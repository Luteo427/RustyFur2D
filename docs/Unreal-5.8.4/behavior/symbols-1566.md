# Записи 1565001–1566000

[По модулям](README.md) · [Предыдущий том](symbols-1565.md) · [Следующий том](symbols-1567.md)

<a id="sym-1565001"></a>

## SListView::IsItemSelected

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1938 · function

```
bool SListView::IsItemSelected(const ItemType & InItem) const
```

AST · строки 1938–1946

```
1940 Если ( GetSelectionMode() == ESelectionMode::None )
1942   Возвращает false
1945 Возвращает Private_IsItemSelected( InItem )
```

<a id="sym-1565002"></a>

## SListView::SetItemSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1955 · function

```
void SListView::SetItemSelection(const ItemType & InItem,bool bSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

AST · строки 1955–1964

```
1957 Если ( GetSelectionMode() == ESelectionMode::None )
1959   Завершает вызов без значения
1962 Вызывает Private_SetItemSelection(InItem, bSelected, SelectInfo != ESelectInfo::Direct)
1963 Вызывает Private_SignalSelectionChanged(SelectInfo)
```

<a id="sym-1565003"></a>

## SListView::SetItemSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1973 · function

```
void SListView::SetItemSelection(TConstArrayView<ItemType> InItems,bool bSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

AST · строки 1973–1988

```
1975 Если ( InItems.Num() == 0 || GetSelectionMode() == ESelectionMode::None )
1977   Завершает вызов без значения
1980 Перебор — for (const ItemType & Item : InItems)
1982   Вызывает Private_SetItemSelection(Item, bSelected, SelectInfo != ESelectInfo::Direct)
1985   Записывает в SelectInfo значение ESelectInfo::Direct
1987 Вызывает Private_SignalSelectionChanged(SelectInfo)
```

<a id="sym-1565004"></a>

## SListView::ClearSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 1993 · function

```
void SListView::ClearSelection()
```

AST · строки 1993–2002

```
1995 Если ( SelectedItems.Num() == 0 )
1997   Завершает вызов без значения
2000 Вызывает Private_ClearSelection()
2001 Вызывает Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-1565005"></a>

## SListView::SetItemHighlighted

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2012 · function

```
void SListView::SetItemHighlighted(const ItemType & TheItem,bool bHighlighted)
```

Передаёт управление Private_SetItemHighlighted с аргументами TheItem, bHighlighted. Сам вызов записан как отдельная инструкция.

AST · строки 2012–2015

```
2014 Вызывает Private_SetItemHighlighted(TheItem, bHighlighted)
```

<a id="sym-1565006"></a>

## SListView::ClearHighlightedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2020 · function

```
void SListView::ClearHighlightedItems()
```

Передаёт управление Private_ClearHighlightedItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2020–2023

```
2022 Вызывает Private_ClearHighlightedItems()
```

<a id="sym-1565007"></a>

## SListView::GetNumItemsSelected

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2030 · function

```
int32 SListView::GetNumItemsSelected() const
```

Возвращает результат SelectedItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2030–2033

```
2032 Возвращает SelectedItems.Num()
```

<a id="sym-1565008"></a>

## SListView::RebuildList

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2035 · function

```
void SListView::RebuildList()
```

AST · строки 2035–2040

```
2037 Вызывает WidgetGenerator.Clear()
2038 Вызывает PinnedWidgetGenerator.Clear()
2039 Вызывает RequestListRefresh()
```

<a id="sym-1565009"></a>

## SListView::GetSelectedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2047 · function

```
TArray<ItemType> SListView::GetSelectedItems() const
```

AST · строки 2047–2056

```
2049 Объявляет — TArray< ItemType > SelectedItemArray;
2050 Вызывает SelectedItemArray.Empty( SelectedItems.Num() )
2051 Цикл — for( typename TItemSet::TConstIterator SelectedItemIt( SelectedItems ); SelectedItemIt; ++SelectedItemIt )
2053   Вызывает SelectedItemArray.Add( *SelectedItemIt )
2055 Возвращает SelectedItemArray
```

<a id="sym-1565010"></a>

## SListView::GetSelectedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2058 · function

```
int32 SListView::GetSelectedItems(TArray<ItemType> & SelectedItemArray) const
```

AST · строки 2058–2066

```
2060 Вызывает SelectedItemArray.Empty(SelectedItems.Num())
2061 Цикл — for (typename TItemSet::TConstIterator SelectedItemIt(SelectedItems); SelectedItemIt; ++SelectedItemIt)
2063   Вызывает SelectedItemArray.Add(*SelectedItemIt)
2065 Возвращает SelectedItems.Num()
```

<a id="sym-1565011"></a>

## SListView::IsItemVisible

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2075 · function

```
bool SListView::IsItemVisible(ItemType Item) const
```

AST · строки 2075–2078

```
2077 Возвращает WidgetGenerator.GetWidgetForItem(Item).IsValid()
```

<a id="sym-1565012"></a>

## SListView::RequestScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2085 · function

```
void SListView::RequestScrollIntoView(ItemType ItemToView,const uint32 UserIndex=0)
```

AST · строки 2085–2090

```
2087 Записывает в ItemToScrollIntoView значение ItemToView
2088 Записывает в UserRequestingScrollIntoView значение UserIndex
2089 Вызывает RequestLayoutRefresh()
```

<a id="sym-1565013"></a>

## SListView::RequestScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2093 · function

```
void SListView::RequestScrollIntoView(ItemType ItemToView,const uint32 UserIndex,const bool NavigateOnScrollIntoView)
```

AST · строки 2093–2103

```
2095 Если (bNavigateOnScrollIntoView)
2097   Вызывает RequestNavigateToItem(ItemToView, UserIndex)
2099 Иначе
2101   Вызывает RequestScrollIntoView(ItemToView, UserIndex)
```

<a id="sym-1565014"></a>

## SListView::RequestNavigateToItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2110 · function

```
void SListView::RequestNavigateToItem(ItemType Item,const uint32 UserIndex=0)
```

AST · строки 2110–2117

```
2112 Объявляет — TOptional<ItemType> FirstValidItem = Private_FindNextSelectableOrNavigable(Item);
2113 Если (FirstValidItem.IsSet())
2115   Вызывает Private_RequestNavigateToItem(FirstValidItem.GetValue(), UserIndex)
```

<a id="sym-1565015"></a>

## SListView::Private_RequestNavigateToItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2120 · function

```
void SListView::Private_RequestNavigateToItem(ItemType Item,const uint32 UserIndex)
```

AST · строки 2120–2124

```
2122 Записывает в bNavigateOnScrollIntoView значение true
2123 Вызывает RequestScrollIntoView(Item, UserIndex)
```

<a id="sym-1565016"></a>

## SListView::CancelScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2131 · function

```
void SListView::CancelScrollIntoView()
```

AST · строки 2131–2136

```
2133 Записывает в UserRequestingScrollIntoView значение 0
2134 Записывает в bNavigateOnScrollIntoView значение false
2135 Вызывает TListTypeTraits<ItemType>::ResetPtr(ItemToScrollIntoView)
```

<a id="sym-1565017"></a>

## SListView::SetSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2144 · function

```
void SListView::SetSelection(ItemType SoleSelectedItem,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

AST · строки 2144–2151

```
2146 Объявляет — TOptional<ItemType> FirstValidItem = Private_FindNextSelectableOrNavigable(SoleSelectedItem);
2147 Если (FirstValidItem.IsSet())
2149   Вызывает Private_SetSelection(FirstValidItem.GetValue(), SelectInfo)
```

<a id="sym-1565018"></a>

## SListView::Private_SetSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2154 · function

```
void SListView::Private_SetSelection(ItemType SoleSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2154–2158

```
2156 Вызывает SelectedItems.Empty()
2157 Вызывает SetItemSelection( SoleSelectedItem, true, SelectInfo )
```

<a id="sym-1565019"></a>

## SListView::SetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2167 · function

```
void SListView::SetSelectionMode(TAttribute<ESelectionMode::Type> NewSelectionMode)
```

AST · строки 2167–2170

```
2169 Вызывает Private_SetSelectionMode(MoveTemp(NewSelectionMode))
```

<a id="sym-1565020"></a>

## SListView::SetScrollIntoViewAlignment

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2173 · function

```
void SListView::SetScrollIntoViewAlignment(EScrollIntoViewAlignment NewScrollIntoViewAlignment)
```

Выполняет присваивание ScrollIntoViewAlignment из NewScrollIntoViewAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2173–2176

```
2175 Записывает в ScrollIntoViewAlignment значение NewScrollIntoViewAlignment
```

<a id="sym-1565021"></a>

## SListView::SetReturnFocusToSelection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2178 · function

```
void SListView::SetReturnFocusToSelection(bool bEnabled)
```

Выполняет присваивание bReturnFocusToSelection из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2178–2181

```
2180 Записывает в bReturnFocusToSelection значение bEnabled
```

<a id="sym-1565022"></a>

## SListView::SetEnableProximateEntryNavigation

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2184 · function

```
void SListView::SetEnableProximateEntryNavigation(bool bEnabled)
```

Выполняет присваивание bEnableProximateEntryNavigation из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2184–2187

```
2186 Записывает в bEnableProximateEntryNavigation значение bEnabled
```

<a id="sym-1565023"></a>

## SListView::WidgetFromItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2196 · function

```
TSharedPtr<ITableRow> SListView::WidgetFromItem(const ItemType & InItem) const
```

AST · строки 2196–2201

```
2198 Объявляет — TSharedPtr<ITableRow> ItemWidget = WidgetGenerator.GetWidgetForItem(InItem);
2200 Возвращает ItemWidget != nullptr ? ItemWidget : PinnedWidgetGenerator.GetWidgetForItem(InItem)
```

<a id="sym-1565024"></a>

## SListView::AddReferencedObjects

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2209 · function

```
void SListView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2209–2212

```
2211 Вызывает TListTypeTraits<ItemType>::AddReferencedObjects( Collector, WidgetGenerator.ItemsWithGeneratedWidgets, SelectedItems, WidgetGenerator.WidgetMapToItem )
```

<a id="sym-1565025"></a>

## SListView::GetReferencerName

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2213 · function

```
FString SListView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SListView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2213–2216

```
2215 Возвращает TEXT("SListView")
```

<a id="sym-1565026"></a>

## SListView::GetMaxRowSizeForColumn

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2226 · function

```
FVector2D SListView::GetMaxRowSizeForColumn(const FName & ColumnId,EOrientation ColumnOrientation)
```

AST · строки 2226–2243

```
2228 Объявляет — FVector2D MaxSize = FVector2D::ZeroVector;
2230 Цикл — for (auto It = WidgetGenerator.WidgetMapToItem.CreateConstIterator(); It; ++It)
2232   Объявляет — const ITableRow* TableRow = It.Key();
2233   Объявляет — FVector2D NewMaxSize = TableRow->GetRowSizeForColumn(ColumnId);
2236   Если (NewMaxSize.Component(ColumnOrientation) > MaxSize.Component(ColumnOrientation))
2238     Записывает в MaxSize значение NewMaxSize
2242 Возвращает MaxSize
```

<a id="sym-1565027"></a>

## SListView::OnSelectionModeChanged

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2246 · function

```
void SListView::OnSelectionModeChanged(ESelectionMode::Type OldSelectionMode,ESelectionMode::Type NewSelectionMode)
```

AST · строки 2246–2269

```
2248 Если (OldSelectionMode != NewSelectionMode)
2250   Если (NewSelectionMode == ESelectionMode::None)
2252     Вызывает ClearSelection()
2254   Иначе
2254     Если (OldSelectionMode == ESelectionMode::Multi)
2257       Если (SelectedItems.Num() == 1)
2259         Вызывает SetSelection(*SelectedItems.CreateIterator())
2261       Иначе
2265         Вызывает ClearSelection()
```

<a id="sym-1565028"></a>

## SListView::GetDefaultDebugDelegate

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2271 · function

```
FOnItemToString_Debug SListView::GetDefaultDebugDelegate()
```

Возвращает результат FOnItemToString_Debug::CreateStatic с аргументами TListTypeTraits<ItemType>::DebugDump. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2271–2274

```
2273 Возвращает FOnItemToString_Debug::CreateStatic(TListTypeTraits<ItemType>::DebugDump)
```

<a id="sym-1565029"></a>

## SListView::ScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2281 · function

```
EScrollIntoViewResult SListView::ScrollIntoView(const FGeometry & ListViewGeometry)
```

AST · строки 2281–2478

```
2283 Объявляет — bool bHandledByPixelScroll = false;
2284 Если (PendingProximateNavType == EUINavigation::Invalid)
2286   Если (TSharedPtr<SWidget> ClippedWidget = PendingScrollContextWidget.Pin())
2288     Вызывает PendingScrollContextWidget.Reset()
2290     Объявляет — const FGeometry& WidgetGeo = ClippedWidget->GetCachedGeometry();
2291     Объявляет — const float ScrollDelta = ComputeScrollDeltaForAlignment(ListViewGeometry, WidgetGeo);
2292     Если (ScrollDelta != 0.f)
2294       Вызывает this->ScrollBy(ListViewGeometry, ScrollDelta, EAllowOverscroll::No)
2295       Записывает в bHandledByPixelScroll значение true
2300 Если (bHandledByPixelScroll && TListTypeTraits<ItemType>::IsPtrValid(ItemToScrollIntoView))
2302   Вызывает TListTypeTraits<ItemType>::ResetPtr(ItemToScrollIntoView)
2304 Иначе
2304   Если (HasValidItemsSource() && TListTypeTraits<ItemType>::IsPtrValid(ItemToScrollIntoView))
2306     Объявляет — const TArrayView<const ItemType> Items = GetItems();
2307     Объявляет — const int32 IndexOfItem = Items.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( ItemToScrollIntoView ) );
2308     Если (IndexOfItem != INDEX_NONE)
2310       Объявляет — double NumLiveWidgets = GetNumLiveWidgets();
2311       Если (NumLiveWidgets == 0. && IsPendingRefresh())
2314         Записывает в NumLiveWidgets значение LastGenerateResults.ExactNumLinesOnScreen
2318         Если (NumLiveWidgets == 0)
2320           Возвращает EScrollIntoViewResult::Deferred
2324       Вызывает EndInertialScrolling()
2329       Объявляет — bool bHandledByPixelAlignment = false;
2330       Если (bEnableProximateEntryNavigation)
2332         Если (TSharedPtr<ITableRow> TableRow = WidgetFromItem(Items[IndexOfItem]))
2334           Объявляет — const FGeometry& WidgetGeo = TableRow->AsWidget()->GetCachedGeometry();
2335           Объявляет — const float ScrollDelta = ComputeScrollDeltaForAlignment(ListViewGeometry, WidgetGeo);
2337           Если (ScrollDelta != 0.f)
2339             Вызывает this->ScrollBy(ListViewGeometry, ScrollDelta, EAllowOverscroll::No)
2341           Записывает в bHandledByPixelAlignment значение true
2348       Если (!bHandledByPixelAlignment)
2350         Объявляет — const int32 NumFullEntriesInView = (int32)(FMath::FloorToDouble(CurrentScrollOffset + NumLiveWidgets) - FMath::CeilToDouble(CurrentScrollOffset));
2354         Объявляет — const double MinDisplayedIndex = bNavigateOnScrollIntoView ? FMath::FloorToDouble(CurrentScrollOffset) : FMath::CeilToDouble(CurrentScrollOffset);
2355         Объявляет — const double MaxDisplayedIndex = bNavigateOnScrollIntoView ? FMath::CeilToDouble(CurrentScrollOffset + NumFullEntriesInView) : FMath::FloorToDouble(CurrentScrollOffset + NumFullEntriesInView);
2356         Объявляет — const bool bForceAlignmentScroll = (ScrollIntoViewAlignment == EScrollIntoViewAlignment::TopOrLeft || ScrollIntoViewAlignment == EScrollIntoViewAlignment::BottomOrRight);
2358         Объявляет — const bool bTargetNotGeneratedForNav = bNavigateOnScrollIntoView && !WidgetFromItem(Items[IndexOfItem]).IsValid();
2360         Если (IndexOfItem < MinDisplayedIndex || IndexOfItem > MaxDisplayedIndex || bForceAlignmentScroll || bTargetNotGeneratedForNav)
2363           Объявляет — double NewScrollOffset = IndexOfItem;
2365           Выбор ветви — switch (ScrollIntoViewAlignment)
2367             Ветка EScrollIntoViewAlignment::CenterAligned
2368               Если (bTargetNotGeneratedForNav && IndexOfItem > MaxDisplayedIndex)
2370                 Обновляет NewScrollOffset операцией -= с (NumLiveWidgets - 1.0)
2372               Иначе
2374                 Обновляет NewScrollOffset операцией -= с (NumLiveWidgets / 2.0)
2376               Выходит из ближайшего цикла или switch — break;
2378             Ветка EScrollIntoViewAlignment::IntoView
2379               Если (IndexOfItem > MaxDisplayedIndex)
2382                 Обновляет NewScrollOffset операцией -= с (NumLiveWidgets - 1.0)
2386               Выходит из ближайшего цикла или switch — break;
2388             Ветка EScrollIntoViewAlignment::TopOrLeft
2390               Записывает в NewScrollOffset значение IndexOfItem
2391               Выходит из ближайшего цикла или switch — break;
2393             Ветка EScrollIntoViewAlignment::BottomOrRight
2395               Записывает в NewScrollOffset значение IndexOfItem - (NumLiveWidgets - 1.0)
2396               Выходит из ближайшего цикла или switch — break;
2400           Объявляет — const double MaxScrollOffset = FMath::Max(0.0, static_cast<double>(Items.Num()) - NumLiveWidgets);
2401           Записывает в NewScrollOffset значение FMath::Clamp<double>(NewScrollOffset, 0.0, MaxScrollOffset)
2403           Вызывает SetScrollOffset((float)NewScrollOffset)
2405         Иначе
2405           Если (bNavigateOnScrollIntoView)
2407             Если (TSharedPtr<ITableRow> TableRow = WidgetFromItem(Items[IndexOfItem]))
2409               Объявляет — const FGeometry& WidgetGeometry = TableRow->AsWidget()->GetCachedGeometry();
2410               Объявляет — const FTableViewDimensions WidgetTopLeft(this->Orientation, WidgetGeometry.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
2411               Объявляет — const FTableViewDimensions ListViewTopLeft(this->Orientation, ListViewGeometry.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
2413               Объявляет — double NewScrollOffset = DesiredScrollOffset;
2414               Если (WidgetTopLeft.ScrollAxis < ListViewTopLeft.ScrollAxis)
2416                 Записывает в NewScrollOffset значение static_cast<double>(IndexOfItem) - NavigationScrollOffset
2418               Иначе
2420                 Объявляет — const FVector2D BottomRight(1.f, 1.f);
2421                 Объявляет — const FTableViewDimensions WidgetBottomRight(this->Orientation, WidgetGeometry.GetAbsolutePositionAtCoordinates(BottomRight));
2422                 Объявляет — const FTableViewDimensions ListViewBottomRight(this->Orientation, ListViewGeometry.GetAbsolutePositionAtCoordinates(BottomRight));
2424                 Если (WidgetBottomRight.ScrollAxis > ListViewBottomRight.ScrollAxis)
2426                   Объявляет — float DistanceRemaining = WidgetBottomRight.ScrollAxis - ListViewBottomRight.ScrollAxis;
2427                   Объявляет — float AdditionalOffset = 0.f;
2428                   Перебор — for (const ItemType& ItemWithWidget : WidgetGenerator.ItemsWithGeneratedWidgets)
2430                     Объявляет — FTableViewDimensions WidgetAbsoluteDimensions(this->Orientation, WidgetGenerator.GetWidgetForItem(ItemWithWidget)->AsWidget()->GetCachedGeometry().GetAbsoluteSize());
2431                     Если (WidgetAbsoluteDimensions.ScrollAxis < DistanceRemaining)
2433                       Обновляет DistanceRemaining операцией -= с WidgetAbsoluteDimensions.ScrollAxis
2434                       Обновляет AdditionalOffset операцией += с 1.f
2436                     Иначе
2438                       Обновляет AdditionalOffset операцией += с DistanceRemaining / WidgetAbsoluteDimensions.ScrollAxis
2439                       Записывает в DistanceRemaining значение 0.f
2440                       Выходит из ближайшего цикла или switch — break;
2444                   Записывает в NewScrollOffset значение DesiredScrollOffset + AdditionalOffset
2448               Если (NewScrollOffset != DesiredScrollOffset)
2450                 Вызывает SetScrollOffset((float)NewScrollOffset)
2456       Вызывает RequestLayoutRefresh()
2458       Записывает в ItemToNotifyWhenInView значение ItemToScrollIntoView
2461     Вызывает TListTypeTraits<ItemType>::ResetPtr(ItemToScrollIntoView)
2464 Если (TListTypeTraits<ItemType>::IsPtrValid(ItemToNotifyWhenInView))
2466   Если (this->bEnableAnimatedScrolling)
2469     Объявляет — const bool bHasWidgetForItem = WidgetFromItem(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(ItemToNotifyWhenInView)).IsValid();
2470     Возвращает bHasWidgetForItem ? EScrollIntoViewResult::Success : EScrollIntoViewResult::Deferred
2473 Иначе
2475   Возвращает EScrollIntoViewResult::Failure
2477 Возвращает EScrollIntoViewResult::Success
```

<a id="sym-1565030"></a>

## SListView::NotifyItemScrolledIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2480 · function

```
void SListView::NotifyItemScrolledIntoView()
```

AST · строки 2480–2511

```
2483 Если ( TListTypeTraits<ItemType>::IsPtrValid( ItemToNotifyWhenInView ) )
2485   Объявляет — ItemType NonNullItemToNotifyWhenInView = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( ItemToNotifyWhenInView );
2486   Объявляет — TSharedPtr<ITableRow> Widget = WidgetGenerator.GetWidgetForItem(NonNullItemToNotifyWhenInView);
2488   Если (Widget.IsValid())
2490     Если (bNavigateOnScrollIntoView)
2492       Записывает в SelectorItem значение NonNullItemToNotifyWhenInView
2493       Вызывает NavigateToWidget(UserRequestingScrollIntoView, Widget->AsWidget(), ENavigationSource::FocusedWidget, NavigationTypeOnScrollIntoView)
2494       Записывает в NavigationTypeOnScrollIntoView значение EUINavigation::Invalid
2497     Вызывает OnItemScrolledIntoView.ExecuteIfBound(NonNullItemToNotifyWhenInView, Widget)
2500   Записывает в bNavigateOnScrollIntoView значение false
2502   Вызывает TListTypeTraits<ItemType>::ResetPtr(ItemToNotifyWhenInView)
2504 Иначе
2504   Если (!TListTypeTraits<ItemType>::IsPtrValid(ItemToScrollIntoView))
2509     Записывает в bNavigateOnScrollIntoView значение false
```

<a id="sym-1565031"></a>

## SListView::NotifyFinishedScrolling

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2513 · function

```
void SListView::NotifyFinishedScrolling()
```

Передаёт управление OnFinishedScrolling.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2513–2516

```
2515 Вызывает OnFinishedScrolling.ExecuteIfBound()
```

<a id="sym-1565032"></a>

## SListView::NotifyTouchStart

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2518 · function

```
void SListView::NotifyTouchStart()
```

Передаёт управление OnTouchStart.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2518–2521

```
2520 Вызывает OnTouchStart.ExecuteIfBound()
```

<a id="sym-1565033"></a>

## SListView::NotifyTouchMove

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2523 · function

```
void SListView::NotifyTouchMove()
```

Передаёт управление OnTouchMove.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2523–2526

```
2525 Вызывает OnTouchMove.ExecuteIfBound()
```

<a id="sym-1565034"></a>

## SListView::NotifyTouchEnd

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2528 · function

```
void SListView::NotifyTouchEnd()
```

Передаёт управление OnTouchEnd.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2528–2531

```
2530 Вызывает OnTouchEnd.ExecuteIfBound()
```

<a id="sym-1565035"></a>

## SListView::ScrollBy

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2533 · function

```
float SListView::ScrollBy(const FGeometry & MyGeometry,float ScrollByAmountInSlateUnits,EAllowOverscroll InAllowOverscroll)
```

AST · строки 2533–2684

```
2535 Объявляет — auto DoubleFractional = [](double Value) -> double { return Value - FMath::TruncToDouble(Value); };
2540 Если (InAllowOverscroll == EAllowOverscroll::No)
2543   Если (DesiredScrollOffset < UE_KINDA_SMALL_NUMBER && ScrollByAmountInSlateUnits < 0)
2545     Возвращает 0.0f
2549   Если (bWasAtEndOfList && ScrollByAmountInSlateUnits > 0)
2551     Возвращает 0.0f
2555 Объявляет — float AbsScrollByAmount = FMath::Abs( ScrollByAmountInSlateUnits );
2556 Объявляет — int32 StartingItemIndex = (int32)CurrentScrollOffset;
2557 Объявляет — double NewScrollOffset = DesiredScrollOffset;
2559 Объявляет — const bool bWholeListVisible = DesiredScrollOffset == 0.0 && bWasAtEndOfList;
2560 Если ( InAllowOverscroll == EAllowOverscroll::Yes && Overscroll.ShouldApplyOverscroll(DesiredScrollOffset == 0.0, bWasAtEndOfList, ScrollByAmountInSlateUnits ) )
2562   Объявляет — const float UnclampedScrollDelta = FMath::Sign(ScrollByAmountInSlateUnits) * AbsScrollByAmount;
2563   Объявляет — const float ActuallyScrolledBy = Overscroll.ScrollBy(MyGeometry, UnclampedScrollDelta);
2564   Если (ActuallyScrolledBy != 0.0f)
2566     Вызывает this->RequestLayoutRefresh()
2568   Возвращает ActuallyScrolledBy
2570 Иначе
2570   Если (!bWholeListVisible)
2578     Объявляет — const TArrayView<const ItemType> Items = GetItems();
2579     Если (Items.Num() > 0)
2581       Объявляет — int32 ItemIndex = StartingItemIndex;
2582       Объявляет — const float LayoutScaleMultiplier = MyGeometry.GetAccumulatedLayoutTransform().GetScale();
2583       Цикл с условием — while( AbsScrollByAmount != 0 && ItemIndex < Items.Num() && ItemIndex >= 0 )
2585         Объявляет — const ItemType& CurItem = Items[ItemIndex];
2586         Если (!TListTypeTraits<ItemType>::IsPtrValid(CurItem))
2589           Операция — ++ItemIndex
2590           Переходит к следующей итерации — continue;
2593         Объявляет — TSharedPtr<ITableRow> RowWidget = WidgetGenerator.GetWidgetForItem( CurItem );
2594         Если (!RowWidget.IsValid())
2598           Записывает в RowWidget значение this->GenerateNewWidget( CurItem )
2602           Вызывает RowWidget->SetIndexInList(ItemIndex)
2605           Вызывает WidgetGenerator.OnItemSeen( CurItem, RowWidget.ToSharedRef() )
2607           Вызывает RowWidget->AsWidget()->SlatePrepass(LayoutScaleMultiplier)
2610         Объявляет — const FTableViewDimensions WidgetDimensions(this->Orientation, RowWidget->AsWidget()->GetDesiredSize());
2611         Если (ScrollByAmountInSlateUnits > 0)
2613           Объявляет — const float RemainingDistance = WidgetDimensions.ScrollAxis * (float)(1.0 - DoubleFractional(NewScrollOffset));
2615           Если (AbsScrollByAmount > RemainingDistance)
2617             Если (ItemIndex != Items.Num())
2619               Обновляет AbsScrollByAmount операцией -= с RemainingDistance
2620               Записывает в NewScrollOffset значение 1.0 + (int32)NewScrollOffset
2621               Операция — ++ItemIndex
2623             Иначе
2625               Записывает в NewScrollOffset значение Items.Num()
2626               Выходит из ближайшего цикла или switch — break;
2629           Иначе
2629             Если ( AbsScrollByAmount == RemainingDistance)
2631               Записывает в NewScrollOffset значение 1.0 + (int32)NewScrollOffset
2632               Выходит из ближайшего цикла или switch — break;
2634             Иначе
2636               Записывает в NewScrollOffset значение (int32)NewScrollOffset + (1.0 - ((RemainingDistance - AbsScrollByAmount) / WidgetDimensions.ScrollAxis))
2637               Выходит из ближайшего цикла или switch — break;
2640         Иначе
2642           Объявляет — float Fractional = FMath::Fractional( (float)NewScrollOffset );
2643           Если ( FMath::IsNearlyEqual(Fractional, 0.f) )
2645             Записывает в Fractional значение 1.0f
2646             Операция — --NewScrollOffset
2649           Объявляет — const float PrecedingDistance = WidgetDimensions.ScrollAxis * Fractional;
2651           Если ( AbsScrollByAmount > PrecedingDistance)
2653             Если ( ItemIndex != 0 )
2655               Обновляет AbsScrollByAmount операцией -= с PrecedingDistance
2656               Обновляет NewScrollOffset операцией -= с DoubleFractional( NewScrollOffset )
2657               Операция — --ItemIndex
2659             Иначе
2661               Записывает в NewScrollOffset значение 0.0
2662               Выходит из ближайшего цикла или switch — break;
2665           Иначе
2665             Если ( AbsScrollByAmount == PrecedingDistance)
2667               Обновляет NewScrollOffset операцией -= с DoubleFractional( NewScrollOffset )
2668               Выходит из ближайшего цикла или switch — break;
2670             Иначе
2672               Записывает в NewScrollOffset значение float(FMath::TruncToInt32(NewScrollOffset)) + ((PrecedingDistance - AbsScrollByAmount) / WidgetDimensions.ScrollAxis)
2673               Выходит из ближайшего цикла или switch — break;
2680     Возвращает ScrollTo( (float)NewScrollOffset )
2683 Возвращает 0
```

<a id="sym-1565036"></a>

## SListView::ScrollBy::__anonf12e5d510302

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2536 · function

```
double SListView::ScrollBy::__anonf12e5d510302(double Value)
```

Лямбда AST · строки 2536–2538

```
2535 Захват лямбды — []
2537 Возвращает Value - FMath::TruncToDouble(Value)
```

<a id="sym-1565037"></a>

## SListView::Private_FindNextSelectableOrNavigableWithIndexAndDirection

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2688 · function

```
TOptional<ItemType> SListView::Private_FindNextSelectableOrNavigableWithIndexAndDirection(const ItemType & InItemToSelect,int32 SelectionIdx,bool bSelectForward)
```

AST · строки 2688–2712

```
2690 Объявляет — ItemType ItemToSelect = InItemToSelect;
2692 Если (OnIsSelectableOrNavigable.IsBound())
2695   Объявляет — const TArrayView<const ItemType> Items = GetItems();
2696   Цикл с условием — while (!OnIsSelectableOrNavigable.Execute(ItemToSelect))
2698     Обновляет SelectionIdx операцией += с (bSelectForward ? 1 : -1)
2699     Если (Items.IsValidIndex(SelectionIdx))
2701       Записывает в ItemToSelect значение Items[SelectionIdx]
2703     Иначе
2706       Возвращает TOptional<ItemType>()
2711 Возвращает TOptional<ItemType>(ItemToSelect)
```

<a id="sym-1565038"></a>

## SListView::Private_FindNextSelectableOrNavigable

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2714 · function

```
TOptional<ItemType> SListView::Private_FindNextSelectableOrNavigable(const ItemType & InItemToSelect)
```

AST · строки 2714–2758

```
2716 Объявляет — ItemType ItemToSelect = InItemToSelect;
2718 Если (OnIsSelectableOrNavigable.IsBound())
2720   Если (!OnIsSelectableOrNavigable.Execute(ItemToSelect))
2722     Объявляет — const TArrayView<const ItemType> Items = GetItems();
2723     Объявляет — int32 NewSelectionIdx = Items.Find(ItemToSelect);
2726     Объявляет — bool bSelectNextItem = true;
2727     Если (SelectedItems.Num() == 1)
2730       Объявляет — NullableItemType LastSelectedItem = *SelectedItems.CreateIterator();
2731       Если (TListTypeTraits<ItemType>::IsPtrValid(LastSelectedItem))
2733         Объявляет — ItemType NonNullLastSelectedItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(LastSelectedItem);
2734         Объявляет — const int32 LastSelectedItemIdx = Items.Find(NonNullLastSelectedItem);
2736         Записывает в bSelectNextItem значение LastSelectedItemIdx < NewSelectionIdx
2741     Тело цикла — do
2743       Обновляет NewSelectionIdx операцией += с (bSelectNextItem ? 1 : -1)
2744       Если (Items.IsValidIndex(NewSelectionIdx))
2746         Записывает в ItemToSelect значение Items[NewSelectionIdx]
2748       Иначе
2751         Возвращает TOptional<ItemType>()
2741     Условие продолжения — (!OnIsSelectableOrNavigable.Execute(ItemToSelect))
2757 Возвращает TOptional<ItemType>(ItemToSelect)
```

<a id="sym-1565039"></a>

## SListView::NavigationSelect

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2767 · function

```
void SListView::NavigationSelect(const ItemType & InItemToSelect,const FInputEvent & InInputEvent)
```

AST · строки 2767–2815

```
2769 Объявляет — TOptional<ItemType> ItemToSelect = Private_FindNextSelectableOrNavigable(InItemToSelect);
2770 Если (!ItemToSelect.IsSet())
2772   Завершает вызов без значения
2775 Объявляет — const ESelectionMode::Type CurrentSelectionMode = GetSelectionMode();
2777 Если (CurrentSelectionMode != ESelectionMode::None)
2780   Записывает в SelectorItem значение ItemToSelect.GetValue()
2783   Вызывает Private_RequestNavigateToItem(ItemToSelect.GetValue(), InInputEvent.GetUserIndex())
2785   Если (bSelectItemOnNavigation)
2787     Если (CurrentSelectionMode == ESelectionMode::Multi && (InInputEvent.IsShiftDown() || InInputEvent.IsControlDown()))
2790       Если (InInputEvent.IsShiftDown())
2793         Если (!(InInputEvent.IsControlDown()))
2795           Вызывает this->Private_ClearSelection()
2798         Вызывает this->Private_SelectRangeFromCurrentTo(ItemToSelect.GetValue())
2801       Иначе
2803         Вызывает this->Private_SetItemSelection(ItemToSelect.GetValue(), true, true)
2806       Вызывает this->Private_SignalSelectionChanged(ESelectInfo::OnNavigation)
2808     Иначе
2811       Вызывает this->Private_SetSelection(ItemToSelect.GetValue(), ESelectInfo::OnNavigation)
```

<a id="sym-1565040"></a>

## SListView::NavigationSelect

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2820 · function

```
void SListView::NavigationSelect(const ItemType & InItemToSelect,const FNavigationEvent & InNavigationEvent)
```

AST · строки 2820–2826

```
2822 Вызывает NavigationSelect(InItemToSelect, StaticCast<FInputEvent>(InNavigationEvent))
2825 Записывает в NavigationTypeOnScrollIntoView значение bNavigateOnScrollIntoView ? InNavigationEvent.GetNavigationType() : EUINavigation::Invalid
```

<a id="sym-1565041"></a>

## SListView::GetMaxPinnedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2829 · function

```
int32 SListView::GetMaxPinnedItems() const
```

Возвращает результат MaxPinnedItemsAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2829–2832

```
2831 Возвращает MaxPinnedItemsAttribute.Get()
```

<a id="sym-1565042"></a>

## SListView::SetMaxPinnedItems

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2833 · function

```
void SListView::SetMaxPinnedItems(TAttribute<int32> InMaxPinnedItems)
```

AST · строки 2833–2836

```
2835 Вызывает MaxPinnedItemsAttribute.Assign(*this, MoveTemp(InMaxPinnedItems))
```

<a id="sym-1565043"></a>

## SListView::GetMaxPinnedItemsAttribute

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2837 · function

```
TSlateAttributeRef<int32> SListView::GetMaxPinnedItemsAttribute() const
```

AST · строки 2837–2840

```
2839 Возвращает TSlateAttributeRef<int32>{SharedThis(this), MaxPinnedItemsAttribute}
```

<a id="sym-1565044"></a>

## SListView::GetStyle

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2842 · function

```
const FTableViewStyle * SListView::GetStyle() const
```

AST · строки 2842–2842

```
2842 Возвращает Style
```

<a id="sym-1565045"></a>

## SListView::FindProximateBoundaryItem

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2861 · function

```
int32 SListView::FindProximateBoundaryItem(TSharedPtr<SWidget> SourceWidget,EUINavigation InNavigationType,const TArrayView<const ItemType> & ItemsSourceRef,int32 NumItems,int32 NumItemsPerLine,bool bNavForward) const
```

AST · строки 2861–2952

```
2863 Объявляет — int32 EffectiveNumItems = NumItems;
2864 Если (!bNavForward)
2866   Цикл — for (int32 i = NumItems - 1; i >= 0; --i)
2868     Если (this->WidgetFromItem(ItemsSourceRef[i]).IsValid())
2870       Записывает в EffectiveNumItems значение i + 1
2871       Выходит из ближайшего цикла или switch — break;
2876 Если (!SourceWidget.IsValid())
2878   Возвращает bNavForward ? 0 : ((EffectiveNumItems - 1) / NumItemsPerLine) * NumItemsPerLine
2884 Объявляет — const EUINavigation NavType = InNavigationType;
2885 Объявляет — const bool bCompareOnXAxis = (NavType == EUINavigation::Down || NavType == EUINavigation::Up);
2890 Объявляет — const bool bNavIsCrossAxis = (Orientation == Orient_Vertical && (NavType == EUINavigation::Left || NavType == EUINavigation::Right)) || (Orientation == Orient_Horizontal && (NavType == EUINavigation::Up || NavType == EUINavigation::Down));
2894 Объявляет — const int32 BoundaryLineStart = bNavIsCrossAxis ? 0 : bNavForward ? 0 : ((EffectiveNumItems - 1) / NumItemsPerLine) * NumItemsPerLine;
2897 Объявляет — const int32 BoundaryLineEnd = bNavIsCrossAxis ? EffectiveNumItems - 1 : bNavForward ? FMath::Min(NumItemsPerLine, EffectiveNumItems) - 1 : EffectiveNumItems - 1;
2901 Объявляет — const FSlateRect SourceBounds = SourceWidget->GetCachedGeometry().GetRenderBoundingRect();
2902 Объявляет — const float SourceCrossCenter = bCompareOnXAxis ? (SourceBounds.Left + SourceBounds.Right) * 0.5f : (SourceBounds.Top + SourceBounds.Bottom) * 0.5f;
2907 Объявляет — int32 BestIndex = BoundaryLineStart;
2908 Объявляет — float BestDist = TNumericLimits<float>::Max();
2910 Цикл — for (int32 Idx = BoundaryLineStart; Idx <= BoundaryLineEnd; ++Idx)
2912   Объявляет — const TSharedPtr<ITableRow> Row = this->WidgetFromItem(ItemsSourceRef[Idx]);
2913   Если (!Row.IsValid())
2915     Переходит к следующей итерации — continue;
2917   Объявляет — const FSlateRect RowBounds = Row->AsWidget()->GetCachedGeometry().GetRenderBoundingRect();
2918   Объявляет — const float ItemCrossCenter = bCompareOnXAxis ? (RowBounds.Left + RowBounds.Right) * 0.5f : (RowBounds.Top + RowBounds.Bottom) * 0.5f;
2921   Объявляет — const float Dist = FMath::Abs(ItemCrossCenter - SourceCrossCenter);
2922   Если (Dist < BestDist)
2924     Записывает в BestDist значение Dist
2925     Записывает в BestIndex значение Idx
2929 Если (BestDist < TNumericLimits<float>::Max())
2931   Возвращает BestIndex
2935 Если (NumItemsPerLine > 1)
2937   Объявляет — const FSlateRect ListBounds = this->GetCachedGeometry().GetRenderBoundingRect();
2938   Объявляет — const float ListExtent = bCompareOnXAxis ? FMath::Max(ListBounds.Right - ListBounds.Left, 1.0f) : FMath::Max(ListBounds.Bottom - ListBounds.Top, 1.0f);
2941   Объявляет — const float ListOrigin = bCompareOnXAxis ? ListBounds.Left : ListBounds.Top;
2942   Объявляет — const float NormalizedPos = FMath::Clamp((SourceCrossCenter - ListOrigin) / ListExtent, 0.0f, 1.0f);
2943   Объявляет — const int32 ColumnIdx = FMath::Clamp(FMath::FloorToInt(NormalizedPos * static_cast<float>(NumItemsPerLine)), 0, NumItemsPerLine - 1);
2944   Объявляет — const int32 CandidateIdx = BoundaryLineStart + ColumnIdx;
2945   Если (ItemsSourceRef.IsValidIndex(CandidateIdx))
2947     Возвращает CandidateIdx
2951 Возвращает BoundaryLineStart
```

<a id="sym-1565046"></a>

## SListView::TryResolveProximateFocusEntry

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 2962 · function

```
void SListView::TryResolveProximateFocusEntry(NullableItemType & ItemNavigatedTo,const FFocusEvent & InFocusEvent) const
```

AST · строки 2962–3000

```
2964 Если (!bEnableProximateEntryNavigation)
2966   Завершает вызов без значения
2969 Если (!TListTypeTraits<ItemType>::IsPtrValid(ItemNavigatedTo))
2971   Если (const TSharedPtr<UE::Slate::Private::FListViewNavigationContext> NavContext = FSlateApplication::Get().GetPendingNavigationContext<UE::Slate::Private::FListViewNavigationContext>(InFocusEvent.GetUser()))
2974     Объявляет — const TArrayView<const ItemType> Items = this->GetItems();
2975     Объявляет — const int32 NumItems = Items.Num();
2976     Объявляет — const int32 NumPerLine = this->GetNumItemsPerLine();
2977     Если (NumItems > 0 && NumPerLine > 0)
2979       Объявляет — const bool bNavForward = (NavContext->NavigationType == EUINavigation::Down || NavContext->NavigationType == EUINavigation::Right);
2980       Объявляет — const int32 ProximateIdx = FindProximateBoundaryItem(NavContext->SourceWidget.Pin(), NavContext->NavigationType, Items, NumItems, NumPerLine, bNavForward);
2981       Если (Items.IsValidIndex(ProximateIdx))
2983         Записывает в ItemNavigatedTo значение Items[ProximateIdx]
2986     Вызывает FSlateApplication::Get().ClearPendingNavigationContext(InFocusEvent.GetUser())
2991 Если (!TListTypeTraits<ItemType>::IsPtrValid(ItemNavigatedTo) && TListTypeTraits<ItemType>::IsPtrValid(SelectorItem) && InFocusEvent.GetCause() == EFocusCause::SetDirectly)
2993   Записывает в ItemNavigatedTo значение SelectorItem
2996 Если (!TListTypeTraits<ItemType>::IsPtrValid(ItemNavigatedTo) && this->GetItems().Num() > 0)
2998   Записывает в ItemNavigatedTo значение this->GetItems()[0]
```

<a id="sym-1565047"></a>

## SListView::SyncSelectorItemFromFocusPath

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3008 · function

```
void SListView::SyncSelectorItemFromFocusPath(const FWidgetPath & InWidgetPath,uint32 UserIndex)
```

AST · строки 3008–3051

```
3010 Объявляет — bool bWasUnset = !TListTypeTraits<ItemType>::IsPtrValid(SelectorItem);
3012 Объявляет — bool bFoundSelf = false;
3013 Цикл — for (int32 i = 0; i < InWidgetPath.Widgets.Num(); ++i)
3015   Если (!bFoundSelf)
3017     Если (&InWidgetPath.Widgets[i].Widget.Get() == this)
3019       Записывает в bFoundSelf значение true
3021     Переходит к следующей итерации — continue;
3024   Объявляет — const TSharedRef<SWidget>& Candidate = InWidgetPath.Widgets[i].Widget;
3025   Перебор — for (const ItemType& Item : this->GetItems())
3027     Если (const TSharedPtr<ITableRow> Row = this->WidgetFromItem(Item))
3029       Если (Row->AsWidget() == Candidate)
3031         Записывает в SelectorItem значение Item
3032         Если (bWasUnset)
3034           Объявляет — const FGeometry& RowGeo = Row->AsWidget()->GetCachedGeometry();
3035           Объявляет — const FGeometry& ListGeo = this->GetCachedGeometry();
3036           Объявляет — FTableViewDimensions RowStart(this->Orientation, RowGeo.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
3037           Объявляет — FTableViewDimensions RowEnd(this->Orientation, RowGeo.GetAbsolutePositionAtCoordinates(FVector2D(1.f, 1.f)));
3038           Объявляет — FTableViewDimensions ListStart(this->Orientation, ListGeo.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
3039           Объявляет — FTableViewDimensions ListEnd(this->Orientation, ListGeo.GetAbsolutePositionAtCoordinates(FVector2D(1.f, 1.f)));
3040           Объявляет — bool bRowClipped = (RowStart.ScrollAxis < ListStart.ScrollAxis) || (RowEnd.ScrollAxis > ListEnd.ScrollAxis);
3041           Если (bRowClipped)
3043             Вызывает RequestScrollIntoView(Item, UserIndex)
3046         Завершает вызов без значения
```

<a id="sym-1565048"></a>

## SListView::ComputeScrollDeltaForAlignment

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3054 · function

```
float SListView::ComputeScrollDeltaForAlignment(const FGeometry & ListGeo,const FGeometry & WidgetGeo) const
```

AST · строки 3054–3113

```
3058 Объявляет — const FVector2f WidgetStartLocal = ListGeo.AbsoluteToLocal(WidgetGeo.GetAbsolutePositionAtCoordinates(FVector2f(0.f, 0.f)));
3059 Объявляет — const FVector2f WidgetEndLocal = ListGeo.AbsoluteToLocal(WidgetGeo.GetAbsolutePositionAtCoordinates(FVector2f(1.f, 1.f)));
3060 Объявляет — const float ListSizeOnScrollAxis = (Orientation == Orient_Vertical) ? ListGeo.GetLocalSize().Y : ListGeo.GetLocalSize().X;
3061 Объявляет — const float WidgetStart = (Orientation == Orient_Vertical) ? WidgetStartLocal.Y : WidgetStartLocal.X;
3062 Объявляет — const float WidgetEnd = (Orientation == Orient_Vertical) ? WidgetEndLocal.Y : WidgetEndLocal.X;
3063 Объявляет — const float ListStart = 0.f;
3064 Объявляет — const float ListEnd = ListSizeOnScrollAxis;
3065 Объявляет — const float TopAlignDelta = WidgetStart - ListStart;
3067 Объявляет — float ScrollDelta = 0.f;
3068 Выбор ветви — switch (ScrollIntoViewAlignment)
3070   Ветка EScrollIntoViewAlignment::IntoView
3071     Если (WidgetEnd > ListEnd)
3073       Записывает в ScrollDelta значение WidgetEnd - ListEnd
3075     Иначе
3075       Если (WidgetStart < ListStart)
3077         Записывает в ScrollDelta значение WidgetStart - ListStart
3079     Если (ScrollDelta > 0.f)
3081       Записывает в ScrollDelta значение FMath::Min(ScrollDelta, FMath::Max(0.f, WidgetStart - ListStart))
3083     Иначе
3083       Если (ScrollDelta < 0.f)
3085         Записывает в ScrollDelta значение FMath::Max(ScrollDelta, FMath::Min(0.f, WidgetEnd - ListEnd))
3087     Выходит из ближайшего цикла или switch — break;
3088   Ветка EScrollIntoViewAlignment::CenterAligned
3089     Если ((WidgetEnd - WidgetStart) > ListSizeOnScrollAxis)
3091       Записывает в ScrollDelta значение TopAlignDelta
3093     Иначе
3095       Записывает в ScrollDelta значение ((WidgetStart + WidgetEnd) * 0.5f) - (ListSizeOnScrollAxis * 0.5f)
3097     Выходит из ближайшего цикла или switch — break;
3098   Ветка EScrollIntoViewAlignment::TopOrLeft
3099     Записывает в ScrollDelta значение TopAlignDelta
3100     Выходит из ближайшего цикла или switch — break;
3101   Ветка EScrollIntoViewAlignment::BottomOrRight
3102     Записывает в ScrollDelta значение WidgetEnd - ListEnd
3103     Выходит из ближайшего цикла или switch — break;
3104   Ветка default
3105     Выходит из ближайшего цикла или switch — break;
3108 Если ((WidgetStart - ScrollDelta) < ListStart)
3110   Записывает в ScrollDelta значение TopAlignDelta
3112 Возвращает ScrollDelta
```

<a id="sym-1565049"></a>

## SListView::ScrollNestedClippedWidgetIntoView

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3121 · function

```
void SListView::ScrollNestedClippedWidgetIntoView(const SWidget & InWidget)
```

AST · строки 3121–3141

```
3123 Если (bNavigateOnScrollIntoView)
3123   Завершает вызов без значения
3125 Объявляет — const FGeometry& ListGeo = this->GetCachedGeometry();
3126 Объявляет — const FGeometry& WidgetGeo = InWidget.GetCachedGeometry();
3127 Объявляет — FTableViewDimensions WidgetStart(this->Orientation, WidgetGeo.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
3128 Объявляет — FTableViewDimensions WidgetEnd(this->Orientation, WidgetGeo.GetAbsolutePositionAtCoordinates(FVector2D(1.f, 1.f)));
3129 Объявляет — FTableViewDimensions ListStart(this->Orientation, ListGeo.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector));
3130 Объявляет — FTableViewDimensions ListEnd(this->Orientation, ListGeo.GetAbsolutePositionAtCoordinates(FVector2D(1.f, 1.f)));
3132 Объявляет — const bool bClipped = (WidgetEnd.ScrollAxis > ListEnd.ScrollAxis) || (WidgetStart.ScrollAxis < ListStart.ScrollAxis);
3135 Если (bClipped)
3138   Записывает в PendingScrollContextWidget значение ConstCastSharedRef<SWidget>(InWidget.AsShared())
3139   Вызывает RequestLayoutRefresh()
```

<a id="sym-1565050"></a>

## SListView::FGenerationPassGuard::FGenerationPassGuard

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3301 · function

```
SListView::FGenerationPassGuard::FGenerationPassGuard(FWidgetGenerator & InGenerator)
```

AST · строки 3301–3306

```
3302 Инициализирует — : Generator(InGenerator)
3305 Вызывает Generator.OnBeginGenerationPass()
```

<a id="sym-1565051"></a>

## SListView::FGenerationPassGuard::~FGenerationPassGuard

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3308 · function

```
SListView::FGenerationPassGuard::~FGenerationPassGuard()
```

Передаёт управление Generator.OnEndGenerationPass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3308–3312

```
3311 Вызывает Generator.OnEndGenerationPass()
```

<a id="sym-1565052"></a>

## SListView::PrivateRegisterAttributes

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3317 · function

```
void SListView::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 3317–3328

```
3319 Операция — struct FInvalidation { static void RequestLayoutRefresh(SWidget& OwningWidget) { static_cast<SListView<ItemType>&>(OwningWidget).RequestLayoutRefresh(); } }
3326 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, MaxPinnedItemsAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::RequestLayoutRefresh))
```

<a id="sym-1565053"></a>

## SListView::PrivateRegisterAttributes::FInvalidation::RequestLayoutRefresh

Source/Runtime/Slate/Public/Widgets/Views/SListView.h, строка 3321 · function

```
void SListView::PrivateRegisterAttributes::FInvalidation::RequestLayoutRefresh(SWidget & OwningWidget)
```

AST · строки 3321–3324

```
3323 Вызывает static_cast<SListView<ItemType>&>(OwningWidget).RequestLayoutRefresh()
```

<a id="sym-1565054"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 67 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTableRowDragEnter,FDragDropEvent const &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTableRowDragEnter,FDragDropEvent const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1565055"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 68 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTableRowDragLeave,FDragDropEvent const &)
```

Явное объявление · строки 68–68

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTableRowDragLeave,FDragDropEvent const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1565056"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 69 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnTableRowDrop,FDragDropEvent const &)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnTableRowDrop,FDragDropEvent const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1565057"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 77 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1565058"></a>

## STableRow::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 94 · prototype

```
STableRow::DECLARE_DELEGATE_RetVal_ThreeParams(TOptional<EItemDropZone>,FOnCanAcceptDrop,const FDragDropEvent &,EItemDropZone,ItemType)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FOnCanAcceptDrop,const FDragDropEvent &,EItemDropZone,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1565059"></a>

## STableRow::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 96 · prototype

```
STableRow::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnAcceptDrop,const FDragDropEvent &,EItemDropZone,ItemType)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnAcceptDrop,const FDragDropEvent &,EItemDropZone,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1565060"></a>

## STableRow::DECLARE_DELEGATE_RetVal_EightParams

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 98 · prototype

```
STableRow::DECLARE_DELEGATE_RetVal_EightParams(int32,FOnPaintDropIndicator,EItemDropZone,const FPaintArgs &,const FGeometry &,const FSlateRect &,FSlateWindowElementList &,int32,const FWidgetStyle &,bool)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnPaintDropIndicator,EItemDropZone,const FPaintArgs &,const FGeometry &,const FSlateRect &,FSlateWindowElementList &,int32,const FWidgetStyle &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:117  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type, Param8Type))
```

<a id="sym-1565061"></a>

## STableRow::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 101 · function

```
STableRow::SLATE_BEGIN_ARGS(STableRow<ItemType>)
```

AST · строки 101–110

```
102 Инициализирует — : _Style( &FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row") ) , _ExpanderStyleSet( &FCoreStyle::Get() ) , _Padding( FMargin(0) ) , _ShowSelection( true ) , _ShowWires( false ) , _bAllowPreselectedItemActivation(false) , _SignalSelectionMode( ETableRowSignalSelectionMode::Deferred ) , _Content()
110 Пустое тело функции.
```

<a id="sym-1565062"></a>

## STableRow::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 112 · function

```
STableRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

Границы Ctags · строки 112–179

```
172 Вызывает ConstructInternal(InArgs, InOwnerTableView)
174 Вызывает ConstructChildren( InOwnerTableView->TableViewMode, InArgs._Padding, InArgs._Content.Widget )
```

<a id="sym-1565063"></a>

## STableRow::ConstructChildren

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 181 · function

```
void STableRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 181–228

```
183 Записывает в this->Content значение InContent
184 Записывает в InnerContentSlot значение nullptr
186 Если ( InOwnerTableMode == ETableViewMode::List || InOwnerTableMode == ETableViewMode::Tile )
189   Операция — this->ChildSlot .Padding( InPadding ) [ InContent ]
195   Записывает в InnerContentSlot значение &ChildSlot.AsSlot()
197 Иначе
200   Объявляет — SHorizontalBox::FSlot* InnerContentSlotNativePtr = nullptr;
203   Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this) ) .StyleSet(ExpanderStyleSet) .ShouldDrawWires(bShowWires) ] + SHorizontalBox::Slot() .FillWidth(1) .Expose( InnerContentSlotNativePtr ) .Padding( InPadding ) [ InContent ] ]
226   Записывает в InnerContentSlot значение InnerContentSlotNativePtr
```

<a id="sym-1565064"></a>

## STableRow::FSlateAccessibleTableRow::FSlateAccessibleTableRow

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 243 · function

```
STableRow::FSlateAccessibleTableRow::FSlateAccessibleTableRow(TWeakPtr<SWidget> InWidget,EAccessibleWidgetType InWidgetType)
```

AST · строки 243–245

```
244 Инициализирует — : FSlateAccessibleWidget(InWidget, InWidgetType)
245 Пустое тело функции.
```

<a id="sym-1565065"></a>

## STableRow::FSlateAccessibleTableRow::AsTableRow

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 248 · function

```
IAccessibleTableRow * STableRow::FSlateAccessibleTableRow::AsTableRow()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 248–251

```
250 Возвращает this
```

<a id="sym-1565066"></a>

## STableRow::FSlateAccessibleTableRow::Select

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 254 · function

```
void STableRow::FSlateAccessibleTableRow::Select()
```

AST · строки 254–275

```
256 Если (Widget.IsValid())
258   Объявляет — TSharedPtr<STableRow<ItemType>> TableRow = StaticCastSharedPtr<STableRow<ItemType>>(Widget.Pin());
259   Если (TableRow->OwnerTablePtr.IsValid())
261     Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = TableRow->OwnerTablePtr.Pin().ToSharedRef();
262     Объявляет — const bool bIsActive = OwnerTable->AsWidget()->HasKeyboardFocus();
264     Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = TableRow->GetItemForThis(OwnerTable))
266       Объявляет — const ItemType& MyItem = *MyItemPtr;
267       Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(MyItem);
268       Вызывает OwnerTable->Private_ClearSelection()
269       Вызывает OwnerTable->Private_SetItemSelection(MyItem, true, true)
271       Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::Direct)
```

<a id="sym-1565067"></a>

## STableRow::FSlateAccessibleTableRow::AddToSelection

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 277 · function

```
void STableRow::FSlateAccessibleTableRow::AddToSelection()
```

AST · строки 277–280

```
278 Пустое тело функции.
```

<a id="sym-1565068"></a>

## STableRow::FSlateAccessibleTableRow::RemoveFromSelection

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 282 · function

```
void STableRow::FSlateAccessibleTableRow::RemoveFromSelection()
```

AST · строки 282–285

```
283 Пустое тело функции.
```

<a id="sym-1565069"></a>

## STableRow::FSlateAccessibleTableRow::IsSelected

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 287 · function

```
bool STableRow::FSlateAccessibleTableRow::IsSelected() const
```

AST · строки 287–295

```
289 Если (Widget.IsValid())
291   Объявляет — TSharedPtr<STableRow<ItemType>> TableRow = StaticCastSharedPtr<STableRow<ItemType>>(Widget.Pin());
292   Возвращает TableRow->IsItemSelected()
294 Возвращает false
```

<a id="sym-1565070"></a>

## STableRow::FSlateAccessibleTableRow::GetOwningTable

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 297 · function

```
TSharedPtr<IAccessibleWidget> STableRow::FSlateAccessibleTableRow::GetOwningTable() const
```

AST · строки 297–309

```
299 Если (Widget.IsValid())
301   Объявляет — TSharedPtr<STableRow<ItemType>> TableRow = StaticCastSharedPtr<STableRow<ItemType>>(Widget.Pin());
302   Если (TableRow->OwnerTablePtr.IsValid())
304     Объявляет — TSharedRef<SWidget> OwningTableWidget = TableRow->OwnerTablePtr.Pin()->AsWidget();
305     Возвращает FSlateAccessibleWidgetCache::GetAccessibleWidgetChecked(OwningTableWidget)
308 Возвращает nullptr
```

<a id="sym-1565071"></a>

## STableRow::CreateAccessibleWidget

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 313 · function

```
TSharedRef<FSlateAccessibleWidget> STableRow::CreateAccessibleWidget()
```

AST · строки 313–319

```
317 Объявляет — EAccessibleWidgetType WidgetType = EAccessibleWidgetType::ListItem;
318 Возвращает MakeShareable<FSlateAccessibleWidget>(new STableRow<ItemType>::FSlateAccessibleTableRow(SharedThis(this), WidgetType))
```

<a id="sym-1565072"></a>

## STableRow::GetDropIndicatorBrush

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 323 · function

```
const FSlateBrush * STableRow::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

AST · строки 323–332

```
325 Выбор ветви — switch (InItemDropZone)
327   Ветка EItemDropZone::AboveItem
327     Возвращает &Style->DropIndicator_Above
327     Выходит из ближайшего цикла или switch — break;
328   Ветка default
329   Ветка EItemDropZone::OntoItem
329     Возвращает &Style->DropIndicator_Onto
329     Выходит из ближайшего цикла или switch — break;
330   Ветка EItemDropZone::BelowItem
330     Возвращает &Style->DropIndicator_Below
330     Выходит из ближайшего цикла или switch — break;
331 Операция — ;
```

<a id="sym-1565073"></a>

## STableRow::PaintSelection

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 334 · function

```
int32 STableRow::PaintSelection(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 334–354

```
336 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
337 Объявляет — const bool bIsActive = OwnerTable->AsWidget()->HasKeyboardFocus();
339 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
341   Если (bIsActive && OwnerTable->Private_UsesSelectorFocus() && OwnerTable->Private_HasSelectorFocus(*MyItemPtr))
343     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), &Style->SelectorFocusedBrush, ESlateDrawEffect::None, Style->SelectorFocusedBrush.GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
353 Возвращает LayerId
```

<a id="sym-1565074"></a>

## STableRow::PaintBorder

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 355 · function

```
int32 STableRow::PaintBorder(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат SBorder::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает SBorder::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1565075"></a>

## STableRow::PaintDropIndicator

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 359 · function

```
int32 STableRow::PaintDropIndicator(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 359–374

```
361 Если (GetItemDropZone().IsSet())
363   Если (PaintDropIndicatorEvent.IsBound())
365     Возвращает PaintDropIndicatorEvent.Execute(GetItemDropZone().GetValue(), Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
367   Иначе
369     Возвращает OnPaintDropIndicator(GetItemDropZone().GetValue(), Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
373 Возвращает LayerId
```

<a id="sym-1565076"></a>

## STableRow::OnPaint

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 377 · function

```
int32 STableRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 377–384

```
379 Записывает в LayerId значение PaintSelection(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
380 Записывает в LayerId значение PaintBorder(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
381 Записывает в LayerId значение PaintDropIndicator(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
383 Возвращает LayerId
```

<a id="sym-1565077"></a>

## STableRow::OnPaintDropIndicator

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 386 · function

```
int32 STableRow::OnPaintDropIndicator(EItemDropZone InItemDropZone,const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 386–427

```
388 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
391 Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(InItemDropZone);
393 Если (OwnerTable->Private_GetOrientation() == Orient_Vertical)
395   Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
405 Иначе
408   Объявляет — const FVector2f LocalSize(AllottedGeometry.GetLocalSize());
409   Объявляет — const FVector2f Pivot(LocalSize * 0.5f);
410   Объявляет — const FVector2f RotatedLocalSize(LocalSize.Y, LocalSize.X);
411   Объявляет — FSlateLayoutTransform RotatedTransform(Pivot - RotatedLocalSize * 0.5f);
413   Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(RotatedLocalSize, RotatedTransform), DropIndicatorBrush, ESlateDrawEffect::None, -UE_HALF_PI, // 90 deg CCW RotatedLocalSize * 0.5f, // Relative center to the flipped FSlateDrawElement::RelativeToElement, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
426 Возвращает LayerId
```

<a id="sym-1565078"></a>

## STableRow::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 436 · function

```
FReply STableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 436–458

```
438 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
440   Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
443   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
447     Объявляет — const bool bWasHandled = OwnerTable->Private_OnItemDoubleClicked(*MyItemPtr);
448     Если (!bWasHandled)
450       Вызывает ToggleExpansion()
453     Возвращает FReply::Handled()
457 Возвращает FReply::Unhandled()
```

<a id="sym-1565079"></a>

## STableRow::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 467 · function

```
FReply STableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 467–525

```
469 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
470 Записывает в bChangedSelectionOnMouseDown значение false
471 Записывает в bDragWasDetected значение false
473 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
475   Объявляет — const ESelectionMode::Type SelectionMode = GetSelectionMode();
476   Если (SelectionMode != ESelectionMode::None)
478     Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
480       Объявляет — const ItemType& MyItem = *MyItemPtr;
481       Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(MyItem);
483       Если (SelectionMode == ESelectionMode::Multi)
485         Если (MouseEvent.IsShiftDown())
487           Вызывает OwnerTable->Private_SelectRangeFromCurrentTo(MyItem)
488           Записывает в bChangedSelectionOnMouseDown значение true
489           Если (SignalSelectionMode == ETableRowSignalSelectionMode::Instantaneous)
491             Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
494         Иначе
494           Если (MouseEvent.IsControlDown())
496             Вызывает OwnerTable->Private_SetItemSelection(MyItem, !bIsSelected, true)
497             Записывает в bChangedSelectionOnMouseDown значение true
498             Если (SignalSelectionMode == ETableRowSignalSelectionMode::Instantaneous)
500               Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
505       Если ((bAllowPreselectedItemActivation || !bIsSelected) && !bChangedSelectionOnMouseDown)
507         Вызывает OwnerTable->Private_ClearSelection()
508         Вызывает OwnerTable->Private_SetItemSelection(MyItem, true, true)
509         Записывает в bChangedSelectionOnMouseDown значение true
510         Если (SignalSelectionMode == ETableRowSignalSelectionMode::Instantaneous)
512           Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
516       Возвращает FReply::Handled() .DetectDrag(SharedThis(this), EKeys::LeftMouseButton) .SetUserFocus(OwnerTable->AsWidget(), EFocusCause::Mouse) .CaptureMouse(SharedThis(this))
524 Возвращает FReply::Unhandled()
```

<a id="sym-1565080"></a>

## STableRow::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 534 · function

```
FReply STableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 534–644

```
536 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
539 Объявляет — TSharedRef< STableViewBase > OwnerTableViewBase = StaticCastSharedRef< SListView<ItemType> >(OwnerTable);
541 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
543   Объявляет — FReply Reply = FReply::Unhandled().ReleaseMouseCapture();
545   Если ( bChangedSelectionOnMouseDown )
547     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
550   Объявляет — const bool bIsUnderMouse = MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition());
551   Если ( HasMouseCapture() )
553     Если ( bIsUnderMouse && !bDragWasDetected )
555       Выбор ветви — switch( GetSelectionMode() )
557         Ветка ESelectionMode::SingleToggle
559           Если ( !bChangedSelectionOnMouseDown )
561             Вызывает OwnerTable->Private_ClearSelection()
562             Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
565           Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
567           Выходит из ближайшего цикла или switch — break;
569         Ветка ESelectionMode::Multi
571           Если ( !bChangedSelectionOnMouseDown && !MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown() )
573             Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
575               Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
576               Если (bIsSelected && OwnerTable->Private_GetNumSelectedItems() > 1)
581                 Вызывает OwnerTable->Private_ClearSelection()
582                 Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
583                 Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
585                 Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
590           Выходит из ближайшего цикла или switch — break;
594     Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
596       Если (OwnerTable->Private_OnItemClicked(*MyItemPtr))
598         Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
602     Если (bChangedSelectionOnMouseDown && !bDragWasDetected && (SignalSelectionMode == ETableRowSignalSelectionMode::Deferred))
604       Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
607     Возвращает Reply
610 Иначе
610   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !OwnerTableViewBase->IsRightClickScrolling() )
615     Выбор ветви — switch( GetSelectionMode() )
617       Ветка ESelectionMode::Single
618       Ветка ESelectionMode::SingleToggle
619       Ветка ESelectionMode::Multi
622         Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
624           Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
627           Если (!bIsSelected)
629             Вызывает OwnerTable->Private_ClearSelection()
630             Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
631             Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
634           Вызывает OwnerTable->Private_OnItemRightClicked(*MyItemPtr, MouseEvent)
636           Возвращает FReply::Handled()
639         Выходит из ближайшего цикла или switch — break;
643 Возвращает FReply::Unhandled()
```

<a id="sym-1565081"></a>

## STableRow::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 646 · function

```
FReply STableRow::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 646–655

```
648 Записывает в bProcessingSelectionTouch значение true
650 Возвращает FReply::Handled() // Drag detect because if this tap turns into a drag, we stop processing // the selection touch. .DetectDrag( SharedThis(this), EKeys::LeftMouseButton )
```

<a id="sym-1565082"></a>

## STableRow::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 657 · function

```
FReply STableRow::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 657–699

```
659 Объявляет — FReply Reply = FReply::Unhandled();
661 Если (bProcessingSelectionTouch)
663   Записывает в bProcessingSelectionTouch значение false
664   Объявляет — const TSharedRef<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
665   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
667     Объявляет — ESelectionMode::Type SelectionMode = GetSelectionMode();
668     Если (SelectionMode != ESelectionMode::None)
670       Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
671       Если (!bIsSelected)
673         Если (SelectionMode != ESelectionMode::Multi)
675           Вызывает OwnerTable->Private_ClearSelection()
677         Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
678         Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
680         Записывает в Reply значение FReply::Handled()
682       Иначе
682         Если (SelectionMode == ESelectionMode::SingleToggle || SelectionMode == ESelectionMode::Multi)
684           Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
685           Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
687           Записывает в Reply значение FReply::Handled()
691     Если (OwnerTable->Private_OnItemClicked(*MyItemPtr))
693       Записывает в Reply значение FReply::Handled()
698 Возвращает Reply
```

<a id="sym-1565083"></a>

## STableRow::OnDragDetected

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 701 · function

```
FReply STableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 701–730

```
703 Если (bProcessingSelectionTouch)
707   Записывает в bProcessingSelectionTouch значение false
708   Возвращает FReply::Handled().CaptureMouse( OwnerTablePtr.Pin()->AsWidget() )
710 Иначе
710   Если ( HasMouseCapture() )
713     Записывает в bDragWasDetected значение true
715     Если ( bChangedSelectionOnMouseDown && SignalSelectionMode == ETableRowSignalSelectionMode::Deferred )
717       Объявляет — TSharedPtr< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin();
718       Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
722 Если (OnDragDetected_Handler.IsBound())
724   Возвращает OnDragDetected_Handler.Execute( MyGeometry, MouseEvent )
726 Иначе
728   Возвращает FReply::Unhandled()
```

<a id="sym-1565084"></a>

## STableRow::OnDragEnter

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 732 · function

```
void STableRow::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 732–738

```
734 Если (OnDragEnter_Handler.IsBound())
736   Вызывает OnDragEnter_Handler.Execute(DragDropEvent)
```

<a id="sym-1565085"></a>

## STableRow::OnDragLeave

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 740 · function

```
void STableRow::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 740–748

```
742 Вызывает SetItemDropZone(TOptional<EItemDropZone>())
744 Если (OnDragLeave_Handler.IsBound())
746   Вызывает OnDragLeave_Handler.Execute(DragDropEvent)
```

<a id="sym-1565086"></a>

## STableRow::ZoneFromPointerPosition

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 751 · function

```
EItemDropZone STableRow::ZoneFromPointerPosition(UE::Slate::FDeprecateVector2DParameter LocalPointerPos,UE::Slate::FDeprecateVector2DParameter LocalSize,EOrientation Orientation)
```

AST · строки 751–769

```
753 Объявляет — const float PointerPos = Orientation == EOrientation::Orient_Horizontal ? LocalPointerPos.X : LocalPointerPos.Y;
754 Объявляет — const float Size = Orientation == EOrientation::Orient_Horizontal ? LocalSize.X : LocalSize.Y;
756 Объявляет — const float ZoneBoundarySu = FMath::Clamp(Size * 0.25f, 3.0f, 10.0f);
757 Если (PointerPos < ZoneBoundarySu)
759   Возвращает EItemDropZone::AboveItem
761 Иначе
761   Если (PointerPos > Size - ZoneBoundarySu)
763     Возвращает EItemDropZone::BelowItem
765   Иначе
767     Возвращает EItemDropZone::OntoItem
```

<a id="sym-1565087"></a>

## STableRow::OnDragOver

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 771 · function

```
FReply STableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 771–797

```
773 Если ( OnCanAcceptDrop.IsBound() )
775   Объявляет — const TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
776   Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
777   Объявляет — const EItemDropZone ItemHoverZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize(), OwnerTable->Private_GetOrientation());
779   Вызывает SetItemDropZone([ItemHoverZone, DragDropEvent, this]() { TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef(); if (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable)) { return OnCanAcceptDrop.Execute(DragDropEvent, ItemHoverZone, *MyItemPtr); } return TOptional<EItemDropZone>(); }())
790   Возвращает FReply::Handled()
792 Иначе
794   Возвращает FReply::Unhandled()
```

<a id="sym-1565088"></a>

## STableRow::OnDragOver::__anon76d0fefa0102

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 780 · function

```
STableRow::OnDragOver::__anon76d0fefa0102()
```

Лямбда AST · строки 780–788

```
779 Захват лямбды — [ItemHoverZone, DragDropEvent, this]
781 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
782 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
784   Возвращает OnCanAcceptDrop.Execute(DragDropEvent, ItemHoverZone, *MyItemPtr)
787 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1565089"></a>

## STableRow::OnDrop

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 799 · function

```
FReply STableRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 799–846

```
801 Объявляет — const FReply Reply = [&]() { if (OnAcceptDrop.IsBound()) { const TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef(); // A drop finishes the drag/drop operation, so we are no longer providing any feedback. SetItemDropZone(TOptional<EItemDropZone>()); // Find item associated with this widget. if (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable)) { // Which physical drop zone is the drop about to be performed onto? const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()); const EItemDropZone HoveredZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize(), OwnerTable->Private_GetOrientation()); // The row gets final say over which zone to drop onto regardless of physical location. const TOptional<EItemDropZone> ReportedZone = OnCanAcceptDrop.IsBound() ? OnCanAcceptDrop.Execute(DragDropEvent, HoveredZone, *MyItemPtr) : HoveredZone; if (ReportedZone.IsSet()) { FReply DropReply = OnAcceptDrop.Execute(DragDropEvent, ReportedZone.GetValue(), *MyItemPtr); if (DropReply.IsEventHandled() && ReportedZone.GetValue() == EItemDropZone::OntoItem) { // Expand the drop target just in case, so that what we dropped is visible. OwnerTable->Private_SetItemExpansion(*MyItemPtr, true); } return DropReply; } } } return FReply::Unhandled(); }();
840 Если ( !Reply.IsEventHandled() && OnDrop_Handler.IsBound() )
842   Возвращает OnDrop_Handler.Execute(DragDropEvent)
845 Возвращает Reply
```

<a id="sym-1565090"></a>

## STableRow::OnDrop::__anon76d0fefa0202

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 802 · function

```
STableRow::OnDrop::__anon76d0fefa0202()
```

Лямбда AST · строки 802–837

```
801 Захват лямбды — [&]
803 Если (OnAcceptDrop.IsBound())
805   Объявляет — const TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
808   Вызывает SetItemDropZone(TOptional<EItemDropZone>())
811   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
814     Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
815     Объявляет — const EItemDropZone HoveredZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize(), OwnerTable->Private_GetOrientation());
818     Объявляет — const TOptional<EItemDropZone> ReportedZone = OnCanAcceptDrop.IsBound() ? OnCanAcceptDrop.Execute(DragDropEvent, HoveredZone, *MyItemPtr) : HoveredZone;
822     Если (ReportedZone.IsSet())
824       Объявляет — FReply DropReply = OnAcceptDrop.Execute(DragDropEvent, ReportedZone.GetValue(), *MyItemPtr);
825       Если (DropReply.IsEventHandled() && ReportedZone.GetValue() == EItemDropZone::OntoItem)
828         Вызывает OwnerTable->Private_SetItemExpansion(*MyItemPtr, true)
831       Возвращает DropReply
836 Возвращает FReply::Unhandled()
```

<a id="sym-1565091"></a>

## STableRow::InitializeRow

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 848 · function

```
void STableRow::InitializeRow()
```

AST · строки 848–848

```
848 Пустое тело функции.
```

<a id="sym-1565092"></a>

## STableRow::ResetRow

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 849 · function

```
void STableRow::ResetRow()
```

AST · строки 849–849

```
849 Пустое тело функции.
```

<a id="sym-1565093"></a>

## STableRow::SetIndexInList

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 851 · function

```
void STableRow::SetIndexInList(int32 InIndexInList)
```

Выполняет присваивание IndexInList из InIndexInList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 851–854

```
853 Записывает в IndexInList значение InIndexInList
```

<a id="sym-1565094"></a>

## STableRow::GetIndexInList

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 856 · function

```
int32 STableRow::GetIndexInList()
```

AST · строки 856–859

```
858 Возвращает IndexInList
```

<a id="sym-1565095"></a>

## STableRow::IsItemExpanded

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 861 · function

```
bool STableRow::IsItemExpanded() const
```

AST · строки 861–870

```
863 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
864 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
866   Возвращает OwnerTable->Private_IsItemExpanded(*MyItemPtr)
869 Возвращает false
```

<a id="sym-1565096"></a>

## STableRow::ToggleExpansion

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 872 · function

```
void STableRow::ToggleExpansion()
```

AST · строки 872–886

```
874 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
876 Объявляет — const bool bItemHasChildren = OwnerTable->Private_DoesItemHaveChildren( IndexInList );
878 Если ( bItemHasChildren )
880   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
882     Объявляет — const bool bIsItemExpanded = bItemHasChildren && OwnerTable->Private_IsItemExpanded(*MyItemPtr);
883     Вызывает OwnerTable->Private_SetItemExpansion(*MyItemPtr, !bIsItemExpanded)
```

<a id="sym-1565097"></a>

## STableRow::IsItemSelected

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 888 · function

```
bool STableRow::IsItemSelected() const
```

AST · строки 888–897

```
890 Объявляет — TSharedRef<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
891 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
893   Возвращает OwnerTable->Private_IsItemSelected(*MyItemPtr)
896 Возвращает false
```

<a id="sym-1565098"></a>

## STableRow::GetIndentLevel

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 899 · function

```
int32 STableRow::GetIndentLevel() const
```

AST · строки 899–902

```
901 Возвращает OwnerTablePtr.Pin()->Private_GetNestingDepth( IndexInList )
```

<a id="sym-1565099"></a>

## STableRow::DoesItemHaveChildren

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 904 · function

```
int32 STableRow::DoesItemHaveChildren() const
```

AST · строки 904–907

```
906 Возвращает OwnerTablePtr.Pin()->Private_DoesItemHaveChildren( IndexInList )
```

<a id="sym-1565100"></a>

## STableRow::GetWiresNeededByDepth

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 909 · function

```
TBitArray<> STableRow::GetWiresNeededByDepth() const
```

AST · строки 909–912

```
911 Возвращает OwnerTablePtr.Pin()->Private_GetWiresNeededByDepth(IndexInList)
```

<a id="sym-1565101"></a>

## STableRow::IsLastChild

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 914 · function

```
bool STableRow::IsLastChild() const
```

AST · строки 914–917

```
916 Возвращает OwnerTablePtr.Pin()->Private_IsLastChild(IndexInList)
```

<a id="sym-1565102"></a>

## STableRow::AsWidget

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 919 · function

```
TSharedRef<SWidget> STableRow::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает SharedThis(this)
```

<a id="sym-1565103"></a>

## STableRow::SetRowContent

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 925 · function

```
void STableRow::SetRowContent(TSharedRef<SWidget> InContent)
```

AST · строки 925–930

```
927 Записывает в this->Content значение InContent
928 Записывает в InnerContentSlot значение nullptr
929 Вызывает SBorder::SetContent(InContent)
```

<a id="sym-1565104"></a>

## STableRow::SetContent

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 933 · function

```
void STableRow::SetContent(TSharedRef<SWidget> InContent)
```

AST · строки 933–945

```
935 Записывает в this->Content значение InContent
937 Если (InnerContentSlot)
939   Вызывает InnerContentSlot->AttachWidget(InContent)
941 Иначе
943   Вызывает SBorder::SetContent(InContent)
```

<a id="sym-1565105"></a>

## STableRow::GetContent

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 948 · function

```
TSharedPtr<SWidget> STableRow::GetContent()
```

AST · строки 948–958

```
950 Если ( this->Content.IsValid() )
952   Возвращает this->Content.Pin()
954 Иначе
956   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1565106"></a>

## STableRow::Private_OnExpanderArrowShiftClicked

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 960 · function

```
void STableRow::Private_OnExpanderArrowShiftClicked()
```

AST · строки 960–974

```
962 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
964 Объявляет — const bool bItemHasChildren = OwnerTable->Private_DoesItemHaveChildren( IndexInList );
966 Если ( bItemHasChildren )
968   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
970     Объявляет — const bool IsItemExpanded = bItemHasChildren && OwnerTable->Private_IsItemExpanded(*MyItemPtr);
971     Вызывает OwnerTable->Private_OnExpanderArrowShiftClicked(*MyItemPtr, !IsItemExpanded)
```

<a id="sym-1565107"></a>

## STableRow::GetBorder

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 977 · function

```
const FSlateBrush * STableRow::GetBorder() const
```

AST · строки 977–1055

```
979 Объявляет — TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
981 Объявляет — const bool bIsActive = OwnerTable->AsWidget()->HasKeyboardFocus();
983 Объявляет — const bool bItemHasChildren = OwnerTable->Private_DoesItemHaveChildren( IndexInList );
985 Объявляет — static FName GenericWhiteBoxBrush("GenericWhiteBox");
988 Объявляет — const FSlateBrush* WhiteBox = FCoreStyle::Get().GetBrush(GenericWhiteBoxBrush);
990 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
992   Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
993   Объявляет — const bool bIsHighlighted = OwnerTable->Private_IsItemHighlighted(*MyItemPtr);
995   Объявляет — const bool bAllowSelection = GetSelectionMode() != ESelectionMode::None;
996   Объявляет — const bool bEvenEntryIndex = (IndexInList % 2 == 0);
998   Если (bIsSelected && bShowSelection)
1000     Если (bIsActive)
1002       Возвращает IsHovered() ? &Style->ActiveHoveredBrush : &Style->ActiveBrush
1006     Иначе
1008       Возвращает IsHovered() ? &Style->InactiveHoveredBrush : &Style->InactiveBrush
1013   Иначе
1013     Если (!bIsSelected && bIsHighlighted)
1015       Если (bIsActive)
1017         Возвращает IsHovered() ? (bEvenEntryIndex ? &Style->EvenRowBackgroundHoveredBrush : &Style->OddRowBackgroundHoveredBrush) : &Style->ActiveHighlightedBrush
1021       Иначе
1023         Возвращает IsHovered() ? (bEvenEntryIndex ? &Style->EvenRowBackgroundHoveredBrush : &Style->OddRowBackgroundHoveredBrush) : &Style->InactiveHighlightedBrush
1028     Иначе
1028       Если (bItemHasChildren && Style->bUseParentRowBrush && GetIndentLevel() == 0)
1030         Возвращает IsHovered() ? &Style->ParentRowBackgroundHoveredBrush : &Style->ParentRowBackgroundBrush
1034       Иначе
1037         Если (bEvenEntryIndex)
1039           Возвращает (IsHovered() && bAllowSelection) ? &Style->EvenRowBackgroundHoveredBrush : &Style->EvenRowBackgroundBrush
1044         Иначе
1046           Возвращает (IsHovered() && bAllowSelection) ? &Style->OddRowBackgroundHoveredBrush : &Style->OddRowBackgroundBrush
1054 Возвращает nullptr
```

<a id="sym-1565108"></a>

## STableRow::IsSelectedExclusively

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1062 · function

```
bool STableRow::IsSelectedExclusively() const
```

AST · строки 1062–1077

```
1064 Объявляет — TSharedRef< ITypedTableView< ItemType > > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
1066 Если (!OwnerTable->AsWidget()->HasKeyboardFocus() || OwnerTable->Private_GetNumSelectedItems() > 1)
1068   Возвращает false
1071 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
1073   Возвращает OwnerTable->Private_IsItemSelected(*MyItemPtr)
1076 Возвращает false
```

<a id="sym-1565109"></a>

## STableRow::IsSelected

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1084 · function

```
bool STableRow::IsSelected() const
```

AST · строки 1084–1094

```
1086 Объявляет — TSharedRef< ITypedTableView< ItemType > > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
1088 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
1090   Возвращает OwnerTable->Private_IsItemSelected(*MyItemPtr)
1093 Возвращает false
```

<a id="sym-1565110"></a>

## STableRow::IsHighlighted

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1101 · function

```
bool STableRow::IsHighlighted() const
```

AST · строки 1101–1111

```
1103 Объявляет — TSharedRef< ITypedTableView< ItemType > > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
1105 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
1107   Возвращает OwnerTable->Private_IsItemHighlighted(*MyItemPtr)
1110 Возвращает false
```

<a id="sym-1565111"></a>

## STableRow::GetRowSizeForColumn

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1114 · function

```
FVector2D STableRow::GetRowSizeForColumn(const FName & InColumnName) const
```

AST · строки 1114–1117

```
1116 Возвращает FVector2D::ZeroVector
```

<a id="sym-1565112"></a>

## STableRow::SetExpanderArrowVisibility

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1119 · function

```
void STableRow::SetExpanderArrowVisibility(const EVisibility InExpanderArrowVisibility)
```

AST · строки 1119–1125

```
1121 Если (ExpanderArrowWidget)
1123   Вызывает ExpanderArrowWidget->SetVisibility(InExpanderArrowVisibility)
```

<a id="sym-1565113"></a>

## STableRow::STableRow

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1128 · function

```
STableRow::STableRow()
```

AST · строки 1128–1142

```
1129 Инициализирует — : IndexInList(0) , bShowSelection(true) , SignalSelectionMode( ETableRowSignalSelectionMode::Deferred ) , ItemDropZoneAttribute(*this, TOptional<EItemDropZone>())
1134 Ветка препроцессора — #if WITH_ACCESSIBILITY
1139   Записывает в AccessibleBehavior значение EAccessibleBehavior::Summary
1140   Записывает в bCanChildrenBeAccessible значение true
```

<a id="sym-1565114"></a>

## STableRow::ConstructInternal

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1154 · function

```
void STableRow::ConstructInternal(FArguments const & InArgs,TSharedRef<STableViewBase> const & InOwnerTableView)
```

AST · строки 1154–1185

```
1156 Записывает в bProcessingSelectionTouch значение false
1158 Вызывает check(InArgs._Style)
1159 Записывает в Style значение InArgs._Style
1161 Вызывает check(InArgs._ExpanderStyleSet)
1162 Записывает в ExpanderStyleSet значение InArgs._ExpanderStyleSet
1164 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &STableRow::GetBorder))
1166 Вызывает this->SetForegroundColor(TAttribute<FSlateColor>( this, &STableRow::GetForegroundBasedOnSelection ))
1168 Записывает в this->OnCanAcceptDrop значение InArgs._OnCanAcceptDrop
1169 Записывает в this->OnAcceptDrop значение InArgs._OnAcceptDrop
1171 Записывает в this->OnDragDetected_Handler значение InArgs._OnDragDetected
1172 Записывает в this->OnDragEnter_Handler значение InArgs._OnDragEnter
1173 Записывает в this->OnDragLeave_Handler значение InArgs._OnDragLeave
1174 Записывает в this->OnDrop_Handler значение InArgs._OnDrop
1176 Вызывает this->SetOwnerTableView( InOwnerTableView )
1178 Записывает в this->bShowSelection значение InArgs._ShowSelection
1180 Записывает в this->SignalSelectionMode значение InArgs._SignalSelectionMode
1182 Записывает в this->bShowWires значение InArgs._ShowWires
1184 Записывает в this->bAllowPreselectedItemActivation значение InArgs._bAllowPreselectedItemActivation
```

<a id="sym-1565115"></a>

## STableRow::SetOwnerTableView

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1187 · function

```
void STableRow::SetOwnerTableView(TSharedPtr<STableViewBase> OwnerTableView)
```

AST · строки 1187–1194

```
1193 Записывает в this->OwnerTablePtr значение StaticCastSharedPtr< SListView<ItemType> >(OwnerTableView)
```

<a id="sym-1565116"></a>

## STableRow::GetForegroundBasedOnSelection

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1196 · function

```
FSlateColor STableRow::GetForegroundBasedOnSelection() const
```

AST · строки 1196–1217

```
1198 Объявляет — const TSharedPtr< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin();
1199 Объявляет — const FSlateColor& NonSelectedForeground = Style->TextColor;
1200 Объявляет — const FSlateColor& SelectedForeground = Style->SelectedTextColor;
1202 Если ( !bShowSelection || !OwnerTable.IsValid() )
1204   Возвращает NonSelectedForeground
1207 Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable.ToSharedRef()))
1209   Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
1211   Возвращает bIsSelected ? SelectedForeground : NonSelectedForeground
1216 Возвращает NonSelectedForeground
```

<a id="sym-1565117"></a>

## STableRow::GetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1219 · function

```
ESelectionMode::Type STableRow::GetSelectionMode() const
```

AST · строки 1219–1223

```
1221 Объявляет — const TSharedPtr< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin();
1222 Возвращает OwnerTable->Private_GetSelectionMode()
```

<a id="sym-1565118"></a>

## STableRow::GetItemForThis

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1225 · function

```
const TObjectPtrWrapTypeOf<ItemType> * STableRow::GetItemForThis(const TSharedRef<ITypedTableView<ItemType>> & OwnerTable) const
```

AST · строки 1225–1238

```
1227 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable->Private_ItemFromWidget(this);
1228 Если (MyItemPtr)
1230   Возвращает MyItemPtr
1232 Иначе
1234   Вызывает checkf(OwnerTable->Private_IsPendingRefresh(), TEXT("We were unable to find the item for this widget.  If it was removed from the source collection, the list should be pending a refresh."))
1237 Возвращает nullptr
```

<a id="sym-1565119"></a>

## STableRow::GetItemDropZone

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1241 · function

```
const TOptional<EItemDropZone> & STableRow::GetItemDropZone() const
```

Возвращает результат ItemDropZoneAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1241–1241

```
1241 Возвращает ItemDropZoneAttribute.Get()
```

<a id="sym-1565120"></a>

## STableRow::SetItemDropZone

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1242 · function

```
void STableRow::SetItemDropZone(TOptional<EItemDropZone> InItemDropZone)
```

AST · строки 1242–1242

```
1242 Вызывает ItemDropZoneAttribute.Assign(*this, MoveTemp(InItemDropZone))
```

<a id="sym-1565121"></a>

## STableRow::GetItemDropZoneAttribute

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1243 · function

```
TSlateAttributeRef<TOptional<EItemDropZone>> STableRow::GetItemDropZoneAttribute() const
```

AST · строки 1243–1246

```
1245 Возвращает TSlateAttributeRef<TOptional<EItemDropZone>>{SharedThis(this), ItemDropZoneAttribute}
```

<a id="sym-1565122"></a>

## STableRow::PrivateRegisterAttributes

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1322 · function

```
void STableRow::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, ItemDropZoneAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 1322–1325

```
1324 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ItemDropZoneAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1565123"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1334 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1334–1334

```
1334 Возвращает true
```

<a id="sym-1565124"></a>

## SMultiColumnTableRow::GenerateWidgetForColumn

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1351 · prototype

```
TSharedRef<SWidget> SMultiColumnTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Явное объявление · строки 1351–1351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565125"></a>

## SMultiColumnTableRow::Construct

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1360 · function

```
void SMultiColumnTableRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 1360–1388

```
1362 Вызывает STableRow<ItemType>::Construct( FTableRowArgs() .Style(InArgs._Style) .ExpanderStyleSet(InArgs._ExpanderStyleSet) .Padding(InArgs._Padding) .ShowSelection(InArgs._ShowSelection) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .OnDragEnter(InArgs._OnDragEnter) .OnDragLeave(InArgs._OnDragLeave) .OnDrop(InArgs._OnDrop) .Content() [ SAssignNew( Box, SHorizontalBox ) ] , OwnerTableView )
1382 Объявляет — TSharedPtr< SHeaderRow > HeaderRow = OwnerTableView->GetHeaderRow();
1383 Вызывает check( HeaderRow.IsValid() )
1384 Вызывает HeaderRow->OnColumnsChanged()->AddSP( this, &SMultiColumnTableRow<ItemType>::GenerateColumns )
1387 Вызывает this->GenerateColumns( HeaderRow.ToSharedRef() )
```

<a id="sym-1565126"></a>

## SMultiColumnTableRow::ConstructChildren

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1390 · function

```
void SMultiColumnTableRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 1390–1400

```
1392 Записывает в STableRow<ItemType>::Content значение InContent
1395 Операция — this->ChildSlot .Padding( InPadding ) [ InContent ]
```

<a id="sym-1565127"></a>

## SMultiColumnTableRow::GenerateColumns

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1402 · function

```
void SMultiColumnTableRow::GenerateColumns(const TSharedRef<SHeaderRow> & InColumnHeaders)
```

AST · строки 1402–1509

```
1404 Вызывает Box->ClearChildren()
1405 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = InColumnHeaders->GetColumns();
1406 Объявляет — const int32 NumColumns = Columns.Num();
1407 Объявляет — TMap< FName, TSharedRef< SWidget > > NewColumnIdToSlotContents;
1409 Цикл — for( int32 ColumnIndex = 0; ColumnIndex < NumColumns; ++ColumnIndex )
1411   Объявляет — const SHeaderRow::FColumn& Column = Columns[ColumnIndex];
1412   Если ( InColumnHeaders->ShouldGeneratedColumn(Column.ColumnId) )
1414     Объявляет — TSharedRef< SWidget >* ExistingWidget = ColumnIdToSlotContents.Find(Column.ColumnId);
1415     Объявляет — TSharedRef< SWidget > CellContents = SNullWidget::NullWidget;
1416     Если (ExistingWidget != nullptr)
1418       Записывает в CellContents значение *ExistingWidget
1420     Иначе
1422       Записывает в CellContents значение GenerateWidgetForColumn(Column.ColumnId)
1425     Объявляет — bool bAddAlignedColumnCell = true;
1426     Если ( CellContents != SNullWidget::NullWidget )
1428       Вызывает CellContents->SetClipping(EWidgetClipping::OnDemand)
1430     Иначе
1430       Если ( !InColumnHeaders->ShouldGenerateEmptyColumnForSpacing(Column.ColumnId) )
1432         Записывает в bAddAlignedColumnCell значение false
1435     Если (bAddAlignedColumnCell)
1437       Выбор ветви — switch (Column.SizeRule)
1439         Ветка EColumnSizeMode::Fill
1441           Объявляет — TAttribute<float> WidthBinding;
1442           Вызывает WidthBinding.BindRaw(&Column, &SHeaderRow::FColumn::GetWidth)
1444           Операция — Box->AddSlot() .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .FillWidth(WidthBinding) [ CellContents ]
1452           Выходит из ближайшего цикла или switch — break;
1454         Ветка EColumnSizeMode::Fixed
1456           Операция — Box->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(Column.Width.Get()) .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .Clipping(EWidgetClipping::OnDemand) [ CellContents ] ]
1469           Выходит из ближайшего цикла или switch — break;
1471         Ветка EColumnSizeMode::Manual
1472         Ветка EColumnSizeMode::FillSized
1474           Объявляет — auto GetColumnWidthAsOptionalSize = [&Column]() -> FOptionalSize { const float DesiredWidth = Column.GetWidth(); return FOptionalSize(DesiredWidth); };
1480           Объявляет — TAttribute<FOptionalSize> WidthBinding;
1481           Вызывает WidthBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateLambda(GetColumnWidthAsOptionalSize))
1483           Операция — Box->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(WidthBinding) .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .Clipping(EWidgetClipping::OnDemand) [ CellContents ] ]
1496           Выходит из ближайшего цикла или switch — break;
1498         Ветка default
1499           Вызывает ensure(false)
1500           Выходит из ближайшего цикла или switch — break;
1504     Вызывает NewColumnIdToSlotContents.Add(Column.ColumnId, CellContents)
1508 Записывает в ColumnIdToSlotContents значение NewColumnIdToSlotContents
```

<a id="sym-1565128"></a>

## SMultiColumnTableRow::GenerateColumns::__anon76d0fefa0302

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1475 · function

```
FOptionalSize SMultiColumnTableRow::GenerateColumns::__anon76d0fefa0302()
```

Лямбда AST · строки 1475–1478

```
1474 Захват лямбды — [&Column]
1476 Объявляет — const float DesiredWidth = Column.GetWidth();
1477 Возвращает FOptionalSize(DesiredWidth)
```

<a id="sym-1565129"></a>

## SMultiColumnTableRow::ClearCellCache

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1511 · function

```
void SMultiColumnTableRow::ClearCellCache()
```

Передаёт управление ColumnIdToSlotContents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1511–1514

```
1513 Вызывает ColumnIdToSlotContents.Empty()
```

<a id="sym-1565130"></a>

## SMultiColumnTableRow::GetWidgetFromColumnId

Source/Runtime/Slate/Public/Widgets/Views/STableRow.h, строка 1516 · function

```
const TSharedRef<SWidget> * SMultiColumnTableRow::GetWidgetFromColumnId(const FName & ColumnId) const
```

Возвращает результат ColumnIdToSlotContents.Find с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1516–1519

```
1518 Возвращает ColumnIdToSlotContents.Find(ColumnId)
```

<a id="sym-1565131"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 74 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTableViewScrolled,double)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTableViewScrolled,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1565132"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 82 · prototype

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559282)

<a id="sym-1565133"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 83 · prototype

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation,float X,float Y)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559283)

<a id="sym-1565134"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 84 · prototype

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation,const UE::Slate::FDeprecateVector2DParameter & Size)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559284)

<a id="sym-1565135"></a>

## FTableViewDimensions::ToVector2D

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 86 · function

```
UE::Slate::FDeprecateVector2DResult FTableViewDimensions::ToVector2D() const
```

AST · строки 86–89

```
88 Возвращает Orientation == Orient_Vertical ? FVector2f(LineAxis, ScrollAxis) : FVector2f(ScrollAxis, LineAxis)
```

<a id="sym-1565136"></a>

## FTableViewDimensions::operator +

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 91 · function

```
FTableViewDimensions FTableViewDimensions::operator +(const FTableViewDimensions & Other) const
```

AST · строки 91–94

```
93 Возвращает FTableViewDimensions(Orientation, ToVector2D() + Other.ToVector2D())
```

<a id="sym-1565137"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 109 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1565138"></a>

## STableViewBase::IsTableView

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 122 · function

```
bool STableViewBase::IsTableView() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-1565139"></a>

## STableViewBase::ConstructChildren

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 125 · prototype

```
void STableViewBase::ConstructChildren(const TAttribute<float> & InItemWidth,const TAttribute<float> & InItemHeight,const TAttribute<EListItemAlignment> & InItemAlignment,const TSharedPtr<SHeaderRow> & InHeaderRow,const TSharedPtr<SScrollBar> & InScrollBar,EOrientation InScrollOrientation,const FOnTableViewScrolled & InOnTableViewScrolled,const FScrollBarStyle * InScrollBarStyle=nullptr,const bool bInPreventThrottling=false)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559289)

Комментарий исходника

```
Create the child widgets that comprise the list
```

<a id="sym-1565140"></a>

## STableViewBase::SetItemHeight

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 128 · prototype

```
void STableViewBase::SetItemHeight(TAttribute<float> Height)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559356)

Комментарий исходника

```
Sets the item height
```

<a id="sym-1565141"></a>

## STableViewBase::SetItemWidth

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 131 · prototype

```
void STableViewBase::SetItemWidth(TAttribute<float> Width)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559357)

Комментарий исходника

```
Sets the item width
```

<a id="sym-1565142"></a>

## STableViewBase::ScrollBar_OnUserScrolled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 138 · prototype

```
void STableViewBase::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559295)

Комментарий исходника

```
Invoked by the scrollbar when the user scrolls.

@param InScrollOffsetFraction  The location to which the user scrolled as a fraction (between 0 and 1) of total height of the content.
```

<a id="sym-1565143"></a>

## STableViewBase::GetNumGeneratedChildren

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 141 · prototype

```
int32 STableViewBase::GetNumGeneratedChildren() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559309)

Комментарий исходника

```
@return The number of Widgets we currently have generated.
```

<a id="sym-1565144"></a>

## STableViewBase::GetGeneratedChildAt

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 144 · prototype

```
TSharedPtr<SWidget> STableViewBase::GetGeneratedChildAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559310)

Комментарий исходника

```
@return The generated row widget at the specified index if it exists (NULL otherwise).
```

<a id="sym-1565145"></a>

## STableViewBase::GetHeaderRow

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 146 · prototype

```
TSharedPtr<SHeaderRow> STableViewBase::GetHeaderRow() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559311)

<a id="sym-1565146"></a>

## STableViewBase::IsRightClickScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 150 · prototype

```
bool STableViewBase::IsRightClickScrolling() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559312)

Комментарий исходника

```
@return Returns true if the user is currently interactively scrolling the view by holding
the right mouse button and dragging.
```

<a id="sym-1565147"></a>

## STableViewBase::IsUserScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 154 · prototype

```
bool STableViewBase::IsUserScrolling() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559313)

Комментарий исходника

```
@return Returns true if the user is currently interactively scrolling the view by holding
either mouse button and dragging.
```

<a id="sym-1565148"></a>

## STableViewBase::RequestListRefresh

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 160 · prototype

```
void STableViewBase::RequestListRefresh()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559314)

Комментарий исходника

```
Mark the list as dirty so that it will refresh its widgets on next tick.
Note that refreshing will only generate/release widgets as needed from any deltas in the list items source.
```

<a id="sym-1565149"></a>

## STableViewBase::RebuildList

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 163 · prototype

```
void STableViewBase::RebuildList()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565150"></a>

## STableViewBase::IsPendingRefresh

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 166 · prototype

```
bool STableViewBase::IsPendingRefresh() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559315)

Комментарий исходника

```
Return true if there is currently a refresh pending, false otherwise
```

<a id="sym-1565151"></a>

## STableViewBase::ScrollToTop

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 172 · prototype

```
void STableViewBase::ScrollToTop()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559366)

Комментарий исходника

```
Scrolls the view to the top
```

<a id="sym-1565152"></a>

## STableViewBase::ScrollToBottom

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 175 · prototype

```
void STableViewBase::ScrollToBottom()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559367)

Комментарий исходника

```
Scrolls the view to the bottom
```

<a id="sym-1565153"></a>

## STableViewBase::IsScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 178 · prototype

```
bool STableViewBase::IsScrolling() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559368)

Комментарий исходника

```
Returns whether the attached scrollbar is scrolling
```

<a id="sym-1565154"></a>

## STableViewBase::GetScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 181 · prototype

```
float STableViewBase::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559325)

Комментарий исходника

```
Gets the scroll offset of this view (in items)
```

<a id="sym-1565155"></a>

## STableViewBase::SetScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 184 · prototype

```
void STableViewBase::SetScrollOffset(const float InScrollOffset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559326)

Комментарий исходника

```
Set the scroll offset of this view (in items)
```

<a id="sym-1565156"></a>

## STableViewBase::EndInertialScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 188 · prototype

```
void STableViewBase::EndInertialScrolling(const bool bInShouldStopScrollNow=false)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559327)

Комментарий исходника

```
Reset the inertial scroll velocity accumulated in the InertialScrollManager
@param bInShouldStopScrollNow true implies the scroll will stop instantly, else the list will scroll until any accumulated scroll offset is cleared.
```

<a id="sym-1565157"></a>

## STableViewBase::AddScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 191 · prototype

```
void STableViewBase::AddScrollOffset(const float InScrollOffsetDelta,bool RefreshList=false)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559328)

Комментарий исходника

```
Add the scroll offset of this view (in items)
```

<a id="sym-1565158"></a>

## STableViewBase::GetScrollbarVisibility

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 193 · prototype

```
EVisibility STableViewBase::GetScrollbarVisibility() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559331)

<a id="sym-1565159"></a>

## STableViewBase::SetScrollbarVisibility

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 195 · prototype

```
void STableViewBase::SetScrollbarVisibility(const EVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559329)

<a id="sym-1565160"></a>

## STableViewBase::SetScrollbarPadding

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 197 · prototype

```
void STableViewBase::SetScrollbarPadding(const FMargin & InScrollbarPadding)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559330)

<a id="sym-1565161"></a>

## STableViewBase::IsScrollbarNeeded

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 200 · prototype

```
bool STableViewBase::IsScrollbarNeeded() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559332)

Комментарий исходника

```
Returns true if scrolling is possible; false if the view is big enough to fit all the content.
```

<a id="sym-1565162"></a>

## STableViewBase::SetFixedLineScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 203 · prototype

```
void STableViewBase::SetFixedLineScrollOffset(TOptional<double> InFixedLineScrollOffset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559333)

Комментарий исходника

```
Sets the fixed offset in items to always apply to the top/left (depending on orientation) of the list.
```

<a id="sym-1565163"></a>

## STableViewBase::SetIsScrollAnimationEnabled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 206 · prototype

```
void STableViewBase::SetIsScrollAnimationEnabled(bool bInEnableScrollAnimation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559334)

Комментарий исходника

```
Sets whether the list should lerp between scroll offsets or jump instantly between them.
```

<a id="sym-1565164"></a>

## STableViewBase::SetScrollingAnimationInterpolationSpeed

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 209 · prototype

```
void STableViewBase::SetScrollingAnimationInterpolationSpeed(float InScrollingAnimationInterpolationSpeed)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559335)

Комментарий исходника

```
Sets the speed of lerp between scroll offsets.
```

<a id="sym-1565165"></a>

## STableViewBase::SetEnableTouchAnimatedScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 212 · prototype

```
void STableViewBase::SetEnableTouchAnimatedScrolling(bool bInEnableTouchAnimatedScrolling)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559336)

Комментарий исходника

```
Sets whether the list should lerp between scroll offsets or jump instantly between them with touch.
```

<a id="sym-1565166"></a>

## STableViewBase::SetAllowOverscroll

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 215 · prototype

```
void STableViewBase::SetAllowOverscroll(EAllowOverscroll InAllowOverscroll)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559337)

Комментарий исходника

```
Sets whether to permit overscroll on this list view
```

<a id="sym-1565167"></a>

## STableViewBase::SetIsRightClickScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 218 · prototype

```
void STableViewBase::SetIsRightClickScrollingEnabled(const bool bInEnableRightClickScrolling)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559338)

Комментарий исходника

```
Enables/disables being able to scroll with the right mouse button.
```

<a id="sym-1565168"></a>

## STableViewBase::SetIsTouchScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 221 · prototype

```
void STableViewBase::SetIsTouchScrollingEnabled(const bool bInEnableTouchScrolling)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559339)

Комментарий исходника

```
Enables/disables being able to scroll using touch input.
```

<a id="sym-1565169"></a>

## STableViewBase::SetSelectItemOnNavigation

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 224 · prototype

```
void STableViewBase::SetSelectItemOnNavigation(const bool bInSelectItemOnNavigation)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559340)

Комментарий исходника

```
Sets whether items will be selected and focused or only focused when navigating to them.
```

<a id="sym-1565170"></a>

## STableViewBase::SetWheelScrollMultiplier

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 227 · prototype

```
void STableViewBase::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559341)

Комментарий исходника

```
Sets the multiplier applied when wheel scrolling. Higher numbers will cover more distance per click of the wheel.
```

<a id="sym-1565171"></a>

## STableViewBase::SetIsPointerScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 230 · prototype

```
void STableViewBase::SetIsPointerScrollingEnabled(bool bInIsPointerScrollingEnabled)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559342)

Комментарий исходника

```
Enables/disables being able to scroll via pointer. This should be use as a temporary mean to disable scrolling.
```

<a id="sym-1565172"></a>

## STableViewBase::SetIsGamepadScrollingEnabled

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 233 · prototype

```
void STableViewBase::SetIsGamepadScrollingEnabled(bool bInIsGamepadScrollingEnabled)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559343)

Комментарий исходника

```
Enables/disables being able to scroll via gamepad.
```

<a id="sym-1565173"></a>

## STableViewBase::SetBackgroundBrush

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 236 · prototype

```
void STableViewBase::SetBackgroundBrush(TAttribute<const FSlateBrush * > InBackgroundBrush)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559344)

Комментарий исходника

```
Sets the Background Brush
```

<a id="sym-1565174"></a>

## STableViewBase::OnFocusLost

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 242 · prototype

```
void STableViewBase::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559291)

<a id="sym-1565175"></a>

## STableViewBase::OnMouseCaptureLost

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 243 · prototype

```
void STableViewBase::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559292)

<a id="sym-1565176"></a>

## STableViewBase::SupportsKeyboardFocus

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 244 · prototype

```
bool STableViewBase::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559290)

<a id="sym-1565177"></a>

## STableViewBase::Tick

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 245 · prototype

```
void STableViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559294)

<a id="sym-1565178"></a>

## STableViewBase::OnPreviewMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 246 · prototype

```
FReply STableViewBase::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559296)

<a id="sym-1565179"></a>

## STableViewBase::OnMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 247 · prototype

```
FReply STableViewBase::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559297)

<a id="sym-1565180"></a>

## STableViewBase::OnMouseButtonDoubleClick

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 248 · prototype

```
FReply STableViewBase::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559298)

<a id="sym-1565181"></a>

## STableViewBase::OnMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 249 · prototype

```
FReply STableViewBase::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559299)

<a id="sym-1565182"></a>

## STableViewBase::OnMouseEnter

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 250 · prototype

```
void STableViewBase::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559301)

<a id="sym-1565183"></a>

## STableViewBase::OnMouseLeave

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 251 · prototype

```
void STableViewBase::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559302)

<a id="sym-1565184"></a>

## STableViewBase::OnMouseMove

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 252 · prototype

```
FReply STableViewBase::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559300)

<a id="sym-1565185"></a>

## STableViewBase::OnMouseWheel

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 253 · prototype

```
FReply STableViewBase::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559303)

<a id="sym-1565186"></a>

## STableViewBase::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 254 · prototype

```
FReply STableViewBase::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559304)

<a id="sym-1565187"></a>

## STableViewBase::OnCursorQuery

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 255 · prototype

```
FCursorReply STableViewBase::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559305)

<a id="sym-1565188"></a>

## STableViewBase::OnPaint

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 256 · prototype

```
int32 STableViewBase::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559316)

<a id="sym-1565189"></a>

## STableViewBase::OnTouchStarted

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 257 · prototype

```
FReply STableViewBase::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559306)

<a id="sym-1565190"></a>

## STableViewBase::OnTouchMoved

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 258 · prototype

```
FReply STableViewBase::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559307)

<a id="sym-1565191"></a>

## STableViewBase::OnTouchEnded

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 259 · prototype

```
FReply STableViewBase::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559308)

<a id="sym-1565192"></a>

## STableViewBase::GetScrollDistance

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 265 · prototype

```
FVector2D STableViewBase::GetScrollDistance()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559369)

<a id="sym-1565193"></a>

## STableViewBase::GetScrollDistanceRemaining

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 266 · prototype

```
FVector2D STableViewBase::GetScrollDistanceRemaining()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559370)

<a id="sym-1565194"></a>

## STableViewBase::GetScrollWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 267 · prototype

```
TSharedRef<class SWidget> STableViewBase::GetScrollWidget()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559372)

<a id="sym-1565195"></a>

## STableViewBase::SetShadowBoxStyle

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 269 · prototype

```
void STableViewBase::SetShadowBoxStyle(const FScrollBoxStyle * InShadowBoxStyle)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559371)

<a id="sym-1565196"></a>

## STableViewBase::GetShadowBoxStyle

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 270 · function

```
const FScrollBoxStyle * STableViewBase::GetShadowBoxStyle() const
```

AST · строки 270–273

```
272 Возвращает ShadowBoxStyle
```

<a id="sym-1565197"></a>

## STableViewBase::STableViewBase

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 277 · prototype

```
STableViewBase::STableViewBase(ETableViewMode::Type InTableViewMode)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559317)

<a id="sym-1565198"></a>

## STableViewBase::~STableViewBase

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 278 · prototype

```
STableViewBase::~STableViewBase()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559318)

<a id="sym-1565199"></a>

## STableViewBase::GetTargetScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 281 · prototype

```
double STableViewBase::GetTargetScrollOffset() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559319)

Комментарий исходника

```
Returns the "true" scroll offset where the list will ultimately settle (and may already be).
```

<a id="sym-1565200"></a>

## STableViewBase::ScrollBy

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 292 · prototype

```
float STableViewBase::ScrollBy(const FGeometry & MyGeometry,float ScrollByAmount,EAllowOverscroll InAllowOverscroll)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559323)

Комментарий исходника

```
Scroll the list view by some number of screen units.

@param MyGeometry      The geometry of the ListView at the time
@param ScrollByAmount  The amount to scroll by in Slate Screen Units.
@param AllowOverscroll Should we allow scrolling past the beginning/end of the list?

@return The amount actually scrolled in items
```

<a id="sym-1565201"></a>

## STableViewBase::ScrollTo

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 301 · prototype

```
float STableViewBase::ScrollTo(float InScrollOffset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559324)

Комментарий исходника

```
Scroll the view to an offset and resets the inertial scroll velocity 

@param InScrollOffset       Offset into the total list length to scroll down.

@return The amount actually scrolled
```

<a id="sym-1565202"></a>

## STableViewBase::InsertWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 304 · prototype

```
void STableViewBase::InsertWidget(const TSharedRef<ITableRow> & WidgetToInset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559346)

Комментарий исходника

```
Insert WidgetToInsert at the top of the view.
```

<a id="sym-1565203"></a>

## STableViewBase::AppendWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 307 · prototype

```
void STableViewBase::AppendWidget(const TSharedRef<ITableRow> & WidgetToAppend)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559347)

Комментарий исходника

```
Add a WidgetToAppend to the bottom of the view.
```

<a id="sym-1565204"></a>

## STableViewBase::GetConstructedTableItems

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 309 · prototype

```
const FChildren * STableViewBase::GetConstructedTableItems() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559349)

<a id="sym-1565205"></a>

## STableViewBase::ClearWidgets

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 314 · prototype

```
void STableViewBase::ClearWidgets()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559348)

Комментарий исходника

```
Remove all the widgets from the view.
```

<a id="sym-1565206"></a>

## STableViewBase::InsertPinnedWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 317 · prototype

```
void STableViewBase::InsertPinnedWidget(const TSharedRef<SWidget> & WidgetToInset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559350)

Комментарий исходника

```
Insert WidgetToInsert at the top of the pinned view.
```

<a id="sym-1565207"></a>

## STableViewBase::AppendPinnedWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 320 · prototype

```
void STableViewBase::AppendPinnedWidget(const TSharedRef<SWidget> & WidgetToAppend)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559351)

Комментарий исходника

```
Add a WidgetToAppend to the bottom of the pinned view.
```

<a id="sym-1565208"></a>

## STableViewBase::ClearPinnedWidgets

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 325 · prototype

```
void STableViewBase::ClearPinnedWidgets()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559352)

Комментарий исходника

```
Remove all the pinned widgets from the view.
```

<a id="sym-1565209"></a>

## STableViewBase::GetItemWidth

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 330 · prototype

```
float STableViewBase::GetItemWidth() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559353)

Комментарий исходника

```
Get the uniform item width.
```

<a id="sym-1565210"></a>

## STableViewBase::GetItemHeight

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 335 · prototype

```
float STableViewBase::GetItemHeight() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559354)

Комментарий исходника

```
Get the uniform item height that is enforced by ListViews.
```

<a id="sym-1565211"></a>

## STableViewBase::GetItemSize

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 340 · prototype

```
UE::Slate::FDeprecateVector2DResult STableViewBase::GetItemSize() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559355)

Комментарий исходника

```
Get the uniform item
```

<a id="sym-1565212"></a>

## STableViewBase::GetNumLiveWidgets

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 343 · prototype

```
float STableViewBase::GetNumLiveWidgets() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559358)

Комментарий исходника

```
@return the number of items that can fit on the screen
```

<a id="sym-1565213"></a>

## STableViewBase::GetNumItemsPerLine

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 349 · prototype

```
int32 STableViewBase::GetNumItemsPerLine() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559359)

Комментарий исходника

```
Get the number of items that can fit in the view along the line axis (orthogonal to the scroll axis) before creating a new line.
Default is 1, but may be more in subclasses (like STileView)
```

<a id="sym-1565214"></a>

## STableViewBase::GetFirstLineScrollOffset

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 354 · prototype

```
float STableViewBase::GetFirstLineScrollOffset() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559360)

Комментарий исходника

```
Get the offset of the first list item.
```

<a id="sym-1565215"></a>

## STableViewBase::OnRightMouseButtonDown

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 359 · function

```
void STableViewBase::OnRightMouseButtonDown(const FPointerEvent & MouseEvent)
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-1565216"></a>

## STableViewBase::OnRightMouseButtonUp

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 364 · prototype

```
void STableViewBase::OnRightMouseButtonUp(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559363)

Комментарий исходника

```
Opens a context menu as the result of a right click if OnContextMenuOpening is bound and we are not right click scrolling.
```

<a id="sym-1565217"></a>

## STableViewBase::GetScrollRateInItems

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 369 · prototype

```
float STableViewBase::GetScrollRateInItems() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559364)

Комментарий исходника

```
Get the scroll rate in items that best approximates a constant physical scroll rate.
```

<a id="sym-1565218"></a>

## STableViewBase::UpdateSelectionSet

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 374 · prototype

```
void STableViewBase::UpdateSelectionSet()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565219"></a>

## STableViewBase::OnSelectionModeChanged

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 379 · function

```
void STableViewBase::OnSelectionModeChanged(ESelectionMode::Type OldSelectionMode,ESelectionMode::Type NewSelectionMode)
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-1565220"></a>

## STableViewBase::RequestLayoutRefresh

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 382 · prototype

```
void STableViewBase::RequestLayoutRefresh()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559365)

Комментарий исходника

```
Internal request for a layout update on the next tick (i.e. a refresh without implication that the source items have changed)
```

<a id="sym-1565221"></a>

## STableViewBase::FReGenerateResults::FReGenerateResults

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 387 · function

```
STableViewBase::FReGenerateResults::FReGenerateResults(double InNewScrollOffset,double InLengthGenerated,double InItemsOnScreen,bool AtEndOfList)
```

AST · строки 387–392

```
388 Инициализирует — : NewScrollOffset(InNewScrollOffset) , LengthOfGeneratedItems(InLengthGenerated) , ExactNumLinesOnScreen(InItemsOnScreen) , bGeneratedPastLastItem(AtEndOfList)
392 Пустое тело функции.
```

<a id="sym-1565222"></a>

## STableViewBase::ReGenerateItems

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 410 · prototype

```
FReGenerateResults STableViewBase::ReGenerateItems(const FGeometry & MyGeometry)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565223"></a>

## STableViewBase::GetNumItemsBeingObserved

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 413 · prototype

```
int32 STableViewBase::GetNumItemsBeingObserved() const
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565224"></a>

## STableViewBase::GetNumPinnedItems

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 416 · prototype

```
int32 STableViewBase::GetNumPinnedItems() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559377)

Комментарий исходника

```
@return how many pinned items are in the table
```

<a id="sym-1565225"></a>

## STableViewBase::GetPinnedItemsVisiblity

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 419 · prototype

```
EVisibility STableViewBase::GetPinnedItemsVisiblity() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559378)

<a id="sym-1565226"></a>

## STableViewBase::ScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 436 · prototype

```
EScrollIntoViewResult STableViewBase::ScrollIntoView(const FGeometry & ListViewGeometry)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565227"></a>

## STableViewBase::NotifyItemScrolledIntoView

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 441 · prototype

```
void STableViewBase::NotifyItemScrolledIntoView()
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565228"></a>

## STableViewBase::NotifyFinishedScrolling

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 449 · prototype

```
void STableViewBase::NotifyFinishedScrolling()
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565229"></a>

## STableViewBase::NotifyTouchStart

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 452 · prototype

```
void STableViewBase::NotifyTouchStart()
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565230"></a>

## STableViewBase::NotifyTouchMove

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 455 · prototype

```
void STableViewBase::NotifyTouchMove()
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565231"></a>

## STableViewBase::NotifyTouchEnd

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 458 · prototype

```
void STableViewBase::NotifyTouchEnd()
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565232"></a>

## STableViewBase::NavigateToWidget

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 461 · prototype

```
void STableViewBase::NavigateToWidget(const uint32 UserIndex,const TSharedPtr<SWidget> & NavigationDestination,ENavigationSource NavigationSource=ENavigationSource::FocusedWidget,EUINavigation NavigationType=EUINavigation::Invalid) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559361)

Комментарий исходника

```
Util Function so templates classes don't need to include SlateApplication
```

<a id="sym-1565233"></a>

## STableViewBase::FindChildUnderPosition

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 464 · prototype

```
int32 STableViewBase::FindChildUnderPosition(FArrangedChildren & ArrangedChildren,const FVector2D & ArrangedSpacePosition) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559362)

Комментарий исходника

```
Util function to find the child index under the given position.
```

<a id="sym-1565234"></a>

## STableViewBase::GetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 467 · function

```
ESelectionMode::Type STableViewBase::GetSelectionMode() const
```

Возвращает результат SelectionModeAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает SelectionModeAttribute.Get()
```

<a id="sym-1565235"></a>

## STableViewBase::Private_SetSelectionMode

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 471 · function

```
void STableViewBase::Private_SetSelectionMode(TAttribute<ESelectionMode::Type> InSelectionMode)
```

AST · строки 471–474

```
473 Вызывает SelectionModeAttribute.Assign(*this, MoveTemp(InSelectionMode))
```

<a id="sym-1565236"></a>

## STableViewBase::GetSelectionModeAttribute

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 475 · function

```
TSlateAttributeRef<ESelectionMode::Type> STableViewBase::GetSelectionModeAttribute() const
```

AST · строки 475–478

```
477 Возвращает TSlateAttributeRef<ESelectionMode::Type>{SharedThis(this), SelectionModeAttribute}
```

<a id="sym-1565237"></a>

## STableViewBase::GetBackgroundBrush

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 480 · function

```
const FSlateBrush * STableViewBase::GetBackgroundBrush() const
```

AST · строки 480–483

```
482 Возвращает BackgroundBrushAttribute.Get().GetImage()
```

<a id="sym-1565238"></a>

## STableViewBase::GetBackgroundBrushAttribute

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 484 · function

```
TSlateAttributeRef<FSlateBrushCached> STableViewBase::GetBackgroundBrushAttribute() const
```

AST · строки 484–487

```
486 Возвращает TSlateAttributeRef<FSlateBrushCached>{SharedThis(this), BackgroundBrushAttribute}
```

<a id="sym-1565239"></a>

## STableViewBase::GetScrollComponentFromVector

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 511 · function

```
float STableViewBase::GetScrollComponentFromVector(FVector2f Vector) const
```

Возвращает результат float с аргументами Orientation == Orient_Vertical ? Vector.Y : Vector.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–514

```
513 Возвращает float(Orientation == Orient_Vertical ? Vector.Y : Vector.X)
```

<a id="sym-1565240"></a>

## STableViewBase::OnClippingChanged

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 615 · prototype

```
void STableViewBase::OnClippingChanged()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559373)

Комментарий исходника

```
Passing over the clipping to SListPanel
```

<a id="sym-1565241"></a>

## STableViewBase::GetStartShadowOpacity

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 627 · prototype

```
FSlateColor STableViewBase::GetStartShadowOpacity() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559374)

Комментарий исходника

```
Does the user need a hint that they can scroll to the start of the list?
```

<a id="sym-1565242"></a>

## STableViewBase::GetEndShadowOpacity

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 630 · prototype

```
FSlateColor STableViewBase::GetEndShadowOpacity() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559375)

Комментарий исходника

```
Does the user need a hint that they can scroll to the end of the list?
```

<a id="sym-1565243"></a>

## STableViewBase::CanUseInertialScroll

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 635 · prototype

```
bool STableViewBase::CanUseInertialScroll(float ScrollAmount) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559376)

Комментарий исходника

```
Check whether the current state of the table warrants inertial scroll by the specified amount
```

<a id="sym-1565244"></a>

## STableViewBase::UpdateInertialScroll

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 638 · prototype

```
EActiveTimerReturnType STableViewBase::UpdateInertialScroll(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559293)

Комментарий исходника

```
Active timer to update the inertial scroll
```

<a id="sym-1565245"></a>

## STableViewBase::GetSmoothDeltaTime

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 653 · prototype

```
float STableViewBase::GetSmoothDeltaTime(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559321)

<a id="sym-1565246"></a>

## STableViewBase::UpdateSmoothDeltaTime

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 654 · prototype

```
void STableViewBase::UpdateSmoothDeltaTime(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559322)

<a id="sym-1565247"></a>

## STableViewBase::GetOverscroll

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 658 · function

```
float STableViewBase::GetOverscroll() const
```

AST · строки 658–658

```
658 Возвращает Overscroll.GetOverscroll(GetTickSpaceGeometry())
```

<a id="sym-1565248"></a>

## STableViewBase::ShouldScrollToFixedLineOffsetAtZeroVelocity

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 665 · prototype

```
bool STableViewBase::ShouldScrollToFixedLineOffsetAtZeroVelocity() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559320)

Комментарий исходника

```
Whether or not the view should scroll to a fixed line offset if the scroll velocity is 0
```

<a id="sym-1565249"></a>

## STableViewBase::ConstructVerticalShadowBox

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 671 · prototype

```
TSharedRef<SWidget> STableViewBase::ConstructVerticalShadowBox(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559287)

Комментарий исходника

```
Construct the vertical shadow box when enabled
```

<a id="sym-1565250"></a>

## STableViewBase::ConstructHorizontalShadowBox

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 674 · prototype

```
TSharedRef<SWidget> STableViewBase::ConstructHorizontalShadowBox(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559288)

Комментарий исходника

```
Construct the horizontal shadow box when enabled
```

<a id="sym-1565251"></a>

## TableViewHelpers::GetEmptyBitArray

Source/Runtime/Slate/Public/Widgets/Views/STableViewBase.h, строка 708 · prototype

```
const TBitArray<> & TableViewHelpers::GetEmptyBitArray()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559379)

Комментарий исходника

```
Helper for implementing an efficient version of an item that is not in the tree
view, and therefore does not to know about parent wires.
```

<a id="sym-1565252"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 25 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1565253"></a>

## STileView::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 52 · function

```
STileView::SLATE_BEGIN_ARGS(STileView<ItemType>)
```

AST · строки 52–85

```
53 Инициализирует — : _OnGenerateTile() , _OnRefreshTile() , _OnTileReleased() , _ItemHeight(128) , _ItemWidth(128) , _ItemAlignment(EListItemAlignment::EvenlyDistributed) , _OnContextMenuOpening() , _OnItemsRebuilt() , _OnMouseButtonClick() , _OnMouseButtonDoubleClick() , _OnSelectionChanged() , _OnIsSelectableOrNavigable() , _SelectionMode(ESelectionMode::Multi) , _ClearSelectionOnClick(true) , _ExternalScrollbar() , _Orientation(Orient_Vertical) , _EnableAnimatedScrolling(false) , _ScrollbarVisibility(EVisibility::Visible) , _ScrollbarDragFocusCause(EFocusCause::Mouse) , _AllowOverscroll(EAllowOverscroll::Yes) , _ScrollBarStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) , _ScrollbarDisabledVisibility(EVisibility::Collapsed) , _ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) , _WheelScrollMultiplier(GetGlobalScrollAmount()) , _HandleGamepadEvents(true) , _HandleDirectionalNavigation(true) , _IsFocusable(true) , _OnItemToString_Debug() , _OnEnteredBadState() , _WrapHorizontalNavigation(true)
84 Записывает в this->_Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1565254"></a>

## STileView::SLATE_EVENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 87 · prototype

```
STileView::SLATE_EVENT(FOnGenerateRow,OnGenerateTile)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1565255"></a>

## STileView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 143 · prototype

```
STileView::SLATE_STYLE_ARGUMENT(FScrollBarStyle,ScrollBarStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1565256"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 145 · prototype

```
STileView::SLATE_ARGUMENT(EVisibility,ScrollbarDisabledVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565257"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 147 · prototype

```
STileView::SLATE_ARGUMENT(EConsumeMouseWheel,ConsumeMouseWheel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565258"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 149 · prototype

```
STileView::SLATE_ARGUMENT(float,WheelScrollMultiplier)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565259"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 151 · prototype

```
STileView::SLATE_ARGUMENT(bool,HandleGamepadEvents)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565260"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 153 · prototype

```
STileView::SLATE_ARGUMENT(bool,HandleDirectionalNavigation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565261"></a>

## STileView::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 155 · prototype

```
STileView::SLATE_ATTRIBUTE(bool,IsFocusable)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1565262"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 162 · prototype

```
STileView::SLATE_ARGUMENT(bool,WrapHorizontalNavigation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565263"></a>

## STileView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 167 · function

```
STileView::SLATE_ARGUMENT(bool,EnableProximateEntryNavigation)
```

Границы Ctags · строки 167–252

```
178 Записывает в this->Clipping значение InArgs._Clipping
180 Записывает в this->OnGenerateRow значение InArgs._OnGenerateTile
181 Записывает в this->OnRefreshRow значение InArgs._OnRefreshTile
182 Записывает в this->OnRowReleased значение InArgs._OnTileReleased
183 Записывает в this->OnItemScrolledIntoView значение InArgs._OnItemScrolledIntoView
185 Вызывает this->SetItemsSource(InArgs.MakeListItemsSource(this->SharedThis(this)))
186 Записывает в this->OnContextMenuOpening значение InArgs._OnContextMenuOpening
187 Записывает в this->OnItemsRebuilt значение InArgs._OnItemsRebuilt
188 Записывает в this->OnClick значение InArgs._OnMouseButtonClick
189 Записывает в this->OnDoubleClick значение InArgs._OnMouseButtonDoubleClick
190 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
191 Записывает в this->OnIsSelectableOrNavigable значение InArgs._OnIsSelectableOrNavigable
192 Вызывает this->SetSelectionMode(InArgs._SelectionMode)
194 Записывает в this->bClearSelectionOnClick значение InArgs._ClearSelectionOnClick
196 Записывает в this->AllowOverscroll значение InArgs._AllowOverscroll
197 Записывает в this->ConsumeMouseWheel значение InArgs._ConsumeMouseWheel
198 Записывает в this->WheelScrollMultiplier значение InArgs._WheelScrollMultiplier
200 Записывает в this->bHandleGamepadEvents значение InArgs._HandleGamepadEvents
201 Записывает в this->bHandleDirectionalNavigation значение InArgs._HandleDirectionalNavigation
202 Записывает в this->IsFocusable значение InArgs._IsFocusable
204 Записывает в this->bEnableAnimatedScrolling значение InArgs._EnableAnimatedScrolling
205 Записывает в this->FixedLineScrollOffset значение InArgs._FixedLineScrollOffset
207 Записывает в this->OnItemToString_Debug значение InArgs._OnItemToString_Debug.IsBound() ? InArgs._OnItemToString_Debug : SListView< ItemType >::GetDefaultDebugDelegate()
210 Записывает в this->OnEnteredBadState значение InArgs._OnEnteredBadState
212 Записывает в this->bWrapHorizontalNavigation значение InArgs._WrapHorizontalNavigation
213 Записывает в this->bEnableProximateEntryNavigation значение InArgs._EnableProximateEntryNavigation
216 Объявляет — FString ErrorString;
218 Если ( !this->OnGenerateRow.IsBound() )
220   Обновляет ErrorString операцией += с TEXT("Please specify an OnGenerateTile. \n")
223 Если ( !this->HasValidItemsSource() )
225   Обновляет ErrorString операцией += с TEXT("Please specify a ListItemsSource. \n")
229 Если (ErrorString.Len() > 0)
232   Операция — this->ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ErrorString)) ]
240 Иначе
243   Вызывает this->ConstructChildren(InArgs._ItemWidth, InArgs._ItemHeight, InArgs._ItemAlignment, TSharedPtr<SHeaderRow>(), InArgs._ExternalScrollbar, InArgs._Orientation, InArgs._OnTileViewScrolled, InArgs._ScrollBarStyle)
244   Если (this->ScrollBar.IsValid())
246     Вызывает this->ScrollBar->SetDragFocusCause(InArgs._ScrollbarDragFocusCause)
247     Вызывает this->ScrollBar->SetUserVisibility(InArgs._ScrollbarVisibility)
248     Вызывает this->ScrollBar->SetScrollbarDisabledVisibility(InArgs._ScrollbarDisabledVisibility)
250   Вызывает this->AddMetadata(MakeShared<TTableViewMetadata<ItemType>>(this->SharedThis(this)))
```

<a id="sym-1565264"></a>

## STileView::STileView

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 254 · function

```
STileView::STileView(ETableViewMode::Type InListMode=ETableViewMode::Tile)
```

AST · строки 254–257

```
255 Инициализирует — : SListView<ItemType>( InListMode )
256 Пустое тело функции.
```

<a id="sym-1565265"></a>

## STileView::OnNavigation

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 263 · function

```
FNavigationReply STileView::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 263–300

```
265 Если (this->HasValidItemsSource() && this->bHandleDirectionalNavigation && (this->bHandleGamepadEvents || InNavigationEvent.GetNavigationGenesis() != ENavigationGenesis::Controller))
267   Объявляет — const TArrayView<const ItemType>& ItemsSourceRef = this->GetItems();
269   Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
270   Объявляет — const int32 CurSelectionIndex = (!TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem)) ? 0 : ItemsSourceRef.Find(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->SelectorItem));
271   Объявляет — int32 AttemptSelectIndex = -1;
273   Объявляет — const EUINavigation NavType = InNavigationEvent.GetNavigationType();
274   Если ((this->Orientation == Orient_Vertical && NavType == EUINavigation::Left) || (this->Orientation == Orient_Horizontal && NavType == EUINavigation::Up))
277     Если (bWrapHorizontalNavigation || (CurSelectionIndex % NumItemsPerLine) > 0)
279       Записывает в AttemptSelectIndex значение CurSelectionIndex - 1
282   Иначе
282     Если ((this->Orientation == Orient_Vertical && NavType == EUINavigation::Right) || (this->Orientation == Orient_Horizontal && NavType == EUINavigation::Down))
285       Если (bWrapHorizontalNavigation || (CurSelectionIndex % NumItemsPerLine) < (NumItemsPerLine - 1))
287         Записывает в AttemptSelectIndex значение CurSelectionIndex + 1
292   Если (ItemsSourceRef.IsValidIndex(AttemptSelectIndex) && this->bIsGamepadScrollingEnabled)
294     Вызывает this->NavigationSelect(ItemsSourceRef[AttemptSelectIndex], InNavigationEvent)
295     Возвращает FNavigationReply::Explicit(nullptr)
299 Возвращает SListView<ItemType>::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1565266"></a>

## STileView::ReGenerateItems

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 304 · function

```
STableViewBase::FReGenerateResults STileView::ReGenerateItems(const FGeometry & MyGeometry)
```

AST · строки 304–400

```
307 Вызывает this->ClearWidgets()
309 Объявляет — const TArrayView<const ItemType> Items = this->GetItems();
310 Если (Items.Num() > 0)
313   Объявляет — FTableViewDimensions TileDimensions = GetTileDimensions();
314   Объявляет — FTableViewDimensions AllottedDimensions(this->Orientation, MyGeometry.GetLocalSize());
316   Объявляет — const int32 NumItems = Items.Num();
317   Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
318   Объявляет — const int32 NumItemsPaddedToFillLastLine = (NumItems % NumItemsPerLine != 0) ? NumItems + NumItemsPerLine - NumItems % NumItemsPerLine : NumItems;
322   Объявляет — const double LinesPerScreen = AllottedDimensions.ScrollAxis / TileDimensions.ScrollAxis;
323   Объявляет — const double EndOfListOffset = NumItemsPaddedToFillLastLine - NumItemsPerLine * LinesPerScreen;
324   Объявляет — const double ClampedScrollOffset = FMath::Clamp(this->CurrentScrollOffset, 0.0, EndOfListOffset);
325   Объявляет — const float LayoutScaleMultiplier = MyGeometry.GetAccumulatedLayoutTransform().GetScale();
328   Объявляет — FTableViewDimensions DimensionsUsedSoFar(this->Orientation);
331   Объявляет — int32 StartIndex = FMath::Max( 0, FMath::FloorToInt32(ClampedScrollOffset / NumItemsPerLine) * NumItemsPerLine);
334   Вызывает this->WidgetGenerator.OnBeginGenerationPass()
337   Объявляет — bool bIsAtEndOfList = false;
338   Объявляет — bool bHasFilledAvailableArea = false;
339   Объявляет — bool bNewLine = true;
340   Объявляет — bool bFirstLine = true;
341   Объявляет — double NumLinesShownOnScreen = 0;
342   Цикл — for( int32 ItemIndex = StartIndex; !bHasFilledAvailableArea && ItemIndex < NumItems; ++ItemIndex )
344     Объявляет — const ItemType& CurItem = Items[ItemIndex];
346     Если (bNewLine)
348       Записывает в bNewLine значение false
350       Объявляет — float LineFraction = 1.f;
351       Если (bFirstLine)
353         Записывает в bFirstLine значение false
354         Обновляет LineFraction операцией -= с (float)FMath::Fractional(ClampedScrollOffset / NumItemsPerLine)
357       Обновляет DimensionsUsedSoFar.ScrollAxis операцией += с TileDimensions.ScrollAxis * LineFraction
359       Если (DimensionsUsedSoFar.ScrollAxis > AllottedDimensions.ScrollAxis)
361         Обновляет NumLinesShownOnScreen операцией += с FMath::Max(1.0f - ((DimensionsUsedSoFar.ScrollAxis - AllottedDimensions.ScrollAxis) / TileDimensions.ScrollAxis), 0.0f)
363       Иначе
365         Обновляет NumLinesShownOnScreen операцией += с LineFraction
369     Вызывает SListView<ItemType>::GenerateWidgetForItem(CurItem, ItemIndex, StartIndex, LayoutScaleMultiplier)
372     Обновляет DimensionsUsedSoFar.LineAxis операцией += с TileDimensions.LineAxis
374     Записывает в bIsAtEndOfList значение ItemIndex >= NumItems - 1
376     Если (DimensionsUsedSoFar.LineAxis + TileDimensions.LineAxis > AllottedDimensions.LineAxis)
379       Записывает в DimensionsUsedSoFar.LineAxis значение 0
380       Записывает в bNewLine значение true
383     Если (bIsAtEndOfList || bNewLine)
386       Объявляет — const float FloatPrecisionOffset = 0.001f;
387       Записывает в bHasFilledAvailableArea значение DimensionsUsedSoFar.ScrollAxis > AllottedDimensions.ScrollAxis + FloatPrecisionOffset
392   Вызывает this->WidgetGenerator.OnEndGenerationPass()
394   Объявляет — const float TotalGeneratedLineAxisSize = (float)(FMath::CeilToFloat(NumLinesShownOnScreen) * TileDimensions.ScrollAxis);
395   Возвращает STableViewBase::FReGenerateResults(ClampedScrollOffset, TotalGeneratedLineAxisSize, NumLinesShownOnScreen, bIsAtEndOfList && !bHasFilledAvailableArea)
398 Возвращает STableViewBase::FReGenerateResults(0, 0, 0, false)
```

<a id="sym-1565267"></a>

## STileView::GetNumItemsBeingObserved

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 402 · function

```
int32 STileView::GetNumItemsBeingObserved() const
```

AST · строки 402–418

```
404 Объявляет — const int32 NumItemsBeingObserved = this->GetItems().Num();
405 Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
407 Объявляет — int32 NumEmptySpacesAtEnd = 0;
408 Если ( NumItemsPerLine > 0 )
410   Записывает в NumEmptySpacesAtEnd значение NumItemsPerLine - (NumItemsBeingObserved % NumItemsPerLine)
411   Если ( NumEmptySpacesAtEnd >= NumItemsPerLine )
413     Записывает в NumEmptySpacesAtEnd значение 0
417 Возвращает NumItemsBeingObserved + NumEmptySpacesAtEnd
```

<a id="sym-1565268"></a>

## STileView::GetTileDimensions

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 422 · function

```
FTableViewDimensions STileView::GetTileDimensions() const
```

AST · строки 422–425

```
424 Возвращает FTableViewDimensions(this->Orientation, this->GetItemWidth(), this->GetItemHeight())
```

<a id="sym-1565269"></a>

## STileView::ScrollBy

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 427 · function

```
float STileView::ScrollBy(const FGeometry & MyGeometry,float ScrollByAmountInSlateUnits,EAllowOverscroll InAllowOverscroll)
```

AST · строки 427–448

```
429 Объявляет — const bool bWholeListVisible = this->DesiredScrollOffset == 0 && this->bWasAtEndOfList;
430 Если (InAllowOverscroll == EAllowOverscroll::Yes && this->Overscroll.ShouldApplyOverscroll(this->DesiredScrollOffset == 0, this->bWasAtEndOfList, ScrollByAmountInSlateUnits))
432   Объявляет — const float UnclampedScrollDelta = ScrollByAmountInSlateUnits / (float)GetNumItemsPerLine();
433   Объявляет — const float ActuallyScrolledBy = this->Overscroll.ScrollBy(MyGeometry, UnclampedScrollDelta);
434   Если (ActuallyScrolledBy != 0.0f)
436     Вызывает this->RequestListRefresh()
438   Возвращает ActuallyScrolledBy
440 Иначе
440   Если (!bWholeListVisible)
442     Объявляет — const double NewScrollOffset = this->DesiredScrollOffset + ((ScrollByAmountInSlateUnits * (float)GetNumItemsPerLine()) / GetTileDimensions().ScrollAxis);
444     Возвращает this->ScrollTo( (float)NewScrollOffset )
447 Возвращает 0.f
```

<a id="sym-1565270"></a>

## STileView::GetNumItemsPerLine

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 450 · function

```
int32 STileView::GetNumItemsPerLine() const
```

AST · строки 450–457

```
452 Объявляет — FTableViewDimensions PanelDimensions(this->Orientation, this->PanelGeometryLastTick.GetLocalSize());
453 Объявляет — FTableViewDimensions TileDimensions = GetTileDimensions();
455 Объявляет — const int32 NumItemsPerLine = TileDimensions.LineAxis > 0 ? FMath::FloorToInt(PanelDimensions.LineAxis / TileDimensions.LineAxis) : 1;
456 Возвращает FMath::Max(1, NumItemsPerLine)
```

<a id="sym-1565271"></a>

## STileView::ScrollIntoView

Source/Runtime/Slate/Public/Widgets/Views/STileView.h, строка 464 · function

```
SListView<ItemType>::EScrollIntoViewResult STileView::ScrollIntoView(const FGeometry & ListViewGeometry)
```

AST · строки 464–588

```
466 Если (TListTypeTraits<ItemType>::IsPtrValid(this->ItemToScrollIntoView) && this->HasValidItemsSource())
468   Объявляет — const int32 IndexOfItem = this->GetItems().Find(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->ItemToScrollIntoView));
469   Если (IndexOfItem != INDEX_NONE)
471     Объявляет — const float NumLinesInView = FTableViewDimensions(this->Orientation, ListViewGeometry.GetLocalSize()).ScrollAxis / GetTileDimensions().ScrollAxis;
473     Объявляет — double NumLiveWidgets = this->GetNumLiveWidgets();
474     Если (NumLiveWidgets == 0 && this->IsPendingRefresh())
477       Записывает в NumLiveWidgets значение this->LastGenerateResults.ExactNumLinesOnScreen
481       Если (NumLiveWidgets == 0)
483         Возвращает SListView<ItemType>::EScrollIntoViewResult::Deferred
487     Вызывает this->EndInertialScrolling()
490     Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
491     Объявляет — const double ScrollLineOffset = this->GetTargetScrollOffset() / NumItemsPerLine;
492     Объявляет — const int32 LineOfItem = FMath::FloorToInt((float)IndexOfItem / (float)NumItemsPerLine);
493     Объявляет — const int32 NumFullLinesInView = FMath::FloorToInt32(ScrollLineOffset + NumLinesInView) - FMath::CeilToInt32(ScrollLineOffset);
495     Объявляет — const double MinDisplayedLine = this->bNavigateOnScrollIntoView ? FMath::FloorToDouble(ScrollLineOffset) : FMath::CeilToDouble(ScrollLineOffset);
496     Объявляет — const double MaxDisplayedLine = this->bNavigateOnScrollIntoView ? FMath::CeilToDouble(ScrollLineOffset + NumFullLinesInView) : FMath::FloorToDouble(ScrollLineOffset + NumFullLinesInView);
498     Если (LineOfItem < MinDisplayedLine || LineOfItem > MaxDisplayedLine)
500       Объявляет — float NewLineOffset = 0.0f;
501       Если (LineOfItem < MinDisplayedLine - 1 || LineOfItem > MaxDisplayedLine + 1)
506         Записывает в NewLineOffset значение (float)LineOfItem
508         Обновляет NewLineOffset операцией -= с NumLinesInView * 0.5f
510         Обновляет NewLineOffset операцией += с 0.5f
512       Иначе
512         Если (LineOfItem == MinDisplayedLine - 1)
516           Записывает в NewLineOffset значение (float)LineOfItem
518         Иначе
522           Если (this->FixedLineScrollOffset.IsSet())
525             Объявляет — const int32 FullLinesInView = FMath::FloorToInt32(NumLinesInView);
526             Записывает в NewLineOffset значение (float)LineOfItem - ((float)FullLinesInView - 1.f)
528           Иначе
531             Записывает в NewLineOffset значение (float)LineOfItem - NumLinesInView + 1.f + this->NavigationScrollOffset
536       Объявляет — double NewScrollOffset = NewLineOffset * (double)NumItemsPerLine;
538       Записывает в NewScrollOffset значение FMath::Clamp(NewScrollOffset, 0., (double)GetNumItemsBeingObserved() - (double)NumItemsPerLine * NumLinesInView)
540       Вызывает this->SetScrollOffset((float)NewScrollOffset)
542     Иначе
545       Если (LineOfItem == MinDisplayedLine)
548         Вызывает this->SetScrollOffset((float)(LineOfItem * NumItemsPerLine) - (this->FixedLineScrollOffset.IsSet() && LineOfItem > 0 ? 0.f : this->NavigationScrollOffset))
550       Иначе
550         Если (LineOfItem == MaxDisplayedLine)
552           Если (this->FixedLineScrollOffset.IsSet())
556             Объявляет — const float HiddenLinesCount = (float)LineOfItem - FMath::FloorToFloat(NumLinesInView);
557             Вызывает this->SetScrollOffset((1.0f + HiddenLinesCount) * (float)NumItemsPerLine)
559           Иначе
563             Объявляет — const float NewLineOffset = (float)LineOfItem - NumLinesInView + 1.f + this->NavigationScrollOffset;
564             Вызывает this->SetScrollOffset(NewLineOffset * (float)NumItemsPerLine)
569     Вызывает this->RequestListRefresh()
571     Записывает в this->ItemToNotifyWhenInView значение this->ItemToScrollIntoView
574   Вызывает TListTypeTraits<ItemType>::ResetPtr(this->ItemToScrollIntoView)
577 Если (TListTypeTraits<ItemType>::IsPtrValid(this->ItemToNotifyWhenInView))
579   Если (this->bEnableAnimatedScrolling)
582     Объявляет — const bool bHasWidgetForItem = this->WidgetFromItem(TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType(this->ItemToNotifyWhenInView)).IsValid();
583     Возвращает bHasWidgetForItem ? SListView<ItemType>::EScrollIntoViewResult::Success : SListView<ItemType>::EScrollIntoViewResult::Deferred
587 Возвращает SListView<ItemType>::EScrollIntoViewResult::Success
```

<a id="sym-1565272"></a>

## FSparseItemInfo::FSparseItemInfo

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 30 · function

```
FSparseItemInfo::FSparseItemInfo(bool InIsExpanded,bool InHasExpandedChildren)
```

AST · строки 30–34

```
31 Инициализирует — : bIsExpanded( InIsExpanded ) , bHasExpandedChildren( InHasExpandedChildren )
33 Пустое тело функции.
```

<a id="sym-1565273"></a>

## FItemInfo::FItemInfo

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 47 · function

```
FItemInfo::FItemInfo()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1565274"></a>

## FItemInfo::FItemInfo

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 51 · function

```
FItemInfo::FItemInfo(TBitArray<> InNeedsVerticalWire,bool InHasChildren,bool InIsLastChild,int32 InParentIndex)
```

AST · строки 51–57

```
52 Инициализирует — : NeedsVerticalWire(InNeedsVerticalWire) , bHasChildren( InHasChildren ) , bIsLastChild( InIsLastChild ) , ParentIndex( InParentIndex )
56 Пустое тело функции.
```

<a id="sym-1565275"></a>

## FItemInfo::GetNestingLevel

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 66 · function

```
int32 FItemInfo::GetNestingLevel() const
```

AST · строки 66–66

```
66 Возвращает NeedsVerticalWire.Num()-1
```

<a id="sym-1565276"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 85 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1565277"></a>

## STreeView::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 129 · function

```
STreeView::SLATE_BEGIN_ARGS(STreeView<ItemType>)
```

AST · строки 129–166

```
130 Инициализирует — : _TreeViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("TreeView")) , _OnGenerateRow() , _OnGeneratePinnedRow() , _OnRefreshRow() , _OnGetChildren() , _OnSetExpansionRecursive() , _MaxPinnedItems(6) // Having more than the max amount of items leads to the extra items in the middle being collapsed into ellipses, and the last item is fully shown , _OnContextMenuOpening() , _OnItemsRebuilt() , _OnMouseButtonClick() , _OnMouseButtonDoubleClick() , _OnSelectionChanged() , _OnExpansionChanged() , _OnIsSelectableOrNavigable() , _SelectionMode(ESelectionMode::Multi) , _ClearSelectionOnClick(true) , _ExternalScrollbar() , _EnableAnimatedScrolling(false) , _ScrollbarDragFocusCause(EFocusCause::Mouse) , _ConsumeMouseWheel( EConsumeMouseWheel::WhenScrollingPossible ) , _AllowOverscroll(EAllowOverscroll::Yes) , _ScrollBarStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) , _PreventThrottling(false) , _WheelScrollMultiplier(GetGlobalScrollAmount()) , _ShadowBoxStyle() , _bEnableShadowBoxStyle(false) , _OnItemToString_Debug() , _OnEnteredBadState() , _HandleGamepadEvents(true) , _HandleDirectionalNavigation(true) , _AllowInvisibleItemSelection(false) , _HighlightParentNodesForSelection(false) , _ReturnFocusToSelection() , _ShouldStackHierarchyHeaders(false)
165 Записывает в this->_Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1565278"></a>

## STreeView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 168 · prototype

```
STreeView::SLATE_STYLE_ARGUMENT(FTableViewStyle,TreeViewStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1565279"></a>

## STreeView::SLATE_EVENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 200 · prototype

```
STreeView::SLATE_EVENT(FOnContextMenuOpening,OnContextMenuOpening)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1565280"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 230 · prototype

```
STreeView::SLATE_ARGUMENT(EAllowOverscroll,AllowOverscroll)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565281"></a>

## STreeView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 232 · prototype

```
STreeView::SLATE_STYLE_ARGUMENT(FScrollBarStyle,ScrollBarStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1565282"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 234 · prototype

```
STreeView::SLATE_ARGUMENT(bool,PreventThrottling)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565283"></a>

## STreeView::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 238 · prototype

```
STreeView::SLATE_STYLE_ARGUMENT(FScrollBoxStyle,ShadowBoxStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1565284"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 247 · prototype

```
STreeView::SLATE_ARGUMENT(bool,HandleGamepadEvents)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565285"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 249 · prototype

```
STreeView::SLATE_ARGUMENT(bool,HandleDirectionalNavigation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565286"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 251 · prototype

```
STreeView::SLATE_ARGUMENT(bool,AllowInvisibleItemSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565287"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 253 · prototype

```
STreeView::SLATE_ARGUMENT(bool,HighlightParentNodesForSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1565288"></a>

## STreeView::SLATE_ARGUMENT

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 255 · function

```
STreeView::SLATE_ARGUMENT(bool,ReturnFocusToSelection)
```

Границы Ctags · строки 255–366

```
273 Записывает в this->Clipping значение InArgs._Clipping
275 Записывает в this->OnGenerateRow значение InArgs._OnGenerateRow
276 Записывает в this->OnGeneratePinnedRow значение InArgs._OnGeneratePinnedRow
277 Записывает в this->OnRefreshRow значение InArgs._OnRefreshRow
278 Записывает в this->OnRowReleased значение InArgs._OnRowReleased
279 Записывает в this->OnItemScrolledIntoView значение InArgs._OnItemScrolledIntoView
280 Записывает в this->OnGetChildren значение InArgs._OnGetChildren
281 Записывает в this->OnSetExpansionRecursive значение InArgs._OnSetExpansionRecursive
283 Вызывает this->SetRootItemsSource(InArgs.MakeTreeItemsSource(this->SharedThis(this)))
285 Записывает в this->OnKeyDownHandler значение InArgs._OnKeyDownHandler
286 Записывает в this->OnContextMenuOpening значение InArgs._OnContextMenuOpening
287 Записывает в this->OnItemsRebuilt значение InArgs._OnItemsRebuilt
288 Записывает в this->OnClick значение InArgs._OnMouseButtonClick
289 Записывает в this->OnDoubleClick значение InArgs._OnMouseButtonDoubleClick
290 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
291 Записывает в this->OnExpansionChanged значение InArgs._OnExpansionChanged
292 Записывает в this->OnIsSelectableOrNavigable значение InArgs._OnIsSelectableOrNavigable
293 Вызывает this->SetSelectionMode(InArgs._SelectionMode)
295 Записывает в this->bClearSelectionOnClick значение InArgs._ClearSelectionOnClick
296 Записывает в this->ConsumeMouseWheel значение InArgs._ConsumeMouseWheel
297 Записывает в this->AllowOverscroll значение InArgs._AllowOverscroll
299 Записывает в this->WheelScrollMultiplier значение InArgs._WheelScrollMultiplier
301 Записывает в this->bEnableAnimatedScrolling значение InArgs._EnableAnimatedScrolling
302 Записывает в this->FixedLineScrollOffset значение InArgs._FixedLineScrollOffset
304 Записывает в this->OnItemToString_Debug значение InArgs._OnItemToString_Debug.IsBound() ? InArgs._OnItemToString_Debug : SListView< ItemType >::GetDefaultDebugDelegate()
307 Записывает в this->OnEnteredBadState значение InArgs._OnEnteredBadState
309 Записывает в this->bHandleGamepadEvents значение InArgs._HandleGamepadEvents
310 Записывает в this->bHandleDirectionalNavigation значение InArgs._HandleDirectionalNavigation
311 Записывает в this->bAllowInvisibleItemSelection значение InArgs._AllowInvisibleItemSelection
312 Записывает в this->bHighlightParentNodesForSelection значение InArgs._HighlightParentNodesForSelection
314 Записывает в this->bReturnFocusToSelection значение InArgs._ReturnFocusToSelection
316 Вызывает this->bShouldStackHierarchyHeaders.Assign(*this, InArgs._ShouldStackHierarchyHeaders)
318 Вызывает this->SetStyle(InArgs._TreeViewStyle)
320 Вызывает this->SetShadowBoxStyle(InArgs._ShadowBoxStyle)
321 Записывает в this->bShouldUseShadowBoxStyle значение InArgs._bEnableShadowBoxStyle
323 Вызывает this->SetMaxPinnedItems(InArgs._MaxPinnedItems)
324 Записывает в this->DefaultMaxPinnedItems значение InArgs._MaxPinnedItems
327 Объявляет — FString ErrorString;
329 Если ( !this->OnGenerateRow.IsBound() )
331   Обновляет ErrorString операцией += с TEXT("Please specify an OnGenerateRow. \n")
334 Если (!this->HasValidRootItemsSource())
336   Обновляет ErrorString операцией += с TEXT("Please specify a TreeItemsSource. \n")
339 Если ( !this->OnGetChildren.IsBound() )
341   Обновляет ErrorString операцией += с TEXT("Please specify an OnGetChildren. \n")
345 Если (ErrorString.Len() > 0)
348   Операция — this->ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ErrorString)) ]
356 Иначе
359   Вызывает this->ConstructChildren( 0.0f, 0.0f, EListItemAlignment::LeftAligned, InArgs._HeaderRow, InArgs._ExternalScrollbar, Orient_Vertical, InArgs._OnTreeViewScrolled, InArgs._ScrollBarStyle, InArgs._PreventThrottling )
360   Если (this->ScrollBar.IsValid())
362     Вызывает this->ScrollBar->SetDragFocusCause(InArgs._ScrollbarDragFocusCause)
364   Вызывает this->AddMetadata(MakeShared<TTableViewMetadata<ItemType>>(this->SharedThis(this)))
```

<a id="sym-1565289"></a>

## STreeView::STreeView

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 369 · function

```
STreeView::STreeView()
```

AST · строки 369–375

```
370 Инициализирует — : SListView< ItemType >( ETableViewMode::Tree ) , bTreeItemsAreDirty( true ) , bShouldStackHierarchyHeaders( *this, false )
374 Вызывает SListView<ItemType>::SetItemsSource(&LinearizedItems)
```

<a id="sym-1565290"></a>

## STreeView::OnKeyDown

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 381 · function

```
FReply STreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 381–470

```
383 Если (this->OnKeyDownHandler.IsBound())
385   Объявляет — FReply Reply = this->OnKeyDownHandler.Execute(MyGeometry, InKeyEvent);
386   Если (Reply.IsEventHandled())
388     Возвращает Reply
395 Если ( TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem) && !InKeyEvent.IsAltDown() )
397   Если ( InKeyEvent.GetKey() == EKeys::Left )
399     Если ( TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem) )
401       Объявляет — ItemType RangeSelectionEndItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( this->SelectorItem );
402       Объявляет — int32 SelectionIndex = this->LinearizedItems.Find( RangeSelectionEndItem );
404       Объявляет — const bool bDoesItemHaveChildren = Private_DoesItemHaveChildren(SelectionIndex);
405       Если ( bDoesItemHaveChildren && InKeyEvent.GetModifierKeys().IsShiftDown() )
408         Вызывает Private_OnExpanderArrowShiftClicked(RangeSelectionEndItem, false)
410       Иначе
410         Если ( bDoesItemHaveChildren && Private_IsItemExpanded( RangeSelectionEndItem ) )
413           Вызывает Private_SetItemExpansion(RangeSelectionEndItem, false)
415         Иначе
418           Объявляет — int32 SelectedNestingDepth = Private_GetNestingDepth(SelectionIndex);
419           Цикл — for (SelectionIndex--; SelectionIndex >= 0; --SelectionIndex)
421             Если ( Private_GetNestingDepth(SelectionIndex) < SelectedNestingDepth )
424               Вызывает this->NavigationSelect(this->LinearizedItems[SelectionIndex], InKeyEvent)
425               Выходит из ближайшего цикла или switch — break;
431     Возвращает FReply::Handled()
433   Иначе
433     Если ( InKeyEvent.GetKey() == EKeys::Right )
435       Если ( TListTypeTraits<ItemType>::IsPtrValid(this->SelectorItem) )
437         Объявляет — ItemType RangeSelectionEndItem = TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( this->SelectorItem );
438         Объявляет — int32 SelectionIndex = this->LinearizedItems.Find( RangeSelectionEndItem );
441         Если ( Private_DoesItemHaveChildren(SelectionIndex) )
443           Если ( InKeyEvent.GetModifierKeys().IsShiftDown() )
446             Вызывает Private_OnExpanderArrowShiftClicked(RangeSelectionEndItem, true)
448           Иначе
448             Если ( !Private_IsItemExpanded(RangeSelectionEndItem) )
451               Вызывает Private_SetItemExpansion(RangeSelectionEndItem, true)
453             Иначе
457               Если ( SelectionIndex < this->LinearizedItems.Num() - 1 )
459                 Вызывает this->NavigationSelect(this->LinearizedItems[SelectionIndex + 1], InKeyEvent)
465       Возвращает FReply::Handled()
469 Возвращает SListView<ItemType>::OnKeyDown_Internal(MyGeometry, InKeyEvent)
```

<a id="sym-1565291"></a>

## STreeView::Private_IsItemExpanded

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 477 · function

```
bool STreeView::Private_IsItemExpanded(const ItemType & TheItem) const
```

AST · строки 477–481

```
479 Объявляет — const FSparseItemInfo* ItemInfo = SparseItemInfos.Find(TheItem);
480 Возвращает ItemInfo != nullptr && ItemInfo->bIsExpanded
```

<a id="sym-1565292"></a>

## STreeView::Private_SetItemExpansion

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 483 · function

```
void STreeView::Private_SetItemExpansion(ItemType TheItem,bool bShouldBeExpanded)
```

AST · строки 483–506

```
485 Объявляет — const FSparseItemInfo* const SparseItemInfo = SparseItemInfos.Find(TheItem);
486 Объявляет — bool bWasExpanded = false;
488 Если (SparseItemInfo)
490   Записывает в bWasExpanded значение SparseItemInfo->bIsExpanded
491   Вызывает SparseItemInfos.Add(TheItem, FSparseItemInfo(bShouldBeExpanded, SparseItemInfo->bHasExpandedChildren))
493 Иначе
493   Если (bShouldBeExpanded)
495     Вызывает SparseItemInfos.Add(TheItem, FSparseItemInfo(bShouldBeExpanded, false))
498 Если (bWasExpanded != bShouldBeExpanded)
500   Вызывает OnExpansionChanged.ExecuteIfBound(TheItem, bShouldBeExpanded)
504   Вызывает RequestTreeRefresh()
```

<a id="sym-1565293"></a>

## STreeView::Private_OnExpanderArrowShiftClicked

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 508 · function

```
void STreeView::Private_OnExpanderArrowShiftClicked(ItemType TheItem,bool bShouldBeExpanded)
```

AST · строки 508–518

```
510 Если (OnSetExpansionRecursive.IsBound())
512   Вызывает OnSetExpansionRecursive.Execute(TheItem, bShouldBeExpanded)
516   Вызывает RequestTreeRefresh()
```

<a id="sym-1565294"></a>

## STreeView::Private_DoesItemHaveChildren

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 520 · function

```
bool STreeView::Private_DoesItemHaveChildren(int32 ItemIndexInList) const
```

AST · строки 520–529

```
522 Объявляет — bool bHasChildren = false;
524 Если (DenseItemInfos.IsValidIndex(ItemIndexInList))
526   Записывает в bHasChildren значение DenseItemInfos[ItemIndexInList].bHasChildren
528 Возвращает bHasChildren
```

<a id="sym-1565295"></a>

## STreeView::Private_GetNestingDepth

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 531 · function

```
int32 STreeView::Private_GetNestingDepth(int32 ItemIndexInList) const
```

AST · строки 531–539

```
533 Объявляет — int32 NestingLevel = 0;
534 Если (DenseItemInfos.IsValidIndex(ItemIndexInList))
536   Записывает в NestingLevel значение DenseItemInfos[ItemIndexInList].GetNestingLevel()
538 Возвращает NestingLevel
```

<a id="sym-1565296"></a>

## STreeView::Private_GetWiresNeededByDepth

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 541 · function

```
const TBitArray<> & STreeView::Private_GetWiresNeededByDepth(int32 ItemIndexInList) const
```

Границы Ctags · строки 541–546

```
543 Возвращает (DenseItemInfos.IsValidIndex(ItemIndexInList)) ? DenseItemInfos[ItemIndexInList].NeedsVerticalWire : TableViewHelpers::GetEmptyBitArray()
```

<a id="sym-1565297"></a>

## STreeView::Private_IsLastChild

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 548 · function

```
bool STreeView::Private_IsLastChild(int32 ItemIndexInList) const
```

AST · строки 548–553

```
550 Возвращает (DenseItemInfos.IsValidIndex(ItemIndexInList)) ? DenseItemInfos[ItemIndexInList].bIsLastChild : false
```

<a id="sym-1565298"></a>

## STreeView::Private_UpdateParentHighlights

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 558 · function

```
void STreeView::Private_UpdateParentHighlights()
```

AST · строки 558–585

```
560 Вызывает this->Private_ClearHighlightedItems()
562 Цикл — for( typename TItemSet::TConstIterator SelectedItemIt(this->SelectedItems); SelectedItemIt; ++SelectedItemIt )
565   Объявляет — int32 ItemIndex = LinearizedItems.Find(*SelectedItemIt);
566   Если (ItemIndex == INDEX_NONE)
568     Переходит к следующей итерации — continue;
571   Если (DenseItemInfos.IsValidIndex(ItemIndex))
573     Объявляет — const FItemInfo& ItemInfo = DenseItemInfos[ItemIndex];
574     Объявляет — int32 ParentIndex = ItemInfo.ParentIndex;
575     Цикл с условием — while (ParentIndex != INDEX_NONE)
577       Объявляет — const ItemType& ParentItem = this->LinearizedItems[ParentIndex];
578       Вызывает this->Private_SetItemHighlighted(ParentItem, true)
580       Объявляет — const FItemInfo& ParentItemInfo = DenseItemInfos[ParentIndex];
581       Записывает в ParentIndex значение ParentItemInfo.ParentIndex
```

<a id="sym-1565299"></a>

## STreeView::Private_SignalSelectionChanged

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 588 · function

```
void STreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 588–596

```
590 Вызывает SListView< ItemType >::Private_SignalSelectionChanged(SelectInfo)
592 Если (bHighlightParentNodesForSelection)
594   Вызывает this->Private_UpdateParentHighlights()
```

<a id="sym-1565300"></a>

## STreeView::Tick

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 607 · function

```
void STreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 607–672

```
609 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STreeView::Tick)
611 Если ( bTreeItemsAreDirty )
614   Если ( this->ItemsPanel.IsValid() )
617     Записывает в bTreeItemsAreDirty значение false
619     Если ( OnGetChildren.IsBound() && HasValidRootItemsSource() )
623       Объявляет — TItemSet TempSelectedItemsMap;
624       Объявляет — TSparseItemMap TempSparseItemInfo;
625       Объявляет — TArray<FItemInfo> TempDenseItemInfos;
628       Вызывает LinearizedItems.Empty()
629       Вызывает PopulateLinearizedItems(GetRootItems(), LinearizedItems, TempDenseItemInfos, TBitArray<>(), TempSelectedItemsMap, TempSparseItemInfo, true, INDEX_NONE)
631       Если ( !bAllowInvisibleItemSelection && (this->SelectedItems.Num() != TempSelectedItemsMap.Num() || this->SelectedItems.Difference(TempSelectedItemsMap).Num() > 0 || TempSelectedItemsMap.Difference(this->SelectedItems).Num() > 0 ))
636         Записывает в this->SelectedItems значение TempSelectedItemsMap
638         Если ( !TListTypeTraits<ItemType>::IsPtrValid( this->RangeSelectionStart ) || !this->SelectedItems.Contains( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( this->RangeSelectionStart ) ))
641           Вызывает TListTypeTraits< ItemType >::ResetPtr( this->RangeSelectionStart )
642           Вызывает TListTypeTraits< ItemType >::ResetPtr( this->SelectorItem )
644         Иначе
644           Если ( !TListTypeTraits<ItemType>::IsPtrValid( this->SelectorItem ) || !this->SelectedItems.Contains( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( this->SelectorItem ) ) )
647             Записывает в this->SelectorItem значение this->RangeSelectionStart
650         Вызывает this->Private_SignalSelectionChanged(ESelectInfo::Direct)
657       Записывает в SparseItemInfos значение MoveTemp(TempSparseItemInfo)
658       Записывает в DenseItemInfos значение MoveTemp(TempDenseItemInfos)
661       Если (bHighlightParentNodesForSelection)
663         Вызывает this->Private_UpdateParentHighlights()
671 Вызывает SListView< ItemType >::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1565301"></a>

## STreeView::PopulateLinearizedItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 691 · function

```
bool STreeView::PopulateLinearizedItems(TArrayView<const ItemType> InItemsSource,TArray<ItemType> & InLinearizedItems,TArray<FItemInfo> & NewDenseItemInfos,TBitArray<> NeedsParentWire,TItemSet & OutNewSelectedItems,TSparseItemMap & NewSparseItemInfo,bool bAddingItems,int32 ParentIndex)
```

AST · строки 691–764

```
701 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STreeView::PopulateLinearizedItems)
703 Вызывает NeedsParentWire.Add(false)
704 Объявляет — const int32 NestingDepthIndex = NeedsParentWire.Num()-1;
706 Объявляет — bool bSawExpandedItems = false;
707 Цикл — for ( int32 ItemIndex = 0; ItemIndex < InItemsSource.Num(); ++ItemIndex )
709   Объявляет — const ItemType& CurItem = InItemsSource[ItemIndex];
712   Объявляет — TArray<ItemType> ChildItems;
714   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STreeView_GetChildren)
715   Вызывает OnGetChildren.Execute(InItemsSource[ItemIndex], ChildItems)
718   Объявляет — const bool bHasChildren = ChildItems.Num() > 0;
722   Объявляет — const bool bIsLastChild = (ItemIndex == InItemsSource.Num() - 1);
723   Записывает в NeedsParentWire[NestingDepthIndex] значение !bIsLastChild
726   Объявляет — const FSparseItemInfo* CurItemInfo = SparseItemInfos.Find( CurItem );
727   Объявляет — const bool bIsExpanded = (CurItemInfo == nullptr) ? false : CurItemInfo->bIsExpanded;
728   Объявляет — bool bHasExpandedChildren = (CurItemInfo == nullptr) ? false : CurItemInfo->bHasExpandedChildren;
731   Если (bAddingItems)
733     Вызывает InLinearizedItems.Add( CurItem )
735     Вызывает NewDenseItemInfos.Add( FItemInfo(NeedsParentWire, bHasChildren, bIsLastChild, ParentIndex) )
737     Объявляет — const bool bIsSelected = this->IsItemSelected( CurItem );
738     Если (bIsSelected)
740       Вызывает OutNewSelectedItems.Add( CurItem )
744   Если ( bIsExpanded || bHasExpandedChildren )
748     Объявляет — const bool bAddChildItems = bAddingItems && bIsExpanded;
749     Записывает в bHasExpandedChildren значение PopulateLinearizedItems( ChildItems, InLinearizedItems, NewDenseItemInfos, NeedsParentWire, OutNewSelectedItems, NewSparseItemInfo, bAddChildItems, InLinearizedItems.Num() - 1)
752   Если ( bIsExpanded || bHasExpandedChildren )
755     Вызывает NewSparseItemInfo.Add( CurItem, FSparseItemInfo( bIsExpanded, bHasExpandedChildren) )
760   Записывает в bSawExpandedItems значение bSawExpandedItems || bIsExpanded || bHasExpandedChildren
763 Возвращает bSawExpandedItems
```

<a id="sym-1565302"></a>

## STreeView::PopulatePinnedItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 766 · function

```
int32 STreeView::PopulatePinnedItems(const TArray<ItemType> & InItemsSource,TArray<ItemType> & InPinnedItems,const STableViewBase::FReGenerateResults & Results)
```

AST · строки 766–869

```
769 Объявляет — int32 MaxPinnedItemsOverride = -1;
771 Если (InItemsSource.IsEmpty())
773   Возвращает MaxPinnedItemsOverride
777 Объявляет — int32 StartIndex = FMath::Clamp((int32)(FMath::FloorToDouble(Results.NewScrollOffset)), 0, InItemsSource.Num() - 1);
778 Объявляет — int32 CurrentItemIndex = StartIndex;
780 Объявляет — auto GetNonVisibleParents = [this, &InItemsSource, StartIndex](TArray<ItemType>& OutParents, int32 ItemIndex) { if (!DenseItemInfos.IsValidIndex(ItemIndex)) { return; } int32 ParentIndex = ItemIndex; // Walk through the list of parents of the current item until you reach the root do { ParentIndex = DenseItemInfos[ItemIndex].ParentIndex; // If the current item has a parent, and the parent is not visible, add the parent to the list of pinned items if (InItemsSource.IsValidIndex(ParentIndex) && ParentIndex < StartIndex) { OutParents.Add(InItemsSource[ParentIndex]); } ItemIndex = ParentIndex; } while (ParentIndex != INDEX_NONE); };
809 Если (Results.bGeneratedPastLastItem && Results.NewScrollOffset > 0)
811   Объявляет — int32 LastItem = InItemsSource.Num() - 1;
812   Объявляет — int32 CurrentMaxPinnedItems = this->GetMaxPinnedItems();
815   Объявляет — int32 NumPinnedItems = (this->GetNumPinnedItems() < CurrentMaxPinnedItems) ? this->GetNumPinnedItems() : CurrentMaxPinnedItems;
818   Объявляет — int32 FirstItem = FMath::TruncToInt32(Results.NewScrollOffset - NumPinnedItems);
821   Объявляет — int32 MinSpaceOccupied = TNumericLimits<int32>::Max();
824   Объявляет — int32 MinIndex = -1;
826   Цикл — for (int32 ItemIndex = FirstItem; ItemIndex <= LastItem; ItemIndex++)
829     Объявляет — TArray<ItemType> NonVisibleParents;
830     Вызывает GetNonVisibleParents(NonVisibleParents, ItemIndex)
832     Объявляет — int32 NumParents = NonVisibleParents.Num();
835     Объявляет — int32 IndexOffset = ItemIndex - FirstItem;
838     Если (NumParents < IndexOffset)
840       Переходит к следующей итерации — continue;
844     Если (NumParents - IndexOffset < MinSpaceOccupied && IndexOffset <= CurrentMaxPinnedItems)
846       Записывает в MinSpaceOccupied значение NumParents - IndexOffset
847       Записывает в MinIndex значение ItemIndex
853   Если (MinIndex == -1)
855     Возвращает MaxPinnedItemsOverride
858   Записывает в CurrentItemIndex значение MinIndex
859   Записывает в MaxPinnedItemsOverride значение MinIndex - FirstItem
863 Вызывает GetNonVisibleParents(InPinnedItems, CurrentItemIndex)
866 Вызывает Algo::Reverse(InPinnedItems)
868 Возвращает MaxPinnedItemsOverride
```

<a id="sym-1565303"></a>

## STreeView::PopulatePinnedItems::__anonbb9fabc50102

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 780 · function

```
STreeView::PopulatePinnedItems::__anonbb9fabc50102(TArray<ItemType>& OutParents, int32 ItemIndex)
```

Лямбда AST · строки 780–802

```
780 Захват лямбды — [this, &InItemsSource, StartIndex]
781 Если (!DenseItemInfos.IsValidIndex(ItemIndex))
783   Завершает вызов без значения
786 Объявляет — int32 ParentIndex = ItemIndex;
789 Тело цикла — do
791   Записывает в ParentIndex значение DenseItemInfos[ItemIndex].ParentIndex
794   Если (InItemsSource.IsValidIndex(ParentIndex) && ParentIndex < StartIndex)
796     Вызывает OutParents.Add(InItemsSource[ParentIndex])
799   Записывает в ItemIndex значение ParentIndex
789 Условие продолжения — (ParentIndex != INDEX_NONE)
```

<a id="sym-1565304"></a>

## STreeView::GenerateNewWidget

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 877 · function

```
TSharedRef<ITableRow> STreeView::GenerateNewWidget(ItemType InItem)
```

AST · строки 877–897

```
879 Если ( this->OnGenerateRow.IsBound() )
881   Возвращает this->OnGenerateRow.Execute( InItem, this->SharedThis(this) )
883 Иначе
885   Объявляет — TSharedRef< STreeView<ItemType> > This = StaticCastSharedRef< STreeView<ItemType> >(this->AsShared());
888   Объявляет — TSharedRef< STableRow<ItemType> > NewTreeItemWidget = SNew( STableRow<ItemType>, This ) .Content() [ SNew(STextBlock) .Text( NSLOCTEXT("STreeView", "BrokenSetupMessage", "OnGenerateWidget() not assigned.") ) ];
895   Возвращает NewTreeItemWidget
```

<a id="sym-1565305"></a>

## STreeView::RequestListRefresh

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 900 · function

```
void STreeView::RequestListRefresh()
```

AST · строки 900–907

```
902 Если (!bTreeItemsAreDirty)
904   Записывает в bTreeItemsAreDirty значение true
905   Вызывает SListView<ItemType>::RequestListRefresh()
```

<a id="sym-1565306"></a>

## STreeView::RequestTreeRefresh

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 909 · function

```
void STreeView::RequestTreeRefresh()
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает RequestListRefresh()
```

<a id="sym-1565307"></a>

## STreeView::RebuildList

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 914 · function

```
void STreeView::RebuildList()
```

AST · строки 914–918

```
916 Вызывает LinearizedItems.Empty()
917 Вызывает SListView<ItemType>::RebuildList()
```

<a id="sym-1565308"></a>

## STreeView::SetItemExpansion

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 926 · function

```
void STreeView::SetItemExpansion(const ItemType & InItem,bool InShouldExpandItem)
```

Передаёт управление Private_SetItemExpansion с аргументами InItem, InShouldExpandItem. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает Private_SetItemExpansion(InItem, InShouldExpandItem)
```

<a id="sym-1565309"></a>

## STreeView::SetSingleExpandedItem

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 932 · function

```
void STreeView::SetSingleExpandedItem(const ItemType & InItem)
```

AST · строки 932–942

```
935 Объявляет — const bool bItemAlreadyLoneExpanded = (this->SparseItemInfos.Num() == 1) && this->IsItemExpanded(InItem);
937 Если (!bItemAlreadyLoneExpanded)
939   Вызывает this->SparseItemInfos.Empty()
940   Вызывает Private_SetItemExpansion(InItem, true)
```

<a id="sym-1565310"></a>

## STreeView::IsItemExpanded

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 949 · function

```
bool STreeView::IsItemExpanded(const ItemType & InItem) const
```

Возвращает результат Private_IsItemExpanded с аргументами  InItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает Private_IsItemExpanded( InItem )
```

<a id="sym-1565311"></a>

## STreeView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 957 · function

```
void STreeView::SetItemsSource(const TArray<ItemType> * InListItemsSource)
```

AST · строки 957–960

```
959 Вызывает SListView<ItemType>::SetItemsSource(InListItemsSource)
```

<a id="sym-1565312"></a>

## STreeView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 962 · function

```
void STreeView::SetItemsSource(TSharedRef<::UE::Slate::Containers::TObservableArray<ItemType>> InListItemsSource)
```

AST · строки 962–965

```
964 Вызывает SListView<ItemType>::SetItemsSource(InListItemsSource)
```

<a id="sym-1565313"></a>

## STreeView::SetItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 967 · function

```
void STreeView::SetItemsSource(TUniquePtr<UE::Slate::ItemsSource::IItemsSource<ItemType>> Provider)
```

AST · строки 967–970

```
969 Вызывает SListView<ItemType>::SetItemsSource(MoveTemp(Provider))
```

<a id="sym-1565314"></a>

## STreeView::ClearItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 972 · function

```
void STreeView::ClearItemsSource()
```

AST · строки 972–975

```
974 Вызывает SListView<ItemType>::ClearItemsSource()
```

<a id="sym-1565315"></a>

## STreeView::HasValidItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 977 · function

```
bool STreeView::HasValidItemsSource() const
```

AST · строки 977–980

```
979 Возвращает SListView<ItemType>::HasValidItemsSource()
```

<a id="sym-1565316"></a>

## STreeView::GetItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 982 · function

```
TArrayView<const ItemType> STreeView::GetItems() const
```

AST · строки 982–985

```
984 Возвращает SListView<ItemType>::GetItems()
```

<a id="sym-1565317"></a>

## STreeView::SetTreeItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 993 · function

```
void STreeView::SetTreeItemsSource(const TArray<ItemType> * InItemsSource)
```

Передаёт управление SetRootItemsSource с аргументами InItemsSource. Сам вызов записан как отдельная инструкция.

AST · строки 993–996

```
995 Вызывает SetRootItemsSource(InItemsSource)
```

<a id="sym-1565318"></a>

## STreeView::SetRootItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1002 · function

```
void STreeView::SetRootItemsSource(const TArray<ItemType> * InItemsSource)
```

AST · строки 1002–1016

```
1004 Вызывает ensureMsgf(InItemsSource, TEXT("The TreeItemsSource is invalid."))
1005 Если (TreeViewSource == nullptr || !TreeViewSource->IsSame(reinterpret_cast<const void*>(InItemsSource)))
1007   Если (InItemsSource)
1009     Вызывает SetRootItemsSource(MakeUnique<UE::Slate::ItemsSource::FArrayPointer<ItemType>>(InItemsSource))
1011   Иначе
1013     Вызывает ClearRootItemsSource()
```

<a id="sym-1565319"></a>

## STreeView::SetRootItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1022 · function

```
void STreeView::SetRootItemsSource(TSharedRef<UE::Slate::Containers::TObservableArray<ItemType>> InItemsSource)
```

AST · строки 1022–1028

```
1024 Если (TreeViewSource == nullptr || !TreeViewSource->IsSame(reinterpret_cast<const void*>(&InItemsSource.Get())))
1026   Вызывает SetRootItemsSource(MakeUnique<UE::Slate::ItemsSource::FSharedObservableArray<ItemType>>(this->SharedThis(this), MoveTemp(InItemsSource)))
```

<a id="sym-1565320"></a>

## STreeView::SetRootItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1034 · function

```
void STreeView::SetRootItemsSource(TUniquePtr<UE::Slate::ItemsSource::IItemsSource<ItemType>> Provider)
```

AST · строки 1034–1038

```
1036 Записывает в TreeViewSource значение MoveTemp(Provider)
1037 Вызывает RequestTreeRefresh()
```

<a id="sym-1565321"></a>

## STreeView::ClearRootItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1040 · function

```
void STreeView::ClearRootItemsSource()
```

AST · строки 1040–1043

```
1042 Вызывает SetRootItemsSource(TUniquePtr<UE::Slate::ItemsSource::IItemsSource<ItemType>>())
```

<a id="sym-1565322"></a>

## STreeView::HasValidRootItemsSource

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1045 · function

```
bool STreeView::HasValidRootItemsSource() const
```

Результат определяет оператор != для левого операнда TreeViewSource и правого операнда nullptr.

AST · строки 1045–1048

```
1047 Возвращает TreeViewSource != nullptr
```

<a id="sym-1565323"></a>

## STreeView::GetRootItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1050 · function

```
TArrayView<const ItemType> STreeView::GetRootItems() const
```

AST · строки 1050–1053

```
1052 Возвращает TreeViewSource ? TreeViewSource->GetItems() : TArrayView<const ItemType>()
```

<a id="sym-1565324"></a>

## STreeView::GetExpandedItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1060 · function

```
void STreeView::GetExpandedItems(TItemSet & ExpandedItems) const
```

AST · строки 1060–1069

```
1062 Цикл — for( typename TSparseItemMap::TConstIterator InfoIterator(SparseItemInfos); InfoIterator; ++InfoIterator )
1064   Если ( InfoIterator.Value().bIsExpanded )
1066     Вызывает ExpandedItems.Add( InfoIterator.Key() )
```

<a id="sym-1565325"></a>

## STreeView::ClearExpandedItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1072 · function

```
void STreeView::ClearExpandedItems()
```

AST · строки 1072–1076

```
1074 Вызывает SparseItemInfos.Empty()
1075 Вызывает RequestTreeRefresh()
```

<a id="sym-1565326"></a>

## STreeView::ReGenerateItems

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1078 · function

```
STableViewBase::FReGenerateResults STreeView::ReGenerateItems(const FGeometry & MyGeometry)
```

AST · строки 1078–1097

```
1081 Объявляет — STableViewBase::FReGenerateResults Results = SListView<ItemType>::ReGenerateItems(MyGeometry);
1083 Если (bShouldStackHierarchyHeaders.Get())
1085   Объявляет — TArray<ItemType> PinnedItems;
1088   Объявляет — int32 MaxPinnedItemsOverride = PopulatePinnedItems(LinearizedItems, PinnedItems, Results);
1089   Вызывает this->ReGeneratePinnedItems(PinnedItems, MyGeometry, MaxPinnedItemsOverride)
1091 Иначе
1093   Вызывает this->ClearPinnedWidgets()
1096 Возвращает Results
```

<a id="sym-1565327"></a>

## STreeView::PrivateRegisterAttributes

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1144 · function

```
void STreeView::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 1144–1155

```
1146 Операция — struct FInvalidation { static void RequestLayoutRefresh(SWidget& OwningWidget) { static_cast<STreeView<ItemType>&>(OwningWidget).RequestLayoutRefresh(); } }
1153 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, bShouldStackHierarchyHeaders, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateStatic(FInvalidation::RequestLayoutRefresh))
```

<a id="sym-1565328"></a>

## STreeView::PrivateRegisterAttributes::FInvalidation::RequestLayoutRefresh

Source/Runtime/Slate/Public/Widgets/Views/STreeView.h, строка 1148 · function

```
void STreeView::PrivateRegisterAttributes::FInvalidation::RequestLayoutRefresh(SWidget & OwningWidget)
```

AST · строки 1148–1151

```
1150 Вызывает static_cast<STreeView<ItemType>&>(OwningWidget).RequestLayoutRefresh()
```

<a id="sym-1565329"></a>

## USlateFXBaseSubsystem::GetPostProcessor

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 10 · function

```
USlatePostBufferProcessor * USlateFXBaseSubsystem::GetPostProcessor(ESlatePostRT InSlatePostBufferBit)
```

AST · строки 10–23

```
12 Объявляет — USlatePostBufferProcessor* Result = nullptr;
14 Если (GEngine)
16   Если (USlateFXBaseSubsystem* SlateFXSubsystem = GEngine->GetEngineSubsystem<USlateFXBaseSubsystem>())
18     Записывает в Result значение SlateFXSubsystem->GetSlatePostProcessor(InSlatePostBufferBit)
22 Возвращает Result
```

<a id="sym-1565330"></a>

## USlateFXBaseSubsystem::ShouldCreateSubsystem

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 25 · function

```
bool USlateFXBaseSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 25–32

```
27 Объявляет — TArray<UClass*> ChildClasses;
28 Вызывает GetDerivedClasses(GetClass(), ChildClasses, false)
31 Возвращает ChildClasses.Num() == 0
```

<a id="sym-1565331"></a>

## USlateFXBaseSubsystem::Initialize

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 34 · function

```
void USlateFXBaseSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 34–40

```
36 Вызывает Super::Initialize(Collection)
38 Вызывает FWorldDelegates::OnPreWorldInitialization.AddUObject(this, &USlateFXBaseSubsystem::OnPreWorldInitialization)
39 Вызывает FWorldDelegates::OnPostWorldCleanup.AddUObject(this, &USlateFXBaseSubsystem::OnPostWorldCleanup)
```

<a id="sym-1565332"></a>

## USlateFXBaseSubsystem::Deinitialize

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 42 · function

```
void USlateFXBaseSubsystem::Deinitialize()
```

AST · строки 42–50

```
44 Вызывает SlatePostBufferProcessors.Empty()
46 Вызывает FWorldDelegates::OnPreWorldInitialization.RemoveAll(this)
47 Вызывает FWorldDelegates::OnPostWorldCleanup.RemoveAll(this)
49 Вызывает Super::Deinitialize()
```

<a id="sym-1565333"></a>

## USlateFXBaseSubsystem::GetSlatePostProcessor

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 52 · function

```
USlatePostBufferProcessor * USlateFXBaseSubsystem::GetSlatePostProcessor(ESlatePostRT InPostBufferBit)
```

AST · строки 52–60

```
54 Если (TObjectPtr<USlatePostBufferProcessor>* Processor = SlatePostBufferProcessors.Find(InPostBufferBit))
56   Возвращает *Processor
59 Возвращает nullptr
```

<a id="sym-1565334"></a>

## USlateFXBaseSubsystem::OnPreWorldInitialization

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 62 · function

```
void USlateFXBaseSubsystem::OnPreWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

AST · строки 62–71

```
64 Если (World && World->WorldType == EWorldType::EditorPreview)
66   Завершает вызов без значения
69 Вызывает SlatePostBufferProcessors.Empty()
70 Вызывает OnInitProcessors()
```

<a id="sym-1565335"></a>

## USlateFXBaseSubsystem::OnPostWorldCleanup

Source/Runtime/SlateBaseRenderer/Private/FX/SlateFXBaseSubsystem.cpp, строка 73 · function

```
void USlateFXBaseSubsystem::OnPostWorldCleanup(UWorld * World,bool SessionEnded,bool bCleanupResources)
```

AST · строки 73–82

```
75 Если (World && World->WorldType == EWorldType::EditorPreview)
77   Завершает вызов без значения
80 Вызывает SlatePostBufferProcessors.Empty()
81 Вызывает OnCleanupProcessors()
```

<a id="sym-1565336"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SlateBaseRenderer/Private/SlateFontInfoBlueprintLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSlateFontInfoBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1565337"></a>

## USlateFontInfoBlueprintLibrary::MakeSlateFontInfo

Source/Runtime/SlateBaseRenderer/Private/SlateFontInfoBlueprintLibrary.cpp, строка 12 · function

```
FSlateFontInfo USlateFontInfoBlueprintLibrary::MakeSlateFontInfo(const UObject * FontObject,UObject * FontMaterial,FFontOutlineSettings OutlineSettings,FName TypefaceFontName,float Size,int32 LetterSpacing,float SkewAmount,bool bForceMonospaced,bool bMaterialIsStencil,float MonospacedWidth)
```

AST с фрагментами · строки 12–44

```
14 Объявляет — FSlateFontInfo SlateFontInfo = FSlateFontInfo();
15 Записывает в SlateFontInfo.FontObject значение FontObject
16 Записывает в SlateFontInfo.FontMaterial значение FontMaterial
17 Записывает в SlateFontInfo.OutlineSettings значение OutlineSettings
18 Записывает в SlateFontInfo.TypefaceFontName значение TypefaceFontName
19 Записывает в SlateFontInfo.Size значение Size
20 Записывает в SlateFontInfo.LetterSpacing значение LetterSpacing
21 Записывает в SlateFontInfo.SkewAmount значение SkewAmount
22 Записывает в SlateFontInfo.bForceMonospaced значение bForceMonospaced
23 Записывает в SlateFontInfo.bMaterialIsStencil значение bMaterialIsStencil
24 Записывает в SlateFontInfo.MonospacedWidth значение MonospacedWidth
26 Если (FontMaterial && !FontMaterial->IsA<UMaterialInterface>())
28   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
29     Если (FFrame::GetThreadLocalTopStackFrame() && FFrame::GetThreadLocalTopStackFrame()->Object)
31       Объявляет — FText ErrorMessage = FText::FromString(TEXT("Font Material is not of type material. Either remove the reference or replace it with an object of type material."));
32       Объявляет — const FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::FatalError, ErrorMessage);
33       Вызывает FBlueprintCoreDelegates::ThrowScriptException(FFrame::GetThreadLocalTopStackFrame()->Object, *FFrame::GetThreadLocalTopStackFrame(), ExceptionInfo)
35     Фрагмент с неоднозначным синтаксисом — else
38   Вызывает UE_LOG(LogSlateFontInfoBlueprint, Warning, TEXT("Font Material is not of type material. It will be replaced with no material."))
40   Записывает в SlateFontInfo.FontMaterial значение nullptr
43 Возвращает SlateFontInfo
```

<a id="sym-1565338"></a>

## USlateFXBaseSubsystem::GetPostProcessor

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 23 · prototype

```
UE_API USlatePostBufferProcessor * USlateFXBaseSubsystem::GetPostProcessor(ESlatePostRT InSlatePostBufferBit)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565329)

Комментарий исходника

```
Get post processor for a particular post buffer index, if it exists
```

<a id="sym-1565339"></a>

## USlateFXBaseSubsystem::ShouldCreateSubsystem

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 26 · prototype

```
UE_API bool USlateFXBaseSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565330)

Комментарий исходника

```
~Begin UEngineSubsystem Interface
```

<a id="sym-1565340"></a>

## USlateFXBaseSubsystem::Initialize

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 27 · prototype

```
UE_API void USlateFXBaseSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565331)

<a id="sym-1565341"></a>

## USlateFXBaseSubsystem::Deinitialize

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 28 · prototype

```
UE_API void USlateFXBaseSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565332)

<a id="sym-1565342"></a>

## USlateFXBaseSubsystem::GetSlatePostProcessor

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 33 · prototype

```
UE_API USlatePostBufferProcessor * USlateFXBaseSubsystem::GetSlatePostProcessor(ESlatePostRT InPostBufferBit)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565333)

Комментарий исходника

```
Get post processor for a particular post buffer index, if it exists
```

<a id="sym-1565343"></a>

## USlateFXBaseSubsystem::OnInitProcessors

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 38 · function

```
void USlateFXBaseSubsystem::OnInitProcessors()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1565344"></a>

## USlateFXBaseSubsystem::OnCleanupProcessors

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 41 · function

```
void USlateFXBaseSubsystem::OnCleanupProcessors()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1565345"></a>

## USlateFXBaseSubsystem::OnPreWorldInitialization

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 50 · prototype

```
void USlateFXBaseSubsystem::OnPreWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565334)

Комментарий исходника

```
Callback to create processors on world init
```

<a id="sym-1565346"></a>

## USlateFXBaseSubsystem::OnPostWorldCleanup

Source/Runtime/SlateBaseRenderer/Public/FX/SlateFXBaseSubsystem.h, строка 53 · prototype

```
void USlateFXBaseSubsystem::OnPostWorldCleanup(UWorld * World,bool SessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565335)

Комментарий исходника

```
Callback to remove processors on world cleanup
```

<a id="sym-1565347"></a>

## USlatePostBufferBlur::USlatePostBufferBlur

Source/Runtime/SlateBaseRenderer/Public/FX/SlatePostBufferBlur.h, строка 27 · function

```
USlatePostBufferBlur::USlatePostBufferBlur()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1565348"></a>

## USlatePostBufferBlur::~USlatePostBufferBlur

Source/Runtime/SlateBaseRenderer/Public/FX/SlatePostBufferBlur.h, строка 28 · function

```
USlatePostBufferBlur::~USlatePostBufferBlur()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1565349"></a>

## FSlatePostBufferProcessorProxy::~FSlatePostBufferProcessorProxy

Source/Runtime/SlateBaseRenderer/Public/FX/SlatePostBufferProcessor.h, строка 16 · function

```
FSlatePostBufferProcessorProxy::~FSlatePostBufferProcessorProxy()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1565350"></a>

## USlatePostBufferProcessor::~USlatePostBufferProcessor

Source/Runtime/SlateBaseRenderer/Public/FX/SlatePostBufferProcessor.h, строка 32 · prototype

```
USlatePostBufferProcessor::~USlatePostBufferProcessor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1565351"></a>

## USlatePostBufferProcessor::SetRenderThreadProxy

Source/Runtime/SlateBaseRenderer/Public/FX/SlatePostBufferProcessor.h, строка 34 · function

```
void USlatePostBufferProcessor::SetRenderThreadProxy(TSharedPtr<FSlatePostBufferProcessorProxy> Proxy)
```

Выполняет присваивание RenderThreadProxy из Proxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в RenderThreadProxy значение Proxy
```

<a id="sym-1565352"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateBaseRenderer/Public/SlateFontInfoBlueprintLibrary.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateFontInfoBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1565353"></a>

## USlateFontInfoBlueprintLibrary::MakeSlateFontInfo

Source/Runtime/SlateBaseRenderer/Public/SlateFontInfoBlueprintLibrary.h, строка 17 · prototype

```
FSlateFontInfo USlateFontInfoBlueprintLibrary::MakeSlateFontInfo(const UObject * FontObject,UObject * FontMaterial,FFontOutlineSettings OutlineSettings,FName TypefaceFontName,float Size=24.0f,int32 LetterSpacing=0,float SkewAmount=0.0f,bool bForceMonospaced=false,bool bMaterialIsStencil=false,float MonospacedWidth=1.0f)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565337)

<a id="sym-1565354"></a>

## FCurveHandle::FCurveHandle

Source/Runtime/SlateCore/Private/Animation/CurveHandle.cpp, строка 13 · function

```
FCurveHandle::FCurveHandle(const struct FCurveSequence * InOwnerSequence,int32 InCurveIndex)
```

AST · строки 13–16

```
14 Инициализирует — : OwnerSequence(InOwnerSequence) , CurveIndex(InCurveIndex)
16 Пустое тело функции.
```

<a id="sym-1565355"></a>

## FCurveHandle::GetLerp

Source/Runtime/SlateCore/Private/Animation/CurveHandle.cpp, строка 22 · function

```
float FCurveHandle::GetLerp() const
```

AST · строки 22–39

```
24 Если (OwnerSequence == nullptr)
26   Возвращает 0.0f
30 Объявляет — const float CurSequenceTime = OwnerSequence->GetSequenceTime();
32 Объявляет — const FCurveSequence::FSlateCurve& TheCurve = OwnerSequence->GetCurve(CurveIndex);
33 Объявляет — const float TimeSinceStarted = CurSequenceTime - TheCurve.StartTime;
36 Объявляет — const float Time = FMath::Clamp(TimeSinceStarted / TheCurve.DurationSeconds, 0.0f, 1.0f);
38 Возвращает ApplyEasing(Time, TheCurve.EaseFunction)
```

<a id="sym-1565356"></a>

## FCurveHandle::ApplyEasing

Source/Runtime/SlateCore/Private/Animation/CurveHandle.cpp, строка 45 · function

```
float FCurveHandle::ApplyEasing(float Time,ECurveEaseFunction EaseFunction)
```

AST · строки 45–116

```
48 Объявляет — const float Distance = 1.0f;
51 Объявляет — const float Start = 0.0f;
52 Объявляет — float CurveValue = 0.0f;
54 Выбор ветви — switch( EaseFunction )
56   Ветка ECurveEaseFunction::Linear
57     Записывает в CurveValue значение Start + Distance * Time
58     Выходит из ближайшего цикла или switch — break;
60   Ветка ECurveEaseFunction::QuadIn
61     Записывает в CurveValue значение Start + Distance * Time * Time
62     Выходит из ближайшего цикла или switch — break;
64   Ветка ECurveEaseFunction::QuadOut
65     Записывает в CurveValue значение Start + -Distance * Time * (Time - 2.0f)
66     Выходит из ближайшего цикла или switch — break;
68   Ветка ECurveEaseFunction::QuadInOut
70     Если ( Time < 0.5f )
72       Объявляет — const float Scaled = Time * 2.0f;
73       Записывает в CurveValue значение Start + Distance * 0.5f * Scaled * Scaled
75     Иначе
77       Объявляет — const float Scaled = (Time - 0.5f) * 2.0f;
78       Записывает в CurveValue значение Start + -Distance * 0.5f * (Scaled * (Scaled - 2.0f) - 1.0f)
81     Выходит из ближайшего цикла или switch — break;
83   Ветка ECurveEaseFunction::CubicIn
84     Записывает в CurveValue значение Start + Distance * Time * Time * Time
85     Выходит из ближайшего цикла или switch — break;
87   Ветка ECurveEaseFunction::CubicOut
89     Объявляет — const float Offset = Time - 1.0f;
90     Записывает в CurveValue значение Start + Distance * (Offset * Offset * Offset + 1.0f)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка ECurveEaseFunction::CubicInOut
96     Объявляет — float Scaled = Time * 2.0f;
97     Если (Scaled < 1.0f)
99       Записывает в CurveValue значение Start + Distance / 2.0f * Scaled * Scaled * Scaled
101     Иначе
103       Обновляет Scaled операцией -= с 2.0f
104       Записывает в CurveValue значение Start + Distance / 2.0f * (Scaled * Scaled * Scaled + 2.0f)
107     Выходит из ближайшего цикла или switch — break;
109   Ветка default
111     Вызывает checkf(0, TEXT("Unrecognized curve easing function type [%i] for FCurveHandle"), (int)EaseFunction)
112     Выходит из ближайшего цикла или switch — break;
115 Возвращает CurveValue
```

<a id="sym-1565357"></a>

## FCurveSequence::FCurveSequence

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 12 · function

```
FCurveSequence::FCurveSequence()
```

AST · строки 12–19

```
13 Инициализирует — : StartTime(0.0) , PauseTime(0.0) , TotalDuration(0.0) , bInReverse(true) , bIsLooping(false) , bIsPaused(false)
19 Пустое тело функции.
```

<a id="sym-1565358"></a>

## FCurveSequence::FCurveSequence

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 21 · function

```
FCurveSequence::FCurveSequence(const float InStartTimeSeconds,const float InDurationSeconds,const ECurveEaseFunction InEaseFunction)
```

AST · строки 21–30

```
22 Инициализирует — : StartTime(0.0) , PauseTime(0.0) , TotalDuration(0.0) , bInReverse(true) , bIsLooping( false ) , bIsPaused( false )
29 Объявляет — const FCurveHandle IgnoredCurveHandle = AddCurve( InStartTimeSeconds, InDurationSeconds, InEaseFunction );
```

<a id="sym-1565359"></a>

## FCurveSequence::~FCurveSequence

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 35 · function

```
FCurveSequence::~FCurveSequence()
```

AST · строки 35–47

```
38 Если ( OwnerWidget.IsValid() && ActiveTimerHandle.IsValid() )
40   Вызывает OwnerWidget.Pin()->UnRegisterActiveTimer(ActiveTimerHandle.Pin().ToSharedRef())
43 Если (TickerHandle.IsValid())
45   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1565360"></a>

## FCurveSequence::AddCurve

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 49 · function

```
FCurveHandle FCurveSequence::AddCurve(const float InStartTimeSeconds,const float InDurationSeconds,const ECurveEaseFunction InEaseFunction)
```

AST · строки 49–59

```
52 Записывает в TotalDuration значение FMath::Max(TotalDuration, (double)(InStartTimeSeconds + InDurationSeconds))
54 Записывает в StartTime значение TotalDuration
57 Вызывает Curves.Add( FSlateCurve(InStartTimeSeconds, InDurationSeconds, InEaseFunction) )
58 Возвращает FCurveHandle(this, Curves.Num() - 1)
```

<a id="sym-1565361"></a>

## FCurveSequence::AddCurveRelative

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 62 · function

```
FCurveHandle FCurveSequence::AddCurveRelative(const float InOffset,const float InDurationSecond,const ECurveEaseFunction InEaseFunction)
```

AST · строки 62–66

```
64 Объявляет — const float CurveStartTime = (float)TotalDuration + InOffset;
65 Возвращает AddCurve(CurveStartTime, InDurationSecond, InEaseFunction)
```

<a id="sym-1565362"></a>

## FCurveSequence::Play

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 68 · function

```
void FCurveSequence::Play(const TSharedRef<SWidget> & InOwnerWidget,bool bPlayLooped,const float StartAtTime,bool bRequiresActiveTimer)
```

AST · строки 68–83

```
70 Если (bRequiresActiveTimer)
72   Вызывает RegisterActiveTimerIfNeeded(InOwnerWidget)
75 Записывает в bIsLooping значение bPlayLooped
76 Записывает в bIsPaused значение false
79 Записывает в bInReverse значение false
82 Вызывает SetStartTime(FSlateApplicationBase::Get().GetCurrentTime() - StartAtTime)
```

<a id="sym-1565363"></a>

## FCurveSequence::Play

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 85 · function

```
void FCurveSequence::Play(const FTickerDelegate & InDelegate,bool bPlayLooped,const float StartAtTime)
```

AST · строки 85–98

```
87 Записывает в bIsLooping значение bPlayLooped
88 Записывает в bIsPaused значение false
91 Записывает в bInReverse значение false
94 Вызывает SetStartTime(FSlateApplicationBase::Get().GetCurrentTime() - StartAtTime)
97 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FCurveSequence::TickPlay, InDelegate))
```

<a id="sym-1565364"></a>

## FCurveSequence::Reverse

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 100 · function

```
void FCurveSequence::Reverse()
```

AST · строки 100–116

```
103 Объявляет — const double FractionCompleted = FMath::Clamp((double)GetSequenceTime() / TotalDuration, 0.0, 1.0);
106 Записывает в bInReverse значение !bInReverse
109 Объявляет — const double CurTime = FSlateApplicationBase::Get().GetCurrentTime();
114 Объявляет — const double NewStartTime = CurTime - TotalDuration * (bInReverse ? (1 - FractionCompleted) : FractionCompleted);
115 Вызывает SetStartTime(NewStartTime)
```

<a id="sym-1565365"></a>

## FCurveSequence::PlayReverse

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 118 · function

```
void FCurveSequence::PlayReverse(const TSharedRef<SWidget> & InOwnerWidget,bool bPlayLooped,const float StartAtTime,bool bRequiresActiveTimer)
```

AST · строки 118–131

```
120 Если (bRequiresActiveTimer)
122   Вызывает RegisterActiveTimerIfNeeded(InOwnerWidget)
124 Записывает в bIsLooping значение bPlayLooped
125 Записывает в bIsPaused значение false
127 Записывает в bInReverse значение true
130 Вызывает SetStartTime(FSlateApplicationBase::Get().GetCurrentTime() - StartAtTime)
```

<a id="sym-1565366"></a>

## FCurveSequence::Pause

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 133 · function

```
void FCurveSequence::Pause()
```

AST · строки 133–140

```
135 Если ( IsPlaying() )
137   Записывает в bIsPaused значение true
138   Записывает в PauseTime значение FSlateApplicationBase::Get().GetCurrentTime()
```

<a id="sym-1565367"></a>

## FCurveSequence::Resume

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 142 · function

```
void FCurveSequence::Resume()
```

AST · строки 142–158

```
144 Если ( bIsPaused )
147   Объявляет — auto PinnedOwner = OwnerWidget.Pin();
148   Если ( PinnedOwner.IsValid() )
150     Записывает в bIsPaused значение false
151     Вызывает RegisterActiveTimerIfNeeded( PinnedOwner.ToSharedRef() )
154     Объявляет — const double NewStartTime = FSlateApplicationBase::Get().GetCurrentTime() - ( PauseTime - StartTime );
155     Вызывает SetStartTime( NewStartTime )
```

<a id="sym-1565368"></a>

## FCurveSequence::PlayRelative

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 160 · function

```
void FCurveSequence::PlayRelative(const TSharedRef<SWidget> & InOwnerWidget,bool bForward)
```

AST · строки 160–186

```
162 Если (IsPlaying() == false)
164   Если (bForward == true)
166     Если (IsAtStart())
168       Вызывает Play(InOwnerWidget)
171   Иначе
173     Если (IsAtEnd())
175       Вызывает PlayReverse(InOwnerWidget)
179 Иначе
181   Если (IsForward() != bForward)
183     Вызывает Reverse()
```

<a id="sym-1565369"></a>

## FCurveSequence::IsPlaying

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 188 · function

```
bool FCurveSequence::IsPlaying() const
```

AST · строки 188–191

```
190 Возвращает !bIsPaused && ( bIsLooping || ( FSlateApplicationBase::Get().GetCurrentTime() - StartTime ) <= TotalDuration )
```

<a id="sym-1565370"></a>

## FCurveSequence::SetStartTime

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 194 · function

```
void FCurveSequence::SetStartTime(double InStartTime)
```

Выполняет присваивание StartTime из InStartTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в StartTime значение InStartTime
```

<a id="sym-1565371"></a>

## FCurveSequence::GetSequenceTime

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 199 · function

```
float FCurveSequence::GetSequenceTime() const
```

AST · строки 199–205

```
201 Объявляет — const double CurrentTime = bIsPaused ? PauseTime : FSlateApplicationBase::Get().GetCurrentTime();
202 Объявляет — const float SequenceTime = IsInReverse() ? (float)(TotalDuration - (CurrentTime - StartTime)) : (float)(CurrentTime - StartTime);
204 Возвращает bIsLooping ? FMath::Fmod( SequenceTime, (float)TotalDuration ) : SequenceTime
```

<a id="sym-1565372"></a>

## FCurveSequence::IsInReverse

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 208 · function

```
bool FCurveSequence::IsInReverse() const
```

AST · строки 208–211

```
210 Возвращает bInReverse
```

<a id="sym-1565373"></a>

## FCurveSequence::IsForward

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 214 · function

```
bool FCurveSequence::IsForward() const
```

Возвращает результат применения оператора ! к bInReverse.

AST · строки 214–217

```
216 Возвращает !bInReverse
```

<a id="sym-1565374"></a>

## FCurveSequence::JumpToStart

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 220 · function

```
void FCurveSequence::JumpToStart()
```

AST · строки 220–226

```
222 Записывает в bInReverse значение true
223 Записывает в bIsLooping значение false
224 Записывает в bIsPaused значение false
225 Вызывает SetStartTime(FSlateApplicationBase::Get().GetCurrentTime() - TotalDuration)
```

<a id="sym-1565375"></a>

## FCurveSequence::JumpToEnd

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 229 · function

```
void FCurveSequence::JumpToEnd()
```

AST · строки 229–235

```
231 Записывает в bInReverse значение false
232 Записывает в bIsLooping значение false
233 Записывает в bIsPaused значение false
234 Вызывает SetStartTime(FSlateApplicationBase::Get().GetCurrentTime() - TotalDuration)
```

<a id="sym-1565376"></a>

## FCurveSequence::IsAtStart

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 238 · function

```
bool FCurveSequence::IsAtStart() const
```

AST · строки 238–241

```
240 Возвращает ( IsInReverse() == true && IsPlaying() == false && !bIsLooping )
```

<a id="sym-1565377"></a>

## FCurveSequence::IsAtEnd

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 244 · function

```
bool FCurveSequence::IsAtEnd() const
```

AST · строки 244–247

```
246 Возвращает ( IsForward() == true && IsPlaying() == false && !bIsLooping )
```

<a id="sym-1565378"></a>

## FCurveSequence::IsLooping

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 249 · function

```
bool FCurveSequence::IsLooping() const
```

AST · строки 249–252

```
251 Возвращает bIsLooping
```

<a id="sym-1565379"></a>

## FCurveSequence::GetLerp

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 254 · function

```
float FCurveSequence::GetLerp() const
```

AST · строки 254–261

```
258 Вызывает checkSlow(Curves.Num() == 1)
260 Возвращает FCurveHandle( this, 0 ).GetLerp()
```

<a id="sym-1565380"></a>

## FCurveSequence::GetCurve

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 263 · function

```
const FCurveSequence::FSlateCurve & FCurveSequence::GetCurve(int32 CurveIndex) const
```

Возвращает результат индексирования Curves значением CurveIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Curves.

Границы Ctags · строки 263–266

```
265 Возвращает Curves[CurveIndex]
```

<a id="sym-1565381"></a>

## FCurveSequence::RegisterActiveTimerIfNeeded

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 268 · function

```
void FCurveSequence::RegisterActiveTimerIfNeeded(TSharedRef<SWidget> InOwnerWidget)
```

AST · строки 268–278

```
271 Если ( !ActiveTimerHandle.IsValid() )
273   Записывает в ActiveTimerHandle значение InOwnerWidget->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateRaw(this, &FCurveSequence::EnsureSlateTickDuringAnimation))
276   Записывает в OwnerWidget значение InOwnerWidget
```

<a id="sym-1565382"></a>

## FCurveSequence::TickPlay

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 280 · function

```
bool FCurveSequence::TickPlay(float InDeltaTime,FTickerDelegate InUserDelegate)
```

AST · строки 280–284

```
282 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurveSequence_TickPlay)
283 Возвращает (InUserDelegate.IsBound() && InUserDelegate.Execute(InDeltaTime)) && IsPlaying()
```

<a id="sym-1565383"></a>

## FCurveSequence::EnsureSlateTickDuringAnimation

Source/Runtime/SlateCore/Private/Animation/CurveSequence.cpp, строка 286 · function

```
EActiveTimerReturnType FCurveSequence::EnsureSlateTickDuringAnimation(double InCurrentTime,float InDeltaTime)
```

AST · строки 286–290

```
289 Возвращает IsPlaying() ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1565384"></a>

## FActiveTimerHandle::FActiveTimerHandle

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.cpp, строка 7 · function

```
FActiveTimerHandle::FActiveTimerHandle(float InExecutionPeriod,FWidgetActiveTimerDelegate InTimerFunction,double InNextExecutionTime)
```

AST · строки 7–13

```
8 Инициализирует — : ExecutionPeriod(InExecutionPeriod) , TimerFunction(InTimerFunction) , NextExecutionTime(InNextExecutionTime) , bExecutionPending(false)
12 Пустое тело функции.
```

<a id="sym-1565385"></a>

## FActiveTimerHandle::IsPendingExecution

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.cpp, строка 15 · function

```
bool FActiveTimerHandle::IsPendingExecution() const
```

AST · строки 15–18

```
17 Возвращает bExecutionPending
```

<a id="sym-1565386"></a>

## FActiveTimerHandle::UpdateExecutionPendingState

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.cpp, строка 20 · function

```
bool FActiveTimerHandle::UpdateExecutionPendingState(double CurrentTime)
```

AST · строки 20–24

```
22 Записывает в bExecutionPending значение IsReady( CurrentTime )
23 Возвращает bExecutionPending
```

<a id="sym-1565387"></a>

## FActiveTimerHandle::ExecuteIfPending

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.cpp, строка 26 · function

```
EActiveTimerReturnType FActiveTimerHandle::ExecuteIfPending(double CurrentTime,float DeltaTime)
```

AST · строки 26–52

```
28 Если ( bExecutionPending )
30   Записывает в bExecutionPending значение false
33   Если ( !TimerFunction.IsBound() )
36     Возвращает EActiveTimerReturnType::Stop
40   Если ( ExecutionPeriod > 0.0 )
42     Цикл с условием — while ( CurrentTime >= NextExecutionTime )
44       Обновляет NextExecutionTime операцией += с ExecutionPeriod
48   Возвращает TimerFunction.Execute( CurrentTime, DeltaTime )
51 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1565388"></a>

## FActiveTimerHandle::IsReady

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.cpp, строка 54 · function

```
bool FActiveTimerHandle::IsReady(double CurrentTime) const
```

Результат определяет оператор >= для левого операнда CurrentTime и правого операнда NextExecutionTime.

AST · строки 54–57

```
56 Возвращает CurrentTime >= NextExecutionTime
```

<a id="sym-1565389"></a>

## FActiveTimerHandle::FActiveTimerHandle

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.h, строка 15 · prototype

```
FActiveTimerHandle::FActiveTimerHandle(float InExecutionPeriod,FWidgetActiveTimerDelegate InTimerFunction,double InNextExecutionTime)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565384)

Комментарий исходника

```
Public ctor that initializes a new active timer handle. Not intended to be called by user code.
```

<a id="sym-1565390"></a>

## FActiveTimerHandle::IsPendingExecution

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.h, строка 18 · prototype

```
bool FActiveTimerHandle::IsPendingExecution() const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565385)

Комментарий исходника

```
@return True if the active timer is pending execution
```

<a id="sym-1565391"></a>

## FActiveTimerHandle::UpdateExecutionPendingState

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.h, строка 24 · prototype

```
bool FActiveTimerHandle::UpdateExecutionPendingState(double CurrentTime)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565386)

Комментарий исходника

```
Updates the pending state of the active timer based on the current time
@return True if the active timer is pending execution
```

<a id="sym-1565392"></a>

## FActiveTimerHandle::ExecuteIfPending

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.h, строка 31 · prototype

```
EActiveTimerReturnType FActiveTimerHandle::ExecuteIfPending(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565387)

Комментарий исходника

```
Execute the bound delegate if the active timer is bPendingExecution.
@return EActiveTimerReturnType::Stop if the handle should be auto-unregistered
        (either the TimerFunction indicated this or the TimerFunction is unbound).
```

<a id="sym-1565393"></a>

## FActiveTimerHandle::IsReady

Source/Runtime/SlateCore/Private/Application/ActiveTimerHandle.h, строка 35 · prototype

```
bool FActiveTimerHandle::IsReady(double CurrentTime) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565388)

Комментарий исходника

```
@return true if the tick handle is ready to have its delegate executed.
```

<a id="sym-1565394"></a>

## FHitTesting::LocateWidgetInWindow

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 23 · function

```
FWidgetPath FHitTesting::LocateWidgetInWindow(FVector2f ScreenspaceMouseCoordinate,const TSharedRef<SWindow> & Window,bool bIgnoreEnabledStatus,int32 UserIndex) const
```

Возвращает результат SlateApp->LocateWidgetInWindow с аргументами ScreenspaceMouseCoordinate, Window, bIgnoreEnabledStatus, UserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SlateApp->LocateWidgetInWindow(ScreenspaceMouseCoordinate, Window, bIgnoreEnabledStatus, UserIndex)
```

<a id="sym-1565395"></a>

## FSlateApplicationBase::FSlateApplicationBase

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 29 · function

```
FSlateApplicationBase::FSlateApplicationBase()
```

AST · строки 29–46

```
30 Инициализирует — : Renderer() , HitTesting(this) #if WITH_ACCESSIBILITY , AccessibleMessageHandler(new FSlateAccessibleMessageHandler()) #endif , bIsSlateAsleep(false) , CustomSafeZoneState(ECustomSafeZoneState::Unset)
38 Вызывает FTextLocalizationManager::Get().OnTextRevisionChangedEvent.AddLambda([]() { if (FSlateApplicationBase::IsInitialized()) { // Redraw widgets when new localized text data is loaded FSlateApplicationBase::Get().InvalidateAllWidgets(false); } })
```

<a id="sym-1565396"></a>

## FSlateApplicationBase::FSlateApplicationBase::__anon1621d94f0102

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 39 · function

```
FSlateApplicationBase::FSlateApplicationBase::__anon1621d94f0102()
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — []
40 Если (FSlateApplicationBase::IsInitialized())
43   Вызывает FSlateApplicationBase::Get().InvalidateAllWidgets(false)
```

<a id="sym-1565397"></a>

## FSlateApplicationBase::GetDisplayMetrics

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 48 · function

```
void FSlateApplicationBase::GetDisplayMetrics(FDisplayMetrics & OutDisplayMetrics)
```

AST · строки 48–53

```
50 Вызывает FDisplayMetrics::RebuildDisplayMetrics(OutDisplayMetrics)
51 Записывает в CachedDisplayMetrics значение OutDisplayMetrics
52 Записывает в CachedDebugTitleSafeRatio значение FDisplayMetrics::GetDebugTitleSafeZoneRatio()
```

<a id="sym-1565398"></a>

## FSlateApplicationBase::GetCachedDisplayMetrics

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 55 · function

```
void FSlateApplicationBase::GetCachedDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

Выполняет присваивание OutDisplayMetrics из CachedDisplayMetrics. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в OutDisplayMetrics значение CachedDisplayMetrics
```

<a id="sym-1565399"></a>

## FSlateApplicationBase::GetSafeZoneSize

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 60 · function

```
void FSlateApplicationBase::GetSafeZoneSize(FMargin & SafeZone,const UE::Slate::FDeprecateVector2DParameter & OverrideSize)
```

AST · строки 60–81

```
62 Объявляет — FVector2f ContainerSize = FVector2f::ZeroVector;
64 Ветка препроцессора — #if WITH_EDITOR
65   Записывает в ContainerSize значение OverrideSize
68 Если (ContainerSize.IsZero())
70   Объявляет — FDisplayMetrics Metrics;
71   Вызывает GetCachedDisplayMetrics(Metrics)
72   Записывает в ContainerSize значение FVector2f((float)Metrics.PrimaryDisplayWidth, (float)Metrics.PrimaryDisplayHeight)
75 Объявляет — FMargin SafeZoneRatio;
76 Вызывает GetSafeZoneRatio(SafeZoneRatio)
77 Записывает в SafeZone.Left значение SafeZoneRatio.Left * ContainerSize.X / 2.0f
78 Записывает в SafeZone.Right значение SafeZoneRatio.Right * ContainerSize.X / 2.0f
79 Записывает в SafeZone.Top значение SafeZoneRatio.Top * ContainerSize.Y / 2.0f
80 Записывает в SafeZone.Bottom значение SafeZoneRatio.Bottom * ContainerSize.Y / 2.0f
```

<a id="sym-1565400"></a>

## FSlateApplicationBase::GetSafeZoneRatio

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 83 · function

```
void FSlateApplicationBase::GetSafeZoneRatio(FMargin & SafeZoneRatio)
```

AST · строки 83–101

```
85 Если (IsCustomSafeZoneSet())
87   Записывает в SafeZoneRatio значение CustomSafeZoneRatio
89 Иначе
91   Объявляет — FDisplayMetrics Metrics;
92   Вызывает GetCachedDisplayMetrics(Metrics)
93   Объявляет — float HalfWidth = (Metrics.PrimaryDisplayWidth * 0.5f);
94   Объявляет — float HalfHeight = (Metrics.PrimaryDisplayHeight * 0.5f);
95   Записывает в SafeZoneRatio значение Metrics.TitleSafePaddingSize
96   Обновляет SafeZoneRatio.Left операцией /= с HalfWidth
97   Обновляет SafeZoneRatio.Top операцией /= с HalfHeight
98   Обновляет SafeZoneRatio.Right операцией /= с HalfWidth
99   Обновляет SafeZoneRatio.Bottom операцией /= с HalfHeight
```

<a id="sym-1565401"></a>

## FSlateApplicationBase::GetHitTesting

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 103 · function

```
const FHitTesting & FSlateApplicationBase::GetHitTesting() const
```

Границы Ctags · строки 103–106

```
105 Возвращает HitTesting
```

<a id="sym-1565402"></a>

## FSlateApplicationBase::RegisterActiveTimer

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 108 · function

```
void FSlateApplicationBase::RegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

AST · строки 108–112

```
110 Объявляет — FScopeLock ActiveTimerLock(&ActiveTimerCS);
111 Вызывает ActiveTimerHandles.Add(ActiveTimerHandle)
```

<a id="sym-1565403"></a>

## FSlateApplicationBase::UnRegisterActiveTimer

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 114 · function

```
void FSlateApplicationBase::UnRegisterActiveTimer(const TSharedRef<FActiveTimerHandle> & ActiveTimerHandle)
```

AST · строки 114–118

```
116 Объявляет — FScopeLock ActiveTimerLock(&ActiveTimerCS);
117 Вызывает ActiveTimerHandles.Remove(ActiveTimerHandle)
```

<a id="sym-1565404"></a>

## FSlateApplicationBase::UpdateAnyActiveTimersArePending

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 120 · function

```
void FSlateApplicationBase::UpdateAnyActiveTimersArePending()
```

AST · строки 120–155

```
122 Объявляет — FScopeLock ActiveTimerLock(&ActiveTimerCS);
124 Объявляет — const double CurrentTime = GetCurrentTime();
125 Объявляет — bool bAnyTickReady = false;
126 Цикл — for (auto It = ActiveTimerHandles.CreateIterator(); It; ++It)
128   Объявляет — auto ActiveTimerInfoPinned = (*It).Pin();
133   Если (!ActiveTimerInfoPinned.IsValid())
135     Вызывает It.RemoveCurrent()
136     Переходит к следующей итерации — continue;
139   Вызывает check(ActiveTimerInfoPinned.IsValid())
143   Если (ActiveTimerInfoPinned->IsPendingExecution())
145     Переходит к следующей итерации — continue;
148   Если (ActiveTimerInfoPinned->UpdateExecutionPendingState(CurrentTime))
150     Записывает в bAnyTickReady значение true
154 Записывает в bAnyActiveTimersPending значение bAnyTickReady
```

<a id="sym-1565405"></a>

## FSlateApplicationBase::IsSlateAsleep

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 157 · function

```
bool FSlateApplicationBase::IsSlateAsleep()
```

AST · строки 157–160

```
159 Возвращает bIsSlateAsleep
```

<a id="sym-1565406"></a>

## FSlateApplicationBase::UpdateCustomSafeZone

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 162 · function

```
void FSlateApplicationBase::UpdateCustomSafeZone(const FMargin & NewSafeZoneRatio,bool bShouldRecacheMetrics)
```

AST · строки 162–176

```
164 Если (bShouldRecacheMetrics)
166   Объявляет — FDisplayMetrics DisplayMetrics;
167   Вызывает GetDisplayMetrics(DisplayMetrics)
169 Записывает в CustomSafeZoneRatio значение NewSafeZoneRatio
172 Если (CustomSafeZoneState != ECustomSafeZoneState::Set)
174   Записывает в CustomSafeZoneState значение NewSafeZoneRatio == FMargin() ? ECustomSafeZoneState::Unset : ECustomSafeZoneState::Debug
```

<a id="sym-1565407"></a>

## FSlateApplicationBase::SwapSafeZoneTypes

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 179 · function

```
void FSlateApplicationBase::SwapSafeZoneTypes()
```

AST · строки 179–190

```
181 Объявляет — FDisplayMetrics DisplayMetrics;
182 Вызывает GetDisplayMetrics(DisplayMetrics)
184 Если (FDisplayMetrics::GetDebugTitleSafeZoneRatio() < 1.0f)
186   Вызывает ResetCustomSafeZone()
187   Записывает в CustomSafeZoneState значение ECustomSafeZoneState::Debug
188   Вызывает OnDebugSafeZoneChanged.Broadcast(FMargin(), false)
```

<a id="sym-1565408"></a>

## FSlateApplicationBase::ResetCustomSafeZone

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 193 · function

```
void FSlateApplicationBase::ResetCustomSafeZone()
```

AST · строки 193–197

```
195 Записывает в CustomSafeZoneRatio значение FMargin()
196 Записывает в CustomSafeZoneState значение ECustomSafeZoneState::Unset
```

<a id="sym-1565409"></a>

## FSlateApplicationBase::IsCustomSafeZoneSet

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 199 · function

```
bool FSlateApplicationBase::IsCustomSafeZoneSet() const
```

AST · строки 199–203

```
201 Возвращает CustomSafeZoneState == ECustomSafeZoneState::Set || (CustomSafeZoneState == ECustomSafeZoneState::Debug && CustomSafeZoneRatio != FMargin())
```

<a id="sym-1565410"></a>

## FSlateApplicationBase::SetCustomSafeZone

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 205 · function

```
void FSlateApplicationBase::SetCustomSafeZone(const FMargin & InSafeZone)
```

AST · строки 205–209

```
207 Записывает в CustomSafeZoneRatio значение InSafeZone
208 Записывает в CustomSafeZoneState значение ECustomSafeZoneState::Set
```

<a id="sym-1565411"></a>

## FSlateApplicationBase::ToggleGlobalInvalidation

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 211 · function

```
void FSlateApplicationBase::ToggleGlobalInvalidation(bool bIsGlobalInvalidationEnabled)
```

AST · строки 211–218

```
213 Если (GSlateEnableGlobalInvalidation != bIsGlobalInvalidationEnabled)
215   Записывает в GSlateEnableGlobalInvalidation значение bIsGlobalInvalidationEnabled
216   Вызывает OnGlobalInvalidationToggledEvent.Broadcast(bIsGlobalInvalidationEnabled)
```

<a id="sym-1565412"></a>

## FSlateApplicationBase::InvalidateAllWidgets

Source/Runtime/SlateCore/Private/Application/SlateApplicationBase.cpp, строка 220 · function

```
void FSlateApplicationBase::InvalidateAllWidgets(bool bClearResourcesImmediately) const
```

AST · строки 220–229

```
223 Если (DoesThreadOwnSlateRendering())
225   Вызывает SCOPED_NAMED_EVENT(Slate_GlobalInvalidate, FColor::Red)
226   Вызывает UE_LOGF(LogSlate, Log, "InvalidateAllWidgets triggered.  All widgets were invalidated")
227   Вызывает OnInvalidateAllWidgetsEvent.Broadcast(bClearResourcesImmediately)
```

<a id="sym-1565413"></a>

## FSlateWindowHelper::ArrangeWindowToFront

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 16 · function

```
void FSlateWindowHelper::ArrangeWindowToFront(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToBringToFront)
```

AST · строки 16–40

```
18 Вызывает Windows.Remove(WindowToBringToFront)
20 Если ((Windows.Num() == 0) || WindowToBringToFront->IsTopmostWindow())
22   Вызывает Windows.Add(WindowToBringToFront)
24 Иначе
26   Объявляет — bool PerformedInsert = false;
28   Объявляет — int32 WindowIndex = Windows.Num() - 1;
29   Цикл — for (; WindowIndex >= 0; --WindowIndex)
32     Если (!Windows[WindowIndex]->IsTopmostWindow() && (!WindowToBringToFront->IsRegularWindow() || Windows[WindowIndex]->IsRegularWindow()))
34       Выходит из ближайшего цикла или switch — break;
38   Вызывает Windows.Insert(WindowToBringToFront, WindowIndex + 1)
```

<a id="sym-1565414"></a>

## FSlateWindowHelper::BringWindowToFront

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 43 · function

```
void FSlateWindowHelper::BringWindowToFront(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & BringMeToFront)
```

AST с фрагментами · строки 43–52

```
45 Объявляет — const TSharedRef<SWindow> TopLevelWindowToReorder = BringToFrontInParent(BringMeToFront);
46 Ветка препроцессора — #if PLATFORM_MAC
47   Если (TopLevelWindowToReorder == BringMeToFront)
47     Операция — 
50 Вызывает FSlateWindowHelper::ArrangeWindowToFront(Windows, TopLevelWindowToReorder)
```

<a id="sym-1565415"></a>

## FSlateWindowHelper::CheckWorkAreaForWindows

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 55 · function

```
bool FSlateWindowHelper::CheckWorkAreaForWindows(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const FSlateRect & WorkAreaRect)
```

AST · строки 55–71

```
57 Цикл — for (TArray<TSharedRef<SWindow>>::TConstIterator CurrentWindowIt(WindowsToSearch); CurrentWindowIt; ++CurrentWindowIt)
59   Объявляет — const TSharedRef<SWindow>& CurrentWindow = *CurrentWindowIt;
60   Объявляет — const FVector2f Position = CurrentWindow->GetPositionInScreen();
61   Объявляет — const FVector2f Size = CurrentWindow->GetSizeInScreen();
62   Объявляет — const FSlateRect WindowRect(Position.X, Position.Y, Size.X, Size.Y);
64   Если (FSlateRect::DoRectanglesIntersect(WorkAreaRect, WindowRect) || CheckWorkAreaForWindows(CurrentWindow->GetChildWindows(), WorkAreaRect))
66     Возвращает true
70 Возвращает false
```

<a id="sym-1565416"></a>

## FSlateWindowHelper::ContainsWindow

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 74 · function

```
bool FSlateWindowHelper::ContainsWindow(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const TSharedRef<SWindow> & WindowToFind)
```

AST · строки 74–90

```
76 Если (WindowsToSearch.Contains(WindowToFind))
78   Возвращает true
81 Цикл — for (int32 WindowIndex=0; WindowIndex < WindowsToSearch.Num(); ++WindowIndex)
83   Если (ContainsWindow(WindowsToSearch[WindowIndex]->GetChildWindows(), WindowToFind))
85     Возвращает true
89 Возвращает false
```

<a id="sym-1565417"></a>

## FSlateWindowHelper::FindPathToWidget

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 93 · function

```
bool FSlateWindowHelper::FindPathToWidget(const TArray<TSharedRef<SWindow>> & WindowsToSearch,TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter)
```

AST · строки 93–181

```
95 Вызывает SCOPE_CYCLE_COUNTER(STAT_FindPathToWidget)
97 Если (GSlateFastWidgetPath)
101   Объявляет — TSharedPtr<SWidget> CurWidget = ConstCastSharedRef<SWidget>(InWidget);
102   Вызывает OutWidgetPath.Widgets.SetFilter(VisibilityFilter)
103   Цикл с условием — while (true)
106     Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*CurWidget.Get(), FSlateAttributeMetaData::EInvalidationPermission::DelayInvalidation)
107     Объявляет — EVisibility CurWidgetVisibility = CurWidget->GetVisibility();
108     Если (OutWidgetPath.Widgets.Accepts(CurWidgetVisibility))
110       Объявляет — FArrangedWidget ArrangedWidget(CurWidget.ToSharedRef(), CurWidget->GetCachedGeometry());
111       Вызывает OutWidgetPath.Widgets.AddWidget(CurWidgetVisibility, ArrangedWidget)
113       Объявляет — TSharedPtr<SWidget> CurWidgetParent = CurWidget->GetParentWidget();
114       Если (!CurWidgetParent.IsValid())
116         Если (CurWidget->Advanced_IsWindow())
118           Записывает в OutWidgetPath.TopLevelWindow значение StaticCastSharedPtr<SWindow>(CurWidget)
119           Вызывает OutWidgetPath.Widgets.Reverse()
121           Возвращает true
125         Вызывает OutWidgetPath.Widgets.Empty()
126         Возвращает false
132       Если (!CurWidgetParent->ValidatePathToChild(CurWidget.Get()))
134         Вызывает OutWidgetPath.Widgets.Empty()
135         Возвращает false
138       Записывает в CurWidget значение CurWidgetParent
140     Иначе
143       Вызывает OutWidgetPath.Widgets.Empty()
144       Возвращает false
148 Иначе
151   Объявляет — bool bFoundWidget = false;
153   Цикл — for (int32 WindowIndex = 0; !bFoundWidget && WindowIndex < WindowsToSearch.Num(); ++WindowIndex)
156     Объявляет — TSharedRef<SWindow> CurWindow = WindowsToSearch[WindowIndex];
158     Объявляет — FArrangedChildren JustWindow(VisibilityFilter);
160     Вызывает JustWindow.AddWidget(FArrangedWidget(CurWindow, CurWindow->GetWindowGeometryInScreen()))
163     Объявляет — FWidgetPath PathToWidget(CurWindow, JustWindow);
166     Если ((CurWindow == InWidget) || PathToWidget.ExtendPathTo(FWidgetMatcher(InWidget), VisibilityFilter))
168       Записывает в OutWidgetPath значение PathToWidget
169       Записывает в bFoundWidget значение true
172     Если (!bFoundWidget)
175       Записывает в bFoundWidget значение FindPathToWidget(CurWindow->GetChildWindows(), InWidget, OutWidgetPath, VisibilityFilter)
179   Возвращает bFoundWidget
```

<a id="sym-1565418"></a>

## FSlateWindowHelper::FindWindowByPlatformWindow

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 184 · function

```
TSharedPtr<SWindow> FSlateWindowHelper::FindWindowByPlatformWindow(const TArray<TSharedRef<SWindow>> & WindowsToSearch,const TSharedRef<FGenericWindow> & PlatformWindow)
```

AST · строки 184–206

```
186 Цикл — for (int32 WindowIndex = 0; WindowIndex < WindowsToSearch.Num(); ++WindowIndex)
188   Объявляет — TSharedRef<SWindow> SomeWindow = WindowsToSearch[WindowIndex];
189   Объявляет — TSharedRef<FGenericWindow> SomeNativeWindow = StaticCastSharedRef<FGenericWindow>(SomeWindow->GetNativeWindow().ToSharedRef());
191   Если (SomeNativeWindow == PlatformWindow)
193     Возвращает SomeWindow
197   Объявляет — TSharedPtr<SWindow> FoundChildWindow = FindWindowByPlatformWindow(SomeWindow->GetChildWindows(), PlatformWindow);
199   Если (FoundChildWindow.IsValid())
201     Возвращает FoundChildWindow
205 Возвращает TSharedPtr<SWindow>(nullptr)
```

<a id="sym-1565419"></a>

## FSlateWindowHelper::RemoveWindowFromList

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 209 · function

```
void FSlateWindowHelper::RemoveWindowFromList(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToRemove)
```

AST · строки 209–220

```
211 Объявляет — int32 NumRemoved = Windows.Remove(WindowToRemove);
213 Если (NumRemoved == 0)
215   Цикл — for (int32 ChildIndex=0; ChildIndex < Windows.Num(); ++ChildIndex)
217     Вызывает RemoveWindowFromList(Windows[ChildIndex]->GetChildWindows(), WindowToRemove)
```

<a id="sym-1565420"></a>

## FSlateWindowHelper::BringToFrontInParent

Source/Runtime/SlateCore/Private/Application/SlateWindowHelper.cpp, строка 226 · function

```
TSharedRef<SWindow> FSlateWindowHelper::BringToFrontInParent(const TSharedRef<SWindow> & WindowToBringToFront)
```

AST · строки 226–238

```
228 Объявляет — const TSharedPtr<SWindow> ParentWindow = WindowToBringToFront->GetParentWindow();
230 Если (!ParentWindow.IsValid())
232   Возвращает WindowToBringToFront
235 Вызывает FSlateWindowHelper::ArrangeWindowToFront(ParentWindow->GetChildWindows(), WindowToBringToFront)
237 Возвращает BringToFrontInParent(ParentWindow.ToSharedRef())
```

<a id="sym-1565421"></a>

## FSlateThrottleManager::FSlateThrottleManager

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 16 · function

```
FSlateThrottleManager::FSlateThrottleManager()
```

AST · строки 16–19

```
17 Инициализирует — : ThrottleCount(0) , DisableThrottleCount(0)
19 Пустое тело функции.
```

<a id="sym-1565422"></a>

## FSlateThrottleManager::EnterResponsiveMode

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 25 · function

```
FThrottleRequest FSlateThrottleManager::EnterResponsiveMode()
```

AST · строки 25–35

```
28 Операция — ++ThrottleCount
31 Объявляет — FThrottleRequest NewHandle;
32 Записывает в NewHandle.Index значение ThrottleCount
34 Возвращает NewHandle
```

<a id="sym-1565423"></a>

## FSlateThrottleManager::IsAllowingExpensiveTasks

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 38 · function

```
bool FSlateThrottleManager::IsAllowingExpensiveTasks() const
```

AST · строки 38–43

```
42 Возвращает (ThrottleCount == 0) || !GSlateAllowThrottling || DisableThrottleCount > 0
```

<a id="sym-1565424"></a>

## FSlateThrottleManager::LeaveResponsiveMode

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 46 · function

```
void FSlateThrottleManager::LeaveResponsiveMode(FThrottleRequest & InHandle)
```

AST · строки 46–56

```
48 Если ( InHandle.IsValid() )
51   Вызывает check(ThrottleCount > 0)
52   Операция — --ThrottleCount
54   Записывает в InHandle.Index значение INDEX_NONE
```

<a id="sym-1565425"></a>

## FSlateThrottleManager::DisableThrottle

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 58 · function

```
void FSlateThrottleManager::DisableThrottle(bool bState)
```

AST · строки 58–62

```
60 Обновляет DisableThrottleCount операцией += с bState ? 1 : -1
61 Вызывает ensure(DisableThrottleCount >= 0)
```

<a id="sym-1565426"></a>

## FSlateThrottleManager::Get

Source/Runtime/SlateCore/Private/Application/ThrottleManager.cpp, строка 69 · function

```
FSlateThrottleManager & FSlateThrottleManager::Get()
```

Границы Ctags · строки 69–79

```
71 Объявляет — static FSlateThrottleManager* Instance = nullptr;
73 Если (Instance == nullptr)
75   Записывает в Instance значение new FSlateThrottleManager
78 Возвращает *Instance
```

<a id="sym-1565427"></a>

## FSlateDynamicImageBrush::CreateWithImageData

Source/Runtime/SlateCore/Private/Brushes/SlateDynamicImageBrush.cpp, строка 11 · function

```
TSharedPtr<FSlateDynamicImageBrush> FSlateDynamicImageBrush::CreateWithImageData(const FName InTextureName,const UE::Slate::FDeprecateVector2DParameter & InImageSize,const TArray<uint8> & InImageData,const FLinearColor & InTint,ESlateBrushTileType::Type InTiling,ESlateBrushImageType::Type InImageType)
```

AST · строки 11–32

```
19 Объявляет — TSharedPtr<FSlateDynamicImageBrush> Brush;
20 Если (FSlateApplicationBase::IsInitialized() && InImageSize.X > 0.f && InImageSize.Y > 0.f && FSlateApplicationBase::Get().GetRenderer()->GenerateDynamicImageResource(InTextureName, (uint32)InImageSize.X, (uint32)InImageSize.Y, InImageData))
24   Записывает в Brush значение MakeShareable(new FSlateDynamicImageBrush( InTextureName, InImageSize, InTint, InTiling, InImageType))
31 Возвращает Brush
```

<a id="sym-1565428"></a>

## FSlateDynamicImageBrush::ReleaseResource

Source/Runtime/SlateCore/Private/Brushes/SlateDynamicImageBrush.cpp, строка 34 · function

```
void FSlateDynamicImageBrush::ReleaseResource()
```

Передаёт управление ReleaseResourceInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает ReleaseResourceInternal()
```

<a id="sym-1565429"></a>

## FSlateDynamicImageBrush::ReleaseResourceInternal

Source/Runtime/SlateCore/Private/Brushes/SlateDynamicImageBrush.cpp, строка 39 · function

```
void FSlateDynamicImageBrush::ReleaseResourceInternal()
```

AST · строки 39–62

```
41 Если (bIsInitalized)
43   Записывает в bIsInitalized значение false
44   Если (FSlateApplicationBase::IsInitialized())
46     Записывает в ResourceHandle значение FSlateResourceHandle()
48     Объявляет — UObject* Object = GetResourceObject();
50     Если (Object && bRemoveResourceFromRootSet)
52       Вызывает Object->RemoveFromRoot()
55     Если (FSlateRenderer* Renderer = FSlateApplicationBase::Get().GetRenderer())
57       Вызывает Renderer->ReleaseDynamicResource(*this)
```

<a id="sym-1565430"></a>

## FSlateDynamicImageBrush::~FSlateDynamicImageBrush

Source/Runtime/SlateCore/Private/Brushes/SlateDynamicImageBrush.cpp, строка 64 · function

```
FSlateDynamicImageBrush::~FSlateDynamicImageBrush()
```

Передаёт управление ReleaseResourceInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ReleaseResourceInternal()
```

<a id="sym-1565431"></a>

## FConsoleSlateDebugger::FConsoleSlateDebugger

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 22 · function

```
FConsoleSlateDebugger::FConsoleSlateDebugger()
```

AST · строки 22–152

```
23 Инициализирует — : bEnabled(false) , bLogWarning(true) , bLogInputEvent(true) , bLogFocusEvent(true) , bLogAttemptNavigationEvent(true) , bLogExecuteNavigationEvent(true) , bLogCaptureStateChangeEvent(true) , bLogCursorChangeEvent(true) , bCaptureStack(false) , bInputRoutingModeEnabled(false) , ProcessInputCounter(0) , RouteInputCounter(0) , EnabledInputEvents(false, (uint8)ESlateDebuggingInputEvent::MAX) , EnabledFocusEvents(false, (uint8)ESlateDebuggingFocusEvent::MAX) , StartDebuggingCommand( TEXT("SlateDebugger.Event.Start"), *LOCTEXT("StartDebugger", "Starts the debugger.").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::StartDebugging)) , StopDebuggingCommand( TEXT("SlateDebugger.Event.Stop"), *LOCTEXT("StopDebugger", "Stops the debugger.").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::StopDebugging)) , StartDebuggingCommandAlias( TEXT("SlateDebugger.Start"), *LOCTEXT("StartDebuggerAlias", "Alias to 'SlateDebugger.Event.Start'.").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::StartDebugging)) , StopDebuggingCommandAlias( TEXT("SlateDebugger.Stop"), *LOCTEXT("StopDebuggerAlias", "Alias to 'SlateDebugger.Event.Stop'.").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::StopDebugging)) , EnableLogWarning( TEXT("SlateDebugger.Event.LogWarning"), bLogWarning, *LOCTEXT("LogWarning", "Log warning events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogInputEvent( TEXT("SlateDebugger.Event.LogInputEvent"), bLogInputEvent, *LOCTEXT("LogInputEvent", "Log input events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogFocusEvent( TEXT("SlateDebugger.Event.LogFocusEvent"), bLogFocusEvent, *LOCTEXT("LogFocusEvent", "Log focus events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogAttemptNavigationEvent( TEXT("SlateDebugger.Event.LogAttemptNavigationEvent"), bLogAttemptNavigationEvent, *LOCTEXT("LogAttemptNavigationEvent", "Log attempt navigation events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogExecuteNavigationEvent( TEXT("SlateDebugger.Event.LogExecuteNavigationEvent"), bLogExecuteNavigationEvent, *LOCTEXT("LogExecuteNavigationEvent", "Log execute navigation events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogCaptureStateChangeEvent( TEXT("SlateDebugger.Event.LogCaptureStateChangeEvent"), bLogCaptureStateChangeEvent, *LOCTEXT("LogCaptureStateChangeEvent", "Log cursor state change events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , EnableLogCursorChangeEvent( TEXT("SlateDebugger.Event.LogCursorChangeEvent"), bLogCursorChangeEvent, *LOCTEXT("LogCursorChangeEvent", "Log cursor change events").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , CaptureStackVariable( TEXT("SlateDebugger.Event.CaptureStack"), bCaptureStack, *LOCTEXT("CaptureStack", "Should we capture the stack when there are events?").ToString()) , EnableInputRoutingMode( TEXT("SlateDebugger.Event.InputRoutingModeEnabled"), bInputRoutingModeEnabled, *LOCTEXT("InputRoutingModeEnabled", "Should we output the route that an input event took?").ToString(), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebugger::OnLogVariablesChanged)) , SetInputFilterCommand( TEXT("SlateDebugger.Event.SetInputFilter"), *LOCTEXT("SetInputFilter", "Enable or Disable specific input filters").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebugger::SetInputFilter)) , ClearInputFiltersCommand( TEXT("SlateDebugger.Event.DisableAllInputFilters"), *LOCTEXT("DisableAllInputFilters", "Disable all input filters").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::ClearInputFilters)) , EnableInputFiltersCommand( TEXT("SlateDebugger.Event.EnableAllInputFilters"), *LOCTEXT("EnableAllInputFilters", "Enable all input filters").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::EnableInputFilters)) , SetFocusFilterCommand( TEXT("SlateDebugger.Event.SetFocusFilter"), *LOCTEXT("SetFocusFilter", "Enable or Disable specific focus filters").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebugger::SetFocusFilter)) , ClearFocusFiltersCommand( TEXT("SlateDebugger.Event.DisableAllFocusFilters"), *LOCTEXT("DisableAllFocusFilters", "Disable all focus filters").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::ClearFocusFilters)) , EnableFocusFiltersCommand( TEXT("SlateDebugger.Event.EnableAllFocusFilters"), *LOCTEXT("EnableAllFocusFilters", "Enable all focus filters").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebugger::EnableFocusFilters))
126 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::MouseButtonDown] значение true
127 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::MouseButtonUp] значение true
128 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::MouseButtonDoubleClick] значение true
129 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::MouseWheel] значение true
130 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::TouchStart] значение true
131 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::TouchEnd] значение true
135 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DragDetected] значение true
136 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DragEnter] значение true
137 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DragLeave] значение true
138 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DragOver] значение true
139 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DragDrop] значение true
140 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::DropMessage] значение true
142 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::KeyDown] значение true
143 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::KeyUp] значение true
146 Записывает в EnabledInputEvents[(uint8)ESlateDebuggingInputEvent::TouchGesture] значение true
149 Записывает в EnabledFocusEvents[(uint8)ESlateDebuggingFocusEvent::FocusChanging] значение true
```

<a id="sym-1565432"></a>

## FConsoleSlateDebugger::~FConsoleSlateDebugger

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 154 · function

```
FConsoleSlateDebugger::~FConsoleSlateDebugger()
```

Передаёт управление RemoveListeners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает RemoveListeners()
```

<a id="sym-1565433"></a>

## FConsoleSlateDebugger::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 159 · function

```
void FConsoleSlateDebugger::StartDebugging()
```

AST · строки 159–164

```
161 Вызывает UE_LOGF(LogSlateDebugger, Log, "Start Slate Debugger")
162 Записывает в bEnabled значение true
163 Вызывает UpdateListeners()
```

<a id="sym-1565434"></a>

## FConsoleSlateDebugger::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 166 · function

```
void FConsoleSlateDebugger::StopDebugging()
```

AST · строки 166–171

```
168 Вызывает UE_LOGF(LogSlateDebugger, Log, "Stop Slate Debugger")
169 Записывает в bEnabled значение false
170 Вызывает RemoveListeners()
```

<a id="sym-1565435"></a>

## FConsoleSlateDebugger::OnLogVariablesChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 173 · function

```
void FConsoleSlateDebugger::OnLogVariablesChanged(IConsoleVariable *)
```

Передаёт управление UpdateListeners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает UpdateListeners()
```

<a id="sym-1565436"></a>

## SlateDebuggerUtils::SetEventFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 180 · function

```
void SlateDebuggerUtils::SetEventFilter(const TArray<FString> & Params,const UEnum * EventEnum,TBitArray<> & Bitfield)
```

AST · строки 180–218

```
182 Если (Params.Num() == 0)
185   Объявляет — const int32 NumEnums = EventEnum->NumEnums();
186   Цикл — for (int32 Index = 0; Index < NumEnums; ++Index)
188     Объявляет — const int32 EnumValue = (int32)EventEnum->GetValueByIndex(Index);
189     Если (Bitfield.IsValidIndex(EnumValue))
191       Объявляет — const TCHAR* FilterValue = Bitfield[uint8(EnumValue)] ? TEXT("True") : TEXT("False");
192       Вызывает UE_LOGF(LogSlateDebugger, Log, "  %ls  %ls", *EventEnum->GetNameStringByIndex(Index), FilterValue)
195   Завершает вызов без значения
197 Иначе
197   Если ((Params.Num() % 2) == 0)
199     Цикл — for (int32 Index = 0; Index < Params.Num(); Index += 2)
201       Объявляет — const int32 InputEventEnumValue = (int32)EventEnum->GetValueByNameString(Params[Index]);
203       Вызывает check(EventEnum->GetMaxEnumValue() < TNumericLimits<uint8>::Max())
204       Если (InputEventEnumValue == INDEX_NONE)
206         Завершает вызов без значения
209       Объявляет — bool bEnable = false;
210       Если (!LexTryParseString(bEnable, *Params[Index+1]))
212         Завершает вызов без значения
215       Записывает в Bitfield[InputEventEnumValue] значение bEnable
```

<a id="sym-1565437"></a>

## FConsoleSlateDebugger::SetInputFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 221 · function

```
void FConsoleSlateDebugger::SetInputFilter(const TArray<FString> & Params)
```

AST · строки 221–224

```
223 Вызывает SlateDebuggerUtils::SetEventFilter(Params, StaticEnum<ESlateDebuggingInputEvent>(), EnabledInputEvents)
```

<a id="sym-1565438"></a>

## FConsoleSlateDebugger::ClearInputFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 226 · function

```
void FConsoleSlateDebugger::ClearInputFilters()
```

AST · строки 226–229

```
228 Вызывает EnabledInputEvents.Init(false, EnabledInputEvents.Num())
```

<a id="sym-1565439"></a>

## FConsoleSlateDebugger::EnableInputFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 231 · function

```
void FConsoleSlateDebugger::EnableInputFilters()
```

AST · строки 231–234

```
233 Вызывает EnabledInputEvents.Init(true, EnabledInputEvents.Num())
```

<a id="sym-1565440"></a>

## FConsoleSlateDebugger::SetFocusFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 236 · function

```
void FConsoleSlateDebugger::SetFocusFilter(const TArray<FString> & Params)
```

AST · строки 236–239

```
238 Вызывает SlateDebuggerUtils::SetEventFilter(Params, StaticEnum<ESlateDebuggingFocusEvent>(), EnabledFocusEvents)
```

<a id="sym-1565441"></a>

## FConsoleSlateDebugger::ClearFocusFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 241 · function

```
void FConsoleSlateDebugger::ClearFocusFilters()
```

AST · строки 241–244

```
243 Вызывает EnabledFocusEvents.Init(false, EnabledFocusEvents.Num())
```

<a id="sym-1565442"></a>

## FConsoleSlateDebugger::EnableFocusFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 246 · function

```
void FConsoleSlateDebugger::EnableFocusFilters()
```

AST · строки 246–249

```
248 Вызывает EnabledFocusEvents.Init(true, EnabledFocusEvents.Num())
```

<a id="sym-1565443"></a>

## FConsoleSlateDebugger::RemoveListeners

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 251 · function

```
void FConsoleSlateDebugger::RemoveListeners()
```

AST · строки 251–261

```
253 Вызывает FSlateDebugging::Warning.RemoveAll(this)
254 Вызывает FSlateDebugging::InputEvent.RemoveAll(this)
255 Вызывает FSlateDebugging::FocusEvent.RemoveAll(this)
256 Вызывает FSlateDebugging::AttemptNavigationEvent.RemoveAll(this)
257 Вызывает FSlateDebugging::MouseCaptureEvent.RemoveAll(this)
258 Вызывает FSlateDebugging::CursorChangedEvent.RemoveAll(this)
260 Вызывает FSlateDebugging::UnregisterWidgetInputRoutingEvent(this)
```

<a id="sym-1565444"></a>

## FConsoleSlateDebugger::UpdateListeners

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 263 · function

```
void FConsoleSlateDebugger::UpdateListeners()
```

AST · строки 263–305

```
265 Вызывает RemoveListeners()
267 Если (bEnabled)
269   Если (bLogWarning)
271     Вызывает FSlateDebugging::Warning.AddRaw(this, &FConsoleSlateDebugger::OnWarning)
273   Если (bLogInputEvent)
275     Если (bInputRoutingModeEnabled)
277       Вызывает FSlateDebugging::RegisterWidgetInputRoutingEvent(this)
279     Иначе
281       Вызывает FSlateDebugging::InputEvent.AddRaw(this, &FConsoleSlateDebugger::OnInputEvent)
284   Если (bLogFocusEvent)
286     Вызывает FSlateDebugging::FocusEvent.AddRaw(this, &FConsoleSlateDebugger::OnFocusEvent)
288   Если (bLogAttemptNavigationEvent)
290     Вызывает FSlateDebugging::AttemptNavigationEvent.AddRaw(this, &FConsoleSlateDebugger::OnAttemptNavigationEvent)
292   Если (bLogExecuteNavigationEvent)
294     Вызывает FSlateDebugging::ExecuteNavigationEvent.AddRaw(this, &FConsoleSlateDebugger::OnExecuteNavigationEvent)
296   Если (bLogCaptureStateChangeEvent)
298     Вызывает FSlateDebugging::MouseCaptureEvent.AddRaw(this, &FConsoleSlateDebugger::OnCaptureStateChangeEvent)
300   Если (bLogCursorChangeEvent)
302     Вызывает FSlateDebugging::CursorChangedEvent.AddRaw(this, &FConsoleSlateDebugger::OnCursorChangeEvent)
```

<a id="sym-1565445"></a>

## ConsoleSlateDebugger::BuildSpaces

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 310 · function

```
void ConsoleSlateDebugger::BuildSpaces(TStringBuilder<64> & Message,int32 Amount)
```

AST · строки 310–317

```
312 Объявляет — const TCHAR* Space = TEXT("    ");
313 Цикл — for (int32 SpaceCounter = 0; SpaceCounter < Amount; ++SpaceCounter)
315   Вызывает Message.Append(Space)
```

<a id="sym-1565446"></a>

## FConsoleSlateDebugger::OnProcessInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 321 · function

```
void FConsoleSlateDebugger::OnProcessInput(ESlateDebuggingInputEvent InputEventType,const FInputEvent & Event)
```

AST · строки 321–338

```
323 Если (EnabledInputEvents[(uint8)InputEventType])
325   Объявляет — ConsoleSlateDebugger::TString Message;
326   Вызывает ConsoleSlateDebugger::BuildSpaces(Message, ProcessInputCounter + RouteInputCounter)
328   Вызывает Message.Append(TEXT(" Process - "))
329   Вызывает Message.Append(StaticEnum<ESlateDebuggingInputEvent>()->GetDisplayNameTextByValue((int64)InputEventType).ToString())
330   Вызывает Message.Append(TEXT(" - "))
331   Вызывает Message.Append(Event.ToText().ToString())
332   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *Message)
334   Вызывает OptionallyDumpCallStack()
337 Операция — ++ProcessInputCounter
```

<a id="sym-1565447"></a>

## FConsoleSlateDebugger::OnPreProcessInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 340 · function

```
void FConsoleSlateDebugger::OnPreProcessInput(ESlateDebuggingInputEvent InputEventType,const TCHAR * InputPrecessor,bool bHandled)
```

AST · строки 340–355

```
342 Если (EnabledInputEvents[(uint8)InputEventType])
344   Объявляет — ConsoleSlateDebugger::TString Message;
345   Вызывает ConsoleSlateDebugger::BuildSpaces(Message, ProcessInputCounter + RouteInputCounter)
347   Вызывает Message.Append(TEXT(" InputProcessor - "))
348   Если (bHandled)
350     Вызывает Message.Append(TEXT(" (Handled) - "))
352   Вызывает Message.Append(InputPrecessor)
353   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *Message)
```

<a id="sym-1565448"></a>

## FConsoleSlateDebugger::OnRouteInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 357 · function

```
void FConsoleSlateDebugger::OnRouteInput(ESlateDebuggingInputEvent InputEventType,const FName & RoutedType)
```

AST · строки 357–373

```
359 Если (EnabledInputEvents[(uint8)InputEventType])
361   Объявляет — ConsoleSlateDebugger::TString Message;
362   Вызывает ConsoleSlateDebugger::BuildSpaces(Message, ProcessInputCounter + RouteInputCounter)
364   Вызывает Message.Append(TEXT(" Route - "))
365   Вызывает Message.Append(StaticEnum<ESlateDebuggingInputEvent>()->GetDisplayNameTextByValue((int64)InputEventType).ToString())
366   Вызывает Message.Append(TEXT(" ("))
367   Вызывает Message.Append(RoutedType.ToString())
368   Вызывает Message.AppendChar(TEXT(')'))
369   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *Message)
372 Операция — ++RouteInputCounter
```

<a id="sym-1565449"></a>

## FConsoleSlateDebugger::OnInputEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 375 · function

```
void FConsoleSlateDebugger::OnInputEvent(ESlateDebuggingInputEvent InputEventType,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget)
```

AST · строки 375–392

```
377 Если (EnabledInputEvents[(uint8)InputEventType])
379   Объявляет — ConsoleSlateDebugger::TString Message;
380   Вызывает ConsoleSlateDebugger::BuildSpaces(Message, ProcessInputCounter + RouteInputCounter)
382   Вызывает Message.Append(TEXT(" Event - "))
383   Если (InReply.IsEventHandled())
385     Вызывает Message.Append(TEXT(" (Handled) - "))
387   Вызывает Message.Append(StaticEnum<ESlateDebuggingInputEvent>()->GetDisplayNameTextByValue((int64)InputEventType).ToString())
388   Вызывает Message.Append(TEXT(" - "))
389   Вызывает Message.Append(FReflectionMetaData::GetWidgetDebugInfo(HandlerWidget.Get()))
390   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *Message)
```

<a id="sym-1565450"></a>

## FConsoleSlateDebugger::OnInputRouted

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 394 · function

```
void FConsoleSlateDebugger::OnInputRouted(ESlateDebuggingInputEvent InputEventType)
```

AST · строки 394–398

```
397 Записывает в RouteInputCounter значение FMath::Max(0, RouteInputCounter - 1)
```

<a id="sym-1565451"></a>

## FConsoleSlateDebugger::OnInputProcessed

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 400 · function

```
void FConsoleSlateDebugger::OnInputProcessed(ESlateDebuggingInputEvent InputEventType)
```

AST · строки 400–404

```
403 Записывает в ProcessInputCounter значение FMath::Max(0, ProcessInputCounter-1)
```

<a id="sym-1565452"></a>

## FConsoleSlateDebugger::OnWarning

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 406 · function

```
void FConsoleSlateDebugger::OnWarning(const FSlateDebuggingWarningEventArgs & EventArgs)
```

AST · строки 406–411

```
408 Вызывает UE_LOGF(LogSlateDebugger, Warning, "%ls", *EventArgs.ToText().ToString())
410 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565453"></a>

## FConsoleSlateDebugger::OnInputEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 413 · function

```
void FConsoleSlateDebugger::OnInputEvent(const FSlateDebuggingInputEventArgs & EventArgs)
```

AST · строки 413–424

```
416 Если (!EnabledInputEvents[(uint8)EventArgs.InputEventType])
418   Завершает вызов без значения
421 Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *EventArgs.ToText().ToString())
423 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565454"></a>

## FConsoleSlateDebugger::OnFocusEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 426 · function

```
void FConsoleSlateDebugger::OnFocusEvent(const FSlateDebuggingFocusEventArgs & EventArgs)
```

AST · строки 426–436

```
428 Если (!EnabledFocusEvents[(uint8)EventArgs.FocusEventType])
430   Завершает вызов без значения
433 Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *EventArgs.ToText().ToString())
435 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565455"></a>

## FConsoleSlateDebugger::OnAttemptNavigationEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 438 · function

```
void FConsoleSlateDebugger::OnAttemptNavigationEvent(const FSlateDebuggingNavigationEventArgs & EventArgs)
```

AST · строки 438–443

```
440 Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *EventArgs.ToText().ToString())
442 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565456"></a>

## FConsoleSlateDebugger::OnExecuteNavigationEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 445 · function

```
void FConsoleSlateDebugger::OnExecuteNavigationEvent(const FSlateDebuggingExecuteNavigationEventArgs & EventArgs)
```

Передаёт управление OptionallyDumpCallStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565457"></a>

## FConsoleSlateDebugger::OnCaptureStateChangeEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 450 · function

```
void FConsoleSlateDebugger::OnCaptureStateChangeEvent(const FSlateDebuggingMouseCaptureEventArgs & EventArgs)
```

AST · строки 450–455

```
452 Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *EventArgs.ToText().ToString())
454 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565458"></a>

## FConsoleSlateDebugger::OnCursorChangeEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 457 · function

```
void FConsoleSlateDebugger::OnCursorChangeEvent(const FSlateDebuggingCursorQueryEventArgs & EventArgs)
```

AST · строки 457–462

```
459 Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *EventArgs.ToText().ToString())
461 Вызывает OptionallyDumpCallStack()
```

<a id="sym-1565459"></a>

## FConsoleSlateDebugger::OptionallyDumpCallStack

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.cpp, строка 464 · function

```
void FConsoleSlateDebugger::OptionallyDumpCallStack()
```

AST · строки 464–485

```
466 Если (!bCaptureStack)
468   Завершает вызов без значения
471 Вызывает PrintScriptCallstack()
473 Объявляет — TArray<FProgramCounterSymbolInfo> Stack = FPlatformStackWalk::GetStack(7, 5);
475 Цикл — for (int i = 0; i < Stack.Num(); i++)
477   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", ANSI_TO_TCHAR(Stack[i].FunctionName))
```

<a id="sym-1565460"></a>

## FConsoleSlateDebugger::FConsoleSlateDebugger

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 28 · prototype

```
FConsoleSlateDebugger::FConsoleSlateDebugger()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565431)

<a id="sym-1565461"></a>

## FConsoleSlateDebugger::~FConsoleSlateDebugger

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 29 · prototype

```
FConsoleSlateDebugger::~FConsoleSlateDebugger()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565432)

<a id="sym-1565462"></a>

## FConsoleSlateDebugger::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 31 · prototype

```
void FConsoleSlateDebugger::StartDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565433)

<a id="sym-1565463"></a>

## FConsoleSlateDebugger::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 32 · prototype

```
void FConsoleSlateDebugger::StopDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565434)

<a id="sym-1565464"></a>

## FConsoleSlateDebugger::IsEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 33 · function

```
bool FConsoleSlateDebugger::IsEnabled() const
```

AST · строки 33–33

```
33 Возвращает bEnabled
```

<a id="sym-1565465"></a>

## FConsoleSlateDebugger::OnProcessInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 37 · prototype

```
void FConsoleSlateDebugger::OnProcessInput(ESlateDebuggingInputEvent InputEventType,const FInputEvent & Event)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565446)

Комментарий исходника

```
~ Begin IWidgetInputRoutingEvent interface
```

<a id="sym-1565466"></a>

## FConsoleSlateDebugger::OnPreProcessInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 38 · prototype

```
void FConsoleSlateDebugger::OnPreProcessInput(ESlateDebuggingInputEvent InputEventType,const TCHAR * InputPrecessor,bool bHandled)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565447)

<a id="sym-1565467"></a>

## FConsoleSlateDebugger::OnRouteInput

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 39 · prototype

```
void FConsoleSlateDebugger::OnRouteInput(ESlateDebuggingInputEvent InputEventType,const FName & RoutedType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565448)

<a id="sym-1565468"></a>

## FConsoleSlateDebugger::OnInputEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 40 · prototype

```
void FConsoleSlateDebugger::OnInputEvent(ESlateDebuggingInputEvent InputEventType,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565449)

<a id="sym-1565469"></a>

## FConsoleSlateDebugger::OnInputRouted

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 41 · prototype

```
void FConsoleSlateDebugger::OnInputRouted(ESlateDebuggingInputEvent InputEventType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565450)

<a id="sym-1565470"></a>

## FConsoleSlateDebugger::OnInputProcessed

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 42 · prototype

```
void FConsoleSlateDebugger::OnInputProcessed(ESlateDebuggingInputEvent InputEventType)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565451)

<a id="sym-1565471"></a>

## FConsoleSlateDebugger::RemoveListeners

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 47 · prototype

```
void FConsoleSlateDebugger::RemoveListeners()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565443)

<a id="sym-1565472"></a>

## FConsoleSlateDebugger::UpdateListeners

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 48 · prototype

```
void FConsoleSlateDebugger::UpdateListeners()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565444)

<a id="sym-1565473"></a>

## FConsoleSlateDebugger::OnLogVariablesChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 50 · prototype

```
void FConsoleSlateDebugger::OnLogVariablesChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565435)

<a id="sym-1565474"></a>

## FConsoleSlateDebugger::SetInputFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 52 · prototype

```
void FConsoleSlateDebugger::SetInputFilter(const TArray<FString> & Parms)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565437)

<a id="sym-1565475"></a>

## FConsoleSlateDebugger::ClearInputFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 53 · prototype

```
void FConsoleSlateDebugger::ClearInputFilters()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565438)

<a id="sym-1565476"></a>

## FConsoleSlateDebugger::EnableInputFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 54 · prototype

```
void FConsoleSlateDebugger::EnableInputFilters()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565439)

<a id="sym-1565477"></a>

## FConsoleSlateDebugger::SetFocusFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 55 · prototype

```
void FConsoleSlateDebugger::SetFocusFilter(const TArray<FString> & Parms)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565440)

<a id="sym-1565478"></a>

## FConsoleSlateDebugger::ClearFocusFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 56 · prototype

```
void FConsoleSlateDebugger::ClearFocusFilters()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565441)

<a id="sym-1565479"></a>

## FConsoleSlateDebugger::EnableFocusFilters

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 57 · prototype

```
void FConsoleSlateDebugger::EnableFocusFilters()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565442)

<a id="sym-1565480"></a>

## FConsoleSlateDebugger::OnWarning

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 59 · prototype

```
void FConsoleSlateDebugger::OnWarning(const FSlateDebuggingWarningEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565452)

<a id="sym-1565481"></a>

## FConsoleSlateDebugger::OnInputEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 60 · prototype

```
void FConsoleSlateDebugger::OnInputEvent(const FSlateDebuggingInputEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565453)

<a id="sym-1565482"></a>

## FConsoleSlateDebugger::OnFocusEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 61 · prototype

```
void FConsoleSlateDebugger::OnFocusEvent(const FSlateDebuggingFocusEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565454)

<a id="sym-1565483"></a>

## FConsoleSlateDebugger::OnAttemptNavigationEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 62 · prototype

```
void FConsoleSlateDebugger::OnAttemptNavigationEvent(const FSlateDebuggingNavigationEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565455)

<a id="sym-1565484"></a>

## FConsoleSlateDebugger::OnExecuteNavigationEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 63 · prototype

```
void FConsoleSlateDebugger::OnExecuteNavigationEvent(const FSlateDebuggingExecuteNavigationEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565456)

<a id="sym-1565485"></a>

## FConsoleSlateDebugger::OnCaptureStateChangeEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 64 · prototype

```
void FConsoleSlateDebugger::OnCaptureStateChangeEvent(const FSlateDebuggingMouseCaptureEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565457)

<a id="sym-1565486"></a>

## FConsoleSlateDebugger::OnCursorChangeEvent

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 65 · prototype

```
void FConsoleSlateDebugger::OnCursorChangeEvent(const FSlateDebuggingCursorQueryEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565458)

<a id="sym-1565487"></a>

## FConsoleSlateDebugger::OptionallyDumpCallStack

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebugger.h, строка 67 · prototype

```
void FConsoleSlateDebugger::OptionallyDumpCallStack()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565459)

<a id="sym-1565488"></a>

## FConsoleSlateDebuggerBreak::FConsoleSlateDebuggerBreak

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 21 · function

```
FConsoleSlateDebuggerBreak::FConsoleSlateDebuggerBreak()
```

AST · строки 21–38

```
22 Инициализирует — : WidgetInvalidationCommand(TEXT("SlateDebugger.Break.OnWidgetInvalidation"), TEXT("Break when the widget get invalidated (must be attached to a debugger).\n") TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345] [Reason=Paint|Volatility|ChildOrder|RenderTransform|Visibility|AttributeRegistration|Prepass|All|]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerBreak::HandleBreakOnWidgetInvalidation)) , WidgetBeginPaintCommand(TEXT("SlateDebugger.Break.OnWidgetBeginPaint"), TEXT("Break before the widget get painted (must be attached to a debugger).\n") TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint)) , WidgetEndPaintCommand(TEXT("SlateDebugger.Break.OnWidgetEndPaint"), TEXT("Break after the widget got painted (must be attached to a debugger).\n") TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerBreak::HandleEndWidgetPaint)) , RemoveAllCommand(TEXT("SlateDebugger.Break.RemoveAll"), TEXT("Remove all request to break.\n"), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerBreak::RemoveAll))
37 Пустое тело функции.
```

<a id="sym-1565489"></a>

## FConsoleSlateDebuggerBreak::~FConsoleSlateDebuggerBreak

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 41 · function

```
FConsoleSlateDebuggerBreak::~FConsoleSlateDebuggerBreak()
```

Передаёт управление RemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RemoveAll()
```

<a id="sym-1565490"></a>

## FConsoleSlateDebuggerBreak::AddInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 47 · function

```
void FConsoleSlateDebuggerBreak::AddInvalidation(const SWidget & Widget,EInvalidateWidgetReason Reason)
```

AST · строки 47–51

```
49 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Widget);
50 Вызывает AddInvalidation( {WidgetId, Reason} )
```

<a id="sym-1565491"></a>

## FConsoleSlateDebuggerBreak::AddInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 54 · function

```
void FConsoleSlateDebuggerBreak::AddInvalidation(FInvalidationElement Element)
```

AST · строки 54–83

```
56 Если (Element.WidgetId == 0 || Element.Reason == EInvalidateWidgetReason::None)
58   Завершает вызов без значения
61 Если (!FPlatformMisc::IsDebuggerPresent())
63   Вызывает UE_LOGF(LogSlateDebugger, Warning, "The debugger is not attached")
67 Если (BreakOnInvalidationElements.Num() == 0)
69   Вызывает FSlateDebugging::WidgetInvalidateEvent.AddRaw(this, &FConsoleSlateDebuggerBreak::HandleWidgetInvalidated)
72 Если (FInvalidationElement* FoundItem = BreakOnInvalidationElements.FindByPredicate([Element](const FInvalidationElement& Other) { return (Other.WidgetId == Element.WidgetId); }))
77   Записывает в *FoundItem значение MoveTemp(Element)
79 Иначе
81   Вызывает BreakOnInvalidationElements.Add(MoveTemp(Element))
```

<a id="sym-1565492"></a>

## FConsoleSlateDebuggerBreak::AddInvalidation::__anon9de106d50102

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 73 · function

```
FConsoleSlateDebuggerBreak::AddInvalidation::__anon9de106d50102(const FInvalidationElement& Other)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [Element]
74 Возвращает (Other.WidgetId == Element.WidgetId)
```

<a id="sym-1565493"></a>

## FConsoleSlateDebuggerBreak::RemoveInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 86 · function

```
void FConsoleSlateDebuggerBreak::RemoveInvalidation(const SWidget & Widget)
```

AST · строки 86–97

```
88 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Widget);
89 Вызывает BreakOnInvalidationElements.RemoveAllSwap([WidgetId](const FInvalidationElement& Element) { return (Element.WidgetId == WidgetId); })
93 Если (BreakOnInvalidationElements.Num() == 0)
95   Вызывает FSlateDebugging::WidgetInvalidateEvent.RemoveAll(this)
```

<a id="sym-1565494"></a>

## FConsoleSlateDebuggerBreak::RemoveInvalidation::__anon9de106d50202

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 90 · function

```
FConsoleSlateDebuggerBreak::RemoveInvalidation::__anon9de106d50202(const FInvalidationElement& Element)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [WidgetId]
91 Возвращает (Element.WidgetId == WidgetId)
```

<a id="sym-1565495"></a>

## FConsoleSlateDebuggerBreak::AddBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 100 · function

```
void FConsoleSlateDebuggerBreak::AddBeginPaint(const SWidget & Widget)
```

AST · строки 100–103

```
102 Вызывает AddBeginPaint(FConsoleSlateDebuggerUtility::GetId(Widget))
```

<a id="sym-1565496"></a>

## FConsoleSlateDebuggerBreak::AddBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 106 · function

```
void FConsoleSlateDebuggerBreak::AddBeginPaint(FConsoleSlateDebuggerUtility::TSWidgetId WidgetId)
```

AST · строки 106–113

```
108 Если (BreakOnBeginPaintElements.Num() == 0)
110   Вызывает FSlateDebugging::BeginWidgetPaint.AddRaw(this, &FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint)
112 Вызывает BreakOnBeginPaintElements.AddUnique(WidgetId)
```

<a id="sym-1565497"></a>

## FConsoleSlateDebuggerBreak::RemoveBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 116 · function

```
void FConsoleSlateDebuggerBreak::RemoveBeginPaint(const SWidget & Widget)
```

AST · строки 116–123

```
118 Вызывает BreakOnBeginPaintElements.RemoveSingleSwap(FConsoleSlateDebuggerUtility::GetId(Widget))
119 Если (BreakOnBeginPaintElements.Num() == 0)
121   Вызывает FSlateDebugging::BeginWidgetPaint.RemoveAll(this)
```

<a id="sym-1565498"></a>

## FConsoleSlateDebuggerBreak::AddEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 126 · function

```
void FConsoleSlateDebuggerBreak::AddEndPaint(const SWidget & Widget)
```

AST · строки 126–129

```
128 Вызывает AddEndPaint(FConsoleSlateDebuggerUtility::GetId(Widget))
```

<a id="sym-1565499"></a>

## FConsoleSlateDebuggerBreak::AddEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 132 · function

```
void FConsoleSlateDebuggerBreak::AddEndPaint(FConsoleSlateDebuggerUtility::TSWidgetId WidgetId)
```

AST · строки 132–139

```
134 Если (BreakOnEndPaintElements.Num() == 0)
136   Вызывает FSlateDebugging::EndWidgetPaint.AddRaw(this, &FConsoleSlateDebuggerBreak::HandleEndWidgetPaint)
138 Вызывает BreakOnEndPaintElements.AddUnique(WidgetId)
```

<a id="sym-1565500"></a>

## FConsoleSlateDebuggerBreak::RemoveEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 142 · function

```
void FConsoleSlateDebuggerBreak::RemoveEndPaint(const SWidget & Widget)
```

AST · строки 142–149

```
144 Вызывает BreakOnEndPaintElements.RemoveSingleSwap(FConsoleSlateDebuggerUtility::GetId(Widget))
145 Если (BreakOnEndPaintElements.Num() == 0)
147   Вызывает FSlateDebugging::EndWidgetPaint.RemoveAll(this)
```

<a id="sym-1565501"></a>

## FConsoleSlateDebuggerBreak::RemoveAll

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 152 · function

```
void FConsoleSlateDebuggerBreak::RemoveAll()
```

AST · строки 152–160

```
154 Вызывает FSlateDebugging::WidgetInvalidateEvent.RemoveAll(this)
155 Вызывает BreakOnInvalidationElements.Empty()
156 Вызывает FSlateDebugging::BeginWidgetPaint.RemoveAll(this)
157 Вызывает BreakOnBeginPaintElements.Empty()
158 Вызывает FSlateDebugging::EndWidgetPaint.RemoveAll(this)
159 Вызывает BreakOnEndPaintElements.Empty()
```

<a id="sym-1565502"></a>

## FConsoleSlateDebuggerBreak::ParseWidgetArgs

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 163 · function

```
bool FConsoleSlateDebuggerBreak::ParseWidgetArgs(FConsoleSlateDebuggerBreak::FInvalidationElement & Out,const TArray<FString> & Params,bool bAllowInvalidationReason)
```

AST · строки 163–218

```
165 Объявляет — const TCHAR* ReasonStr = TEXT("Reason=");
166 Объявляет — const TCHAR* WidgetPtrStr = TEXT("WidgetPtr=");
167 Объявляет — const TCHAR* WidgetIdStr = TEXT("WidgetId=");
168 Объявляет — FStringView ReasonView{ ReasonStr };
169 Объявляет — FStringView WidgetPtrView{ WidgetPtrStr };
170 Объявляет — FStringView WidgetIdView{ WidgetIdStr };
171 Перебор — for (const FString& Param : Params)
173   Объявляет — FStringView ParamView{Param};
174   Если (ParamView.StartsWith(ReasonView, ESearchCase::IgnoreCase))
176     Если (!bAllowInvalidationReason)
178       Возвращает false
180     Вызывает ParamView.RightChopInline(ReasonView.Len())
181     Если (!LexTryParseString(Out.Reason, ParamView.GetData()))
183       Возвращает false
186   Иначе
186     Если (ParamView.StartsWith(WidgetPtrView, ESearchCase::IgnoreCase))
188       Вызывает ParamView.RightChopInline(WidgetPtrView.Len())
189       Объявляет — FConsoleSlateDebuggerUtility::TSWidgetId WidgetNumber;
190       Если (LexTryParseString(WidgetNumber, ParamView.GetData()) && WidgetNumber != 0)
192         Записывает в Out.WidgetId значение FConsoleSlateDebuggerUtility::GetId((SWidget*)WidgetNumber)
194       Иначе
196         Возвращает false
199     Иначе
199       Если (ParamView.StartsWith(WidgetIdView, ESearchCase::IgnoreCase))
201         Вызывает ParamView.RightChopInline(WidgetIdView.Len())
202         Объявляет — FConsoleSlateDebuggerUtility::TSWidgetId WidgetNumber;
203         Если (LexTryParseString(WidgetNumber, ParamView.GetData()) && WidgetNumber != 0)
205           Записывает в Out.WidgetId значение FConsoleSlateDebuggerUtility::GetId((SWidget*)WidgetNumber)
207         Иначе
209           Возвращает false
212       Иначе
214         Возвращает false
217 Возвращает Params.Num() != 0
```

<a id="sym-1565503"></a>

## FConsoleSlateDebuggerBreak::HandleBreakOnWidgetInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 220 · function

```
void FConsoleSlateDebuggerBreak::HandleBreakOnWidgetInvalidation(const TArray<FString> & Params)
```

AST · строки 220–233

```
222 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345] [Reason=Paint|Volatility|ChildOrder|RenderTransform|Visibility|AttributeRegistration|Prepass|Any|]");
224 Объявляет — FInvalidationElement InvalidationElement;
225 Если (ParseWidgetArgs(InvalidationElement, Params, true))
227   Вызывает AddInvalidation(InvalidationElement)
229 Иначе
231   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
```

<a id="sym-1565504"></a>

## FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 236 · function

```
void FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint(const TArray<FString> & Params)
```

AST · строки 236–249

```
238 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345]");
240 Объявляет — FInvalidationElement InvalidationElement;
241 Если (ParseWidgetArgs(InvalidationElement, Params, false))
243   Вызывает AddBeginPaint(InvalidationElement.WidgetId)
245 Иначе
247   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
```

<a id="sym-1565505"></a>

## FConsoleSlateDebuggerBreak::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 252 · function

```
void FConsoleSlateDebuggerBreak::HandleEndWidgetPaint(const TArray<FString> & Params)
```

AST · строки 252–265

```
254 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: [WidgetPtr=0x1234567]|[WidgetId=12345]");
256 Объявляет — FInvalidationElement InvalidationElement;
257 Если (ParseWidgetArgs(InvalidationElement, Params, false))
259   Вызывает AddEndPaint(InvalidationElement.WidgetId)
261 Иначе
263   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
```

<a id="sym-1565506"></a>

## FConsoleSlateDebuggerBreak::HandleWidgetInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 268 · function

```
void FConsoleSlateDebuggerBreak::HandleWidgetInvalidated(const FSlateDebuggingInvalidateArgs & Args)
```

AST · строки 268–287

```
270 Если (Args.WidgetInvalidated == nullptr)
272   Завершает вызов без значения
275 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetInvalidatedId = FConsoleSlateDebuggerUtility::GetId(Args.WidgetInvalidated);
276 Если (FInvalidationElement* FoundItem = BreakOnInvalidationElements.FindByPredicate([WidgetInvalidatedId](const FInvalidationElement& Element) { return (Element.WidgetId == WidgetInvalidatedId); }))
281   Если (EnumHasAnyFlags(Args.InvalidateWidgetReason, FoundItem->Reason))
283     Вызывает UE_LOGF(LogSlateDebugger, Log, "Widget '%ls' was invalidated.", *FReflectionMetaData::GetWidgetPath(Args.WidgetInvalidated))
284     Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
```

<a id="sym-1565507"></a>

## FConsoleSlateDebuggerBreak::HandleWidgetInvalidated::__anon9de106d50302

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 277 · function

```
FConsoleSlateDebuggerBreak::HandleWidgetInvalidated::__anon9de106d50302(const FInvalidationElement& Element)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [WidgetInvalidatedId]
278 Возвращает (Element.WidgetId == WidgetInvalidatedId)
```

<a id="sym-1565508"></a>

## FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 290 · function

```
void FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint(const SWidget * Widget,const FPaintArgs &,const FGeometry &,const FSlateRect &,const FSlateWindowElementList &,int32)
```

AST · строки 290–303

```
292 Если (Widget == nullptr)
294   Завершает вызов без значения
297 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Widget);
298 Если (BreakOnBeginPaintElements.Contains(WidgetId))
300   Вызывает UE_LOGF(LogSlateDebugger, Log, "Widget '%ls' was invalidated.", *FReflectionMetaData::GetWidgetPath(Widget))
301   Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
```

<a id="sym-1565509"></a>

## FConsoleSlateDebuggerBreak::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.cpp, строка 306 · function

```
void FConsoleSlateDebuggerBreak::HandleEndWidgetPaint(const SWidget * Widget,const FSlateWindowElementList &,int32)
```

AST · строки 306–319

```
308 Если (Widget == nullptr)
310   Завершает вызов без значения
313 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Widget);
314 Если (BreakOnEndPaintElements.Contains(WidgetId))
316   Вызывает UE_LOGF(LogSlateDebugger, Log, "Widget '%ls' was invalidated.", *FReflectionMetaData::GetWidgetPath(Widget))
317   Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
```

<a id="sym-1565510"></a>

## FConsoleSlateDebuggerBreak::FConsoleSlateDebuggerBreak

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 26 · prototype

```
FConsoleSlateDebuggerBreak::FConsoleSlateDebuggerBreak()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565488)

<a id="sym-1565511"></a>

## FConsoleSlateDebuggerBreak::~FConsoleSlateDebuggerBreak

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 27 · prototype

```
FConsoleSlateDebuggerBreak::~FConsoleSlateDebuggerBreak()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565489)

<a id="sym-1565512"></a>

## FConsoleSlateDebuggerBreak::AddInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 29 · prototype

```
void FConsoleSlateDebuggerBreak::AddInvalidation(const SWidget & Widget,EInvalidateWidgetReason Reason)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565490)

<a id="sym-1565513"></a>

## FConsoleSlateDebuggerBreak::RemoveInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 30 · prototype

```
void FConsoleSlateDebuggerBreak::RemoveInvalidation(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565493)

<a id="sym-1565514"></a>

## FConsoleSlateDebuggerBreak::AddBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 32 · prototype

```
void FConsoleSlateDebuggerBreak::AddBeginPaint(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565495)

<a id="sym-1565515"></a>

## FConsoleSlateDebuggerBreak::RemoveBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 33 · prototype

```
void FConsoleSlateDebuggerBreak::RemoveBeginPaint(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565497)

<a id="sym-1565516"></a>

## FConsoleSlateDebuggerBreak::AddEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 35 · prototype

```
void FConsoleSlateDebuggerBreak::AddEndPaint(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565498)

<a id="sym-1565517"></a>

## FConsoleSlateDebuggerBreak::RemoveEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 36 · prototype

```
void FConsoleSlateDebuggerBreak::RemoveEndPaint(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565500)

<a id="sym-1565518"></a>

## FConsoleSlateDebuggerBreak::RemoveAll

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 38 · prototype

```
void FConsoleSlateDebuggerBreak::RemoveAll()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565501)

<a id="sym-1565519"></a>

## FConsoleSlateDebuggerBreak::AddInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 46 · prototype

```
void FConsoleSlateDebuggerBreak::AddInvalidation(FInvalidationElement Element)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565491)

<a id="sym-1565520"></a>

## FConsoleSlateDebuggerBreak::AddBeginPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 47 · prototype

```
void FConsoleSlateDebuggerBreak::AddBeginPaint(FConsoleSlateDebuggerUtility::TSWidgetId Element)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565496)

<a id="sym-1565521"></a>

## FConsoleSlateDebuggerBreak::AddEndPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 48 · prototype

```
void FConsoleSlateDebuggerBreak::AddEndPaint(FConsoleSlateDebuggerUtility::TSWidgetId Element)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565499)

<a id="sym-1565522"></a>

## FConsoleSlateDebuggerBreak::HandleWidgetInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 51 · prototype

```
void FConsoleSlateDebuggerBreak::HandleWidgetInvalidated(const FSlateDebuggingInvalidateArgs &)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565506)

<a id="sym-1565523"></a>

## FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 52 · prototype

```
void FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint(const SWidget *,const FPaintArgs &,const FGeometry &,const FSlateRect &,const FSlateWindowElementList &,int32)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565508)

<a id="sym-1565524"></a>

## FConsoleSlateDebuggerBreak::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 53 · prototype

```
void FConsoleSlateDebuggerBreak::HandleEndWidgetPaint(const SWidget *,const FSlateWindowElementList &,int32)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565509)

<a id="sym-1565525"></a>

## FConsoleSlateDebuggerBreak::HandleBreakOnWidgetInvalidation

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 62 · prototype

```
void FConsoleSlateDebuggerBreak::HandleBreakOnWidgetInvalidation(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565503)

<a id="sym-1565526"></a>

## FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 63 · prototype

```
void FConsoleSlateDebuggerBreak::HandleBeginWidgetPaint(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565504)

<a id="sym-1565527"></a>

## FConsoleSlateDebuggerBreak::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 64 · prototype

```
void FConsoleSlateDebuggerBreak::HandleEndWidgetPaint(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565505)

<a id="sym-1565528"></a>

## FConsoleSlateDebuggerBreak::ParseWidgetArgs

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerBreak.h, строка 66 · prototype

```
bool FConsoleSlateDebuggerBreak::ParseWidgetArgs(FInvalidationElement & Out,const TArray<FString> & Params,bool bAllowInvalidationReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1565529"></a>

## FConsoleSlateDebuggerInvalidate::FConsoleSlateDebuggerInvalidate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 22 · function

```
FConsoleSlateDebuggerInvalidate::FConsoleSlateDebuggerInvalidate()
```

AST · строки 22–95

```
23 Инициализирует — : bEnabled(false) , bEnabledCVarValue(false) , bShowWidgetList(true) , bUseWidgetPathAsName(false) , bShowLegend(false) , bLogInvalidatedWidget(false) , bUsePerformanceThreshold(false) , InvalidateWidgetReasonFilter(static_cast<EInvalidateWidgetReason>(0xFF)) , InvalidateRootReasonFilter(static_cast<ESlateDebuggingInvalidateRootReason>(0xFF)) , DrawRootRootColor(FColorList::Red) , DrawRootChildOrderColor(FColorList::Blue) , DrawRootScreenPositionColor(FColorList::Green) , DrawWidgetPrepassColor(FColorList::Orange) , DrawWidgetLayoutColor(FColorList::Magenta) , DrawWidgetPaintColor(FColorList::Yellow) , DrawWidgetVolatilityColor(FColorList::Grey) , DrawWidgetChildOrderColor(FColorList::Cyan) , DrawWidgetRenderTransformColor(FColorList::Black) , DrawWidgetVisibilityColor(FColorList::White) , MaxNumberOfWidgetInList(20) , CacheDuration(2.0f) , ThresholdPerformanceMs(1.5f) //1.5ms , StartCommand( TEXT("SlateDebugger.Invalidate.Start"), TEXT("Start the Invalidation widget debug tool. It shows widgets that are invalidated."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::StartDebugging)) , StopCommand( TEXT("SlateDebugger.Invalidate.Stop"), TEXT("Stop the Invalidation widget debug tool."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::StopDebugging)) , EnabledRefCVar( TEXT("SlateDebugger.Invalidate.Enabled"), bEnabledCVarValue, TEXT("Start/Stop the Invalidation widget debug tool. It shows widgets that are invalidated."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandleEnabled)) , ShowLegendRefCVar( TEXT("SlateDebugger.Invalidate.bShowLegend"), bShowLegend, TEXT("Option to display the color legend."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandledConfigChanged)) , ShowWidgetsNameListRefCVar( TEXT("SlateDebugger.Invalidate.bShowWidgetList"), bShowWidgetList, TEXT("Option to display the names of invalidated widgets."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandledConfigChanged)) , LogInvalidatedWidgetRefCVar( TEXT("SlateDebugger.Invalidate.bLogInvalidatedWidget"), bLogInvalidatedWidget, TEXT("Option to log the invalidated widget to the console."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandledConfigChanged)) , UsePerformanceThresholdRefCVar( TEXT("SlateDebugger.Invalidate.bUsePerformanceThreshold"), bUsePerformanceThreshold, TEXT("Only display the invalidated widgets and/or log them if the performance are worst than the threshold (in millisecond)."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandledConfigChanged)) , ThresholdPerformanceRefCVar( TEXT("SlateDebugger.Invalidate.ThresholdPerformanceMS"), ThresholdPerformanceMs, TEXT("For bUsePerformanceThreshold, threshold in milliseconds to reach before logging and/or displaying the invalidated widgets."), FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandledConfigChanged)) , SetInvalidateWidgetReasonFilterCommand( TEXT("SlateDebugger.Invalidate.SetInvalidateWidgetReasonFilter"), TEXT("Enable Invalidate Widget Reason filters. Usage: SetInvalidateWidgetReasonFilter None|Layout|Paint|Volatility|ChildOrder|RenderTransform|Visibility|Any"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandleSetInvalidateWidgetReasonFilter)) , SetInvalidateRootReasonFilterCommand( TEXT("SlateDebugger.Invalidate.SetInvalidateRootReasonFilter"), TEXT("Enable Invalidate Root Reason filters. Usage: SetInvalidateRootReasonFilter None|ChildOrder|Root|ScreenPosition|Any"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidate::HandleSetInvalidateRootReasonFilter)) , LastPerformanceThresholdFrameCount(0) , LastPerformanceThresholdSeconds(0.0)
94 Вызывает LoadConfig()
```

<a id="sym-1565530"></a>

## FConsoleSlateDebuggerInvalidate::~FConsoleSlateDebuggerInvalidate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 97 · function

```
FConsoleSlateDebuggerInvalidate::~FConsoleSlateDebuggerInvalidate()
```

Передаёт управление StopDebugging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает StopDebugging()
```

<a id="sym-1565531"></a>

## FConsoleSlateDebuggerInvalidate::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 102 · function

```
void FConsoleSlateDebuggerInvalidate::LoadConfig()
```

AST · строки 102–137

```
104 Объявляет — FColor TmpColor;
105 Объявляет — auto GetColor = [&](const TCHAR* ColorText, FLinearColor& Color) { if (GConfig->GetColor(TEXT("SlateDebugger.Invalidate"), ColorText, TmpColor, *GEditorPerProjectIni)) { Color = TmpColor; } };
113 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bEnabled"), bEnabledCVarValue, *GEditorPerProjectIni)
114 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bShowWidgetList"), bShowWidgetList, *GEditorPerProjectIni)
115 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
116 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bShowLegend"), bShowLegend, *GEditorPerProjectIni)
117 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bLogInvalidatedWidget"), bLogInvalidatedWidget, *GEditorPerProjectIni)
118 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bUsePerformanceThreshold"), bUsePerformanceThreshold, *GEditorPerProjectIni)
119 Вызывает GetColor(TEXT("DrawRootRootColor"), DrawRootRootColor)
120 Вызывает GetColor(TEXT("DrawRootChildOrderColor"), DrawRootChildOrderColor)
121 Вызывает GetColor(TEXT("DrawRootScreenPositionColor"), DrawRootScreenPositionColor)
122 Вызывает GetColor(TEXT("DrawWidgetPrepassColor"), DrawWidgetPrepassColor)
123 Вызывает GetColor(TEXT("DrawWidgetLayoutColor"), DrawWidgetLayoutColor)
124 Вызывает GetColor(TEXT("DrawWidgetPaintColor"), DrawWidgetPaintColor)
125 Вызывает GetColor(TEXT("DrawWidgetVolatilityColor"), DrawWidgetVolatilityColor)
126 Вызывает GetColor(TEXT("DrawWidgetChildOrderColor"), DrawWidgetChildOrderColor)
127 Вызывает GetColor(TEXT("DrawWidgetRenderTransformColor"), DrawWidgetRenderTransformColor)
128 Вызывает GetColor(TEXT("DrawWidgetVisibilityColor"), DrawWidgetVisibilityColor)
129 Вызывает GConfig->GetInt(TEXT("SlateDebugger.Invalidate"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
130 Вызывает GConfig->GetFloat(TEXT("SlateDebugger.Invalidate"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
131 Вызывает GConfig->GetFloat(TEXT("SlateDebugger.Invalidate"), TEXT("ThresholdPerformanceMs"), ThresholdPerformanceMs, *GEditorPerProjectIni)
133 Если (bEnabledCVarValue)
135   Вызывает StartDebugging()
```

<a id="sym-1565532"></a>

## FConsoleSlateDebuggerInvalidate::LoadConfig::__anon5aa251910102

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 106 · function

```
FConsoleSlateDebuggerInvalidate::LoadConfig::__anon5aa251910102(const TCHAR* ColorText, FLinearColor& Color)
```

Лямбда AST · строки 106–111

```
105 Захват лямбды — [&]
107 Если (GConfig->GetColor(TEXT("SlateDebugger.Invalidate"), ColorText, TmpColor, *GEditorPerProjectIni))
109   Записывает в Color значение TmpColor
```

<a id="sym-1565533"></a>

## FConsoleSlateDebuggerInvalidate::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 139 · function

```
void FConsoleSlateDebuggerInvalidate::SaveConfig()
```

AST · строки 139–165

```
141 Объявляет — auto SetColor = [](const TCHAR* ColorText, const FLinearColor& Color) { FColor TmpColor = Color.ToFColor(true); GConfig->SetColor(TEXT("SlateDebugger.Invalidate"), ColorText, TmpColor, *GEditorPerProjectIni); };
147 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bShowWidgetList"), bShowWidgetList, *GEditorPerProjectIni)
148 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
149 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bShowLegend"), bShowLegend, *GEditorPerProjectIni)
150 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bLogInvalidatedWidget"), bLogInvalidatedWidget, *GEditorPerProjectIni)
151 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Invalidate"), TEXT("bUsePerformanceThreshold"), bUsePerformanceThreshold, *GEditorPerProjectIni)
152 Вызывает SetColor(TEXT("DrawRootRootColor"), DrawRootRootColor)
153 Вызывает SetColor(TEXT("DrawRootChildOrderColor"), DrawRootChildOrderColor)
154 Вызывает SetColor(TEXT("DrawRootScreenPositionColor"), DrawRootScreenPositionColor)
155 Вызывает SetColor(TEXT("DrawWidgetPrepassColor"), DrawWidgetPrepassColor)
156 Вызывает SetColor(TEXT("DrawWidgetLayoutColor"), DrawWidgetLayoutColor)
157 Вызывает SetColor(TEXT("DrawWidgetPaintColor"), DrawWidgetPaintColor)
158 Вызывает SetColor(TEXT("DrawWidgetVolatilityColor"), DrawWidgetVolatilityColor)
159 Вызывает SetColor(TEXT("DrawWidgetChildOrderColor"), DrawWidgetChildOrderColor)
160 Вызывает SetColor(TEXT("DrawWidgetRenderTransformColor"), DrawWidgetRenderTransformColor)
161 Вызывает SetColor(TEXT("DrawWidgetVisibilityColor"), DrawWidgetVisibilityColor)
162 Вызывает GConfig->SetInt(TEXT("SlateDebugger.Invalidate"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
163 Вызывает GConfig->SetFloat(TEXT("SlateDebugger.Invalidate"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
164 Вызывает GConfig->SetFloat(TEXT("SlateDebugger.Invalidate"), TEXT("ThresholdPerformanceMs"), ThresholdPerformanceMs, *GEditorPerProjectIni)
```

<a id="sym-1565534"></a>

## FConsoleSlateDebuggerInvalidate::SaveConfig::__anon5aa251910202

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 142 · function

```
FConsoleSlateDebuggerInvalidate::SaveConfig::__anon5aa251910202(const TCHAR* ColorText, const FLinearColor& Color)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — []
143 Объявляет — FColor TmpColor = Color.ToFColor(true);
144 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Invalidate"), ColorText, TmpColor, *GEditorPerProjectIni)
```

<a id="sym-1565535"></a>

## FConsoleSlateDebuggerInvalidate::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 167 · function

```
void FConsoleSlateDebuggerInvalidate::StartDebugging()
```

AST · строки 167–181

```
169 Если (!bEnabled)
171   Записывает в bEnabled значение true
172   Вызывает InvalidationInfos.Empty()
173   Вызывает FrameInvalidationInfos.Empty()
174   Вызывает FrameRootHandles.Empty()
176   Вызывает FSlateDebugging::PaintDebugElements.AddRaw(this, &FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo)
177   Вызывает FSlateDebugging::WidgetInvalidateEvent.AddRaw(this, &FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated)
178   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConsoleSlateDebuggerInvalidate::HandleEndFrame)
180 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565536"></a>

## FConsoleSlateDebuggerInvalidate::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 183 · function

```
void FConsoleSlateDebuggerInvalidate::StopDebugging()
```

AST · строки 183–197

```
185 Если (bEnabled)
187   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
188   Вызывает FSlateDebugging::WidgetInvalidateEvent.RemoveAll(this)
189   Вызывает FSlateDebugging::PaintDebugElements.RemoveAll(this)
191   Вызывает InvalidationInfos.Empty()
192   Вызывает FrameInvalidationInfos.Empty()
193   Вызывает FrameRootHandles.Empty()
194   Записывает в bEnabled значение false
196 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565537"></a>

## FConsoleSlateDebuggerInvalidate::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 199 · function

```
void FConsoleSlateDebuggerInvalidate::HandleEnabled(IConsoleVariable * Variable)
```

AST · строки 199–209

```
201 Если (bEnabledCVarValue)
203   Вызывает StartDebugging()
205 Иначе
207   Вызывает StopDebugging()
```

<a id="sym-1565538"></a>

## FConsoleSlateDebuggerInvalidate::HandledConfigChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 211 · function

```
void FConsoleSlateDebuggerInvalidate::HandledConfigChanged(IConsoleVariable * Variable)
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает SaveConfig()
```

<a id="sym-1565539"></a>

## FConsoleSlateDebuggerInvalidate::HandleSetInvalidateWidgetReasonFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 216 · function

```
void FConsoleSlateDebuggerInvalidate::HandleSetInvalidateWidgetReasonFilter(const TArray<FString> & Params)
```

AST · строки 216–243

```
218 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: SetInvalidateWidgetReasonFilter None|Layout|Paint|Volatility|ChildOrder|RenderTransform|Visibility|Any");
219 Если (Params.Num() == 0)
221   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
223   Объявляет — TStringBuilder<512> MessageBuilder;
224   Операция — MessageBuilder << TEXT("Current Invalidate Widget Reason set: ")
225   Операция — MessageBuilder << LexToString(InvalidateWidgetReasonFilter)
226   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", MessageBuilder.GetData())
228 Иначе
230   Объявляет — TStringBuilder<512> MessageBuilder;
231   Вызывает MessageBuilder.Join(Params, TEXT('|'))
232   Объявляет — EInvalidateWidgetReason NewInvalidateWidgetReasonFilter;
233   Если (!LexTryParseString(NewInvalidateWidgetReasonFilter, MessageBuilder.ToString()))
235     Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
237   Иначе
239     Записывает в InvalidateWidgetReasonFilter значение NewInvalidateWidgetReasonFilter
240     Вызывает SaveConfig()
```

<a id="sym-1565540"></a>

## FConsoleSlateDebuggerInvalidate::HandleSetInvalidateRootReasonFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 245 · function

```
void FConsoleSlateDebuggerInvalidate::HandleSetInvalidateRootReasonFilter(const TArray<FString> & Params)
```

AST · строки 245–272

```
247 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: SetInvalidateRootReasonFilter None|ChildOrder|Root|ScreenPosition|Any");
248 Если (Params.Num() == 0)
250   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
252   Объявляет — TStringBuilder<512> MessageBuilder;
253   Операция — MessageBuilder << TEXT("Current Invalidate Root Reason set: ")
254   Операция — MessageBuilder << LexToString(InvalidateRootReasonFilter)
255   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", MessageBuilder.GetData())
257 Иначе
259   Объявляет — TStringBuilder<512> MessageBuilder;
260   Вызывает MessageBuilder.Join(Params, TEXT('|'))
261   Объявляет — ESlateDebuggingInvalidateRootReason NewInvalidateRootReasonFilter;
262   Если (!LexTryParseString(NewInvalidateRootReasonFilter, MessageBuilder.ToString()))
264     Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
266   Иначе
268     Записывает в InvalidateRootReasonFilter значение NewInvalidateRootReasonFilter
269     Вызывает SaveConfig()
```

<a id="sym-1565541"></a>

## FConsoleSlateDebuggerInvalidate::GetInvalidationPriority

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 274 · function

```
int32 FConsoleSlateDebuggerInvalidate::GetInvalidationPriority(EInvalidateWidgetReason InvalidationInfo,ESlateDebuggingInvalidateRootReason InvalidationRootReason) const
```

AST · строки 274–317

```
276 Обновляет InvalidationInfo операцией &= с InvalidateWidgetReasonFilter
277 Обновляет InvalidationRootReason операцией &= с InvalidateRootReasonFilter
279 Если (EnumHasAnyFlags(InvalidationRootReason, ESlateDebuggingInvalidateRootReason::Root))
281   Возвращает 100
283 Иначе
283   Если (EnumHasAnyFlags(InvalidationRootReason, ESlateDebuggingInvalidateRootReason::ChildOrder))
285     Возвращает 80
287   Иначе
287     Если (EnumHasAnyFlags(InvalidationRootReason, ESlateDebuggingInvalidateRootReason::ScreenPosition))
289       Возвращает 50
292 Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::ChildOrder))
294   Возвращает 45
296 Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::Prepass))
298   Возвращает 40
300 Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::Layout))
302   Возвращает 35
304 Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::Visibility | EInvalidateWidgetReason::RenderTransform))
306   Возвращает 30
308 Иначе
308   Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::Volatility))
310     Возвращает 25
312   Иначе
312     Если (EnumHasAnyFlags(InvalidationInfo, EInvalidateWidgetReason::Paint))
314       Возвращает 20
316 Возвращает 0
```

<a id="sym-1565542"></a>

## FConsoleSlateDebuggerInvalidate::GetColor

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 319 · function

```
const FLinearColor & FConsoleSlateDebuggerInvalidate::GetColor(const FInvalidationInfo & InvalidationInfo) const
```

Границы Ctags · строки 319–365

```
321 Если (EnumHasAnyFlags(InvalidationInfo.InvalidationRootReason, ESlateDebuggingInvalidateRootReason::Root))
323   Возвращает DrawRootRootColor
325 Иначе
325   Если (EnumHasAnyFlags(InvalidationInfo.InvalidationRootReason, ESlateDebuggingInvalidateRootReason::ChildOrder))
327     Возвращает DrawRootChildOrderColor
329   Иначе
329     Если (EnumHasAnyFlags(InvalidationInfo.InvalidationRootReason, ESlateDebuggingInvalidateRootReason::ScreenPosition))
331       Возвращает DrawRootScreenPositionColor
334 Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::ChildOrder))
336   Возвращает DrawWidgetChildOrderColor
338 Иначе
338   Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::Prepass))
340     Возвращает DrawWidgetPrepassColor
342   Иначе
342     Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::Layout))
344       Возвращает DrawWidgetLayoutColor
346     Иначе
346       Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::RenderTransform))
348         Возвращает DrawWidgetRenderTransformColor
350       Иначе
350         Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::Visibility))
352           Возвращает DrawWidgetVisibilityColor
354         Иначе
354           Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::Volatility))
356             Возвращает DrawWidgetVolatilityColor
358           Иначе
358             Если (EnumHasAnyFlags(InvalidationInfo.WidgetReason, EInvalidateWidgetReason::Paint))
360               Возвращает DrawWidgetPaintColor
363 Вызывает check(false)
364 Возвращает FLinearColor::Black
```

<a id="sym-1565543"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::FInvalidationInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 367 · function

```
FConsoleSlateDebuggerInvalidate::FInvalidationInfo::FInvalidationInfo(const FSlateDebuggingInvalidateArgs & Args,int32 InInvalidationPriority,bool bBuildWidgetName,bool bUseWidgetPathAsName)
```

Границы Ctags · строки 367–384

```
379 Если (bBuildWidgetName)
381   Записывает в WidgetInvalidatedName значение bUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(Args.WidgetInvalidated) : FReflectionMetaData::GetWidgetDebugInfo(Args.WidgetInvalidated)
382   Записывает в WidgetInvalidatorName значение bUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(Args.WidgetInvalidateInvestigator) : FReflectionMetaData::GetWidgetDebugInfo(Args.WidgetInvalidateInvestigator)
```

<a id="sym-1565544"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 386 · function

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidated(const FSlateDebuggingInvalidateArgs & InArgs,int32 InInvalidationPriority,bool bInBuildWidgetName,bool bInUseWidgetPathAsName)
```

Границы Ctags · строки 386–406

```
388 Если (WidgetInvalidatorId == FConsoleSlateDebuggerUtility::InvalidWidgetId)
390   Записывает в WidgetInvalidatorId значение WidgetInvalidatedId
391   Записывает в WidgetInvalidator значение MoveTemp(WidgetInvalidated)
392   Записывает в WidgetInvalidatorName значение MoveTemp(WidgetInvalidatedName)
395 Вызывает check(InArgs.WidgetInvalidated)
396 Записывает в WidgetInvalidatedId значение FConsoleSlateDebuggerUtility::GetId(InArgs.WidgetInvalidated)
397 Записывает в WidgetInvalidated значение InArgs.WidgetInvalidated->DoesSharedInstanceExist() ? InArgs.WidgetInvalidated->AsShared() : TWeakPtr<const SWidget>()
398 Если (bInBuildWidgetName)
400   Записывает в WidgetInvalidatedName значение bInUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(InArgs.WidgetInvalidated) : FReflectionMetaData::GetWidgetDebugInfo(InArgs.WidgetInvalidated)
402 Обновляет WidgetReason операцией |= с InArgs.InvalidateWidgetReason
403 Обновляет InvalidationRootReason операцией |= с InArgs.InvalidateInvalidationRootReason
404 Записывает в InvalidationPriority значение InInvalidationPriority
```

<a id="sym-1565545"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidator

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 408 · function

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidator(const FSlateDebuggingInvalidateArgs & InArgs,int32 InInvalidationPriority,bool bInBuildWidgetName,bool bInUseWidgetPathAsName)
```

Границы Ctags · строки 408–418

```
410 Записывает в WidgetInvalidatorId значение FConsoleSlateDebuggerUtility::GetId(InArgs.WidgetInvalidateInvestigator)
411 Если (bInBuildWidgetName)
413   Записывает в WidgetInvalidatorName значение bInUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(InArgs.WidgetInvalidateInvestigator) : FReflectionMetaData::GetWidgetDebugInfo(InArgs.WidgetInvalidateInvestigator)
415 Обновляет WidgetReason операцией |= с InArgs.InvalidateWidgetReason
416 Обновляет InvalidationRootReason операцией |= с InArgs.InvalidateInvalidationRootReason
417 Записывает в InvalidationPriority значение InInvalidationPriority
```

<a id="sym-1565546"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::UpdateInvalidationReason

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 420 · function

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::UpdateInvalidationReason(const FSlateDebuggingInvalidateArgs & Args,int32 InInvalidationPriority)
```

Границы Ctags · строки 420–425

```
422 Обновляет WidgetReason операцией |= с Args.InvalidateWidgetReason
423 Обновляет InvalidationRootReason операцией |= с Args.InvalidateInvalidationRootReason
424 Записывает в InvalidationPriority значение InInvalidationPriority
```

<a id="sym-1565547"></a>

## FConsoleSlateDebuggerInvalidate::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 427 · function

```
void FConsoleSlateDebuggerInvalidate::HandleEndFrame()
```

AST · строки 427–444

```
429 Объявляет — const double LastTime = FSlateApplicationBase::Get().GetCurrentTime() - CacheDuration;
430 Цикл — for (int32 Index = InvalidationInfos.Num() - 1; Index >= 0; --Index)
432   Если (InvalidationInfos[Index].InvalidationTime < LastTime)
434     Вызывает InvalidationInfos.RemoveAtSwap(Index)
437 Если (LastPerformanceThresholdSeconds < LastTime)
439   Записывает в LastPerformanceThresholdFrameCount значение 0
442 Вызывает CleanFrameList()
443 Вызывает ProcessFrameList()
```

<a id="sym-1565548"></a>

## FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 446 · function

```
void FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated(const FSlateDebuggingInvalidateArgs & Args)
```

AST · строки 446–536

```
460 Если (Args.WidgetInvalidated == nullptr)
462   Завершает вызов без значения
465 Если (!Args.WidgetInvalidated->GetProxyHandle().IsValid(Args.WidgetInvalidated))
467   Завершает вызов без значения
470 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetInvalidatedId = FConsoleSlateDebuggerUtility::GetId(Args.WidgetInvalidated);
471 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetInvalidatorId = FConsoleSlateDebuggerUtility::GetId(Args.WidgetInvalidateInvestigator);
473 Объявляет — const int32 InvalidationPriority = GetInvalidationPriority(Args.InvalidateWidgetReason, Args.InvalidateInvalidationRootReason);
474 Если (InvalidationPriority == 0)
477   Завершает вызов без значения
480 Объявляет — FInvalidationInfo* FoundInvalidated = FrameInvalidationInfos.FindByPredicate([WidgetInvalidatedId, WidgetInvalidatorId](const FInvalidationInfo& InvalidationInfo) { return InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatedId && InvalidationInfo.WidgetInvalidatorId == WidgetInvalidatorId; });
487 Если (FoundInvalidated)
492   Если (FoundInvalidated->InvalidationPriority < InvalidationPriority)
494     Вызывает FoundInvalidated->UpdateInvalidationReason(Args, InvalidationPriority)
497 Иначе
499   Записывает в FoundInvalidated значение FrameInvalidationInfos.FindByPredicate([WidgetInvalidatedId](const FInvalidationInfo& InvalidationInfo) { return InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatedId; })
504   Если (FoundInvalidated)
508     Если (FoundInvalidated->InvalidationPriority < InvalidationPriority)
510       Вызывает FoundInvalidated->ReplaceInvalidator(Args, InvalidationPriority, bShowWidgetList, bUseWidgetPathAsName)
513   Иначе
515     Записывает в FoundInvalidated значение FrameInvalidationInfos.FindByPredicate([WidgetInvalidatorId](const FInvalidationInfo& InvalidationInfo) { return InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatorId; })
520     Если (FoundInvalidated)
523       Если (FoundInvalidated->InvalidationPriority <= InvalidationPriority)
525         Вызывает FoundInvalidated->ReplaceInvalidated(Args, InvalidationPriority, bShowWidgetList, bUseWidgetPathAsName)
528     Иначе
531       Вызывает FrameInvalidationInfos.Emplace(Args, InvalidationPriority, bShowWidgetList, bUseWidgetPathAsName)
532       Вызывает FrameRootHandles.AddUnique(Args.WidgetInvalidated->GetProxyHandle().GetInvalidationRootHandle())
```

<a id="sym-1565549"></a>

## FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910302

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 481 · function

```
FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910302(const FInvalidationInfo& InvalidationInfo)
```

Лямбда AST · строки 481–484

```
480 Захват лямбды — [WidgetInvalidatedId, WidgetInvalidatorId]
482 Возвращает InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatedId && InvalidationInfo.WidgetInvalidatorId == WidgetInvalidatorId
```

<a id="sym-1565550"></a>

## FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910402

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 500 · function

```
FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910402(const FInvalidationInfo& InvalidationInfo)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [WidgetInvalidatedId]
501 Возвращает InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatedId
```

<a id="sym-1565551"></a>

## FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910502

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 516 · function

```
FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated::__anon5aa251910502(const FInvalidationInfo& InvalidationInfo)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [WidgetInvalidatorId]
517 Возвращает InvalidationInfo.WidgetInvalidatedId == WidgetInvalidatorId
```

<a id="sym-1565552"></a>

## FConsoleSlateDebuggerInvalidate::CleanFrameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 538 · function

```
void FConsoleSlateDebuggerInvalidate::CleanFrameList()
```

AST с фрагментами · строки 538–586

```
540 Если (bUsePerformanceThreshold)
542   Объявляет — const double ThresholdPerformanceSeconds = double(ThresholdPerformanceMs)/1000.0;
543   Объявляет — bool bFirstItem = true;
544   Цикл — for (int32 Index = FrameRootHandles.Num() - 1; Index >= 0; --Index)
546     Объявляет — FSlateInvalidationRootHandle RootHandle = FrameRootHandles[Index];
547     Если (RootHandle.GetInvalidationRoot() == nullptr)
549       Вызывает FrameRootHandles.RemoveAtSwap(Index)
551     Иначе
551       Если (RootHandle.Advanced_GetInvalidationRootNoCheck()->GetPerformanceStat().InvalidationProcessing < ThresholdPerformanceSeconds)
553         Вызывает FrameRootHandles.RemoveAtSwap(Index)
555       Иначе
557         Если (bFirstItem)
559           Вызывает UE_LOG(LogSlateDebugger, Log, TEXT("Slate Performance Threshold reached at frame %" UINT64_FMT), GFrameCounter)
560           Вызывает UE_TRACE_SLATE_BOOKMARK(TEXT("Slate Performance Threshold %" UINT64_FMT), GFrameCounter)
561           Записывает в LastPerformanceThresholdFrameCount значение GFrameCounter
562           Записывает в LastPerformanceThresholdSeconds значение FSlateApplicationBase::Get().GetCurrentTime()
565         Если (bLogInvalidatedWidget)
567           Если (const SWidget* InvalidationRootAsWidget = RootHandle.Advanced_GetInvalidationRootNoCheck()->GetInvalidationRootWidget())
569             Объявляет — const FSlateInvalidationRoot::FPerformanceStat PerformanceStat = RootHandle.Advanced_GetInvalidationRootNoCheck()->GetPerformanceStat();
571             Вызывает UE_LOGF(LogSlateDebugger, Log, "InvalidationRoot: '%ls' Total: %f" "   PreUpdate: %f  Attribute: %f  Prepass: %f  Update: %f" , *(bUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(InvalidationRootAsWidget) : FReflectionMetaData::GetWidgetDebugInfo(InvalidationRootAsWidget)) , PerformanceStat.InvalidationProcessing , PerformanceStat.WidgetsPreUpdate , PerformanceStat.WidgetsAttribute , PerformanceStat.WidgetsPrepass , PerformanceStat.WidgetsUpdate )
582         Записывает в bFirstItem значение false
```

<a id="sym-1565553"></a>

## FConsoleSlateDebuggerInvalidate::ProcessFrameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 588 · function

```
void FConsoleSlateDebuggerInvalidate::ProcessFrameList()
```

AST · строки 588–649

```
590 Объявляет — const double CurrentTime = FSlateApplicationBase::Get().GetCurrentTime();
592 Объявляет — bool bLogOnce = false;
593 Перебор — for (FInvalidationInfo& FrameInvalidationInfo : FrameInvalidationInfos)
595   Объявляет — TSharedPtr<const SWidget> InvalidatedWidget = FrameInvalidationInfo.WidgetInvalidated.Pin();
596   Если (bUsePerformanceThreshold)
598     Если (InvalidatedWidget == nullptr)
600       Переходит к следующей итерации — continue;
604     Объявляет — FSlateInvalidationRootHandle RootHandle = InvalidatedWidget->GetProxyHandle().GetInvalidationRootHandle();
605     Если (!FrameRootHandles.Contains(RootHandle))
607       Переходит к следующей итерации — continue;
611   Если (bLogInvalidatedWidget)
613     Объявляет — TStringBuilder<512> MessageBuilder;
614     Операция — MessageBuilder << TEXT("Invalidator: '")
615     Операция — MessageBuilder << FrameInvalidationInfo.WidgetInvalidatorName
616     Операция — MessageBuilder << TEXT("' Invalidated: '")
617     Операция — MessageBuilder << FrameInvalidationInfo.WidgetInvalidatedName
618     Операция — MessageBuilder << TEXT("' Root Reason: '")
619     Операция — MessageBuilder << LexToString(FrameInvalidationInfo.InvalidationRootReason)
620     Операция — MessageBuilder << TEXT("' Widget Reason: '")
621     Операция — MessageBuilder << LexToString(FrameInvalidationInfo.WidgetReason)
622     Операция — MessageBuilder << TEXT("'")
624     Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", MessageBuilder.ToString())
627   Если (InvalidatedWidget)
629     Записывает в FrameInvalidationInfo.WindowId значение FConsoleSlateDebuggerUtility::FindWindowId(InvalidatedWidget.Get())
630     Если (FrameInvalidationInfo.WindowId != FConsoleSlateDebuggerUtility::InvalidWindowId)
632       Записывает в FrameInvalidationInfo.DisplayColor значение GetColor(FrameInvalidationInfo)
633       Записывает в FrameInvalidationInfo.InvalidationTime значение CurrentTime
634       Записывает в FrameInvalidationInfo.InvalidatedPaintLocation значение InvalidatedWidget->GetPersistentState().AllottedGeometry.GetAbsolutePosition()
635       Записывает в FrameInvalidationInfo.InvalidatedPaintSize значение InvalidatedWidget->GetPersistentState().AllottedGeometry.GetAbsoluteSize()
637       Если (TSharedPtr<const SWidget> Invalidator = FrameInvalidationInfo.WidgetInvalidator.Pin())
639         Записывает в FrameInvalidationInfo.bIsInvalidatorPaintValid значение true
640         Записывает в FrameInvalidationInfo.InvalidatorPaintLocation значение Invalidator->GetPersistentState().AllottedGeometry.GetAbsolutePosition()
641         Записывает в FrameInvalidationInfo.InvalidatorPaintSize значение Invalidator->GetPersistentState().AllottedGeometry.GetAbsoluteSize()
643       Вызывает InvalidationInfos.Emplace(MoveTemp(FrameInvalidationInfo))
647 Вызывает FrameInvalidationInfos.Reset()
648 Вызывает FrameRootHandles.Reset()
```

<a id="sym-1565554"></a>

## FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 651 · function

```
void FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

AST с фрагментами · строки 651–791

```
653 Операция — ++InOutLayerId
655 Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId PaintWindow = FConsoleSlateDebuggerUtility::GetId(InOutDrawElements.GetPaintWindow());
656 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("SmallFont");
657 Объявляет — const FSlateBrush* BoxBrush = FCoreStyle::Get().GetBrush("WhiteBrush");
658 Объявляет — const FSlateBrush* CheckerboardBrush = FCoreStyle::Get().GetBrush("Checkerboard");
659 Записывает в FontInfo.OutlineSettings.OutlineSize значение 1
661 Записывает в CacheDuration значение FMath::Max(CacheDuration, 0.01f)
662 Объявляет — const double SlateApplicationCurrentTime = FSlateApplicationBase::Get().GetCurrentTime();
664 Объявляет — FVector2f TextElementLocation {16.f, 64.f};
665 Объявляет — auto MakeText = [&](const FString& Text, const FLinearColor& Color) { FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(TextElementLocation)) , Text , FontInfo , ESlateDrawEffect::None , Color); TextElementLocation.Y += 12.f; };
678 Объявляет — TArray<FConsoleSlateDebuggerUtility::TSWidgetId, TInlineAllocator<32>> AlreadyProcessedInvalidatedId;
679 Объявляет — TArray<FConsoleSlateDebuggerUtility::TSWidgetId, TInlineAllocator<32>> InvalidationInfoIndexToPaint;
680 Цикл — for (int32 Index = 0; Index < InvalidationInfos.Num(); ++Index)
682   Объявляет — const FInvalidationInfo& InvalidationInfo = InvalidationInfos[Index];
683   Если (InvalidationInfo.WindowId != PaintWindow)
685     Переходит к следующей итерации — continue;
687   Если (AlreadyProcessedInvalidatedId.Contains(InvalidationInfo.WidgetInvalidatedId))
689     Переходит к следующей итерации — continue;
691   Если (InvalidationInfo.WidgetInvalidatorId != FConsoleSlateDebuggerUtility::InvalidWidgetId && AlreadyProcessedInvalidatedId.Contains(InvalidationInfo.WidgetInvalidatorId))
693     Переходит к следующей итерации — continue;
695   Вызывает AlreadyProcessedInvalidatedId.Add(InvalidationInfo.WidgetInvalidatedId)
696   Если (InvalidationInfo.WidgetInvalidatorId != FConsoleSlateDebuggerUtility::InvalidWidgetId)
698     Вызывает AlreadyProcessedInvalidatedId.Add(InvalidationInfo.WidgetInvalidatorId)
701   Объявляет — const float LerpValue = FMath::Clamp((float)(SlateApplicationCurrentTime - InvalidationInfo.InvalidationTime) / CacheDuration, 0.0f, 1.0f);
702   Объявляет — const FLinearColor ColorWithOpacity = InvalidationInfo.DisplayColor.CopyWithNewOpacity(FMath::InterpExpoOut(1.0f, 0.2f, LerpValue));
705   Объявляет — const FGeometry InvalidatedGeometry = FGeometry::MakeRoot(InvalidationInfo.InvalidatedPaintSize, FSlateLayoutTransform(1.f, InvalidationInfo.InvalidatedPaintLocation));
706   Объявляет — const FPaintGeometry InvalidatedPaintGeometry = InvalidatedGeometry.ToPaintGeometry();
708   Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, InvalidatedPaintGeometry, BoxBrush, ESlateDrawEffect::None, ColorWithOpacity)
717   Если (InvalidationInfo.bIsInvalidatorPaintValid)
719     Объявляет — const FGeometry InvalidatorGeometry = FGeometry::MakeRoot(InvalidationInfo.InvalidatorPaintSize, FSlateLayoutTransform(1.f, InvalidationInfo.InvalidatorPaintLocation));
720     Объявляет — const FPaintGeometry InvalidatorPaintGeometry = InvalidatorGeometry.ToPaintGeometry();
722     Вызывает FSlateDrawElement::MakeDebugQuad( InOutDrawElements, InOutLayerId, InvalidatorPaintGeometry, ColorWithOpacity)
727     Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, InvalidatorPaintGeometry, CheckerboardBrush, ESlateDrawEffect::None, ColorWithOpacity)
736   Если (bShowWidgetList)
738     Вызывает InvalidationInfoIndexToPaint.Add(Index)
743 Если (bShowLegend)
745   Вызывает MakeText(TEXT("Invalidation Root - Root"), DrawRootRootColor)
746   Вызывает MakeText(TEXT("Invalidation Root - Child Order"), DrawRootChildOrderColor)
747   Вызывает MakeText(TEXT("Invalidation Root - Screen Position"), DrawRootScreenPositionColor)
748   Вызывает MakeText(TEXT("Widget - Layout"), DrawWidgetLayoutColor)
749   Вызывает MakeText(TEXT("Widget - Prepass"), DrawWidgetPrepassColor)
750   Вызывает MakeText(TEXT("Widget - Paint"), DrawWidgetPaintColor)
751   Вызывает MakeText(TEXT("Widget - Volatility"), DrawWidgetVolatilityColor)
752   Вызывает MakeText(TEXT("Widget - Child Order"), DrawWidgetChildOrderColor)
753   Вызывает MakeText(TEXT("Widget - Render Transform"), DrawWidgetRenderTransformColor)
754   Вызывает MakeText(TEXT("Widget - Visibility"), DrawWidgetVisibilityColor)
755   Обновляет TextElementLocation.Y операцией += с 20.f
758 Если (LastPerformanceThresholdFrameCount > 0)
760   Объявляет — FSlateFontInfo NormalFontInfo = FCoreStyle::Get().GetFontStyle("NormalFont");
761   Вызывает FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(TextElementLocation)) , FString::Printf(TEXT("Slate Performance Threshold Reached: %" UINT64_FMT), LastPerformanceThresholdFrameCount) , NormalFontInfo , ESlateDrawEffect::None , FLinearColor::Red)
769   Обновляет TextElementLocation.Y операцией += с 20.f
772 Если (bShowWidgetList)
774   Объявляет — int32 MaxCount = FMath::Min(InvalidationInfoIndexToPaint.Num(), MaxNumberOfWidgetInList);
775   Цикл — for (int32 Index = 0; Index < MaxCount; ++Index)
777     Объявляет — const int32 IndexValue = InvalidationInfoIndexToPaint[Index];
778     Объявляет — const FInvalidationInfo& InvalidationInfo = InvalidationInfos[IndexValue];
780     Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("'%s' -> '%s'"), *InvalidationInfo.WidgetInvalidatorName, *InvalidationInfo.WidgetInvalidatedName);
781     Вызывает MakeText(WidgetDisplayName, InvalidationInfo.DisplayColor)
784   Если (InvalidationInfoIndexToPaint.Num() > MaxNumberOfWidgetInList)
786     Обновляет TextElementLocation.Y операцией += с 12.f
787     Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("   %d more invalidations"), InvalidationInfoIndexToPaint.Num() - MaxNumberOfWidgetInList);
788     Вызывает MakeText(WidgetDisplayName, FLinearColor::White)
```

<a id="sym-1565555"></a>

## FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo::__anon5aa251910602

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.cpp, строка 666 · function

```
FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo::__anon5aa251910602(const FString& Text, const FLinearColor& Color)
```

Лямбда AST · строки 666–676

```
665 Захват лямбды — [&]
667 Вызывает FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(TextElementLocation)) , Text , FontInfo , ESlateDrawEffect::None , Color)
675 Обновляет TextElementLocation.Y операцией += с 12.f
```

<a id="sym-1565556"></a>

## FConsoleSlateDebuggerInvalidate::FConsoleSlateDebuggerInvalidate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 32 · prototype

```
FConsoleSlateDebuggerInvalidate::FConsoleSlateDebuggerInvalidate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565529)

<a id="sym-1565557"></a>

## FConsoleSlateDebuggerInvalidate::~FConsoleSlateDebuggerInvalidate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 33 · prototype

```
FConsoleSlateDebuggerInvalidate::~FConsoleSlateDebuggerInvalidate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565530)

<a id="sym-1565558"></a>

## FConsoleSlateDebuggerInvalidate::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 35 · prototype

```
void FConsoleSlateDebuggerInvalidate::StartDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565535)

<a id="sym-1565559"></a>

## FConsoleSlateDebuggerInvalidate::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 36 · prototype

```
void FConsoleSlateDebuggerInvalidate::StopDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565536)

<a id="sym-1565560"></a>

## FConsoleSlateDebuggerInvalidate::IsEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 37 · function

```
bool FConsoleSlateDebuggerInvalidate::IsEnabled() const
```

AST · строки 37–37

```
37 Возвращает bEnabled
```

<a id="sym-1565561"></a>

## FConsoleSlateDebuggerInvalidate::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 39 · prototype

```
void FConsoleSlateDebuggerInvalidate::LoadConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565531)

<a id="sym-1565562"></a>

## FConsoleSlateDebuggerInvalidate::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 40 · prototype

```
void FConsoleSlateDebuggerInvalidate::SaveConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565533)

<a id="sym-1565563"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::FInvalidationInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 45 · prototype

```
FConsoleSlateDebuggerInvalidate::FInvalidationInfo::FInvalidationInfo(const FSlateDebuggingInvalidateArgs & Args,int32 InvalidationPriority,bool bBuildWidgetName,bool bUseWidgetPathAsName)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565543)

<a id="sym-1565564"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 47 · prototype

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidated(const FSlateDebuggingInvalidateArgs & Args,int32 InvalidationPriority,bool bBuildWidgetName,bool bUseWidgetPathAsName)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565544)

<a id="sym-1565565"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidator

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 48 · prototype

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::ReplaceInvalidator(const FSlateDebuggingInvalidateArgs & Args,int32 InvalidationPriority,bool bBuildWidgetName,bool bUseWidgetPathAsName)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565545)

<a id="sym-1565566"></a>

## FConsoleSlateDebuggerInvalidate::FInvalidationInfo::UpdateInvalidationReason

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 49 · prototype

```
void FConsoleSlateDebuggerInvalidate::FInvalidationInfo::UpdateInvalidationReason(const FSlateDebuggingInvalidateArgs & Args,int32 InInvalidationPriority)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565546)

<a id="sym-1565567"></a>

## FConsoleSlateDebuggerInvalidate::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 70 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandleEnabled(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565537)

<a id="sym-1565568"></a>

## FConsoleSlateDebuggerInvalidate::HandledConfigChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 71 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandledConfigChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565538)

<a id="sym-1565569"></a>

## FConsoleSlateDebuggerInvalidate::HandleSetInvalidateWidgetReasonFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 72 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandleSetInvalidateWidgetReasonFilter(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565539)

<a id="sym-1565570"></a>

## FConsoleSlateDebuggerInvalidate::HandleSetInvalidateRootReasonFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 73 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandleSetInvalidateRootReasonFilter(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565540)

<a id="sym-1565571"></a>

## FConsoleSlateDebuggerInvalidate::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 75 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandleEndFrame()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565547)

<a id="sym-1565572"></a>

## FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 76 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandleWidgetInvalidated(const FSlateDebuggingInvalidateArgs & Args)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565548)

<a id="sym-1565573"></a>

## FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 77 · prototype

```
void FConsoleSlateDebuggerInvalidate::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565554)

<a id="sym-1565574"></a>

## FConsoleSlateDebuggerInvalidate::GetInvalidationPriority

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 79 · prototype

```
int32 FConsoleSlateDebuggerInvalidate::GetInvalidationPriority(EInvalidateWidgetReason InvalidationInfo,ESlateDebuggingInvalidateRootReason InvalidationRootReason) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565541)

<a id="sym-1565575"></a>

## FConsoleSlateDebuggerInvalidate::GetColor

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 80 · prototype

```
const FLinearColor & FConsoleSlateDebuggerInvalidate::GetColor(const FInvalidationInfo & InvalidationInfo) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565542)

<a id="sym-1565576"></a>

## FConsoleSlateDebuggerInvalidate::CleanFrameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 81 · prototype

```
void FConsoleSlateDebuggerInvalidate::CleanFrameList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565552)

<a id="sym-1565577"></a>

## FConsoleSlateDebuggerInvalidate::ProcessFrameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidate.h, строка 82 · prototype

```
void FConsoleSlateDebuggerInvalidate::ProcessFrameList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565553)

<a id="sym-1565578"></a>

## FConsoleSlateDebuggerInvalidationRoot::FConsoleSlateDebuggerInvalidationRoot

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 22 · function

```
FConsoleSlateDebuggerInvalidationRoot::FConsoleSlateDebuggerInvalidationRoot()
```

AST · строки 22–76

```
23 Инициализирует — : bEnabled(false) , bEnabledCVarValue(false) , bDisplayInvalidationRootList(true) , bUseWidgetPathAsName(false) , bShowLegend(false) , bShowQuad(true) , DrawSlowPathColor(FColorList::Red) , DrawFastPathColor(FColorList::Green) , DrawNoneColor(FColorList::Blue) , MaxNumberOfWidgetInList(20) , CacheDuration(2.0f) , StartCommand( TEXT("SlateDebugger.InvalidationRoot.Start"), TEXT("Start the Invalidation Root widget debug tool. It shows when Invalidation Roots are using the slow or the fast path."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidationRoot::StartDebugging)) , StopCommand( TEXT("SlateDebugger.InvalidationRoot.Stop"), TEXT("Stop the Invalidation Root widget debug tool."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidationRoot::StopDebugging)) , EnabledRefCVar( TEXT("SlateDebugger.InvalidationRoot.Enable") , bEnabledCVarValue , TEXT("Start/Stop the Invalidation Root widget debug tool. It shows when Invalidation Roots are using the slow or the fast path.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidationRoot::HandleEnabled)) , ToggleLegendCommand( TEXT("SlateDebugger.InvalidationRoot.ToggleLegend"), TEXT("Option to display the color legend."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidationRoot::ToggleLegend)) , ToogleWidgetsNameListCommand( TEXT("SlateDebugger.InvalidationRoot.ToggleWidgetNameList"), TEXT("Option to display the name of the Invalidation Root."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerInvalidationRoot::ToggleWidgetNameList))
57 Вызывает GConfig->GetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bDisplayInvalidationRootList"), bDisplayInvalidationRootList, *GEditorPerProjectIni)
58 Вызывает GConfig->GetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
59 Вызывает GConfig->GetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bShowLegend"), bShowLegend, *GEditorPerProjectIni)
60 Вызывает GConfig->GetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bShowQuad"), bShowQuad, *GEditorPerProjectIni)
61 Объявляет — FColor TmpColor;
62 Если (GConfig->GetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawSlowPathColor"), TmpColor, *GEditorPerProjectIni))
64   Записывает в DrawSlowPathColor значение TmpColor
66 Если (GConfig->GetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawFastPathColor"), TmpColor, *GEditorPerProjectIni))
68   Записывает в DrawFastPathColor значение TmpColor
70 Если (GConfig->GetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawNoneColor"), TmpColor, *GEditorPerProjectIni))
72   Записывает в DrawNoneColor значение TmpColor
74 Вызывает GConfig->GetInt(TEXT("SlateDebugger.InvalidationRoot"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
75 Вызывает GConfig->GetFloat(TEXT("SlateDebugger.InvalidationRoot"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
```

<a id="sym-1565579"></a>

## FConsoleSlateDebuggerInvalidationRoot::~FConsoleSlateDebuggerInvalidationRoot

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 78 · function

```
FConsoleSlateDebuggerInvalidationRoot::~FConsoleSlateDebuggerInvalidationRoot()
```

Передаёт управление StopDebugging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает StopDebugging()
```

<a id="sym-1565580"></a>

## FConsoleSlateDebuggerInvalidationRoot::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 83 · function

```
void FConsoleSlateDebuggerInvalidationRoot::SaveConfig()
```

AST · строки 83–96

```
85 Вызывает GConfig->SetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bDisplayInvalidationRootList"), bDisplayInvalidationRootList, *GEditorPerProjectIni)
86 Вызывает GConfig->SetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
87 Вызывает GConfig->SetBool(TEXT("SlateDebugger.InvalidationRoot"), TEXT("bShowQuad"), bShowQuad, *GEditorPerProjectIni)
88 Объявляет — FColor TmpColor = DrawSlowPathColor.ToFColor(true);
89 Вызывает GConfig->SetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawSlowPathColor"), TmpColor, *GEditorPerProjectIni)
90 Записывает в TmpColor значение DrawFastPathColor.ToFColor(true)
91 Вызывает GConfig->SetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawFastPathColor"), TmpColor, *GEditorPerProjectIni)
92 Записывает в TmpColor значение DrawNoneColor.ToFColor(true)
93 Вызывает GConfig->SetColor(TEXT("SlateDebugger.InvalidationRoot"), TEXT("DrawNoneColor"), TmpColor, *GEditorPerProjectIni)
94 Вызывает GConfig->SetInt(TEXT("SlateDebugger.InvalidationRoot"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
95 Вызывает GConfig->SetFloat(TEXT("SlateDebugger.InvalidationRoot"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
```

<a id="sym-1565581"></a>

## FConsoleSlateDebuggerInvalidationRoot::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 98 · function

```
void FConsoleSlateDebuggerInvalidationRoot::StartDebugging()
```

AST · строки 98–108

```
100 Если (!bEnabled)
102   Записывает в bEnabled значение true
103   Вызывает InvaliadatedRoots.Empty()
105   Вызывает FSlateDebugging::PaintDebugElements.AddRaw(this, &FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo)
107 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565582"></a>

## FConsoleSlateDebuggerInvalidationRoot::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 110 · function

```
void FConsoleSlateDebuggerInvalidationRoot::StopDebugging()
```

AST · строки 110–120

```
112 Если (bEnabled)
114   Вызывает FSlateDebugging::PaintDebugElements.RemoveAll(this)
116   Вызывает InvaliadatedRoots.Empty()
117   Записывает в bEnabled значение false
119 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565583"></a>

## FConsoleSlateDebuggerInvalidationRoot::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 122 · function

```
void FConsoleSlateDebuggerInvalidationRoot::HandleEnabled(IConsoleVariable * Variable)
```

AST · строки 122–132

```
124 Если (bEnabledCVarValue)
126   Вызывает StartDebugging()
128 Иначе
130   Вызывает StopDebugging()
```

<a id="sym-1565584"></a>

## FConsoleSlateDebuggerInvalidationRoot::ToggleLegend

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 134 · function

```
void FConsoleSlateDebuggerInvalidationRoot::ToggleLegend()
```

AST · строки 134–138

```
136 Записывает в bShowLegend значение !bShowLegend
137 Вызывает SaveConfig()
```

<a id="sym-1565585"></a>

## FConsoleSlateDebuggerInvalidationRoot::ToggleWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 140 · function

```
void FConsoleSlateDebuggerInvalidationRoot::ToggleWidgetNameList()
```

AST · строки 140–144

```
142 Записывает в bDisplayInvalidationRootList значение !bDisplayInvalidationRootList
143 Вызывает SaveConfig()
```

<a id="sym-1565586"></a>

## FConsoleSlateDebuggerInvalidationRoot::GetColor

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 146 · function

```
const FLinearColor & FConsoleSlateDebuggerInvalidationRoot::GetColor(ESlateInvalidationPaintType PaintType) const
```

Границы Ctags · строки 146–159

```
148 Выбор ветви — switch (PaintType)
150   Ветка ESlateInvalidationPaintType::None
151     Возвращает DrawNoneColor
152   Ветка ESlateInvalidationPaintType::Slow
153     Возвращает DrawSlowPathColor
154   Ветка ESlateInvalidationPaintType::Fast
155     Возвращает DrawFastPathColor
157 Вызывает check(false)
158 Возвращает FLinearColor::Black
```

<a id="sym-1565587"></a>

## FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 161 · function

```
void FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

AST · строки 161–320

```
163 Операция — ++InOutLayerId
165 Объявляет — const TMap<int32, FSlateInvalidationRoot*>& AllInvalidationRootInstance = GSlateInvalidationRootListInstance.GetInvalidationRoots();
166 Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId PaintWindow = FConsoleSlateDebuggerUtility::GetId(InOutDrawElements.GetPaintWindow());
167 Объявляет — const FSlateBrush* QuadBrush = FCoreStyle::Get().GetBrush(TEXT("FocusRectangle"));
168 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("SmallFont");
169 Записывает в FontInfo.OutlineSettings.OutlineSize значение 1
171 Объявляет — int32 NumberOfWidget = 0;
172 Записывает в CacheDuration значение FMath::Max(CacheDuration, 0.01f)
173 Объявляет — const double SlateApplicationCurrentTime = FSlateApplicationBase::Get().GetCurrentTime();
176 Объявляет — float TextElementY = 48.f;
177 Объявляет — auto MakeText = [&](const FString& Text, const FVector2f& Location, const FLinearColor& Color) { FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color); };
189 Если (bShowLegend)
205   Вызывает MakeText(TEXT("Slow Path"), FVector2f(10.f, 10.f+0.f), DrawSlowPathColor)
206   Вызывает MakeText(TEXT("Fast Path"), FVector2f(10.f, 10.f+12.f), DrawFastPathColor)
207   Вызывает MakeText(TEXT("No Paint occurred"), FVector2f(10.f, 10.f+24.f), DrawNoneColor)
208   Обновляет TextElementY операцией += с 36.f
211 Перебор — for (const auto& Itt : AllInvalidationRootInstance)
214   Если (!Itt.Value->GetInvalidationRootWidget()->Advanced_IsInvalidationRoot())
216     Переходит к следующей итерации — continue;
219   Объявляет — const ESlateInvalidationPaintType LastPaintType = Itt.Value->GetLastPaintType();
220   Объявляет — FConsoleSlateDebuggerUtility::TSWindowId WindowId = FConsoleSlateDebuggerUtility::InvalidWindowId;
222   Объявляет — FInvalidatedInfo* FoundInvalidationInfo = InvaliadatedRoots.Find(Itt.Key);
223   Если (FoundInvalidationInfo)
225     Записывает в WindowId значение FoundInvalidationInfo->WindowId
227   Иначе
230     Записывает в WindowId значение FConsoleSlateDebuggerUtility::FindWindowId(Itt.Value->GetInvalidationRootWidget())
231     Если (WindowId != FConsoleSlateDebuggerUtility::InvalidWindowId)
233       Объявляет — FInvalidatedInfo Info;
234       Записывает в Info.WindowId значение WindowId
235       Записывает в Info.PaintType значение LastPaintType
236       Записывает в Info.FlashingSeconds значение 0.0
237       Вызывает InvaliadatedRoots.Add(Itt.Key, Info)
242   Если (WindowId == PaintWindow)
244     Объявляет — FLinearColor DrawColor = GetColor(LastPaintType);
245     Объявляет — float LerpValue = 1.0f;
247     Объявляет — FInvalidatedInfo& FoundInvalidationInfo = InvaliadatedRoots[Itt.Key];
249     Если (LastPaintType != FoundInvalidationInfo.PaintType)
251       Если (LastPaintType == ESlateInvalidationPaintType::Slow || LastPaintType == ESlateInvalidationPaintType::Fast)
253         Если (FoundInvalidationInfo.PaintType != ESlateInvalidationPaintType::Slow)
255           Записывает в FoundInvalidationInfo.FlashingSeconds значение SlateApplicationCurrentTime
256           Записывает в FoundInvalidationInfo.FlashingColor значение DrawColor
260     Записывает в FoundInvalidationInfo.PaintType значение LastPaintType
262     Объявляет — const float DeltaTime = (float)(SlateApplicationCurrentTime - FoundInvalidationInfo.FlashingSeconds);
263     Объявляет — const bool bLearp = DeltaTime <= CacheDuration;
264     Если (bLearp)
266       Записывает в DrawColor значение FoundInvalidationInfo.FlashingColor
267       Записывает в LerpValue значение FMath::Clamp(DeltaTime / CacheDuration, 0.1f, 1.0f)
270     Объявляет — const SWidget* Widget = Itt.Value->GetInvalidationRootWidget();
271     Объявляет — const FGeometry& AllottedGeometry = Widget->GetPersistentState().AllottedGeometry;
272     Объявляет — const FGeometry Geometry = FGeometry::MakeRoot(AllottedGeometry.GetAbsoluteSize(), FSlateLayoutTransform(1.f, AllottedGeometry.GetAbsolutePosition()));
273     Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
274     Объявляет — const FLinearColor ColorWithOpacity = DrawColor.CopyWithNewOpacity(FMath::InterpExpoOut(1.0f, 0.2f, LerpValue));
276     Если (bShowQuad)
278       Вызывает FSlateDrawElement::MakeDebugQuad( InOutDrawElements, InOutLayerId, PaintGeometry, ColorWithOpacity)
285     Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, PaintGeometry, QuadBrush, ESlateDrawEffect::None, ColorWithOpacity)
293     Объявляет — FString WidgetId = FString::Printf(TEXT("Id:('%d')"), Itt.Key);
294     Вызывает FSlateDrawElement::MakeText( InOutDrawElements, InOutLayerId, PaintGeometry, *WidgetId, FontInfo, ESlateDrawEffect::None, DrawColor)
303     Если (bDisplayInvalidationRootList)
305       Если (NumberOfWidget < MaxNumberOfWidgetInList)
307         Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("Id:('%d') - %s"), Itt.Key, *FReflectionMetaData::GetWidgetDebugInfo(Widget));
308         Вызывает MakeText(WidgetDisplayName, FVector2f(0.f, (12.f * NumberOfWidget) + TextElementY), DrawColor)
311     Операция — ++NumberOfWidget
315 Если (bDisplayInvalidationRootList && NumberOfWidget == MaxNumberOfWidgetInList)
317   Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("   %d more invalidation root"), NumberOfWidget - MaxNumberOfWidgetInList);
318   Вызывает MakeText(WidgetDisplayName, FVector2f(0.f, (12.f * NumberOfWidget) + TextElementY), FLinearColor::White)
```

<a id="sym-1565588"></a>

## FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo::__anon3f1b7a560102

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.cpp, строка 178 · function

```
FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo::__anon3f1b7a560102(const FString& Text, const FVector2f& Location, const FLinearColor& Color)
```

Лямбда AST · строки 178–187

```
177 Захват лямбды — [&]
179 Вызывает FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color)
```

<a id="sym-1565589"></a>

## FConsoleSlateDebuggerInvalidationRoot::FConsoleSlateDebuggerInvalidationRoot

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 32 · prototype

```
FConsoleSlateDebuggerInvalidationRoot::FConsoleSlateDebuggerInvalidationRoot()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565578)

<a id="sym-1565590"></a>

## FConsoleSlateDebuggerInvalidationRoot::~FConsoleSlateDebuggerInvalidationRoot

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 33 · prototype

```
FConsoleSlateDebuggerInvalidationRoot::~FConsoleSlateDebuggerInvalidationRoot()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565579)

<a id="sym-1565591"></a>

## FConsoleSlateDebuggerInvalidationRoot::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 35 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::StartDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565581)

<a id="sym-1565592"></a>

## FConsoleSlateDebuggerInvalidationRoot::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 36 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::StopDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565582)

<a id="sym-1565593"></a>

## FConsoleSlateDebuggerInvalidationRoot::IsEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 37 · function

```
bool FConsoleSlateDebuggerInvalidationRoot::IsEnabled() const
```

AST · строки 37–37

```
37 Возвращает bEnabled
```

<a id="sym-1565594"></a>

## FConsoleSlateDebuggerInvalidationRoot::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 39 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::SaveConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565580)

<a id="sym-1565595"></a>

## FConsoleSlateDebuggerInvalidationRoot::ToggleLegend

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 42 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::ToggleLegend()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565584)

<a id="sym-1565596"></a>

## FConsoleSlateDebuggerInvalidationRoot::ToggleWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 43 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::ToggleWidgetNameList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565585)

<a id="sym-1565597"></a>

## FConsoleSlateDebuggerInvalidationRoot::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 44 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::HandleEnabled(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565583)

<a id="sym-1565598"></a>

## FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 45 · prototype

```
void FConsoleSlateDebuggerInvalidationRoot::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565587)

<a id="sym-1565599"></a>

## FConsoleSlateDebuggerInvalidationRoot::GetColor

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerInvalidationRoot.h, строка 47 · prototype

```
const FLinearColor & FConsoleSlateDebuggerInvalidationRoot::GetColor(ESlateInvalidationPaintType PaintType) const
```

[Разбор связанной реализации](symbols-1566.md#sym-1565586)

<a id="sym-1565600"></a>

## FConsoleSlateDebuggerPaint::FConsoleSlateDebuggerPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 15 · function

```
FConsoleSlateDebuggerPaint::FConsoleSlateDebuggerPaint()
```

AST · строки 15–80

```
16 Инициализирует — : FConsoleSlateDebuggerPassBase() , bLogWarningIfWidgetIsPaintedMoreThanOnce(true) , EnabledRefCVar( TEXT("SlateDebugger.Paint.Enable") , bEnabled , TEXT("Start/Stop the painted widget debug tool. It shows when widgets are painted.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::HandleEnabled)) , ShowPaintWidgetCommand( TEXT("SlateDebugger.Paint.Start") , TEXT("Start the painted widget debug tool. Use to show widget that have been painted this frame.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::StartDebugging)) , HidePaintWidgetCommand( TEXT("SlateDebugger.Paint.Stop") , TEXT("Stop the painted widget debug tool.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::StopDebugging)) , LogPaintedWidgetOnceCommand( TEXT("SlateDebugger.Paint.LogOnce") , TEXT("Log the names of all widgets that were painted during the last update.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::HandleLogOnce)) , EnableWidgetsNameListRefCVar( TEXT("SlateDebugger.Paint.EnableWidgetNameList") , bDisplayWidgetsNameList , TEXT("Start/Stop displaying the name of the widgets that have been painted.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::SaveConfigOnVariableChanged)) , ToggleWidgetsNameListCommand( TEXT("SlateDebugger.Paint.ToggleWidgetNameList") , TEXT("Option displaying the name of the widgets that have been painted.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::HandleToggleWidgetNameList)) , MaxNumberOfWidgetInListRefCVar( TEXT("SlateDebugger.Paint.MaxNumberOfWidgetDisplayedInList") , MaxNumberOfWidgetInList , TEXT("The max number of widgets that will be displayed when DisplayWidgetNameList is active.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::SaveConfigOnVariableChanged)) , LogWarningIfWidgetIsPaintedMoreThanOnceRefCVar( TEXT("SlateDebugger.Paint.LogWarningIfWidgetIsPaintedMoreThanOnce") , bLogWarningIfWidgetIsPaintedMoreThanOnce , TEXT("Option to log a warning if a widget is painted more than once in a single frame.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::SaveConfigOnVariableChanged)) , OnlyProjectContentRefCVar( TEXT("SlateDebugger.Paint.OnlyProjectContent") , bDebugProjectContentOnly , TEXT("Only debug the project's contents (exclude editor, chrome, diagnostic output)") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::RebuildWidgetListOnVariableChanged)) , OnlyGameWindowDepCVar( TEXT("SlateDebugger.Paint.OnlyGameWindow"), TEXT("SlateDebugger.Paint.OnlyProjectContent"), TEXT("5.8"), EShadowCVarBehavior::Warn) , OnlyInvalidationRootRefCVar( TEXT("SlateDebugger.Paint.OnlyInvalidationRoot") , bInvalidationRootOnly , TEXT("Option to only debug widgets within an Invalidation Root") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::RebuildWidgetListOnVariableChanged)) , DrawBorderEnabledRefCVar( TEXT("SlateDebugger.Paint.DrawBorder") , bDrawBorder , TEXT("Draw a border around the widgets being painted") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::SaveConfigOnVariableChanged)) , DrawFillEnabledRefCVar( TEXT("SlateDebugger.Paint.DrawFill") , bDrawBox , TEXT("Fill the widgets being painted") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPaint::SaveConfigOnVariableChanged))
79 Пустое тело функции.
```

<a id="sym-1565601"></a>

## FConsoleSlateDebuggerPaint::~FConsoleSlateDebuggerPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 82 · function

```
FConsoleSlateDebuggerPaint::~FConsoleSlateDebuggerPaint()
```

Передаёт управление StopDebugging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–86

```
85 Вызывает StopDebugging()
```

<a id="sym-1565602"></a>

## FConsoleSlateDebuggerPaint::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 88 · function

```
void FConsoleSlateDebuggerPaint::LoadConfig()
```

AST · строки 88–100

```
90 Вызывает FConsoleSlateDebuggerPassBase::LoadConfig()
92 Объявляет — const FString Section = *GetConfigSection();
93 Вызывает GConfig->GetBool(*Section, TEXT("bLogWarningIfWidgetIsPaintedMoreThanOnce"), bLogWarningIfWidgetIsPaintedMoreThanOnce, *GEditorPerProjectIni)
95 Вызывает OnlyProjectContentRefCVar->Set(bDebugProjectContentOnly, ECVF_SetByProjectSetting)
96 Вызывает OnlyInvalidationRootRefCVar->Set(bInvalidationRootOnly, ECVF_SetByProjectSetting)
97 Вызывает EnableWidgetsNameListRefCVar->Set(bDisplayWidgetsNameList, ECVF_SetByProjectSetting)
98 Вызывает DrawFillEnabledRefCVar->Set(bDrawBox, ECVF_SetByProjectSetting)
99 Вызывает DrawBorderEnabledRefCVar->Set(bDrawBorder, ECVF_SetByProjectSetting)
```

<a id="sym-1565603"></a>

## FConsoleSlateDebuggerPaint::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 102 · function

```
void FConsoleSlateDebuggerPaint::SaveConfig()
```

AST · строки 102–108

```
104 Вызывает FConsoleSlateDebuggerPassBase::SaveConfig()
106 Объявляет — const FString Section = *GetConfigSection();
107 Вызывает GConfig->SetBool(*Section, TEXT("bLogWarningIfWidgetIsPaintedMoreThanOnce"), bLogWarningIfWidgetIsPaintedMoreThanOnce, *GEditorPerProjectIni)
```

<a id="sym-1565604"></a>

## FConsoleSlateDebuggerPaint::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 110 · function

```
void FConsoleSlateDebuggerPaint::StartDebugging_Internal()
```

AST · строки 110–115

```
112 Вызывает FConsoleSlateDebuggerPassBase::StartDebugging_Internal()
114 Вызывает FSlateDebugging::EndWidgetPaint.AddRaw(this, &FConsoleSlateDebuggerPaint::HandleEndWidgetPaint)
```

<a id="sym-1565605"></a>

## FConsoleSlateDebuggerPaint::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 117 · function

```
void FConsoleSlateDebuggerPaint::StopDebugging_Internal()
```

AST · строки 117–122

```
119 Вызывает FSlateDebugging::EndWidgetPaint.RemoveAll(this)
121 Вызывает FConsoleSlateDebuggerPassBase::StopDebugging_Internal()
```

<a id="sym-1565606"></a>

## FConsoleSlateDebuggerPaint::AddUpdatedWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 124 · function

```
void FConsoleSlateDebuggerPaint::AddUpdatedWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,bool bIncrementUpdateCount)
```

AST · строки 124–137

```
126 Объявляет — FWidgetInfo& WidgetInfo = AddUpdatedWidget_Internal(Widget, WindowId, Widget.Debug_GetLastPaintFrame());
128 Если (bLogWarningIfWidgetIsPaintedMoreThanOnce && WidgetInfo.UpdateCount != 0)
130   Вызывает UE_LOGF(LogSlateDebugger, Warning, "'%ls' got painted more than once on frame %u.", *(WidgetInfo.WidgetName), GFrameNumber)
133 Если (bIncrementUpdateCount)
135   Операция — ++WidgetInfo.UpdateCount
```

<a id="sym-1565607"></a>

## FConsoleSlateDebuggerPaint::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.cpp, строка 139 · function

```
void FConsoleSlateDebuggerPaint::HandleEndWidgetPaint(const SWidget * Widget,const FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 139–148

```
141 Если (bDebugProjectContentOnly && !Widget->IsProjectContent())
143   Завершает вызов без значения
146 Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId WindowId = FConsoleSlateDebuggerUtility::GetId(OutDrawElements.GetPaintWindow());
147 Вызывает AddUpdatedWidget(*Widget, WindowId)
```

<a id="sym-1565608"></a>

## FConsoleSlateDebuggerPaint::FConsoleSlateDebuggerPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 26 · prototype

```
FConsoleSlateDebuggerPaint::FConsoleSlateDebuggerPaint()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565600)

<a id="sym-1565609"></a>

## FConsoleSlateDebuggerPaint::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 29 · prototype

```
void FConsoleSlateDebuggerPaint::LoadConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565602)

<a id="sym-1565610"></a>

## FConsoleSlateDebuggerPaint::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 30 · prototype

```
void FConsoleSlateDebuggerPaint::SaveConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565603)

<a id="sym-1565611"></a>

## FConsoleSlateDebuggerPaint::GetConfigSection

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 33 · function

```
FString FConsoleSlateDebuggerPaint::GetConfigSection() const
```

Возвращает результат TEXT с аргументами "SlateDebugger.Paint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("SlateDebugger.Paint")
```

<a id="sym-1565612"></a>

## FConsoleSlateDebuggerPaint::GetNumberOfWidgetsUpdatedLogString

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 34 · function

```
FString FConsoleSlateDebuggerPaint::GetNumberOfWidgetsUpdatedLogString(uint32 NumberOfWidgetsUpdatedThisFrame) const
```

AST · строки 34–37

```
36 Возвращает FString::Printf(TEXT("%d widgets painted"), NumberOfWidgetsUpdatedThisFrame)
```

<a id="sym-1565613"></a>

## FConsoleSlateDebuggerPaint::GetEnabledCVar

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 38 · function

```
FAutoConsoleVariableRef & FConsoleSlateDebuggerPaint::GetEnabledCVar()
```

Границы Ctags · строки 38–38

```
38 Возвращает EnabledRefCVar
```

<a id="sym-1565614"></a>

## FConsoleSlateDebuggerPaint::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 39 · prototype

```
void FConsoleSlateDebuggerPaint::StartDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565604)

<a id="sym-1565615"></a>

## FConsoleSlateDebuggerPaint::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 40 · prototype

```
void FConsoleSlateDebuggerPaint::StopDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565605)

<a id="sym-1565616"></a>

## FConsoleSlateDebuggerPaint::AddUpdatedWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 42 · prototype

```
void FConsoleSlateDebuggerPaint::AddUpdatedWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,bool bIncrementUpdateCount=true)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565606)

<a id="sym-1565617"></a>

## FConsoleSlateDebuggerPaint::HandleEndWidgetPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPaint.h, строка 45 · prototype

```
void FConsoleSlateDebuggerPaint::HandleEndWidgetPaint(const SWidget * Widget,const FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565607)

<a id="sym-1565618"></a>

## FConsoleSlateDebuggerPassBase::FConsoleSlateDebuggerPassBase

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 17 · function

```
FConsoleSlateDebuggerPassBase::FConsoleSlateDebuggerPassBase()
```

AST · строки 17–33

```
18 Инициализирует — : bEnabled(false) , bDisplayWidgetsNameList(false) , bUseWidgetPathAsName(false) , bDrawBox(false) , bDrawBorder(true) , bLogWidgetName(false) , bLogWidgetNameOnce(false) , bDebugProjectContentOnly(true) , bInvalidationRootOnly(false) , MostRecentColor(0.75f, 0.0f, 0.0f, 0.02f) , LeastRecentColor(0.0f, 0.75f, 0.0f, 0.5f) , DrawWidgetNameColor(FColorList::SpicyPink) , MaxNumberOfWidgetInList(20) , FadeDuration(2.0f)
32 Пустое тело функции.
```

<a id="sym-1565619"></a>

## FConsoleSlateDebuggerPassBase::~FConsoleSlateDebuggerPassBase

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 35 · function

```
FConsoleSlateDebuggerPassBase::~FConsoleSlateDebuggerPassBase()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1565620"></a>

## FConsoleSlateDebuggerPassBase::GetWidgets

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 39 · function

```
const FConsoleSlateDebuggerPassBase::TUpdatedWidgetMap & FConsoleSlateDebuggerPassBase::GetWidgets()
```

Границы Ctags · строки 39–42

```
41 Возвращает Widgets
```

<a id="sym-1565621"></a>

## FConsoleSlateDebuggerPassBase::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 44 · function

```
void FConsoleSlateDebuggerPassBase::LoadConfig()
```

AST · строки 44–77

```
46 Объявляет — const FString Section = *GetConfigSection();
49 Объявляет — FString Text;
50 Если (GConfig->GetString(*Section, TEXT("bDebugGameWindowOnly"), Text, *GEditorPerProjectIni))
52   Записывает в bDebugProjectContentOnly значение FCString::ToBool(*Text)
55 Вызывает GConfig->GetBool(*Section, TEXT("bDebugProjectContentOnly"), bDebugProjectContentOnly, *GEditorPerProjectIni)
56 Вызывает GConfig->GetBool(*Section, TEXT("bInvalidationRootOnly"), bInvalidationRootOnly, *GEditorPerProjectIni)
57 Вызывает GConfig->GetBool(*Section, TEXT("bDisplayWidgetsNameList"), bDisplayWidgetsNameList, *GEditorPerProjectIni)
58 Вызывает GConfig->GetBool(*Section, TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
59 Вызывает GConfig->GetBool(*Section, TEXT("bDrawBox"), bDrawBox, *GEditorPerProjectIni)
60 Вызывает GConfig->GetBool(*Section, TEXT("bDrawBorder"), bDrawBorder, *GEditorPerProjectIni)
61 Вызывает GConfig->GetBool(*Section, TEXT("bLogWidgetName"), bLogWidgetName, *GEditorPerProjectIni)
62 Объявляет — FColor TmpColor;
63 Если (GConfig->GetColor(*Section, TEXT("MostRecentPaintColor"), TmpColor, *GEditorPerProjectIni))
65   Записывает в MostRecentColor значение TmpColor
67 Если (GConfig->GetColor(*Section, TEXT("LeastRecentPaintColor"), TmpColor, *GEditorPerProjectIni))
69   Записывает в LeastRecentColor значение TmpColor
71 Если (GConfig->GetColor(*Section, TEXT("DrawWidgetNameColor"), TmpColor, *GEditorPerProjectIni))
73   Записывает в DrawWidgetNameColor значение TmpColor
75 Вызывает GConfig->GetInt(*Section, TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
76 Вызывает GConfig->GetFloat(*Section, TEXT("FadeDuration"), FadeDuration, *GEditorPerProjectIni)
```

<a id="sym-1565622"></a>

## FConsoleSlateDebuggerPassBase::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 79 · function

```
void FConsoleSlateDebuggerPassBase::SaveConfig()
```

AST · строки 79–98

```
81 Объявляет — const FString Section = *GetConfigSection();
82 Вызывает GConfig->SetBool(*Section, TEXT("bDebugProjectContentOnly"), bDebugProjectContentOnly, *GEditorPerProjectIni)
83 Вызывает GConfig->RemoveKeyFromSection(*Section, TEXT("bDebugGameWindowOnly"), *GEditorPerProjectIni)
84 Вызывает GConfig->SetBool(*Section, TEXT("bInvalidationRootOnly"), bInvalidationRootOnly, *GEditorPerProjectIni)
85 Вызывает GConfig->SetBool(*Section, TEXT("bDisplayWidgetsNameList"), bDisplayWidgetsNameList, *GEditorPerProjectIni)
86 Вызывает GConfig->SetBool(*Section, TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
87 Вызывает GConfig->SetBool(*Section, TEXT("bDrawBox"), bDrawBox, *GEditorPerProjectIni)
88 Вызывает GConfig->SetBool(*Section, TEXT("bDrawBorder"), bDrawBorder, *GEditorPerProjectIni)
89 Вызывает GConfig->SetBool(*Section, TEXT("bLogWidgetName"), bLogWidgetName, *GEditorPerProjectIni)
90 Объявляет — FColor TmpColor = MostRecentColor.ToFColor(true);
91 Вызывает GConfig->SetColor(*Section, TEXT("MostRecentPaintColor"), TmpColor, *GEditorPerProjectIni)
92 Записывает в TmpColor значение LeastRecentColor.ToFColor(true)
93 Вызывает GConfig->SetColor(*Section, TEXT("LeastRecentPaintColor"), TmpColor, *GEditorPerProjectIni)
94 Записывает в TmpColor значение DrawWidgetNameColor.ToFColor(true)
95 Вызывает GConfig->SetColor(*Section, TEXT("DrawWidgetNameColor"), TmpColor, *GEditorPerProjectIni)
96 Вызывает GConfig->SetInt(*Section, TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
97 Вызывает GConfig->SetFloat(*Section, TEXT("FadeDuration"), FadeDuration, *GEditorPerProjectIni)
```

<a id="sym-1565623"></a>

## FConsoleSlateDebuggerPassBase::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 100 · function

```
void FConsoleSlateDebuggerPassBase::StartDebugging()
```

AST · строки 100–107

```
102 Если (!bEnabled)
105   Вызывает GetEnabledCVar()->Set(true, EConsoleVariableFlags::ECVF_SetByCode)
```

<a id="sym-1565624"></a>

## FConsoleSlateDebuggerPassBase::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 109 · function

```
void FConsoleSlateDebuggerPassBase::StopDebugging()
```

AST · строки 109–116

```
111 Если (bEnabled)
114   Вызывает GetEnabledCVar()->Set(false, EConsoleVariableFlags::ECVF_SetByCode)
```

<a id="sym-1565625"></a>

## FConsoleSlateDebuggerPassBase::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 118 · function

```
void FConsoleSlateDebuggerPassBase::HandleEnabled(IConsoleVariable * Variable)
```

AST · строки 118–129

```
121 Если (bEnabled)
123   Вызывает StartDebugging_Internal()
125 Иначе
127   Вызывает StopDebugging_Internal()
```

<a id="sym-1565626"></a>

## FConsoleSlateDebuggerPassBase::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 131 · function

```
void FConsoleSlateDebuggerPassBase::StartDebugging_Internal()
```

AST · строки 131–140

```
133 Записывает в bEnabled значение true
134 Вызывает Widgets.Empty()
136 Вызывает BuildInitialWidgetList()
138 Вызывает FSlateDebugging::PaintDebugElements.AddRaw(this, &FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo)
139 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConsoleSlateDebuggerPassBase::HandleEndFrame)
```

<a id="sym-1565627"></a>

## FConsoleSlateDebuggerPassBase::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 142 · function

```
void FConsoleSlateDebuggerPassBase::StopDebugging_Internal()
```

AST · строки 142–149

```
144 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
145 Вызывает FSlateDebugging::PaintDebugElements.RemoveAll(this)
147 Вызывает Widgets.Empty()
148 Записывает в bEnabled значение false
```

<a id="sym-1565628"></a>

## FConsoleSlateDebuggerPassBase::HandleLogOnce

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 151 · function

```
void FConsoleSlateDebuggerPassBase::HandleLogOnce()
```

Выполняет присваивание bLogWidgetNameOnce из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в bLogWidgetNameOnce значение true
```

<a id="sym-1565629"></a>

## FConsoleSlateDebuggerPassBase::SaveConfigOnVariableChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 156 · function

```
void FConsoleSlateDebuggerPassBase::SaveConfigOnVariableChanged(IConsoleVariable * Variable)
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает SaveConfig()
```

<a id="sym-1565630"></a>

## FConsoleSlateDebuggerPassBase::RebuildWidgetListOnVariableChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 161 · function

```
void FConsoleSlateDebuggerPassBase::RebuildWidgetListOnVariableChanged(IConsoleVariable * Variable)
```

AST · строки 161–170

```
163 Вызывает SaveConfig()
164 Если (bEnabled)
167   Вызывает Widgets.Empty()
168   Вызывает BuildInitialWidgetList()
```

<a id="sym-1565631"></a>

## FConsoleSlateDebuggerPassBase::HandleToggleWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 172 · function

```
void FConsoleSlateDebuggerPassBase::HandleToggleWidgetNameList()
```

AST · строки 172–176

```
174 Записывает в bDisplayWidgetsNameList значение !bDisplayWidgetsNameList
175 Вызывает SaveConfig()
```

<a id="sym-1565632"></a>

## FConsoleSlateDebuggerPassBase::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 178 · function

```
void FConsoleSlateDebuggerPassBase::HandleEndFrame()
```

AST · строки 178–191

```
180 Цикл — for (TUpdatedWidgetMap::TIterator It(Widgets); It; ++It)
182   Если (!It.Value().Widget.IsValid())
184     Вызывает It.RemoveCurrent()
186   Иначе
188     Записывает в It.Value().UpdateCount значение 0
```

<a id="sym-1565633"></a>

## FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 193 · function

```
void FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

AST · строки 193–313

```
195 Операция — ++InOutLayerId
197 Объявляет — FConsoleSlateDebuggerUtility::TSWindowId PaintWindow = FConsoleSlateDebuggerUtility::GetId(InOutDrawElements.GetPaintWindow());
199 Объявляет — uint32 NumberOfWidgetsUpdatedThisFrame = 0;
200 Объявляет — uint32 NumberOfWidgetsLoggedThisFrame = 0;
201 Объявляет — const float TextElementY = 36.f;
202 Объявляет — const FSlateBrush* BoxBrush = FCoreStyle::Get().GetBrush("WhiteBrush");
203 Объявляет — const FSlateBrush* QuadBrush = FCoreStyle::Get().GetBrush("Border");
204 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("SmallFont");
205 Записывает в FontInfo.OutlineSettings.OutlineSize значение 1
207 Записывает в FadeDuration значение FMath::Max(FadeDuration, 0.01f)
208 Объявляет — const double SlateApplicationCurrentTime = FSlateApplicationBase::Get().GetCurrentTime();
210 Объявляет — auto MakeText = [&](const FString& Text, const FVector2f& Location, const FLinearColor& Color) { FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color ); };
223 Перебор — for (TPair<FConsoleSlateDebuggerUtility::TSWidgetId, FWidgetInfo>& Pair : Widgets)
225   Объявляет — FWidgetInfo& WidgetInfo = Pair.Value;
226   Если (WidgetInfo.Window != PaintWindow)
228     Переходит к следующей итерации — continue;
231   Если (bInvalidationRootOnly & !WidgetInfo.bInInvalidationRoot)
233     Переходит к следующей итерации — continue;
236   Если (TSharedPtr<const SWidget> Widget = WidgetInfo.Widget.Pin())
239     Если ( (Widget->GetProxyHandle().IsValid(Widget.Get()) && !Widget->GetProxyHandle().GetWidgetVisibility(Widget.Get()).IsVisible()) || !FSlateApplicationBase::Get().FindWidgetWindow(Widget.ToSharedRef()))
242       Переходит к следующей итерации — continue;
245     Записывает в WidgetInfo.PaintLocation значение Widget->GetPersistentState().AllottedGeometry.GetAbsolutePosition()
246     Записывает в WidgetInfo.PaintSize значение Widget->GetPersistentState().AllottedGeometry.GetAbsoluteSize()
249   Если (WidgetInfo.LastUpdatedFrame == GFrameNumber)
251     Операция — ++NumberOfWidgetsUpdatedThisFrame
252     Если (bLogWidgetNameOnce)
254       Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *WidgetInfo.WidgetName)
259   Объявляет — const float LerpValue = FMath::Clamp((float)(SlateApplicationCurrentTime - WidgetInfo.LastUpdatedTime) / FadeDuration, 0.0f, 1.0f);
260   Объявляет — const FLinearColor FinalColor = FMath::Lerp(MostRecentColor, LeastRecentColor, LerpValue);
261   Объявляет — const FGeometry Geometry = FGeometry::MakeRoot(WidgetInfo.PaintSize, FSlateLayoutTransform(1.f, WidgetInfo.PaintLocation));
262   Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
264   Если (bDrawBox)
266     Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, PaintGeometry, BoxBrush, ESlateDrawEffect::None, FinalColor )
276   Если (bDrawBorder)
278     Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, PaintGeometry, QuadBrush, ESlateDrawEffect::None, FinalColor.CopyWithNewOpacity(1.0f) )
288   Если (bDisplayWidgetsNameList && LerpValue < 1.0f)
290     Если (NumberOfWidgetsLoggedThisFrame < (uint32)MaxNumberOfWidgetInList)
292       Объявляет — const FString LoggedName = WidgetInfo.LastUpdatedFrame == GFrameNumber ? // Show differently a widget that was updated on a previous frame WidgetInfo.WidgetName : FString::Printf(TEXT("%s ( %3d frames ago )"), *WidgetInfo.WidgetName, GFrameNumber - WidgetInfo.LastUpdatedFrame);
296       Вызывает MakeText(LoggedName, FVector2f(0.f, (12.f * NumberOfWidgetsLoggedThisFrame) + TextElementY), DrawWidgetNameColor)
297       Операция — ++NumberOfWidgetsLoggedThisFrame
301 Записывает в bLogWidgetNameOnce значение false
304 Объявляет — FString NumberOfWidgetsDrawn = GetNumberOfWidgetsUpdatedLogString(NumberOfWidgetsUpdatedThisFrame);
305 Вызывает MakeText(NumberOfWidgetsDrawn, WidgetLogLocation, DrawWidgetNameColor)
308 Если (bDisplayWidgetsNameList && NumberOfWidgetsUpdatedThisFrame > (uint32)MaxNumberOfWidgetInList)
310   Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("   %d more widgets"), NumberOfWidgetsUpdatedThisFrame - MaxNumberOfWidgetInList);
311   Вызывает MakeText(WidgetDisplayName, FVector2f(0.f, (12.f * NumberOfWidgetsLoggedThisFrame) + TextElementY), FLinearColor::White)
```

<a id="sym-1565634"></a>

## FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo::__anonc13308820102

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 211 · function

```
FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo::__anonc13308820102(const FString& Text, const FVector2f& Location, const FLinearColor& Color)
```

Лямбда AST · строки 211–221

```
210 Захват лямбды — [&]
212 Вызывает FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color )
```

<a id="sym-1565635"></a>

## FConsoleSlateDebuggerPassBase::BuildInitialWidgetList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 315 · function

```
void FConsoleSlateDebuggerPassBase::BuildInitialWidgetList()
```

AST · строки 315–330

```
318 Объявляет — TGuardValue LogWidgetNameGuard(bLogWidgetName, false);
320 Объявляет — TArray<TSharedRef<SWindow>> SlateWindows = FSlateApplicationBase::Get().GetTopLevelWindows();
321 Цикл — for (TArray<TSharedRef<SWindow>>::TIterator It(SlateWindows); It; ++It)
323   Объявляет — const TSharedRef<SWindow>& Window = *It;
325   Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId WindowId = FConsoleSlateDebuggerUtility::GetId(*Window);
326   Вызывает AddInitialVisibleWidget(*StaticCastSharedRef<SWidget>(Window), WindowId)
328   Вызывает SlateWindows.Append(Window->GetChildWindows())
```

<a id="sym-1565636"></a>

## FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 332 · function

```
void FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId)
```

AST · строки 332–353

```
334 Если (!Widget.GetVisibility().IsVisible() || Widget.Debug_GetLastPaintFrame() == 0)
336   Завершает вызов без значения
339 Если (!(bDebugProjectContentOnly && !Widget.IsProjectContent()))
341   Объявляет — constexpr bool bIncrementUpdateCount = false;
342   Вызывает AddUpdatedWidget(Widget, WindowId, bIncrementUpdateCount)
345 Объявляет — const FChildren* Children = const_cast<SWidget&>(Widget).Debug_GetChildrenForReflector();
346 Если (ensure(Children))
348   Вызывает Children->ForEachWidget([&](const SWidget& ChildWidget) { AddInitialVisibleWidget(ChildWidget, WindowId); })
```

<a id="sym-1565637"></a>

## FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget::__anonc13308820202

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 349 · function

```
FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget::__anonc13308820202(const SWidget& ChildWidget)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [&]
350 Вызывает AddInitialVisibleWidget(ChildWidget, WindowId)
```

<a id="sym-1565638"></a>

## FConsoleSlateDebuggerPassBase::AddUpdatedWidget_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.cpp, строка 355 · function

```
FConsoleSlateDebuggerPassBase::FWidgetInfo & FConsoleSlateDebuggerPassBase::AddUpdatedWidget_Internal(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,uint32 LastUpdatedFrame)
```

Границы Ctags · строки 355–403

```
360 Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Widget);
362 Объявляет — FWidgetInfo* FoundItem = Widgets.Find(WidgetId);
363 Если (FoundItem == nullptr)
365   Записывает в FoundItem значение &Widgets.Add(WidgetId)
366   Записывает в FoundItem->UpdateCount значение 0
367   Записывает в FoundItem->Window значение WindowId
368   Записывает в FoundItem->WidgetName значение bUseWidgetPathAsName ? FReflectionMetaData::GetWidgetPath(Widget) : FReflectionMetaData::GetWidgetDebugInfo(Widget)
370 Иначе
370   Если (FoundItem->Window != WindowId)
372     Вызывает UE_LOGF(LogSlateDebugger, Log, "The WindowId of this widget '%ls' has changed since the last time it was seen.", *FoundItem->WidgetName)
373     Записывает в FoundItem->Window значение WindowId
376 Если (bLogWidgetName)
378   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", *(FoundItem->WidgetName))
381 Записывает в FoundItem->Widget значение Widget.AsWeak()
382 Записывает в FoundItem->PaintLocation значение Widget.GetPersistentState().AllottedGeometry.GetAbsolutePosition()
383 Записывает в FoundItem->PaintSize значение Widget.GetPersistentState().AllottedGeometry.GetAbsoluteSize()
384 Записывает в FoundItem->bInInvalidationRoot значение Widget.GetProxyHandle().GetInvalidationRootHandle().GetInvalidationRoot() != nullptr
385 Если (!FoundItem->bInInvalidationRoot)
388   Объявляет — TSharedPtr<const SWidget> InvalidationRoot = Widget.AsShared();
389   Цикл с условием — while (InvalidationRoot && !InvalidationRoot->Advanced_IsInvalidationRoot())
391     Записывает в InvalidationRoot значение InvalidationRoot->GetParentWidget()
393   Записывает в FoundItem->bInInvalidationRoot значение InvalidationRoot.IsValid()
395 Записывает в FoundItem->LastUpdatedFrame значение LastUpdatedFrame
396 Записывает в FoundItem->LastUpdatedTime значение FSlateApplicationBase::Get().GetCurrentTime()
397 Если (GFrameNumber != FoundItem->LastUpdatedFrame)
399   Обновляет FoundItem->LastUpdatedTime операцией -= с (GFrameNumber - FoundItem->LastUpdatedFrame) * FApp::GetDeltaTime()
402 Возвращает *FoundItem
```

<a id="sym-1565639"></a>

## FConsoleSlateDebuggerPassBase::FConsoleSlateDebuggerPassBase

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 35 · prototype

```
FConsoleSlateDebuggerPassBase::FConsoleSlateDebuggerPassBase()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565618)

<a id="sym-1565640"></a>

## FConsoleSlateDebuggerPassBase::~FConsoleSlateDebuggerPassBase

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 36 · prototype

```
FConsoleSlateDebuggerPassBase::~FConsoleSlateDebuggerPassBase()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565619)

<a id="sym-1565641"></a>

## FConsoleSlateDebuggerPassBase::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 39 · prototype

```
void FConsoleSlateDebuggerPassBase::StartDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565623)

Комментарий исходника

```
Starts debugging by setting the enabled CVar to true. See GetEnabledCVar
```

<a id="sym-1565642"></a>

## FConsoleSlateDebuggerPassBase::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 41 · prototype

```
void FConsoleSlateDebuggerPassBase::StopDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565624)

Комментарий исходника

```
Stops debugging by setting the enabled CVar to false. See GetEnabledCVar
```

<a id="sym-1565643"></a>

## FConsoleSlateDebuggerPassBase::IsEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 43 · function

```
bool FConsoleSlateDebuggerPassBase::IsEnabled() const
```

AST · строки 43–43

```
43 Возвращает bEnabled
```

<a id="sym-1565644"></a>

## FConsoleSlateDebuggerPassBase::GetWidgets

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 45 · prototype

```
const TUpdatedWidgetMap & FConsoleSlateDebuggerPassBase::GetWidgets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1565645"></a>

## FConsoleSlateDebuggerPassBase::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 47 · prototype

```
void FConsoleSlateDebuggerPassBase::LoadConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565621)

<a id="sym-1565646"></a>

## FConsoleSlateDebuggerPassBase::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 48 · prototype

```
void FConsoleSlateDebuggerPassBase::SaveConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565622)

<a id="sym-1565647"></a>

## FConsoleSlateDebuggerPassBase::GetConfigSection

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 52 · prototype

```
FString FConsoleSlateDebuggerPassBase::GetConfigSection() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565648"></a>

## FConsoleSlateDebuggerPassBase::GetNumberOfWidgetsUpdatedLogString

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 54 · prototype

```
FString FConsoleSlateDebuggerPassBase::GetNumberOfWidgetsUpdatedLogString(uint32 NumberOfWidgetsUpdatedThisFrame) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565649"></a>

## FConsoleSlateDebuggerPassBase::GetEnabledCVar

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 56 · prototype

```
FAutoConsoleVariableRef & FConsoleSlateDebuggerPassBase::GetEnabledCVar()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565650"></a>

## FConsoleSlateDebuggerPassBase::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 58 · prototype

```
void FConsoleSlateDebuggerPassBase::StartDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565626)

Комментарий исходника

```
Function called when the debugging starts. Used to attach delegates
```

<a id="sym-1565651"></a>

## FConsoleSlateDebuggerPassBase::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 60 · prototype

```
void FConsoleSlateDebuggerPassBase::StopDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565627)

Комментарий исходника

```
Function called when the debugging stops. Used to remove delegates
```

<a id="sym-1565652"></a>

## FConsoleSlateDebuggerPassBase::AddUpdatedWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 68 · prototype

```
void FConsoleSlateDebuggerPassBase::AddUpdatedWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,bool bIncrementUpdateCount=true)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1565653"></a>

## FConsoleSlateDebuggerPassBase::AddUpdatedWidget_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 78 · prototype

```
FWidgetInfo & FConsoleSlateDebuggerPassBase::AddUpdatedWidget_Internal(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,uint32 LastUpdatedFrame)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565638)

Комментарий исходника

```
The internal function that should be called from AddUpdatedWidget to update the internal widget list.
This internal version has a parameter LastUpdatedFrame used to set when the widget was last updated.
@param Widget The Widget to add to the list
@param WindowId The ID of the window owning the widget
@param LastUpdatedFrame The Frame at which the widget was last updated
@return Returns the internal FWidgetInfo allowing additional properties to be set, like the widget's UpdateCount
```

<a id="sym-1565654"></a>

## FConsoleSlateDebuggerPassBase::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 81 · prototype

```
void FConsoleSlateDebuggerPassBase::HandleEnabled(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565625)

Комментарий исходника

```
Should be called by the GetEnabledCVar when it is updated. Will end up calling Start/StopDebugging_Internal
```

<a id="sym-1565655"></a>

## FConsoleSlateDebuggerPassBase::HandleLogOnce

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 83 · prototype

```
void FConsoleSlateDebuggerPassBase::HandleLogOnce()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565628)

Комментарий исходника

```
Should be called by the CVar enabling a one time log of the updated widgets
```

<a id="sym-1565656"></a>

## FConsoleSlateDebuggerPassBase::HandleToggleWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 85 · prototype

```
void FConsoleSlateDebuggerPassBase::HandleToggleWidgetNameList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565631)

Комментарий исходника

```
Should be called by the CVar enabling the updated widget list to be shown on screen
```

<a id="sym-1565657"></a>

## FConsoleSlateDebuggerPassBase::SaveConfigOnVariableChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 87 · prototype

```
void FConsoleSlateDebuggerPassBase::SaveConfigOnVariableChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565629)

Комментарий исходника

```
Should be called by CVars that should only save the current config
```

<a id="sym-1565658"></a>

## FConsoleSlateDebuggerPassBase::RebuildWidgetListOnVariableChanged

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 89 · prototype

```
void FConsoleSlateDebuggerPassBase::RebuildWidgetListOnVariableChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565630)

Комментарий исходника

```
Should be called by the CVar that changes the scope of the widgets retrieved. Ends up rebuilding the widget list
```

<a id="sym-1565659"></a>

## FConsoleSlateDebuggerPassBase::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 91 · prototype

```
void FConsoleSlateDebuggerPassBase::HandleEndFrame()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565632)

Комментарий исходника

```
Called on EndFrame to reset the counts and remove deleted widgets
```

<a id="sym-1565660"></a>

## FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 93 · prototype

```
void FConsoleSlateDebuggerPassBase::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565633)

Комментарий исходника

```
Called by Slate to draw additional elements on screen.
```

<a id="sym-1565661"></a>

## FConsoleSlateDebuggerPassBase::BuildInitialWidgetList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 97 · prototype

```
void FConsoleSlateDebuggerPassBase::BuildInitialWidgetList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565635)

Комментарий исходника

```
Not all widgets are accessible from the PaintEvents, so we need to loop through all of them to add all current ones
```

<a id="sym-1565662"></a>

## FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPassBase.h, строка 99 · prototype

```
void FConsoleSlateDebuggerPassBase::AddInitialVisibleWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565636)

<a id="sym-1565663"></a>

## FConsoleSlateDebuggerPrepass::FConsoleSlateDebuggerPrepass

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 16 · function

```
FConsoleSlateDebuggerPrepass::FConsoleSlateDebuggerPrepass()
```

AST · строки 16–76

```
17 Инициализирует — : FConsoleSlateDebuggerPassBase() , EnabledRefCVar( TEXT("SlateDebugger.Prepass.Enable") , bEnabled , TEXT("Start/Stop the prepassed widget debug tool. It shows when widgets are prepassed.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::HandleEnabled)) , ShowPrepassWidgetCommand( TEXT("SlateDebugger.Prepass.Start") , TEXT("Start the prepassed widget debug tool. Use to show widget that have been prepassed this frame.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::StartDebugging)) , HidePrepassWidgetCommand( TEXT("SlateDebugger.Prepass.Stop") , TEXT("Stop the prepassed widget debug tool.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::StopDebugging)) , LogPrepassedWidgetOnceCommand( TEXT("SlateDebugger.Prepass.LogOnce") , TEXT("Log the names of all widgets that were prepassed during the last update.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::HandleLogOnce)) , EnableWidgetsNameListRefCVar( TEXT("SlateDebugger.Prepass.EnableWidgetNameList") , bDisplayWidgetsNameList , TEXT("Start/Stop displaying the name of the widgets that have been prepassed.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::SaveConfigOnVariableChanged)) , ToggleWidgetsNameListCommand( TEXT("SlateDebugger.Prepass.ToggleWidgetNameList") , TEXT("Option displaying the name of the widgets that have been prepassed.") , FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::HandleToggleWidgetNameList)) , MaxNumberOfWidgetInListRefCVar( TEXT("SlateDebugger.Prepass.MaxNumberOfWidgetDisplayedInList") , MaxNumberOfWidgetInList , TEXT("The max number of widgets that will be displayed when DisplayWidgetNameList is active.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::SaveConfigOnVariableChanged)) , OnlyProjectContentRefCVar( TEXT("SlateDebugger.Prepass.OnlyProjectContent") , bDebugProjectContentOnly , TEXT("Only debug the project's contents (exclude editor, chrome, diagnostic output)") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::RebuildWidgetListOnVariableChanged)) , OnlyGameWindowDepCVar( TEXT("SlateDebugger.Prepass.OnlyGameWindow"), TEXT("SlateDebugger.Prepass.OnlyProjectContent"), TEXT("5.8"), EShadowCVarBehavior::Warn) , OnlyInvalidationRootRefCVar( TEXT("SlateDebugger.Prepass.OnlyInvalidationRoot") , bInvalidationRootOnly , TEXT("Option to only debug widgets within an Invalidation Root") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::RebuildWidgetListOnVariableChanged)) , DrawBorderEnabledRefCVar( TEXT("SlateDebugger.Prepass.DrawBorder") , bDrawBorder , TEXT("Draw a border around the widgets being prepassed") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::SaveConfigOnVariableChanged)) , DrawFillEnabledRefCVar( TEXT("SlateDebugger.Prepass.DrawFill") , bDrawBox , TEXT("Fill the widgets being prepassed") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerPrepass::SaveConfigOnVariableChanged))
75 Записывает в WidgetLogLocation значение FVector2f(10.f, 20.f)
```

<a id="sym-1565664"></a>

## FConsoleSlateDebuggerPrepass::~FConsoleSlateDebuggerPrepass

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 78 · function

```
FConsoleSlateDebuggerPrepass::~FConsoleSlateDebuggerPrepass()
```

Передаёт управление StopDebugging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–82

```
81 Вызывает StopDebugging()
```

<a id="sym-1565665"></a>

## FConsoleSlateDebuggerPrepass::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 84 · function

```
void FConsoleSlateDebuggerPrepass::LoadConfig()
```

AST · строки 84–93

```
86 Вызывает FConsoleSlateDebuggerPassBase::LoadConfig()
88 Вызывает OnlyProjectContentRefCVar->Set(bDebugProjectContentOnly, ECVF_SetByProjectSetting)
89 Вызывает OnlyInvalidationRootRefCVar->Set(bInvalidationRootOnly, ECVF_SetByProjectSetting)
90 Вызывает EnableWidgetsNameListRefCVar->Set(bDisplayWidgetsNameList, ECVF_SetByProjectSetting)
91 Вызывает DrawFillEnabledRefCVar->Set(bDrawBox, ECVF_SetByProjectSetting)
92 Вызывает DrawBorderEnabledRefCVar->Set(bDrawBorder, ECVF_SetByProjectSetting)
```

<a id="sym-1565666"></a>

## FConsoleSlateDebuggerPrepass::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 95 · function

```
void FConsoleSlateDebuggerPrepass::StartDebugging_Internal()
```

AST · строки 95–100

```
97 Вызывает FConsoleSlateDebuggerPassBase::StartDebugging_Internal()
99 Вызывает FSlateDebugging::EndWidgetPrepass.AddRaw(this, &FConsoleSlateDebuggerPrepass::HandleEndWidgetPrepass)
```

<a id="sym-1565667"></a>

## FConsoleSlateDebuggerPrepass::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 102 · function

```
void FConsoleSlateDebuggerPrepass::StopDebugging_Internal()
```

AST · строки 102–107

```
104 Вызывает FSlateDebugging::EndWidgetPrepass.RemoveAll(this)
106 Вызывает FConsoleSlateDebuggerPassBase::StopDebugging_Internal()
```

<a id="sym-1565668"></a>

## FConsoleSlateDebuggerPrepass::AddUpdatedWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 109 · function

```
void FConsoleSlateDebuggerPrepass::AddUpdatedWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,bool bIncrementUpdateCount)
```

AST · строки 109–117

```
111 Объявляет — FWidgetInfo& WidgetInfo = AddUpdatedWidget_Internal(Widget, WindowId, Widget.Debug_GetLastPrepassFrame());
113 Если (bIncrementUpdateCount)
115   Операция — ++WidgetInfo.UpdateCount
```

<a id="sym-1565669"></a>

## FConsoleSlateDebuggerPrepass::HandleEndWidgetPrepass

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.cpp, строка 119 · function

```
void FConsoleSlateDebuggerPrepass::HandleEndWidgetPrepass(const SWidget * Widget)
```

AST · строки 119–130

```
121 Объявляет — const TSharedPtr<SWindow> WindowToDrawIn = FSlateApplicationBase::Get().FindWidgetWindow(Widget->AsShared());
123 Если (!WindowToDrawIn || (bDebugProjectContentOnly && !Widget->IsProjectContent()))
125   Завершает вызов без значения
128 Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId WindowId = FConsoleSlateDebuggerUtility::GetId(*WindowToDrawIn);
129 Вызывает AddUpdatedWidget(*Widget, WindowId)
```

<a id="sym-1565670"></a>

## FConsoleSlateDebuggerPrepass::FConsoleSlateDebuggerPrepass

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 26 · prototype

```
FConsoleSlateDebuggerPrepass::FConsoleSlateDebuggerPrepass()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565663)

<a id="sym-1565671"></a>

## FConsoleSlateDebuggerPrepass::LoadConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 29 · prototype

```
void FConsoleSlateDebuggerPrepass::LoadConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565665)

<a id="sym-1565672"></a>

## FConsoleSlateDebuggerPrepass::GetConfigSection

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 32 · function

```
FString FConsoleSlateDebuggerPrepass::GetConfigSection() const
```

Возвращает результат TEXT с аргументами "SlateDebugger.Prepass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("SlateDebugger.Prepass")
```

<a id="sym-1565673"></a>

## FConsoleSlateDebuggerPrepass::GetNumberOfWidgetsUpdatedLogString

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 33 · function

```
FString FConsoleSlateDebuggerPrepass::GetNumberOfWidgetsUpdatedLogString(uint32 NumberOfWidgetsUpdatedThisFrame) const
```

AST · строки 33–36

```
35 Возвращает FString::Printf(TEXT("%d widgets prepassed"), NumberOfWidgetsUpdatedThisFrame)
```

<a id="sym-1565674"></a>

## FConsoleSlateDebuggerPrepass::GetEnabledCVar

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 37 · function

```
FAutoConsoleVariableRef & FConsoleSlateDebuggerPrepass::GetEnabledCVar()
```

Границы Ctags · строки 37–37

```
37 Возвращает EnabledRefCVar
```

<a id="sym-1565675"></a>

## FConsoleSlateDebuggerPrepass::StartDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 38 · prototype

```
void FConsoleSlateDebuggerPrepass::StartDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565666)

<a id="sym-1565676"></a>

## FConsoleSlateDebuggerPrepass::StopDebugging_Internal

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 39 · prototype

```
void FConsoleSlateDebuggerPrepass::StopDebugging_Internal()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565667)

<a id="sym-1565677"></a>

## FConsoleSlateDebuggerPrepass::AddUpdatedWidget

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 41 · prototype

```
void FConsoleSlateDebuggerPrepass::AddUpdatedWidget(const SWidget & Widget,const FConsoleSlateDebuggerUtility::TSWindowId WindowId,bool bIncrementUpdateCount=true)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565668)

<a id="sym-1565678"></a>

## FConsoleSlateDebuggerPrepass::HandleEndWidgetPrepass

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerPrepass.h, строка 44 · prototype

```
void FConsoleSlateDebuggerPrepass::HandleEndWidgetPrepass(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565669)

<a id="sym-1565679"></a>

## FConsoleSlateDebuggerUpdate::FConsoleSlateDebuggerUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 21 · function

```
FConsoleSlateDebuggerUpdate::FConsoleSlateDebuggerUpdate()
```

AST · строки 21–114

```
22 Инициализирует — : bEnabled(false) , bEnabledCVarValue(false) , bDisplayWidgetsNameList(false) , bUseWidgetPathAsName(false) , bDisplayUpdateFromPaint(false) , bShowLegend(false) , bShowQuad(false) , bDebugProjectContentOnly(true) , WidgetUpdateFlagsFilter(EWidgetUpdateFlags::AnyUpdate) , DrawVolatilePaintColor(FColorList::Red) , DrawRepaintColor(FColorList::Yellow) , DrawTickColor(FColorList::Blue) , DrawActiveTimerColor(FColorList::Green) , DrawWidgetNameColor(FColorList::Red) , MaxNumberOfWidgetInList(20) , InvalidationRootIdFilter(-1) , CacheDuration(2.0f) , StartCommand( TEXT("SlateDebugger.Update.Start"), TEXT("Start the update widget debug tool. It shows when widgets are updated."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::StartDebugging)) , StopCommand( TEXT("SlateDebugger.Update.Stop"), TEXT("Stop the update widget debug tool."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::StopDebugging)) , EnabledRefCVar( TEXT("SlateDebugger.Update.Enable") , bEnabledCVarValue , TEXT("Start/Stop the painted widget debug tool. It shows when widgets are updated.") , FConsoleVariableDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::HandleEnabled)) , ToggleLegendCommand( TEXT("SlateDebugger.Update.ToggleLegend"), TEXT("Option to display the color legend."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::ToggleDisplayLegend)) , ToogleWidgetsNameListCommand( TEXT("SlateDebugger.Update.ToggleWidgetNameList"), TEXT("Option to display the name of the widgets that have been updated."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::ToogleDisplayWidgetNameList)) , ToogleDisplayUpdateFromPaintCommand( TEXT("SlateDebugger.Update.ToggleUpdateFromPaint"), TEXT("Option to also display the widgets that do not have an update flag but are updated as a side effect of an other widget."), FConsoleCommandDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::ToogleDisplayUpdateFromPaint)) , SetWidgetUpdateFlagsFilterCommand( TEXT("SlateDebugger.Update.SetWidgetUpdateFlagsFilter"), TEXT("Enable or Disable specific Widget Update Flags filters. Usage: SetWidgetUpdateFlagsFilter [None] [Tick] [ActiveTimer] [Repaint] [VolatilePaint] [Any]"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter)) , InvalidationRootFilterRefCVar( TEXT("SlateDebugger.Update.SetInvalidationRootIdFilter"), InvalidationRootIdFilter, TEXT("Option to show only the widgets that are part of an invalidation root.")) , OnlyProjectContentRefCVar( TEXT("SlateDebugger.Update.OnlyProjectContent"), bDebugProjectContentOnly, TEXT("Only debug content widgets (exclude editor, chrome, diagnostic output)")) , OnlyGameWindowDepCVar( TEXT("SlateDebugger.Update.OnlyGameWindow"), TEXT("SlateDebugger.Update.OnlyProjectContent"), TEXT("5.8"), EShadowCVarBehavior::Warn)
82 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Update"), TEXT("bDisplayWidgetsNameList"), bDisplayWidgetsNameList, *GEditorPerProjectIni)
83 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Update"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
84 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Update"), TEXT("bDisplayUpdateFromPaint"), bDisplayUpdateFromPaint, *GEditorPerProjectIni)
85 Вызывает GConfig->GetBool(TEXT("SlateDebugger.Update"), TEXT("bShowQuad"), bShowQuad, *GEditorPerProjectIni)
86 Объявляет — int32 TmpInt = 0;
87 Если (GConfig->GetInt(TEXT("SlateDebugger.Update"), TEXT("WidgetUpdateFlagsFilter"), TmpInt, *GEditorPerProjectIni))
89   Записывает в WidgetUpdateFlagsFilter значение static_cast<EWidgetUpdateFlags>(TmpInt)
91 Объявляет — FColor TmpColor;
92 Если (GConfig->GetColor(TEXT("SlateDebugger.Update"), TEXT("DrawVolatilePaintColor"), TmpColor, *GEditorPerProjectIni))
94   Записывает в DrawVolatilePaintColor значение TmpColor
96 Если (GConfig->GetColor(TEXT("SlateDebugger.Update"), TEXT("DrawRepaintColor"), TmpColor, *GEditorPerProjectIni))
98   Записывает в DrawRepaintColor значение TmpColor
100 Если (GConfig->GetColor(TEXT("SlateDebugger.Update"), TEXT("DrawTickColor"), TmpColor, *GEditorPerProjectIni))
102   Записывает в DrawTickColor значение TmpColor
104 Если (GConfig->GetColor(TEXT("SlateDebugger.Update"), TEXT("DrawActiveTimerColor"), TmpColor, *GEditorPerProjectIni))
106   Записывает в DrawActiveTimerColor значение TmpColor
108 Если (GConfig->GetColor(TEXT("SlateDebugger.Update"), TEXT("DrawWidgetNameColor"), TmpColor, *GEditorPerProjectIni))
110   Записывает в DrawWidgetNameColor значение TmpColor
112 Вызывает GConfig->GetInt(TEXT("SlateDebugger.Update"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
113 Вызывает GConfig->GetFloat(TEXT("SlateDebugger.Update"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
```

<a id="sym-1565680"></a>

## FConsoleSlateDebuggerUpdate::~FConsoleSlateDebuggerUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 116 · function

```
FConsoleSlateDebuggerUpdate::~FConsoleSlateDebuggerUpdate()
```

Передаёт управление StopDebugging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает StopDebugging()
```

<a id="sym-1565681"></a>

## FConsoleSlateDebuggerUpdate::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 121 · function

```
void FConsoleSlateDebuggerUpdate::SaveConfig()
```

AST · строки 121–140

```
123 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Update"), TEXT("bDisplayWidgetsNameList"), bDisplayWidgetsNameList, *GEditorPerProjectIni)
124 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Update"), TEXT("bUseWidgetPathAsName"), bUseWidgetPathAsName, *GEditorPerProjectIni)
125 Вызывает GConfig->SetBool(TEXT("SlateDebugger.Update"), TEXT("bDisplayUpdateFromPaint"), bDisplayUpdateFromPaint, *GEditorPerProjectIni)
126 Объявляет — int32 TmpInt = static_cast<int32>(WidgetUpdateFlagsFilter);
127 Вызывает GConfig->SetInt(TEXT("SlateDebugger.Update"), TEXT("WidgetUpdateFlagsFilter"), TmpInt, *GEditorPerProjectIni)
128 Объявляет — FColor TmpColor = DrawVolatilePaintColor.ToFColor(true);
129 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Update"), TEXT("DrawVolatilePaintColor"), TmpColor, *GEditorPerProjectIni)
130 Записывает в TmpColor значение DrawRepaintColor.ToFColor(true)
131 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Update"), TEXT("DrawRepaintColor"), TmpColor, *GEditorPerProjectIni)
132 Записывает в TmpColor значение DrawTickColor.ToFColor(true)
133 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Update"), TEXT("DrawTickColor"), TmpColor, *GEditorPerProjectIni)
134 Записывает в TmpColor значение DrawActiveTimerColor.ToFColor(true)
135 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Update"), TEXT("DrawActiveTimerColor"), TmpColor, *GEditorPerProjectIni)
136 Записывает в TmpColor значение DrawWidgetNameColor.ToFColor(true)
137 Вызывает GConfig->SetColor(TEXT("SlateDebugger.Update"), TEXT("DrawWidgetNameColor"), TmpColor, *GEditorPerProjectIni)
138 Вызывает GConfig->SetInt(TEXT("SlateDebugger.Update"), TEXT("MaxNumberOfWidgetInList"), MaxNumberOfWidgetInList, *GEditorPerProjectIni)
139 Вызывает GConfig->SetFloat(TEXT("SlateDebugger.Update"), TEXT("CacheDuration"), CacheDuration, *GEditorPerProjectIni)
```

<a id="sym-1565682"></a>

## FConsoleSlateDebuggerUpdate::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 142 · function

```
void FConsoleSlateDebuggerUpdate::StartDebugging()
```

AST · строки 142–154

```
144 Если (!bEnabled)
146   Записывает в bEnabled значение true
147   Вызывает UpdatedWidgets.Empty()
149   Вызывает FSlateDebugging::PaintDebugElements.AddRaw(this, &FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo)
150   Вызывает FSlateDebugging::WidgetUpdatedEvent.AddRaw(this, &FConsoleSlateDebuggerUpdate::HandleWidgetUpdate)
151   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FConsoleSlateDebuggerUpdate::HandleEndFrame)
153 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565683"></a>

## FConsoleSlateDebuggerUpdate::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 156 · function

```
void FConsoleSlateDebuggerUpdate::StopDebugging()
```

AST · строки 156–168

```
158 Если (bEnabled)
160   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
161   Вызывает FSlateDebugging::WidgetUpdatedEvent.RemoveAll(this)
162   Вызывает FSlateDebugging::PaintDebugElements.RemoveAll(this)
164   Вызывает UpdatedWidgets.Empty()
165   Записывает в bEnabled значение false
167 Записывает в bEnabledCVarValue значение bEnabled
```

<a id="sym-1565684"></a>

## FConsoleSlateDebuggerUpdate::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 170 · function

```
void FConsoleSlateDebuggerUpdate::HandleEnabled(IConsoleVariable * Variable)
```

AST · строки 170–180

```
172 Если (bEnabledCVarValue)
174   Вызывает StartDebugging()
176 Иначе
178   Вызывает StopDebugging()
```

<a id="sym-1565685"></a>

## FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 182 · function

```
void FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter(const TArray<FString> & Params)
```

AST · строки 182–276

```
184 Объявляет — const TCHAR* UsageMessage = TEXT("Usage: SetWidgetUpdateFlagsFilter [None] [Tick] [ActiveTimer] [Repaint] [VolatilePaint] [Any]");
185 Если (Params.Num() == 0)
187   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
189   Объявляет — TStringBuilder<128> Message;
190   Операция — Message << TEXT("Current Widget Update Flags set: ")
191   Объявляет — bool bFirstFlag = true;
192   Объявляет — auto AddPipeChar = [&]() { if (bFirstFlag) { Message << TEXT("|"); } bFirstFlag = false; };
201   Если (EnumHasAnyFlags(WidgetUpdateFlagsFilter, EWidgetUpdateFlags::NeedsTick))
203     Вызывает AddPipeChar()
204     Операция — Message << TEXT("Tick")
206   Если (EnumHasAnyFlags(WidgetUpdateFlagsFilter, EWidgetUpdateFlags::NeedsTick))
208     Вызывает AddPipeChar()
209     Операция — Message << TEXT("ActiveTimer")
211   Если (EnumHasAnyFlags(WidgetUpdateFlagsFilter, EWidgetUpdateFlags::NeedsTick))
213     Вызывает AddPipeChar()
214     Операция — Message << TEXT("Repaint")
216   Если (EnumHasAnyFlags(WidgetUpdateFlagsFilter, EWidgetUpdateFlags::NeedsTick))
218     Вызывает AddPipeChar()
219     Операция — Message << TEXT("VolatilePaint")
221   Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", Message.GetData())
223 Иначе
225   Объявляет — EWidgetUpdateFlags NewWidgetUpdateFlagsFilter = EWidgetUpdateFlags::None;
226   Объявляет — bool bHasValidFlags = false;
227   Перебор — for (const FString& Param : Params)
229     Если (Param == TEXT("Tick"))
231       Обновляет NewWidgetUpdateFlagsFilter операцией |= с EWidgetUpdateFlags::NeedsTick
232       Записывает в bHasValidFlags значение true
234     Иначе
234       Если (Param == TEXT("ActiveTimer"))
236         Обновляет NewWidgetUpdateFlagsFilter операцией |= с EWidgetUpdateFlags::NeedsActiveTimerUpdate
237         Записывает в bHasValidFlags значение true
239       Иначе
239         Если (Param == TEXT("Repaint"))
241           Обновляет NewWidgetUpdateFlagsFilter операцией |= с EWidgetUpdateFlags::NeedsRepaint
242           Записывает в bHasValidFlags значение true
244         Иначе
244           Если (Param == TEXT("VolatilePaint"))
246             Обновляет NewWidgetUpdateFlagsFilter операцией |= с EWidgetUpdateFlags::NeedsVolatilePaint
247             Записывает в bHasValidFlags значение true
249           Иначе
249             Если (Param == TEXT("Any"))
251               Обновляет NewWidgetUpdateFlagsFilter операцией |= с EWidgetUpdateFlags::AnyUpdate
252               Записывает в bHasValidFlags значение true
254             Иначе
254               Если (Param == TEXT("None"))
256                 Записывает в NewWidgetUpdateFlagsFilter значение EWidgetUpdateFlags::None
257                 Записывает в bHasValidFlags значение true
259               Иначе
261                 Записывает в bHasValidFlags значение false
262                 Вызывает UE_LOGF(LogSlateDebugger, Warning, "Param '%ls' is invalid.", *Param)
266   Если (!bHasValidFlags)
268     Вызывает UE_LOGF(LogSlateDebugger, Log, "%ls", UsageMessage)
270   Иначе
272     Записывает в WidgetUpdateFlagsFilter значение NewWidgetUpdateFlagsFilter
273     Вызывает SaveConfig()
```

<a id="sym-1565686"></a>

## FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter::__anonea545a730102

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 193 · function

```
FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter::__anonea545a730102()
```

Лямбда AST · строки 193–199

```
192 Захват лямбды — [&]
194 Если (bFirstFlag)
196   Операция — Message << TEXT("|")
198 Записывает в bFirstFlag значение false
```

<a id="sym-1565687"></a>

## FConsoleSlateDebuggerUpdate::ToggleDisplayLegend

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 278 · function

```
void FConsoleSlateDebuggerUpdate::ToggleDisplayLegend()
```

AST · строки 278–282

```
280 Записывает в bShowLegend значение !bShowLegend
281 Вызывает SaveConfig()
```

<a id="sym-1565688"></a>

## FConsoleSlateDebuggerUpdate::ToogleDisplayWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 284 · function

```
void FConsoleSlateDebuggerUpdate::ToogleDisplayWidgetNameList()
```

AST · строки 284–288

```
286 Записывает в bDisplayWidgetsNameList значение !bDisplayWidgetsNameList
287 Вызывает SaveConfig()
```

<a id="sym-1565689"></a>

## FConsoleSlateDebuggerUpdate::ToogleDisplayUpdateFromPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 290 · function

```
void FConsoleSlateDebuggerUpdate::ToogleDisplayUpdateFromPaint()
```

AST · строки 290–294

```
292 Записывает в bDisplayUpdateFromPaint значение !bDisplayUpdateFromPaint
293 Вызывает SaveConfig()
```

<a id="sym-1565690"></a>

## FConsoleSlateDebuggerUpdate::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 296 · function

```
void FConsoleSlateDebuggerUpdate::HandleEndFrame()
```

AST · строки 296–306

```
298 Объявляет — double LastTime = FSlateApplicationBase::Get().GetCurrentTime() - CacheDuration;
299 Цикл — for (TWidgetMap::TIterator It(UpdatedWidgets); It; ++It)
301   Если (It.Value().LastInvalidationTime < LastTime)
303     Вызывает It.RemoveCurrent()
```

<a id="sym-1565691"></a>

## FConsoleSlateDebuggerUpdate::FWidgetInfo::FWidgetInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 308 · function

```
FConsoleSlateDebuggerUpdate::FWidgetInfo::FWidgetInfo(const SWidget * Widget,EWidgetUpdateFlags InUpdateFlags)
```

Границы Ctags · строки 308–319

```
314 Записывает в PaintLocation значение Widget->GetPersistentState().AllottedGeometry.GetAbsolutePosition()
315 Записывает в PaintSize значение Widget->GetPersistentState().AllottedGeometry.GetAbsoluteSize()
316 Записывает в WidgetName значение FReflectionMetaData::GetWidgetDebugInfo(Widget)
318 Записывает в WindowId значение FConsoleSlateDebuggerUtility::FindWindowId(Widget)
```

<a id="sym-1565692"></a>

## FConsoleSlateDebuggerUpdate::FWidgetInfo::Update

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 321 · function

```
void FConsoleSlateDebuggerUpdate::FWidgetInfo::Update(const SWidget * Widget,EWidgetUpdateFlags InUpdateFlags)
```

Границы Ctags · строки 321–327

```
323 Записывает в UpdateFlags значение InUpdateFlags
324 Записывает в LastInvalidationTime значение FSlateApplicationBase::Get().GetCurrentTime()
325 Записывает в PaintLocation значение Widget->GetPersistentState().AllottedGeometry.GetAbsolutePosition()
326 Записывает в PaintSize значение Widget->GetPersistentState().AllottedGeometry.GetAbsoluteSize()
```

<a id="sym-1565693"></a>

## FConsoleSlateDebuggerUpdate::HandleWidgetUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 329 · function

```
void FConsoleSlateDebuggerUpdate::HandleWidgetUpdate(const FSlateDebuggingWidgetUpdatedEventArgs & Args)
```

AST · строки 329–362

```
331 Если (Args.Widget)
333   Объявляет — const FConsoleSlateDebuggerUtility::TSWidgetId WidgetId = FConsoleSlateDebuggerUtility::GetId(Args.Widget);
335   Объявляет — EWidgetUpdateFlags UpdateFlags = Args.UpdateFlags;
336   Если (Args.Widget->Advanced_IsInvalidationRoot())
339     Обновляет UpdateFlags операцией &= с (~EWidgetUpdateFlags::NeedsVolatilePaint)
342   Если (Args.bFromPaint && bDisplayUpdateFromPaint)
344     Обновляет UpdateFlags операцией |= с EWidgetUpdateFlags::NeedsRepaint
347   Если (EnumHasAnyFlags(UpdateFlags, WidgetUpdateFlagsFilter))
349     Если (InvalidationRootIdFilter < 0 || Args.Widget->GetProxyHandle().GetInvalidationRootHandle().GetUniqueId() == InvalidationRootIdFilter)
351       Если (FWidgetInfo* WidgetInfo = UpdatedWidgets.Find(WidgetId))
353         Вызывает WidgetInfo->Update(Args.Widget, Args.UpdateFlags)
355       Иначе
357         Вызывает UpdatedWidgets.Emplace(WidgetId, FWidgetInfo{ Args.Widget, Args.UpdateFlags })
```

<a id="sym-1565694"></a>

## FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 364 · function

```
void FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

AST · строки 364–467

```
367 Операция — ++InOutLayerId
369 Объявляет — const FConsoleSlateDebuggerUtility::TSWindowId PaintWindow = FConsoleSlateDebuggerUtility::GetId(InOutDrawElements.GetPaintWindow());
370 Объявляет — int32 NumberOfWidget = 0;
371 Объявляет — TArray<const FString*, TInlineAllocator<100>> NamesToDisplay;
372 Объявляет — const FSlateBrush* FocusBrush = FCoreStyle::Get().GetBrush(TEXT("FocusRectangle"));
373 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::Get().GetFontStyle("SmallFont");
374 Записывает в FontInfo.OutlineSettings.OutlineSize значение 1
376 Записывает в CacheDuration значение FMath::Max(CacheDuration, 0.01f)
377 Объявляет — const double SlateApplicationCurrentTime = FSlateApplicationBase::Get().GetCurrentTime();
379 Объявляет — float TextElementY = 48.f;
380 Объявляет — auto MakeText = [&](const FString& Text, const FVector2f& Location, const FLinearColor& Color) { FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color); };
392 Если (bShowLegend)
394   Вызывает MakeText(TEXT("Repaint"), FVector2f(10.f, 10.f + 0.f), DrawRepaintColor)
395   Вызывает MakeText(TEXT("Volatile Paint"), FVector2f(10.f, 10.f + 12.f), DrawVolatilePaintColor)
396   Вызывает MakeText(TEXT("Tick"), FVector2f(10.f, 10.f + 24.f), DrawTickColor)
397   Вызывает MakeText(TEXT("Active Timer"), FVector2f(10.f, 10.f + 36.f), DrawActiveTimerColor)
398   Обновляет TextElementY операцией += с 48.f
401 Перебор — for (const auto& Itt : UpdatedWidgets)
403   Если (Itt.Value.WindowId == PaintWindow)
405     Если (bDebugProjectContentOnly && !Itt.Value.bIsProjectContent)
407       Переходит к следующей итерации — continue;
410     Объявляет — const float LerpValue = FMath::Clamp((float)(SlateApplicationCurrentTime - Itt.Value.LastInvalidationTime) / CacheDuration, 0.f, 1.f);
411     Объявляет — const FGeometry Geometry = FGeometry::MakeRoot(Itt.Value.PaintSize, FSlateLayoutTransform(1.f, Itt.Value.PaintLocation));
412     Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
413     Объявляет — FLinearColor Color = DrawVolatilePaintColor;
415     Если (EnumHasAnyFlags(Itt.Value.UpdateFlags, EWidgetUpdateFlags::NeedsRepaint))
417       Записывает в Color значение DrawRepaintColor
419     Иначе
419       Если (EnumHasAnyFlags(Itt.Value.UpdateFlags, EWidgetUpdateFlags::NeedsVolatilePaint))
421         Записывает в Color значение DrawVolatilePaintColor
423       Иначе
423         Если (EnumHasAnyFlags(Itt.Value.UpdateFlags, EWidgetUpdateFlags::NeedsTick))
425           Записывает в Color значение DrawTickColor
427         Иначе
427           Если (EnumHasAnyFlags(Itt.Value.UpdateFlags, EWidgetUpdateFlags::NeedsActiveTimerUpdate))
429             Записывает в Color значение DrawActiveTimerColor
432     Объявляет — const FLinearColor ColorWithOpacity = Color.CopyWithNewOpacity(FMath::InterpExpoOut(1.0f, 0.2f, LerpValue));
434     Если (bShowQuad)
436       Вызывает FSlateDrawElement::MakeDebugQuad( InOutDrawElements, InOutLayerId, PaintGeometry, ColorWithOpacity)
443     Вызывает FSlateDrawElement::MakeBox( InOutDrawElements, InOutLayerId, PaintGeometry, FocusBrush, ESlateDrawEffect::None, ColorWithOpacity)
451     Если (bDisplayWidgetsNameList)
453       Если (NumberOfWidget < MaxNumberOfWidgetInList)
455         Вызывает MakeText(Itt.Value.WidgetName, FVector2f(0.f, (12.f * NumberOfWidget) + TextElementY), Color)
458     Операция — ++NumberOfWidget
462 Если (bDisplayWidgetsNameList && NumberOfWidget > MaxNumberOfWidgetInList)
464   Объявляет — FString WidgetDisplayName = FString::Printf(TEXT("   %d more updates"), NumberOfWidget - MaxNumberOfWidgetInList);
465   Вызывает MakeText(WidgetDisplayName, FVector2f(0.f, (12.f * NumberOfWidget) + TextElementY), FLinearColor::White)
```

<a id="sym-1565695"></a>

## FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo::__anonea545a730202

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.cpp, строка 381 · function

```
FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo::__anonea545a730202(const FString& Text, const FVector2f& Location, const FLinearColor& Color)
```

Лямбда AST · строки 381–390

```
380 Захват лямбды — [&]
382 Вызывает FSlateDrawElement::MakeText( InOutDrawElements , InOutLayerId , InAllottedGeometry.ToPaintGeometry(FVector2f(1.f, 1.f), FSlateLayoutTransform(Location)) , Text , FontInfo , ESlateDrawEffect::None , Color)
```

<a id="sym-1565696"></a>

## FConsoleSlateDebuggerUpdate::FConsoleSlateDebuggerUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 32 · prototype

```
FConsoleSlateDebuggerUpdate::FConsoleSlateDebuggerUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565679)

<a id="sym-1565697"></a>

## FConsoleSlateDebuggerUpdate::~FConsoleSlateDebuggerUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 33 · prototype

```
FConsoleSlateDebuggerUpdate::~FConsoleSlateDebuggerUpdate()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565680)

<a id="sym-1565698"></a>

## FConsoleSlateDebuggerUpdate::StartDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 35 · prototype

```
void FConsoleSlateDebuggerUpdate::StartDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565682)

<a id="sym-1565699"></a>

## FConsoleSlateDebuggerUpdate::StopDebugging

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 36 · prototype

```
void FConsoleSlateDebuggerUpdate::StopDebugging()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565683)

<a id="sym-1565700"></a>

## FConsoleSlateDebuggerUpdate::IsEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 37 · function

```
bool FConsoleSlateDebuggerUpdate::IsEnabled() const
```

AST · строки 37–37

```
37 Возвращает bEnabled
```

<a id="sym-1565701"></a>

## FConsoleSlateDebuggerUpdate::ToggleDisplayLegend

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 39 · prototype

```
void FConsoleSlateDebuggerUpdate::ToggleDisplayLegend()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565687)

<a id="sym-1565702"></a>

## FConsoleSlateDebuggerUpdate::IsLegendShown

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 40 · function

```
bool FConsoleSlateDebuggerUpdate::IsLegendShown() const
```

AST · строки 40–40

```
40 Возвращает bShowLegend
```

<a id="sym-1565703"></a>

## FConsoleSlateDebuggerUpdate::ToogleDisplayWidgetNameList

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 41 · prototype

```
void FConsoleSlateDebuggerUpdate::ToogleDisplayWidgetNameList()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565688)

<a id="sym-1565704"></a>

## FConsoleSlateDebuggerUpdate::ToogleDisplayUpdateFromPaint

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 42 · prototype

```
void FConsoleSlateDebuggerUpdate::ToogleDisplayUpdateFromPaint()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565689)

<a id="sym-1565705"></a>

## FConsoleSlateDebuggerUpdate::SaveConfig

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 44 · prototype

```
void FConsoleSlateDebuggerUpdate::SaveConfig()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565681)

<a id="sym-1565706"></a>

## FConsoleSlateDebuggerUpdate::HandleEnabled

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 47 · prototype

```
void FConsoleSlateDebuggerUpdate::HandleEnabled(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565684)

<a id="sym-1565707"></a>

## FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 48 · prototype

```
void FConsoleSlateDebuggerUpdate::HandleSetWidgetUpdateFlagsFilter(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565685)

<a id="sym-1565708"></a>

## FConsoleSlateDebuggerUpdate::HandleEndFrame

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 50 · prototype

```
void FConsoleSlateDebuggerUpdate::HandleEndFrame()
```

[Разбор связанной реализации](symbols-1566.md#sym-1565690)

<a id="sym-1565709"></a>

## FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 51 · prototype

```
void FConsoleSlateDebuggerUpdate::HandlePaintDebugInfo(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,FSlateWindowElementList & InOutDrawElements,int32 & InOutLayerId)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565694)

<a id="sym-1565710"></a>

## FConsoleSlateDebuggerUpdate::HandleWidgetUpdate

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 52 · prototype

```
void FConsoleSlateDebuggerUpdate::HandleWidgetUpdate(const FSlateDebuggingWidgetUpdatedEventArgs & Args)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565693)

<a id="sym-1565711"></a>

## FConsoleSlateDebuggerUpdate::FWidgetInfo::FWidgetInfo

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 89 · prototype

```
FConsoleSlateDebuggerUpdate::FWidgetInfo::FWidgetInfo(const SWidget * Widget,EWidgetUpdateFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565691)

<a id="sym-1565712"></a>

## FConsoleSlateDebuggerUpdate::FWidgetInfo::Update

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUpdate.h, строка 90 · prototype

```
void FConsoleSlateDebuggerUpdate::FWidgetInfo::Update(const SWidget * Widget,EWidgetUpdateFlags InUpdateFlags)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565692)

<a id="sym-1565713"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogSlateDebugger)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1565714"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 12 · function

```
FConsoleSlateDebuggerUtility::TSWidgetId FConsoleSlateDebuggerUtility::GetId(const SWidget & Widget)
```

AST · строки 12–19

```
14 Ветка препроцессора — #if UE_SLATE_WITH_WIDGET_UNIQUE_IDENTIFIER
15   Возвращает Widget.GetId()
16   Ветка препроцессора — #else
17     Возвращает reinterpret_cast<TSWidgetId>(&Widget)
```

<a id="sym-1565715"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 21 · function

```
FConsoleSlateDebuggerUtility::TSWidgetId FConsoleSlateDebuggerUtility::GetId(const SWidget * Widget)
```

AST · строки 21–32

```
27 Ветка препроцессора — #if UE_SLATE_WITH_WIDGET_UNIQUE_IDENTIFIER
28   Возвращает Widget ? Widget->GetId() : InvalidWidgetId
29   Ветка препроцессора — #else
30     Возвращает reinterpret_cast<TSWidgetId>(Widget)
```

<a id="sym-1565716"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 34 · function

```
FConsoleSlateDebuggerUtility::TSWindowId FConsoleSlateDebuggerUtility::GetId(const SWindow & Widget)
```

AST · строки 34–41

```
36 Ветка препроцессора — #if UE_SLATE_WITH_WIDGET_UNIQUE_IDENTIFIER
37   Возвращает Widget.GetId()
38   Ветка препроцессора — #else
39     Возвращает reinterpret_cast<TSWindowId>(&Widget)
```

<a id="sym-1565717"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 43 · function

```
FConsoleSlateDebuggerUtility::TSWindowId FConsoleSlateDebuggerUtility::GetId(const SWindow * Widget)
```

AST · строки 43–50

```
45 Ветка препроцессора — #if UE_SLATE_WITH_WIDGET_UNIQUE_IDENTIFIER
46   Возвращает Widget ? Widget->GetId() : InvalidWindowId
47   Ветка препроцессора — #else
48     Возвращает reinterpret_cast<TSWindowId>(Widget)
```

<a id="sym-1565718"></a>

## FConsoleSlateDebuggerUtility::FindWindowId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 52 · function

```
FConsoleSlateDebuggerUtility::TSWindowId FConsoleSlateDebuggerUtility::FindWindowId(const SWidget & Widget)
```

Возвращает результат FindWindowId с аргументами &Widget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FindWindowId(&Widget)
```

<a id="sym-1565719"></a>

## FConsoleSlateDebuggerUtility::FindWindowId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.cpp, строка 57 · function

```
FConsoleSlateDebuggerUtility::TSWindowId FConsoleSlateDebuggerUtility::FindWindowId(const SWidget * Widget)
```

AST · строки 57–68

```
59 Цикл с условием — while (Widget)
61   Если (Widget->Advanced_IsWindow())
63     Возвращает GetId(static_cast<const SWindow*>(Widget))
65   Записывает в Widget значение Widget->GetParentWidget().Get()
67 Возвращает InvalidWindowId
```

<a id="sym-1565720"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateDebugger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1565721"></a>

## FConsoleSlateDebuggerUtility::FConsoleSlateDebuggerUtility

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 21 · prototype

```
FConsoleSlateDebuggerUtility::FConsoleSlateDebuggerUtility()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1565722"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 33 · prototype

```
TSWidgetId FConsoleSlateDebuggerUtility::GetId(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565714)

<a id="sym-1565723"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 34 · prototype

```
TSWidgetId FConsoleSlateDebuggerUtility::GetId(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565715)

<a id="sym-1565724"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 35 · prototype

```
TSWindowId FConsoleSlateDebuggerUtility::GetId(const SWindow & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565716)

<a id="sym-1565725"></a>

## FConsoleSlateDebuggerUtility::GetId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 36 · prototype

```
TSWindowId FConsoleSlateDebuggerUtility::GetId(const SWindow * Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565717)

<a id="sym-1565726"></a>

## FConsoleSlateDebuggerUtility::FindWindowId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 37 · prototype

```
TSWindowId FConsoleSlateDebuggerUtility::FindWindowId(const SWidget & Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565718)

<a id="sym-1565727"></a>

## FConsoleSlateDebuggerUtility::FindWindowId

Source/Runtime/SlateCore/Private/Debugging/ConsoleSlateDebuggerUtility.h, строка 38 · prototype

```
TSWindowId FConsoleSlateDebuggerUtility::FindWindowId(const SWidget * Widget)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565719)

<a id="sym-1565728"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::FContext::FContext

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 38 · function

```
UE::Slate::Private::FSlateCrashReporterHandler::FContext::FContext(const SWidget & Widget)
```

AST · строки 38–45

```
39 Инициализирует — : WidgetWeak(Widget.AsWeak()) , Type(Widget.GetType()) , Tag(Widget.GetTag()) , CreatedInLocation(Widget.GetCreatedInLocation()) , ContextName(NAME_None)
44 Пустое тело функции.
```

<a id="sym-1565729"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::FContext::FContext

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 47 · function

```
UE::Slate::Private::FSlateCrashReporterHandler::FContext::FContext(const SWidget & Widget,FName InContextName)
```

AST · строки 47–51

```
48 Инициализирует — : FContext(Widget)
50 Записывает в ContextName значение InContextName
```

<a id="sym-1565730"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::FSlateCrashReporterHandler

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 60 · prototype

```
UE::Slate::Private::FSlateCrashReporterHandler::FSlateCrashReporterHandler()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1565731"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::FSlateCrashReporterHandler

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 61 · prototype

```
UE::Slate::Private::FSlateCrashReporterHandler::FSlateCrashReporterHandler(const FSlateCrashReporterHandler &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1565732"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::operator =

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 62 · prototype

```
FSlateCrashReporterHandler & UE::Slate::Private::FSlateCrashReporterHandler::operator =(const FSlateCrashReporterHandler &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1565733"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::GetThreadId

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 65 · function

```
EThread UE::Slate::Private::FSlateCrashReporterHandler::GetThreadId()
```

AST · строки 65–68

```
67 Возвращает IsInGameThread() ? EThread::Thread_Game : (IsInSlateThread() ? EThread::Thread_Slate : EThread::Thread_Other)
```

<a id="sym-1565734"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::LexToString

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 70 · function

```
const TCHAR * UE::Slate::Private::FSlateCrashReporterHandler::LexToString(EThread Thread)
```

AST · строки 70–80

```
72 Выбор ветви — switch(Thread)
74   Ветка EThread::Thread_Game
75     Возвращает TEXT("Game")
76   Ветка EThread::Thread_Slate
77     Возвращает TEXT("Slate")
79 Возвращает TEXT("Other")
```

<a id="sym-1565735"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::Get

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 82 · function

```
FSlateCrashReporterHandler & UE::Slate::Private::FSlateCrashReporterHandler::Get()
```

Границы Ctags · строки 82–100

```
84 Операция — struct FLocal { FSlateCrashReporterHandler* Instance; FLocal() { Instance = new FSlateCrashReporterHandler(); FGenericCrashContext::OnAdditionalCrashContextDelegate().AddRaw(Instance, &FSlateCrashReporterHandler::DumpInfo); } ~FLocal() { FGenericCrashContext::OnAdditionalCrashContextDelegate().RemoveAll(Instance); delete Instance; } }
98 Объявляет — static FLocal Local;
99 Возвращает *Local.Instance
```

<a id="sym-1565736"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::Get::FLocal::FLocal

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 87 · function

```
UE::Slate::Private::FSlateCrashReporterHandler::Get::FLocal::FLocal()
```

AST · строки 87–91

```
89 Записывает в Instance значение new FSlateCrashReporterHandler()
90 Вызывает FGenericCrashContext::OnAdditionalCrashContextDelegate().AddRaw(Instance, &FSlateCrashReporterHandler::DumpInfo)
```

<a id="sym-1565737"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::Get::FLocal::~FLocal

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 92 · function

```
UE::Slate::Private::FSlateCrashReporterHandler::Get::FLocal::~FLocal()
```

AST · строки 92–96

```
94 Вызывает FGenericCrashContext::OnAdditionalCrashContextDelegate().RemoveAll(Instance)
95 Операция — delete Instance
```

<a id="sym-1565738"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::PushInfo

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 102 · function

```
EThread UE::Slate::Private::FSlateCrashReporterHandler::PushInfo(const SWidget & Widget,FName ContextName)
```

AST · строки 102–115

```
104 Объявляет — const EThread Thread = GetThreadId();
105 Если (Thread == EThread::Thread_Other)
107   Объявляет — FScopeLock LockGuard(&CriticalSection);
108   Вызывает Contexts[EThread::Thread_Other].Emplace(Widget, ContextName)
110 Иначе
112   Вызывает Contexts[Thread].Emplace(Widget, ContextName)
114 Возвращает Thread
```

<a id="sym-1565739"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::PopInfo

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 117 · function

```
void UE::Slate::Private::FSlateCrashReporterHandler::PopInfo(EThread InThread)
```

AST · строки 117–128

```
119 Если (InThread == EThread::Thread_Other)
121   Объявляет — FScopeLock LockGuard(&CriticalSection);
122   Вызывает Contexts[EThread::Thread_Other].Pop()
124 Иначе
126   Вызывает Contexts[InThread].Pop()
```

<a id="sym-1565740"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::DumpInfo

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 130 · function

```
void UE::Slate::Private::FSlateCrashReporterHandler::DumpInfo(FCrashContextExtendedWriter & Writer)
```

AST · строки 130–166

```
132 Объявляет — FScopeLock LockGuard(&CriticalSection);
134 Вызывает Builder.Reset()
135 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < NumberOfThread; ++ThreadIndex)
137   Если (Contexts[ThreadIndex].Num())
139     Вызывает Builder.Append(TEXT("Thread: "))
140     Вызывает Builder.Append(LexToString((EThread)ThreadIndex))
141     Вызывает Builder.AppendChar(TEXT('\n'))
142     Перебор — for (const FContext& Context : Contexts[ThreadIndex])
144       Вызывает Builder.Append(TEXT("Context:'"))
145       Вызывает Context.ContextName.AppendString(Builder)
146       Вызывает Builder.Append(TEXT("' Type:'"))
147       Вызывает Context.Type.AppendString(Builder)
148       Вызывает Builder.Append(TEXT("' Tag:'"))
149       Вызывает Context.Tag.AppendString(Builder)
150       Вызывает Builder.Append(TEXT("' Location:'"))
151       Вызывает Context.CreatedInLocation.AppendString(Builder)
152       Если (TSharedPtr<const SWidget> Widget = Context.WidgetWeak.Pin())
154         Вызывает Builder.Append(TEXT("' Path:'"))
155         Вызывает AddWidgetPath(Widget)
157       Вызывает Builder.Append(TEXT("'\n"))
162 Если (Builder.Len())
164   Вызывает Writer.AddString(TEXT("Slate"), Builder.ToString())
```

<a id="sym-1565741"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::AddWidgetPath

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 173 · function

```
void UE::Slate::Private::FSlateCrashReporterHandler::AddWidgetPath(TSharedPtr<const SWidget> InLeafNode)
```

AST · строки 173–236

```
175 Объявляет — constexpr int32 StackSize = 500;
177 Объявляет — SWidget* Stack[StackSize];
178 Объявляет — int32 StackPtr = 0;
180 Записывает в Stack[StackPtr] значение const_cast<SWidget*>(InLeafNode.Get())
182 Цикл с условием — while (Stack[StackPtr] && StackPtr < (StackSize - 1)) //-V781
184   Операция — ++StackPtr
185   Записывает в Stack[StackPtr] значение Stack[StackPtr - 1]->GetParentWidget().Get()
189 Если (!Stack[StackPtr])
191   Операция — --StackPtr
194 Объявляет — auto GetChildIndex = [](SWidget* InParent, SWidget* InChild) -> int32 { if (FChildren* Children = InParent->GetChildren()) { for (int32 Index = 0; Index < Children->Num(); ++Index) { if (&*Children->GetChildAt(Index) == InChild) { return Index; } } } return -1; };
210 Цикл с условием — while (StackPtr >= 0)
212   Вызывает Builder.Append(*Stack[StackPtr]->GetTypeAsString())
214   Объявляет — const FName WidgetTag = Stack[StackPtr]->GetTag();
216   Если (!WidgetTag.IsNone())
218     Вызывает Builder.Appendf(TEXT(" (%s)"), *WidgetTag.ToString())
221   Если (StackPtr > 0)
223     Если (FChildren* Children = Stack[StackPtr]->GetChildren())
225       Если (Children->Num() > 1)
227         Вызывает Builder.Appendf(TEXT(" [%i]"), GetChildIndex(Stack[StackPtr], Stack[StackPtr - 1]))
231     Вызывает Builder.Append(TEXT(": "))
234   Операция — --StackPtr
```

<a id="sym-1565742"></a>

## UE::Slate::Private::FSlateCrashReporterHandler::AddWidgetPath::__anon97b624da0102

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 195 · function

```
int32 UE::Slate::Private::FSlateCrashReporterHandler::AddWidgetPath::__anon97b624da0102(SWidget* InParent, SWidget* InChild)
```

Лямбда AST · строки 195–208

```
194 Захват лямбды — []
196 Если (FChildren* Children = InParent->GetChildren())
198   Цикл — for (int32 Index = 0; Index < Children->Num(); ++Index)
200     Если (&*Children->GetChildAt(Index) == InChild)
202       Возвращает Index
207 Возвращает -1
```

<a id="sym-1565743"></a>

## UE::Slate::FSlateCrashReporterScope::FSlateCrashReporterScope

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 247 · function

```
UE::Slate::FSlateCrashReporterScope::FSlateCrashReporterScope(const SWidget & Widget,FName Tag)
```

AST · строки 247–254

```
249 Записывает в bWasEnabled значение Private::GSlateEnableCrashHandler != 0
250 Если (bWasEnabled)
252   Записывает в ThreadId значение Private::FSlateCrashReporterHandler::Get().PushInfo(Widget, Tag)
```

<a id="sym-1565744"></a>

## UE::Slate::FSlateCrashReporterScope::~FSlateCrashReporterScope

Source/Runtime/SlateCore/Private/Debugging/SlateCrashReporterHandler.cpp, строка 257 · function

```
UE::Slate::FSlateCrashReporterScope::~FSlateCrashReporterScope()
```

AST · строки 257–263

```
259 Если (bWasEnabled)
261   Вызывает Private::FSlateCrashReporterHandler::Get().PopInfo((Private::FSlateCrashReporterHandler::EThread)ThreadId)
```

<a id="sym-1565745"></a>

## FSlateDebuggingInputEventArgs::FSlateDebuggingInputEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 32 · function

```
FSlateDebuggingInputEventArgs::FSlateDebuggingInputEventArgs(ESlateDebuggingInputEvent InInputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & InHandlerWidget,const FString & InAdditionalContent)
```

AST · строки 32–39

```
33 Инициализирует — : InputEventType(InInputEventType) , InputEvent(InInputEvent) , Reply(InReply) , HandlerWidget(InHandlerWidget) , AdditionalContent(InAdditionalContent)
38 Пустое тело функции.
```

<a id="sym-1565746"></a>

## FSlateDebuggingInputEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 41 · function

```
FText FSlateDebuggingInputEventArgs::ToText() const
```

AST · строки 41–58

```
43 Объявляет — static const FText InputEventFormat = LOCTEXT("InputEventFormat", "{0} - ({1}) - ({2}) - [{3}]");
45 Объявляет — const UEnum* SlateDebuggingInputEventEnum = StaticEnum<ESlateDebuggingInputEvent>();
46 Объявляет — const FText InputEventTypeText = SlateDebuggingInputEventEnum->GetDisplayNameTextByValue((int64)InputEventType);
47 Объявляет — const FText InputEventText = InputEvent ? InputEvent->ToText() : LOCTEXT("NullEvent", "<null event>");
48 Объявляет — const FText AdditionalContentText = FText::FromString(AdditionalContent);
49 Объявляет — const FText HandlerWidgetText = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(HandlerWidget.Get()));
51 Возвращает FText::Format( InputEventFormat, InputEventTypeText, HandlerWidgetText, InputEventText, AdditionalContentText )
```

<a id="sym-1565747"></a>

## FSlateDebuggingFocusEventArgs::FSlateDebuggingFocusEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 60 · function

```
FSlateDebuggingFocusEventArgs::FSlateDebuggingFocusEventArgs(ESlateDebuggingFocusEvent InFocusEventType,const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

AST · строки 60–74

```
67 Инициализирует — : FocusEventType(InFocusEventType) , FocusEvent(InFocusEvent) , OldFocusedWidgetPath(InOldFocusedWidgetPath) , OldFocusedWidget(InOldFocusedWidget) , NewFocusedWidgetPath(InNewFocusedWidgetPath) , NewFocusedWidget(InNewFocusedWidget)
73 Пустое тело функции.
```

<a id="sym-1565748"></a>

## FSlateDebuggingFocusEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 76 · function

```
FText FSlateDebuggingFocusEventArgs::ToText() const
```

AST · строки 76–134

```
78 Объявляет — static const FText FocusEventFormat = LOCTEXT("FocusEventFormat", "{0}({1}:{2}) - {3} -> {4}");
80 Объявляет — FText FocusEventText;
81 Выбор ветви — switch (FocusEventType)
83   Ветка ESlateDebuggingFocusEvent::FocusChanging
84     Записывает в FocusEventText значение LOCTEXT("FocusChanging", "Focus Changing")
85     Выходит из ближайшего цикла или switch — break;
86   Ветка ESlateDebuggingFocusEvent::FocusLost
87     Записывает в FocusEventText значение LOCTEXT("FocusLost", "Focus Lost")
88     Выходит из ближайшего цикла или switch — break;
89   Ветка ESlateDebuggingFocusEvent::FocusReceived
90     Записывает в FocusEventText значение LOCTEXT("FocusReceived", "Focus Received")
91     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93     Вызывает ensureMsgf(false, TEXT("A focus event was not handled."))
96 Объявляет — FText CauseText;
97 Выбор ветви — switch (FocusEvent.GetCause())
99   Ветка EFocusCause::Mouse
100     Записывает в CauseText значение LOCTEXT("FocusCause_Mouse", "Mouse")
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EFocusCause::Navigation
103     Записывает в CauseText значение LOCTEXT("FocusCause_Navigation", "Navigation")
104     Выходит из ближайшего цикла или switch — break;
105   Ветка EFocusCause::SetDirectly
106     Записывает в CauseText значение LOCTEXT("FocusCause_SetDirectly", "SetDirectly")
107     Выходит из ближайшего цикла или switch — break;
108   Ветка EFocusCause::Cleared
109     Записывает в CauseText значение LOCTEXT("FocusCause_Cleared", "Cleared")
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EFocusCause::OtherWidgetLostFocus
112     Записывает в CauseText значение LOCTEXT("FocusCause_OtherWidgetLostFocus", "OtherWidgetLostFocus")
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EFocusCause::WindowActivate
115     Записывает в CauseText значение LOCTEXT("FocusCause_WindowActivate", "WindowActivate")
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118     Вызывает ensureMsgf(false, TEXT("A focus case was not handled."))
121 Объявляет — const int32 UserIndex = FocusEvent.GetUser();
123 Объявляет — const FText OldFocusedWidgetText = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(OldFocusedWidget.Get()));
124 Объявляет — const FText NewFocusedWidgetText = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(NewFocusedWidget.Get()));
126 Возвращает FText::Format( FocusEventFormat, FocusEventText, UserIndex, CauseText, OldFocusedWidgetText, NewFocusedWidgetText )
```

<a id="sym-1565749"></a>

## FSlateDebuggingNavigationEventArgs::FSlateDebuggingNavigationEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 136 · function

```
FSlateDebuggingNavigationEventArgs::FSlateDebuggingNavigationEventArgs(const FNavigationEvent & InNavigationEvent,const FNavigationReply & InNavigationReply,const FWidgetPath & InNavigationSource,const TSharedPtr<SWidget> & InDestinationWidget,const ESlateDebuggingNavigationMethod InNavigationMethod)
```

AST · строки 136–148

```
142 Инициализирует — : NavigationEvent(InNavigationEvent) , NavigationReply(InNavigationReply) , NavigationSource(InNavigationSource) , DestinationWidget(InDestinationWidget) , NavigationMethod(InNavigationMethod)
147 Пустое тело функции.
```

<a id="sym-1565750"></a>

## FSlateDebuggingNavigationEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 150 · function

```
FText FSlateDebuggingNavigationEventArgs::ToText() const
```

AST · строки 150–169

```
152 Объявляет — static const FText NavEventFormat = LOCTEXT("NavEventFormat", "Navigation User({4}) Source({0}:{1}) | {5} | {2} -> {3}");
154 Объявляет — const FText SourceWidgetText = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(&NavigationSource.GetLastWidget().Get()));
155 Объявляет — const FText DestinationWidgetText = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(DestinationWidget.Get()));
156 Объявляет — const FText NavigationTypeText = StaticEnum<EUINavigation>()->GetDisplayNameTextByValue((int64)NavigationEvent.GetNavigationType());
157 Объявляет — const FText NavigationGenesisText = StaticEnum<ENavigationGenesis>()->GetDisplayNameTextByValue((int64)NavigationEvent.GetNavigationGenesis());
158 Объявляет — const FText NavigationMethodText = StaticEnum<ESlateDebuggingNavigationMethod>()->GetDisplayNameTextByValue((int64)NavigationMethod);
160 Возвращает FText::Format( NavEventFormat, NavigationGenesisText, NavigationTypeText, SourceWidgetText, DestinationWidgetText, NavigationEvent.GetUserIndex(), NavigationMethodText )
```

<a id="sym-1565751"></a>

## FSlateDebuggingWarningEventArgs::FSlateDebuggingWarningEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 171 · function

```
FSlateDebuggingWarningEventArgs::FSlateDebuggingWarningEventArgs(const FText & InWarning,const TSharedPtr<SWidget> & InOptionalContextWidget)
```

AST · строки 171–177

```
174 Инициализирует — : Warning(InWarning) , OptionalContextWidget(InOptionalContextWidget)
176 Пустое тело функции.
```

<a id="sym-1565752"></a>

## FSlateDebuggingWarningEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 179 · function

```
FText FSlateDebuggingWarningEventArgs::ToText() const
```

AST · строки 179–190

```
181 Объявляет — static const FText InputEventFormat = LOCTEXT("WarningEventFormat", "{0} (Widget: {1})");
183 Объявляет — const FText ContextWidget = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(OptionalContextWidget.Get()));
185 Возвращает FText::Format( InputEventFormat, Warning, ContextWidget )
```

<a id="sym-1565753"></a>

## FSlateDebuggingMouseCaptureEventArgs::FSlateDebuggingMouseCaptureEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 192 · function

```
FSlateDebuggingMouseCaptureEventArgs::FSlateDebuggingMouseCaptureEventArgs(bool InCaptured,uint32 InUserIndex,uint32 InPointerIndex,const TSharedPtr<const SWidget> & InCapturingWidget)
```

AST · строки 192–202

```
197 Инициализирует — : Captured(InCaptured) , UserIndex(InUserIndex) , PointerIndex(InPointerIndex) , CaptureWidget(InCapturingWidget)
201 Пустое тело функции.
```

<a id="sym-1565754"></a>

## FSlateDebuggingMouseCaptureEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 204 · function

```
FText FSlateDebuggingMouseCaptureEventArgs::ToText() const
```

AST · строки 204–218

```
206 Объявляет — static const FText StateChangeEventFormat = LOCTEXT("StateChangeEventFormat", "{0}({1}:{2}) : {3}");
208 Объявляет — const FText StateText = Captured ? LOCTEXT("MouseCaptured", "Mouse Captured") : LOCTEXT("MouseCaptureLost", "Mouse Capture Lost");
209 Объявляет — const FText SourceWidget = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(CaptureWidget.Get()));
211 Возвращает FText::Format( StateChangeEventFormat, StateText, UserIndex, PointerIndex, SourceWidget )
```

<a id="sym-1565755"></a>

## FSlateDebuggingCursorQueryEventArgs::FSlateDebuggingCursorQueryEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 220 · function

```
FSlateDebuggingCursorQueryEventArgs::FSlateDebuggingCursorQueryEventArgs(const TSharedPtr<const SWidget> & InWidgetOverridingCursor,const FCursorReply & InReply)
```

AST · строки 220–224

```
221 Инициализирует — : WidgetOverridingCursor(InWidgetOverridingCursor) , Reply(InReply)
223 Пустое тело функции.
```

<a id="sym-1565756"></a>

## FSlateDebuggingCursorQueryEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 226 · function

```
FText FSlateDebuggingCursorQueryEventArgs::ToText() const
```

AST · строки 226–250

```
228 Объявляет — const FText ContextWidget = FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(WidgetOverridingCursor.Get()));
230 Объявляет — FText EventText;
231 Если (Reply.GetCursorWidget().IsValid())
233   Объявляет — static const FText InputEventFormat = LOCTEXT("CursorChangedToWidget", "{0} To Widget: {0} (Widget: {1})");
234   Записывает в EventText значение FText::Format( InputEventFormat, FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(Reply.GetCursorWidget().Get())), ContextWidget )
240 Иначе
242   Объявляет — static const FText InputEventFormat = LOCTEXT("CursorChangedToCursor", "Cursor Changed: To Type: {0} (By Widget: {1})");
243   Записывает в EventText значение FText::Format( InputEventFormat, FText::FromString(StaticEnum<EMouseCursor::Type>()->GetNameStringByValue((int64)Reply.GetCursorType())), ContextWidget )
249 Возвращает EventText
```

<a id="sym-1565757"></a>

## LexToString

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 252 · function

```
FString LexToString(ESlateDebuggingInvalidateRootReason InValue)
```

AST · строки 252–271

```
254 Если (InValue == ESlateDebuggingInvalidateRootReason::None)
256   Возвращает TEXT("None")
258 Если (InValue == (ESlateDebuggingInvalidateRootReason)0xFF)
260   Возвращает TEXT("All")
263 Объявляет — TStringBuilder<512> Result;
264 Операция — #define ENUM_CASE_TO_STRING(Enum) if (EnumHasAnyFlags(InValue, ESlateDebuggingInvalidateRootReason::Enum)) { if (Result.Len() != 0) { Result.AppendChar(TEXT('|')); } Result.Append(TEXT(#Enum)); }
265 Вызывает ENUM_CASE_TO_STRING(ChildOrder)
266 Вызывает ENUM_CASE_TO_STRING(Root)
267 Вызывает ENUM_CASE_TO_STRING(ScreenPosition)
268 Операция — #undef ENUM_CASE_TO_STRING
270 Возвращает Result.ToString()
```

<a id="sym-1565758"></a>

## LexTryParseString

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 273 · function

```
bool LexTryParseString(ESlateDebuggingInvalidateRootReason & OutValue,const TCHAR * Buffer)
```

AST с фрагментами · строки 273–314

```
275 Объявляет — bool bResult = false;
276 Объявляет — ESlateDebuggingInvalidateRootReason Value = ESlateDebuggingInvalidateRootReason::None;
277 Объявляет — auto ParseResult = [&bResult, &Value](FStringView& SubString) { SubString.TrimStartAndEndInline(); if (SubString.Equals(TEXT("All"), ESearchCase::IgnoreCase)) { Value = (ESlateDebuggingInvalidateRootReason)0xFF; return; } if (SubString.Equals(TEXT("Any"), ESearchCase::IgnoreCase)) { Value = (ESlateDebuggingInvalidateRootReason)0xFF; return; } #define ENUM_CASE_FROM_STRING(Enum) if (SubString.Equals(TEXT(#Enum), ESearchCase::IgnoreCase)) { Value |= ESlateDebuggingInvalidateRootReason::Enum; return; } ENUM_CASE_FROM_STRING(None) ENUM_CASE_FROM_STRING(ChildOrder) ENUM_CASE_FROM_STRING(Root) ENUM_CASE_FROM_STRING(ScreenPosition) bResult = false; #undef ENUM_CASE_FROM_STRING };
293 Если (Buffer && *Buffer)
295   Записывает в bResult значение true
296   Цикл с условием — while (const TCHAR* At = FCString::Strchr(Buffer, TEXT('|')))
298     Объявляет — FStringView SubString{ Buffer, UE_PTRDIFF_TO_INT32(At - Buffer) };
299     Вызывает ParseResult(SubString)
300     Записывает в Buffer значение At + 1
302   Если (*Buffer)
304     Объявляет — FStringView SubString{ Buffer };
305     Вызывает ParseResult(SubString)
309 Если (bResult)
311   Записывает в OutValue значение Value
313 Возвращает bResult
```

<a id="sym-1565759"></a>

## LexTryParseString::__anon315f41640102

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 278 · function

```
LexTryParseString::__anon315f41640102(FStringView& SubString)
```

Лямбда AST с фрагментами · строки 278–291

```
277 Захват лямбды — [&bResult, &Value]
279 Вызывает SubString.TrimStartAndEndInline()
281 Если (SubString.Equals(TEXT("All"), ESearchCase::IgnoreCase))
281   Записывает в Value значение (ESlateDebuggingInvalidateRootReason)0xFF
281   Завершает вызов без значения
282 Если (SubString.Equals(TEXT("Any"), ESearchCase::IgnoreCase))
282   Записывает в Value значение (ESlateDebuggingInvalidateRootReason)0xFF
282   Завершает вызов без значения
284 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (SubString.Equals(TEXT(#Enum), ESearchCase::IgnoreCase)) { Value |= ESlateDebuggingInvalidateRootReason::Enum; return; }
285 Вызывает ENUM_CASE_FROM_STRING(None)
286 Вызывает ENUM_CASE_FROM_STRING(ChildOrder)
287 Вызывает ENUM_CASE_FROM_STRING(Root)
288 Обновляет ENUM_CASE_FROM_STRING(ScreenPosition) операцией bResult = с false
290 Операция — #undef ENUM_CASE_FROM_STRING
```

<a id="sym-1565760"></a>

## LexFromString

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 316 · function

```
void LexFromString(ESlateDebuggingInvalidateRootReason & OutValue,const TCHAR * Buffer)
```

AST · строки 316–320

```
318 Записывает в OutValue значение ESlateDebuggingInvalidateRootReason::None
319 Вызывает LexTryParseString(OutValue, Buffer)
```

<a id="sym-1565761"></a>

## FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 322 · function

```
FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs(const SWidget * InWidgetInvalidated,const SWidget * InWidgetInvalidateInvestigator,EInvalidateWidgetReason InInvalidateReason)
```

AST · строки 322–331

```
326 Инициализирует — : WidgetInvalidated(InWidgetInvalidated) , WidgetInvalidateInvestigator(InWidgetInvalidateInvestigator) , InvalidateWidgetReason(InInvalidateReason) , InvalidateInvalidationRootReason(ESlateDebuggingInvalidateRootReason::None)
330 Пустое тело функции.
```

<a id="sym-1565762"></a>

## FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 333 · function

```
FSlateDebuggingInvalidateArgs::FSlateDebuggingInvalidateArgs(const SWidget * InWidgetInvalidated,const SWidget * InWidgetInvalidateInvestigator,ESlateDebuggingInvalidateRootReason InInvalidateReason)
```

AST · строки 333–342

```
337 Инициализирует — : WidgetInvalidated(InWidgetInvalidated) , WidgetInvalidateInvestigator(InWidgetInvalidateInvestigator) , InvalidateWidgetReason(EInvalidateWidgetReason::None) , InvalidateInvalidationRootReason(InInvalidateReason)
341 Пустое тело функции.
```

<a id="sym-1565763"></a>

## FSlateDebuggingWidgetUpdatedEventArgs::FSlateDebuggingWidgetUpdatedEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 344 · function

```
FSlateDebuggingWidgetUpdatedEventArgs::FSlateDebuggingWidgetUpdatedEventArgs(const SWidget * InWidget,EWidgetUpdateFlags InUpdateFlags,bool bInFromPaint)
```

AST · строки 344–352

```
348 Инициализирует — : Widget(InWidget) , UpdateFlags(InUpdateFlags) , bFromPaint(bInFromPaint)
351 Пустое тело функции.
```

<a id="sym-1565764"></a>

## FSlateDebuggingElementTypeAddedEventArgs::FSlateDebuggingElementTypeAddedEventArgs

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 354 · function

```
FSlateDebuggingElementTypeAddedEventArgs::FSlateDebuggingElementTypeAddedEventArgs(const FSlateWindowElementList & InElementList,int32 InElementIndex,EElementType InElementType)
```

AST · строки 354–362

```
358 Инициализирует — : ElementList(InElementList) , ElementIndex(InElementIndex) , ElementType(InElementType)
361 Пустое тело функции.
```

<a id="sym-1565765"></a>

## FSlateDebuggingWidgetUpdatedEventArgs::ToText

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 364 · function

```
FText FSlateDebuggingWidgetUpdatedEventArgs::ToText() const
```

AST · строки 364–392

```
366 Объявляет — TArray<FText> UpdateText;
367 Если (EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsVolatilePaint))
369   Вызывает UpdateText.Add( LOCTEXT("NeedsVolatilePaint", "Volatile Repaint"))
371 Иначе
371   Если (EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsRepaint))
373     Вызывает UpdateText.Add(LOCTEXT("NeedsRepaint", "Repaint"))
375   Иначе
375     Если (EnumHasAllFlags(UpdateFlags, EWidgetUpdateFlags::NeedsActiveTimerUpdate|EWidgetUpdateFlags::NeedsTick ))
377       Вызывает UpdateText.Add(LOCTEXT("NeedsTickNeedsActiveTimerUpdate", "Active Timer and Tick"))
379     Иначе
379       Если (EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsActiveTimerUpdate))
381         Вызывает UpdateText.Add(LOCTEXT("NeedsActiveTimerUpdate", "Active Timer"))
383       Иначе
383         Если (EnumHasAnyFlags(UpdateFlags, EWidgetUpdateFlags::NeedsTick))
385           Вызывает UpdateText.Add(LOCTEXT("NeedsTick", "Tick"))
388 Возвращает FText::Format( LOCTEXT("WidgetUpdatedEventFormat", "{0} {1}"), FText::Join(FText::FromString(TEXT("|")), UpdateText), FText::FromString(FReflectionMetaData::GetWidgetDebugInfo(Widget)))
```

<a id="sym-1565766"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 434 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWidgetMouseCaptureEvent,const FSlateDebuggingMouseCaptureEventArgs &)
```

Явное объявление · строки 434–434

```
Объявляет многоадресный делегат. Аргументы объявления — (FWidgetMouseCaptureEvent,const FSlateDebuggingMouseCaptureEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1565767"></a>

## FSlateDebugging::BroadcastWarning

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 440 · function

```
void FSlateDebugging::BroadcastWarning(const FText & WarningText,const TSharedPtr<SWidget> & OptionalContextWidget)
```

AST · строки 440–446

```
442 Если (Warning.IsBound())
444   Вызывает Warning.Broadcast(FSlateDebuggingWarningEventArgs(WarningText, OptionalContextWidget))
```

<a id="sym-1565768"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 448 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply)
```

AST · строки 448–458

```
450 Если (InReply.IsEventHandled() && InputEvent.IsBound())
452   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, InReply, TSharedPtr<SWidget>(), FString()))
454 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
456   Вызывает Event->OnInputEvent(InputEventType, InReply, TSharedPtr<SWidget>())
```

<a id="sym-1565769"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 460 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const TSharedPtr<SWidget> & HandlerWidget)
```

AST · строки 460–470

```
462 Если (InputEvent.IsBound())
464   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, FReply::Handled(), HandlerWidget, FString()))
466 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
468   Вызывает Event->OnInputEvent(InputEventType, FReply::Handled(), HandlerWidget)
```

<a id="sym-1565770"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 472 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget)
```

AST · строки 472–482

```
474 Если (InReply.IsEventHandled() && InputEvent.IsBound())
476   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, InReply, HandlerWidget, FString()))
478 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
480   Вызывает Event->OnInputEvent(InputEventType, InReply, HandlerWidget)
```

<a id="sym-1565771"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 484 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const FString & AdditionalContent)
```

AST · строки 484–494

```
486 Если (InReply.IsEventHandled() && InputEvent.IsBound())
488   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, InReply, HandlerWidget, AdditionalContent))
490 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
492   Вызывает Event->OnInputEvent(InputEventType, InReply, HandlerWidget)
```

<a id="sym-1565772"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 496 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const FName & AdditionalContent)
```

AST · строки 496–506

```
498 Если (InReply.IsEventHandled() && InputEvent.IsBound())
500   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, InReply, HandlerWidget, AdditionalContent.ToString()))
502 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
504   Вызывает Event->OnInputEvent(InputEventType, InReply, HandlerWidget)
```

<a id="sym-1565773"></a>

## FSlateDebugging::BroadcastInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 508 · function

```
void FSlateDebugging::BroadcastInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const FReply & InReply,const TSharedPtr<SWidget> & HandlerWidget,const TCHAR AdditionalContent)
```

AST · строки 508–518

```
510 Если (InReply.IsEventHandled() && InputEvent.IsBound())
512   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, InReply, HandlerWidget, FString::ConstructFromPtrSize(&AdditionalContent, 1)))
514 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
516   Вызывает Event->OnInputEvent(InputEventType, InReply, HandlerWidget)
```

<a id="sym-1565774"></a>

## FSlateDebugging::BroadcastNoReplyInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 520 · function

```
void FSlateDebugging::BroadcastNoReplyInputEvent(ESlateDebuggingInputEvent InputEventType,const FInputEvent * InInputEvent,const TSharedPtr<SWidget> & HandlerWidget)
```

AST · строки 520–530

```
522 Если (InputEvent.IsBound())
524   Вызывает InputEvent.Broadcast(FSlateDebuggingInputEventArgs(InputEventType, InInputEvent, FReply::Unhandled(), HandlerWidget, TEXT("")))
526 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
528   Вызывает Event->OnInputEvent(InputEventType, FReply::Unhandled(), HandlerWidget)
```

<a id="sym-1565775"></a>

## FSlateDebugging::BroadcastPreProcessInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 532 · function

```
void FSlateDebugging::BroadcastPreProcessInputEvent(ESlateDebuggingInputEvent InputEventType,const TCHAR * InputPrecessorName,bool bHandled)
```

AST · строки 532–538

```
534 Перебор — for (IWidgetInputRoutingEvent* Event : RoutingEvents)
536   Вызывает Event->OnPreProcessInput(InputEventType, InputPrecessorName, bHandled)
```

<a id="sym-1565776"></a>

## FSlateDebugging::FScopeProcessInputEvent::FScopeProcessInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 540 · function

```
FSlateDebugging::FScopeProcessInputEvent::FScopeProcessInputEvent(ESlateDebuggingInputEvent InInputEvent,const FInputEvent & Event)
```

Границы Ctags · строки 540–547

```
543 Перебор — for (IWidgetInputRoutingEvent* RoutingEvent : FSlateDebugging::RoutingEvents)
545   Вызывает RoutingEvent->OnProcessInput(InputEvent, Event)
```

<a id="sym-1565777"></a>

## FSlateDebugging::FScopeProcessInputEvent::~FScopeProcessInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 549 · function

```
FSlateDebugging::FScopeProcessInputEvent::~FScopeProcessInputEvent()
```

Границы Ctags · строки 549–555

```
551 Перебор — for (IWidgetInputRoutingEvent* RoutingEvent : FSlateDebugging::RoutingEvents)
553   Вызывает RoutingEvent->OnInputProcessed(InputEvent)
```

<a id="sym-1565778"></a>

## FSlateDebugging::FScopeRouteInputEvent::FScopeRouteInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 557 · function

```
FSlateDebugging::FScopeRouteInputEvent::FScopeRouteInputEvent(ESlateDebuggingInputEvent InInputEvent,const FName & RoutingType)
```

Границы Ctags · строки 557–564

```
560 Перебор — for (IWidgetInputRoutingEvent* RoutingEvent : FSlateDebugging::RoutingEvents)
562   Вызывает RoutingEvent->OnRouteInput(InputEvent, RoutingType)
```

<a id="sym-1565779"></a>

## FSlateDebugging::FScopeRouteInputEvent::~FScopeRouteInputEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 566 · function

```
FSlateDebugging::FScopeRouteInputEvent::~FScopeRouteInputEvent()
```

Границы Ctags · строки 566–572

```
568 Перебор — for (IWidgetInputRoutingEvent* RoutingEvent : FSlateDebugging::RoutingEvents)
570   Вызывает RoutingEvent->OnInputRouted(InputEvent)
```

<a id="sym-1565780"></a>

## FSlateDebugging::RegisterWidgetInputRoutingEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 574 · function

```
void FSlateDebugging::RegisterWidgetInputRoutingEvent(IWidgetInputRoutingEvent * Event)
```

AST · строки 574–578

```
576 Вызывает check(Event)
577 Вызывает RoutingEvents.Add(Event)
```

<a id="sym-1565781"></a>

## FSlateDebugging::UnregisterWidgetInputRoutingEvent

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 580 · function

```
void FSlateDebugging::UnregisterWidgetInputRoutingEvent(IWidgetInputRoutingEvent * Event)
```

AST · строки 580–584

```
582 Вызывает check(Event)
583 Вызывает RoutingEvents.RemoveSwap(Event)
```

<a id="sym-1565782"></a>

## FSlateDebugging::BroadcastFocusChanging

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 586 · function

```
void FSlateDebugging::BroadcastFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

AST · строки 586–592

```
588 Если (FocusEvent.IsBound())
590   Вызывает FocusEvent.Broadcast(FSlateDebuggingFocusEventArgs(ESlateDebuggingFocusEvent::FocusChanging, InFocusEvent, InOldFocusedWidgetPath, InOldFocusedWidget, InNewFocusedWidgetPath, InNewFocusedWidget))
```

<a id="sym-1565783"></a>

## FSlateDebugging::BroadcastFocusLost

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 594 · function

```
void FSlateDebugging::BroadcastFocusLost(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

AST · строки 594–600

```
596 Если (FocusEvent.IsBound())
598   Вызывает FocusEvent.Broadcast(FSlateDebuggingFocusEventArgs(ESlateDebuggingFocusEvent::FocusLost, InFocusEvent, InOldFocusedWidgetPath, InOldFocusedWidget, InNewFocusedWidgetPath, InNewFocusedWidget))
```

<a id="sym-1565784"></a>

## FSlateDebugging::BroadcastFocusReceived

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 602 · function

```
void FSlateDebugging::BroadcastFocusReceived(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

AST · строки 602–608

```
604 Если (FocusEvent.IsBound())
606   Вызывает FocusEvent.Broadcast(FSlateDebuggingFocusEventArgs(ESlateDebuggingFocusEvent::FocusReceived, InFocusEvent, InOldFocusedWidgetPath, InOldFocusedWidget, InNewFocusedWidgetPath, InNewFocusedWidget))
```

<a id="sym-1565785"></a>

## FSlateDebugging::BroadcastAttemptNavigation

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 610 · function

```
void FSlateDebugging::BroadcastAttemptNavigation(const FNavigationEvent & InNavigationEvent,const FNavigationReply & InNavigationReply,const FWidgetPath & InNavigationSource,const TSharedPtr<SWidget> & InDestinationWidget,ESlateDebuggingNavigationMethod InNavigationMethod)
```

AST · строки 610–616

```
612 Если (AttemptNavigationEvent.IsBound())
614   Вызывает AttemptNavigationEvent.Broadcast(FSlateDebuggingNavigationEventArgs(InNavigationEvent, InNavigationReply, InNavigationSource, InDestinationWidget, InNavigationMethod))
```

<a id="sym-1565786"></a>

## FSlateDebugging::BroadcastExecuteNavigation

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 618 · function

```
void FSlateDebugging::BroadcastExecuteNavigation()
```

AST · строки 618–624

```
620 Если (ExecuteNavigationEvent.IsBound())
622   Вызывает ExecuteNavigationEvent.Broadcast(FSlateDebuggingExecuteNavigationEventArgs())
```

<a id="sym-1565787"></a>

## FSlateDebugging::BroadcastMouseCapture

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 626 · function

```
void FSlateDebugging::BroadcastMouseCapture(uint32 UserIndex,uint32 PointerIndex,TSharedPtr<const SWidget> InCapturingWidget)
```

AST · строки 626–632

```
628 Если (MouseCaptureEvent.IsBound())
630   Вызывает MouseCaptureEvent.Broadcast(FSlateDebuggingMouseCaptureEventArgs(true, UserIndex, PointerIndex, InCapturingWidget))
```

<a id="sym-1565788"></a>

## FSlateDebugging::BroadcastMouseCaptureLost

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 634 · function

```
void FSlateDebugging::BroadcastMouseCaptureLost(uint32 UserIndex,uint32 PointerIndex,TSharedPtr<const SWidget> InWidgetLostCapture)
```

AST · строки 634–640

```
636 Если (MouseCaptureEvent.IsBound())
638   Вызывает MouseCaptureEvent.Broadcast(FSlateDebuggingMouseCaptureEventArgs(false, UserIndex, PointerIndex, InWidgetLostCapture))
```

<a id="sym-1565789"></a>

## FSlateDebugging::BroadcastCursorQuery

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 642 · function

```
void FSlateDebugging::BroadcastCursorQuery(TSharedPtr<const SWidget> InWidgetOverridingCursor,const FCursorReply & InReply)
```

AST · строки 642–654

```
644 Если (LastCursorQuery.WidgetThatOverrideCursorLast_UnsafeToUseForAnythingButCompare != InWidgetOverridingCursor.Get() || LastCursorQuery.MouseCursor != InReply.GetCursorType() || LastCursorQuery.CursorWidget.Pin() != InReply.GetCursorWidget())
648   Записывает в LastCursorQuery.WidgetThatOverrideCursorLast_UnsafeToUseForAnythingButCompare значение InWidgetOverridingCursor.Get()
649   Записывает в LastCursorQuery.MouseCursor значение InReply.GetCursorType()
650   Записывает в LastCursorQuery.CursorWidget значение InReply.GetCursorWidget()
652   Вызывает CursorChangedEvent.Broadcast(FSlateDebuggingCursorQueryEventArgs(InWidgetOverridingCursor, InReply))
```

<a id="sym-1565790"></a>

## FSlateDebugging::BroadcastWidgetInvalidate

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 656 · function

```
void FSlateDebugging::BroadcastWidgetInvalidate(const SWidget * InWidgetInvalidated,const SWidget * InWidgetInvalidateInvestigator,EInvalidateWidgetReason InInvalidateReason)
```

AST · строки 656–662

```
658 Если (WidgetInvalidateEvent.IsBound())
660   Вызывает WidgetInvalidateEvent.Broadcast(FSlateDebuggingInvalidateArgs(InWidgetInvalidated, InWidgetInvalidateInvestigator, InInvalidateReason))
```

<a id="sym-1565791"></a>

## FSlateDebugging::BroadcastInvalidationRootInvalidate

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 664 · function

```
void FSlateDebugging::BroadcastInvalidationRootInvalidate(const SWidget * InWidgetInvalidated,const SWidget * InWidgetInvalidateInvestigator,ESlateDebuggingInvalidateRootReason InInvalidateReason)
```

AST · строки 664–670

```
666 Если (WidgetInvalidateEvent.IsBound())
668   Вызывает WidgetInvalidateEvent.Broadcast(FSlateDebuggingInvalidateArgs(InWidgetInvalidated, InWidgetInvalidateInvestigator, InInvalidateReason))
```

<a id="sym-1565792"></a>

## FSlateDebugging::BroadcastWidgetUpdated

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 672 · function

```
void FSlateDebugging::BroadcastWidgetUpdated(const SWidget * Invalidated,EWidgetUpdateFlags UpdateFlags)
```

AST · строки 672–678

```
674 Если (WidgetUpdatedEvent.IsBound())
676   Вызывает WidgetUpdatedEvent.Broadcast(FSlateDebuggingWidgetUpdatedEventArgs(Invalidated, UpdateFlags, false))
```

<a id="sym-1565793"></a>

## FSlateDebugging::BroadcastWidgetUpdatedByPaint

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 680 · function

```
void FSlateDebugging::BroadcastWidgetUpdatedByPaint(const SWidget * Invalidated,EWidgetUpdateFlags UpdateFlags)
```

AST · строки 680–686

```
682 Если (WidgetUpdatedEvent.IsBound())
684   Вызывает WidgetUpdatedEvent.Broadcast(FSlateDebuggingWidgetUpdatedEventArgs(Invalidated, UpdateFlags, true))
```

<a id="sym-1565794"></a>

## FSlateDebugging::GetAllWidgets

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 688 · function

```
const TArray<const SWidget * > & FSlateDebugging::GetAllWidgets()
```

Границы Ctags · строки 688–696

```
690 Ветка препроцессора — #if UE_WITH_SLATE_DEBUG_WIDGETLIST
691   Возвращает UE::Slate::FWidgetList::GetAllWidgets()
692   Ветка препроцессора — #else
693     Объявляет — static const TArray<const SWidget*> EmptyArray;
694     Возвращает EmptyArray
```

<a id="sym-1565795"></a>

## FSlateDebugging::ExportWidgetList

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 698 · function

```
void FSlateDebugging::ExportWidgetList(FStringView Filename)
```

AST · строки 698–703

```
700 Ветка препроцессора — #if UE_WITH_SLATE_DEBUG_WIDGETLIST
701   Вызывает UE::Slate::FWidgetList::ExportToCSV(*WriteToString<256>(Filename))
```

<a id="sym-1565796"></a>

## FSlateDebugging::IncrementInvalidationPanelCount

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 709 · function

```
void FSlateDebugging::IncrementInvalidationPanelCount(bool bCanCache,bool bCanUseDynamic,bool bSupportsInvalidation)
```

AST · строки 709–725

```
711 Если (!bCanCache)
713   Завершает вызов без значения
716 Операция — ++NoInvalidationPanels
717 Если (bCanUseDynamic)
719   Операция — ++NoDynamicInvalidationPanels
720   Если (bSupportsInvalidation)
722     Операция — ++NoDynamicInvalidationPanelsSupportingInvalidation
```

<a id="sym-1565797"></a>

## FSlateDebugging::ResetInvalidationPanelCount

Source/Runtime/SlateCore/Private/Debugging/SlateDebugging.cpp, строка 727 · function

```
void FSlateDebugging::ResetInvalidationPanelCount()
```

AST · строки 727–732

```
729 Записывает в NoInvalidationPanels значение 0
730 Записывает в NoDynamicInvalidationPanels значение 0
731 Записывает в NoDynamicInvalidationPanelsSupportingInvalidation значение 0
```

<a id="sym-1565798"></a>

## UE::Slate::FLogAllWidgetsDebugInfoFlags::Parse

Source/Runtime/SlateCore/Private/Debugging/WidgetList.cpp, строка 48 · function

```
void UE::Slate::FLogAllWidgetsDebugInfoFlags::Parse(const FString & Arg)
```

AST · строки 48–104

```
50 Если (FParse::Bool(*Arg, TEXT("Debug="), bDebug))
52   Завершает вызов без значения
55 Если (FParse::Bool(*Arg, TEXT("Paint="), bPaint))
57   Завершает вызов без значения
60 Если (FParse::Bool(*Arg, TEXT("Proxy="), bProxy))
62   Завершает вызов без значения
65 Если (FParse::Bool(*Arg, TEXT("Children="), bChildren))
67   Завершает вызов без значения
70 Если (FParse::Bool(*Arg, TEXT("Parent="), bParent))
72   Завершает вызов без значения
75 Если (FParse::Bool(*Arg, TEXT("ToolTip="), bToolTip))
77   Завершает вызов без значения
80 Если (FParse::Bool(*Arg, TEXT("Cursor="), bCursor))
82   Завершает вызов без значения
85 Если (FParse::Bool(*Arg, TEXT("SlateAttribute="), bSlateAttribute))
87   Завершает вызов без значения
90 Если (FParse::Bool(*Arg, TEXT("MouseEvents="), bMouseEventsHandler))
92   Завершает вызов без значения
95 Если (FParse::Bool(*Arg, TEXT("ActiveTimers="), bActiveTimers))
97   Завершает вызов без значения
100 Если (FParse::Bool(*Arg, TEXT("RenderTransform="), bRenderTransform))
102   Завершает вызов без значения
```

<a id="sym-1565799"></a>

## UE::Slate::LogAllWidgetsDebugInfoImpl

Source/Runtime/SlateCore/Private/Debugging/WidgetList.cpp, строка 107 · function

```
void UE::Slate::LogAllWidgetsDebugInfoImpl(FOutputDevice & Ar,const FLogAllWidgetsDebugInfoFlags & DebugInfoFlags)
```

AST · строки 107–319

```
109 Объявляет — TStringBuilder<1024> MessageBuilder;
111 Операция — MessageBuilder << TEXT("Pointer;DebugInfo")
112 Если (DebugInfoFlags.bDebug)
114   Операция — MessageBuilder << TEXT(";Type;WidgetPath;ReadableLocation")
116 Если (DebugInfoFlags.bPaint)
118   Операция — MessageBuilder << TEXT(";LastPaintFrame;LayerId;AllottedGeometryAbsoluteSizeX;AllottedGeometryAbsoluteSizeY")
120 Если (DebugInfoFlags.bProxy)
122   Операция — MessageBuilder << TEXT(";InvalidationRootPointer;InvalidationRootDebugInfo;ProxyIndex")
124 Если (DebugInfoFlags.bChildren)
126   Операция — MessageBuilder << TEXT(";NumAllChildren;NumChildren")
128 Если (DebugInfoFlags.bParent)
130   Операция — MessageBuilder << TEXT(";ParentPointer;ParentDebugInfo")
132 Если (DebugInfoFlags.bToolTip)
134   Операция — MessageBuilder << TEXT(";ToolTipIsSet;ToolTipIsEmpty")
136 Если (DebugInfoFlags.bCursor)
138   Операция — MessageBuilder << TEXT(";CursorIsSet;CursorValue")
140 Если (DebugInfoFlags.bSlateAttribute)
142   Операция — MessageBuilder << TEXT(";NumSlateAttribute;NumSlateCollaspedAttribute")
144 Если (DebugInfoFlags.bMouseEventsHandler)
146   Операция — MessageBuilder << TEXT(";MouseButtonDown;MouseButtonUp;MouseMove;MouseDblClick;MouseEnter;MouseLeave")
148 Если (DebugInfoFlags.bActiveTimers)
150   Операция — MessageBuilder << TEXT(";HasActiveTimers")
152 Если (DebugInfoFlags.bRenderTransform)
154   Операция — MessageBuilder << TEXT(";RenderTransformSet;RenderTransformPivot")
157 Вызывает Ar.Log(MessageBuilder.ToString())
159 Объявляет — const TArray<const SWidget*>& WidgetList = FWidgetList::GetAllWidgets();
160 Перебор — for (const SWidget* Widget : WidgetList)
162   Вызывает MessageBuilder.Reset()
164   Вызывает MessageBuilder.Appendf(TEXT("%p"), (void*)Widget)
165   Операция — MessageBuilder << TEXT(";")
166   Операция — MessageBuilder << FReflectionMetaData::GetWidgetDebugInfo(Widget)
168   Если (DebugInfoFlags.bDebug)
170     Операция — MessageBuilder << TEXT(";")
171     Операция — MessageBuilder << Widget->GetTypeAsString()
172     Операция — MessageBuilder << TEXT(";")
173     Операция — MessageBuilder << FReflectionMetaData::GetWidgetPath(Widget)
174     Операция — MessageBuilder << TEXT(";")
175     Операция — MessageBuilder << Widget->GetReadableLocation()
178   Если (DebugInfoFlags.bPaint)
180     Объявляет — FVector2f AbsoluteSize = Widget->GetPersistentState().AllottedGeometry.GetAbsoluteSize();
181     Операция — MessageBuilder << TEXT(";")
182     Операция — MessageBuilder << Widget->Debug_GetLastPaintFrame()
183     Операция — MessageBuilder << TEXT(";")
184     Операция — MessageBuilder << Widget->GetPersistentState().LayerId
185     Операция — MessageBuilder << TEXT(";")
186     Вызывает MessageBuilder.Appendf(TEXT("%f"), AbsoluteSize.X)
187     Операция — MessageBuilder << TEXT(";")
188     Вызывает MessageBuilder.Appendf(TEXT("%f"), AbsoluteSize.Y)
191   Если (DebugInfoFlags.bProxy)
193     Объявляет — const FWidgetProxyHandle& ProxyHandle = Widget->GetProxyHandle();
194     Если (ProxyHandle.IsValid(Widget))
196       Операция — MessageBuilder << TEXT(";")
197       Вызывает MessageBuilder.Appendf(TEXT("%p"), (void*)ProxyHandle.GetInvalidationRootHandle().Advanced_GetInvalidationRootNoCheck())
198       Операция — MessageBuilder << TEXT(";")
199       Операция — MessageBuilder << FReflectionMetaData::GetWidgetDebugInfo(ProxyHandle.GetInvalidationRootHandle().Advanced_GetInvalidationRootNoCheck()->GetInvalidationRootWidget())
200       Операция — MessageBuilder << TEXT(";")
201       Операция — MessageBuilder << ProxyHandle.GetWidgetIndex().ToString()
203     Иначе
205       Операция — MessageBuilder << TEXT(";;;")
209   Если (DebugInfoFlags.bChildren)
211     Операция — MessageBuilder << TEXT(";")
212     Операция — MessageBuilder << const_cast<SWidget*>(Widget)->GetAllChildren()->Num()
213     Операция — MessageBuilder << TEXT(";")
214     Операция — MessageBuilder << const_cast<SWidget*>(Widget)->GetChildren()->Num()
217   Если (DebugInfoFlags.bParent)
219     Объявляет — const SWidget* ParentWidget = Widget->GetParentWidget().Get();
220     Операция — MessageBuilder << TEXT(";")
221     Вызывает MessageBuilder.Appendf(TEXT("%p"), (void*)ParentWidget)
222     Операция — MessageBuilder << TEXT(";")
223     Операция — MessageBuilder << FReflectionMetaData::GetWidgetDebugInfo(ParentWidget)
226   Если (DebugInfoFlags.bToolTip)
228     Если (TSharedPtr<IToolTip> ToolTip = const_cast<SWidget*>(Widget)->GetToolTip())
230       Операция — MessageBuilder << TEXT(";true")
231       Если (ToolTip->IsEmpty())
233         Операция — MessageBuilder << TEXT(";true")
235       Иначе
237         Операция — MessageBuilder << TEXT(";false")
240     Иначе
242       Операция — MessageBuilder << TEXT(";false;false")
246   Если (DebugInfoFlags.bCursor)
248     Если (TSharedPtr<FSlateCursorMetaData> Data = Widget->GetMetaData<FSlateCursorMetaData>())
250       Если (Data->Cursor.IsSet())
252         Объявляет — TOptional<EMouseCursor::Type> Cursor = Data->Cursor.Get();
253         Если (Cursor.IsSet())
255           Операция — MessageBuilder << TEXT(";Set;")
256           Операция — MessageBuilder << static_cast<int32>(Data->Cursor.Get().GetValue())
258         Иначе
260           Операция — MessageBuilder << TEXT(";Optional;0")
263       Иначе
265         Операция — MessageBuilder << TEXT(";MetaData;0")
268     Иначе
270       Операция — MessageBuilder << TEXT(";None;0")
274   Если (DebugInfoFlags.bSlateAttribute)
276     Если (FSlateAttributeMetaData* MetaData = FSlateAttributeMetaData::FindMetaData(*Widget))
278       Операция — MessageBuilder << TEXT(";")
279       Операция — MessageBuilder << MetaData->GetRegisteredAttributeCount()
280       Операция — MessageBuilder << TEXT(";")
281       Операция — MessageBuilder << MetaData->GetRegisteredAffectVisibilityAttributeCount()
283     Иначе
285       Операция — MessageBuilder << TEXT(";0;0")
289   Если (DebugInfoFlags.bMouseEventsHandler)
291     Если (TSharedPtr<FSlateMouseEventsMetaData> Data = Widget->GetMetaData<FSlateMouseEventsMetaData>())
293       Операция — MessageBuilder << (Data->MouseButtonDownHandle.IsBound() ? TEXT(";bound") : TEXT(";"))
294       Операция — MessageBuilder << (Data->MouseButtonUpHandle.IsBound() ? TEXT(";bound") : TEXT(";"))
295       Операция — MessageBuilder << (Data->MouseMoveHandle.IsBound() ? TEXT(";bound") : TEXT(";"))
296       Операция — MessageBuilder << (Data->MouseDoubleClickHandle.IsBound() ? TEXT(";bound") : TEXT(";"))
297       Операция — MessageBuilder << (Data->MouseEnterHandler.IsBound() ? TEXT(";bound") : TEXT(";"))
298       Операция — MessageBuilder << (Data->MouseLeaveHandler.IsBound() ? TEXT(";bound") : TEXT(";"))
300     Иначе
302       Операция — MessageBuilder << TEXT(";;;;;;")
306   Если (DebugInfoFlags.bActiveTimers)
308     Операция — MessageBuilder << (Widget->HasActiveTimers() ? TEXT(";true") : TEXT(";false"))
311   Если (DebugInfoFlags.bRenderTransform)
313     Операция — MessageBuilder << (Widget->GetRenderTransform().IsSet() ? TEXT(";true") : TEXT(";false"))
314     Вызывает MessageBuilder.Appendf(TEXT("%f,%f;"), Widget->GetRenderTransformPivot().X, Widget->GetRenderTransformPivot().Y)
317   Вызывает Ar.Log(MessageBuilder.ToString())
```

<a id="sym-1565800"></a>

## UE::Slate::LogAllWidgetsDebugInfo

Source/Runtime/SlateCore/Private/Debugging/WidgetList.cpp, строка 321 · function

```
void UE::Slate::LogAllWidgetsDebugInfo(const TArray<FString> & Args,UWorld *,FOutputDevice & Ar)
```

AST · строки 321–345

```
323 Объявляет — FLogAllWidgetsDebugInfoFlags DebugInfoFlags;
324 Объявляет — FString OutputFilename;
325 Перебор — for (const FString& Arg : Args)
327   Если (FParse::Value(*Arg, TEXT("File="), OutputFilename))
329     Переходит к следующей итерации — continue;
332   Вызывает DebugInfoFlags.Parse(Arg)
335 Если (OutputFilename.Len() > 0)
337   Объявляет — FOutputDeviceFile OutputDeviceFile {*FPaths::Combine(FPaths::ProjectSavedDir(), OutputFilename), true};
338   Вызывает OutputDeviceFile.SetSuppressEventTag(true)
339   Вызывает LogAllWidgetsDebugInfoImpl(OutputDeviceFile, DebugInfoFlags)
341 Иначе
343   Вызывает LogAllWidgetsDebugInfoImpl(Ar, DebugInfoFlags)
```

<a id="sym-1565801"></a>

## UE::Slate::FWidgetList::ExportToCSV

Source/Runtime/SlateCore/Private/Debugging/WidgetList.cpp, строка 355 · function

```
void UE::Slate::FWidgetList::ExportToCSV(FStringView OutputFilename)
```

AST · строки 355–378

```
357 Если (OutputFilename.Len() == 0)
359   Завершает вызов без значения
362 Объявляет — FLogAllWidgetsDebugInfoFlags Flags;
363 Записывает в Flags.bDebug значение true
364 Записывает в Flags.bPaint значение true
365 Записывает в Flags.bProxy значение true
366 Записывает в Flags.bChildren значение true
367 Записывает в Flags.bParent значение true
368 Записывает в Flags.bToolTip значение true
369 Записывает в Flags.bCursor значение true
370 Записывает в Flags.bSlateAttribute значение true
371 Записывает в Flags.bMouseEventsHandler значение true
372 Записывает в Flags.bActiveTimers значение true
374 Объявляет — FOutputDeviceFile OutputDeviceFile(*WriteToString<256>(OutputFilename), true /*bDisableBackup*/);
375 Вызывает OutputDeviceFile.SetSuppressEventTag(true)
377 Вызывает LogAllWidgetsDebugInfoImpl(OutputDeviceFile, Flags)
```

<a id="sym-1565802"></a>

## UE::Slate::FWidgetList::AddWidget

Source/Runtime/SlateCore/Private/Debugging/WidgetList.h, строка 25 · function

```
void UE::Slate::FWidgetList::AddWidget(const SWidget * Widget)
```

Передаёт управление AllWidgets.Add с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает AllWidgets.Add(Widget)
```

<a id="sym-1565803"></a>

## UE::Slate::FWidgetList::RemoveWidget

Source/Runtime/SlateCore/Private/Debugging/WidgetList.h, строка 26 · function

```
void UE::Slate::FWidgetList::RemoveWidget(const SWidget * Widget)
```

Передаёт управление AllWidgets.RemoveSingleSwap с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает AllWidgets.RemoveSingleSwap(Widget)
```

<a id="sym-1565804"></a>

## UE::Slate::FWidgetList::GetAllWidgets

Source/Runtime/SlateCore/Private/Debugging/WidgetList.h, строка 28 · function

```
const TArray<const SWidget * > & UE::Slate::FWidgetList::GetAllWidgets()
```

Границы Ctags · строки 28–28

```
28 Возвращает AllWidgets
```

<a id="sym-1565805"></a>

## UE::Slate::FWidgetList::ExportToCSV

Source/Runtime/SlateCore/Private/Debugging/WidgetList.h, строка 30 · prototype

```
void UE::Slate::FWidgetList::ExportToCSV(FStringView FileName)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565801)

<a id="sym-1565806"></a>

## UE::Slate::FWidgetList::FWidgetList

Source/Runtime/SlateCore/Private/Debugging/WidgetList.h, строка 33 · prototype

```
UE::Slate::FWidgetList::FWidgetList()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1565807"></a>

## TSlateElementSortedArray::operator []

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 26 · function

```
ElementParamType TSlateElementSortedArray::operator [](SizeType Index) const
```

AST · строки 26–29

```
28 Возвращает Data.GetData()[Index]
```

<a id="sym-1565808"></a>

## TSlateElementSortedArray::Empty

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 33 · function

```
void TSlateElementSortedArray::Empty(SizeType ExpectedNumElements=0)
```

Передаёт управление Data.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Data.Empty(ExpectedNumElements)
```

<a id="sym-1565809"></a>

## TSlateElementSortedArray::IsValidIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 39 · function

```
bool TSlateElementSortedArray::IsValidIndex(SizeType Index) const
```

Возвращает результат Data.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Data.IsValidIndex(Index)
```

<a id="sym-1565810"></a>

## TSlateElementSortedArray::Num

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 45 · function

```
SizeType TSlateElementSortedArray::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Data.Num()
```

<a id="sym-1565811"></a>

## TSlateElementSortedArray::Find

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 57 · function

```
SizeType TSlateElementSortedArray::Find(ElementParamType Item) const
```

AST · строки 57–60

```
59 Возвращает Algo::BinarySearch(Data, Item, SortPredicate())
```

<a id="sym-1565812"></a>

## TSlateElementSortedArray::Contains

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 68 · function

```
bool TSlateElementSortedArray::Contains(ElementParamType Item) const
```

AST · строки 68–71

```
70 Возвращает Find(Item) != INDEX_NONE
```

<a id="sym-1565813"></a>

## TSlateElementSortedArray::FindLowerBound

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 76 · function

```
SizeType TSlateElementSortedArray::FindLowerBound(ElementParamType Value) const
```

AST · строки 76–80

```
78 Объявляет — const SizeType FoundIndex = Algo::LowerBound(Data, Value, SortPredicate());
79 Возвращает Data.IsValidIndex(FoundIndex) ? FoundIndex : INDEX_NONE
```

<a id="sym-1565814"></a>

## TSlateElementSortedArray::FindUpperBound

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 85 · function

```
SizeType TSlateElementSortedArray::FindUpperBound(ElementParamType Value) const
```

AST · строки 85–89

```
87 Объявляет — const SizeType FoundIndex = Algo::UpperBound(Data, Value, SortPredicate());
88 Возвращает Data.IsValidIndex(FoundIndex) ? FoundIndex : INDEX_NONE
```

<a id="sym-1565815"></a>

## TSlateElementSortedArray::InsertUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 98 · function

```
SizeType TSlateElementSortedArray::InsertUnique(ElementParamType Item)
```

AST · строки 98–106

```
100 Объявляет — SizeType LowerBoundIndex = Algo::LowerBound(Data, Item, SortPredicate());
101 Если (LowerBoundIndex >= Num() || SortPredicate()(Item, Data.GetData()[LowerBoundIndex]))
103   Возвращает Data.Insert(Item, LowerBoundIndex)
105 Возвращает 0
```

<a id="sym-1565816"></a>

## TSlateElementSortedArray::AddUnsorted

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 115 · function

```
SizeType TSlateElementSortedArray::AddUnsorted(ElementType Item)
```

Возвращает результат Data.Add с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Data.Add(Item)
```

<a id="sym-1565817"></a>

## TSlateElementSortedArray::RemoveSingle

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 126 · function

```
SizeType TSlateElementSortedArray::RemoveSingle(ElementParamType Item)
```

AST · строки 126–135

```
128 Объявляет — SizeType Index = Find(Item);
129 Если (Index != INDEX_NONE)
131   Вызывает Data.RemoveAt(Index, EAllowShrinking::No)
132   Возвращает 1
134 Возвращает 0
```

<a id="sym-1565818"></a>

## TSlateElementSortedArray::RemoveAt

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 146 · function

```
void TSlateElementSortedArray::RemoveAt(SizeType Index,CountType Count)
```

Передаёт управление Data.RemoveAt с аргументами Index, Count, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Data.RemoveAt(Index, Count, EAllowShrinking::No)
```

<a id="sym-1565819"></a>

## TSlateElementSortedArray::Sort

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 152 · function

```
void TSlateElementSortedArray::Sort()
```

AST · строки 152–155

```
154 Вызывает Algo::Sort(Data, SortPredicate())
```

<a id="sym-1565820"></a>

## TSlateElementSortedArray::begin

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 163 · function

```
RangedForConstIteratorType TSlateElementSortedArray::begin() const
```

Возвращает результат Data.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает Data.begin()
```

<a id="sym-1565821"></a>

## TSlateElementSortedArray::end

Source/Runtime/SlateCore/Private/FastUpdate/SlateElementSortedArray.h, строка 164 · function

```
RangedForConstIteratorType TSlateElementSortedArray::end() const
```

Возвращает результат Data.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает Data.end()
```

<a id="sym-1565822"></a>

## DumpUpdateList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 30 · prototype

```
void DumpUpdateList(const FSlateInvalidationWidgetList & FastWidgetPathList,const TArray<FSlateInvalidationWidgetHeapElement> &)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565884)

<a id="sym-1565823"></a>

## __anondb0a0de30102

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 42 · function

```
__anondb0a0de30102()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Записывает в GSlateInvalidationRootDumpUpdateListOnce значение true
```

<a id="sym-1565824"></a>

## LogPreInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 51 · prototype

```
void LogPreInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565885)

<a id="sym-1565825"></a>

## LogPrepassInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 59 · prototype

```
void LogPrepassInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565886)

<a id="sym-1565826"></a>

## LogPostInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 67 · prototype

```
void LogPostInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565887)

<a id="sym-1565827"></a>

## VerifyWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 77 · prototype

```
void VerifyWidgetList(TSharedRef<SWidget> RootWidget,FSlateInvalidationRootHandle InvalidationRootHandle,FSlateInvalidationWidgetList & WidgetList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565888)

<a id="sym-1565828"></a>

## VerifyHittest

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 99 · prototype

```
void VerifyHittest(SWidget * InvalidationRootWidget,FSlateInvalidationWidgetList & WidgetList,FHittestGrid * HittestGrid)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565889)

<a id="sym-1565829"></a>

## VerifyWidgetVisibility

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 107 · prototype

```
void VerifyWidgetVisibility(FSlateInvalidationWidgetList & WidgetList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565893)

<a id="sym-1565830"></a>

## VerifyWidgetVolatile

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 115 · prototype

```
void VerifyWidgetVolatile(FSlateInvalidationWidgetList & WidgetList,TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565895)

<a id="sym-1565831"></a>

## VerifyWidgetsUpdateList_BeforeProcessPreUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 123 · prototype

```
void VerifyWidgetsUpdateList_BeforeProcessPreUpdate(const TSharedRef<SWidget> &,FSlateInvalidationWidgetList *,FSlateInvalidationWidgetPreHeap *,FSlateInvalidationWidgetPostHeap *,TArray<FSlateInvalidationWidgetHeapElement> &)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565898)

<a id="sym-1565832"></a>

## VerifyWidgetsUpdateList_ProcessPrepassUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 124 · prototype

```
void VerifyWidgetsUpdateList_ProcessPrepassUpdate(FSlateInvalidationWidgetList *,FSlateInvalidationWidgetPrepassHeap *,FSlateInvalidationWidgetPostHeap *)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565901)

<a id="sym-1565833"></a>

## VerifyWidgetsUpdateList_BeforeProcessPostUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 125 · prototype

```
void VerifyWidgetsUpdateList_BeforeProcessPostUpdate(const TSharedRef<SWidget> &,FSlateInvalidationWidgetList *,FSlateInvalidationWidgetPreHeap *,FSlateInvalidationWidgetPostHeap *,TArray<FSlateInvalidationWidgetHeapElement> &)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565903)

<a id="sym-1565834"></a>

## VerifyWidgetsUpdateList_AfterProcessPostUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 126 · prototype

```
void VerifyWidgetsUpdateList_AfterProcessPostUpdate(const TSharedRef<SWidget> &,FSlateInvalidationWidgetList *,FSlateInvalidationWidgetPreHeap *,FSlateInvalidationWidgetPostHeap *,TArray<FSlateInvalidationWidgetHeapElement> &)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565906)

<a id="sym-1565835"></a>

## VerifySlateAttribute_BeforeUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 134 · prototype

```
void VerifySlateAttribute_BeforeUpdate(FSlateInvalidationWidgetList & FastWidgetPathList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565907)

<a id="sym-1565836"></a>

## VerifySlateAttribute_AfterUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 135 · prototype

```
void VerifySlateAttribute_AfterUpdate(const FSlateInvalidationWidgetList & FastWidgetPathList)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565909)

<a id="sym-1565837"></a>

## VerifyCachedElementDataList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 150 · prototype

```
void VerifyCachedElementDataList(const FSlateInvalidationRoot * InvalidationRoot)
```

[Разбор связанной реализации](symbols-1566.md#sym-1565910)

<a id="sym-1565838"></a>

## UE::Slate::Private::EInvalidateWidgetReason_HasPreUpdateFlag

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 189 · function

```
bool UE::Slate::Private::EInvalidateWidgetReason_HasPreUpdateFlag(EInvalidateWidgetReason InvalidateReason)
```

Возвращает результат EnumHasAnyFlags с аргументами InvalidateReason, PreInvalidationReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает EnumHasAnyFlags(InvalidateReason, PreInvalidationReason)
```

<a id="sym-1565839"></a>

## UE::Slate::Private::EInvalidateWidgetReason_HasPostUpdateFlag

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 194 · function

```
bool UE::Slate::Private::EInvalidateWidgetReason_HasPostUpdateFlag(EInvalidateWidgetReason InvalidateReason)
```

AST · строки 194–199

```
196 Операция — static_assert(std::is_same<std::underlying_type_t<EInvalidateWidgetReason>, uint8>::value, "EInvalidateWidgetReason is not a uint8");
197 Объявляет — const uint8 AnyPostUpdate = (0xFF & ~(uint8)EInvalidateWidgetReason::AttributeRegistration);
198 Возвращает (((uint8)InvalidateReason & AnyPostUpdate) != 0)
```

<a id="sym-1565840"></a>

## FSlateInvalidationRoot::FSlateInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 208 · function

```
FSlateInvalidationRoot::FSlateInvalidationRoot()
```

AST · строки 208–240

```
209 Инициализирует — : CachedViewOffset(0.0f, 0.0f) , CachedElementData(new FSlateCachedElementData) , InvalidationRootWidget(nullptr) , RootHittestGrid(nullptr) , CachedMaxLayerId(0) , bNeedsSlowPath(true) , bNeedScreenPositionShift(false) , bProcessingPreUpdate(false) , bProcessingAttributeUpdate(false) , bProcessingPrepassUpdate(false) , bProcessingPostUpdate(false) , bBuildingWidgetList(false) , bProcessingChildOrderInvalidation(false) , bDeferInvalidateAllWidgetsAndClearResources(TOptional<bool>{}) #if WITH_SLATE_DEBUGGING , LastPaintType(ESlateInvalidationPaintType::None) , PerformanceStat()
228 Записывает в InvalidationRootHandle значение FSlateInvalidationRootHandle(GSlateInvalidationRootListInstance.AddInvalidationRoot(this))
229 Вызывает FSlateApplicationBase::Get().OnInvalidateAllWidgets().AddRaw(this, &FSlateInvalidationRoot::HandleInvalidateAllWidgets)
231 Объявляет — const FSlateInvalidationWidgetList::FArguments Arg = { GSlateInvalidationWidgetListMaxArrayElements, GSlateInvalidationWidgetListNumberElementLeftBeforeSplitting };
232 Записывает в FastWidgetPathList значение MakeUnique<FSlateInvalidationWidgetList>(InvalidationRootHandle, Arg)
233 Записывает в WidgetsNeedingPreUpdate значение MakeUnique<FSlateInvalidationWidgetPreHeap>(*FastWidgetPathList)
234 Записывает в WidgetsNeedingPrepassUpdate значение MakeUnique<FSlateInvalidationWidgetPrepassHeap>(*FastWidgetPathList)
235 Записывает в WidgetsNeedingPostUpdate значение MakeUnique<FSlateInvalidationWidgetPostHeap>(*FastWidgetPathList)
237 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
238   Вызывает SetLastPaintType(ESlateInvalidationPaintType::None)
```

<a id="sym-1565841"></a>

## FSlateInvalidationRoot::~FSlateInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 242 · function

```
FSlateInvalidationRoot::~FSlateInvalidationRoot()
```

AST · строки 242–262

```
244 Вызывает ClearAllFastPathData(true)
246 Ветка препроцессора — #if UE_SLATE_DEBUGGING_CLEAR_ALL_FAST_PATH_DATA
247   Вызывает ensure(FastWidgetPathToClearedBecauseOfDelay.Num() == 0)
250 Если (FSlateApplicationBase::IsInitialized())
252   Вызывает FSlateApplicationBase::Get().OnInvalidateAllWidgets().RemoveAll(this)
254   Вызывает FSlateApplicationBase::Get().GetRenderer()->DestroyCachedFastPathElementData(CachedElementData)
256 Иначе
258   Операция — delete CachedElementData
261 Вызывает GSlateInvalidationRootListInstance.RemoveInvalidationRoot(InvalidationRootHandle.GetUniqueId())
```

<a id="sym-1565842"></a>

## FSlateInvalidationRoot::AddReferencedObjects

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 264 · function

```
void FSlateInvalidationRoot::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление CachedElementData->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает CachedElementData->AddReferencedObjects(Collector)
```

<a id="sym-1565843"></a>

## FSlateInvalidationRoot::GetReferencerName

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 269 · function

```
FString FSlateInvalidationRoot::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSlateInvalidationRoot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает TEXT("FSlateInvalidationRoot")
```

<a id="sym-1565844"></a>

## FSlateInvalidationRoot::InvalidateRootChildOrder

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 274 · function

```
void FSlateInvalidationRoot::InvalidateRootChildOrder(const SWidget * Investigator)
```

AST · строки 274–288

```
277 Вызывает FastWidgetPathList->Reset()
278 Вызывает WidgetsNeedingPreUpdate->Reset(false)
279 Вызывает WidgetsNeedingPrepassUpdate->Reset(false)
280 Вызывает WidgetsNeedingPostUpdate->Reset(false)
281 Вызывает InvalidationRootWidget->Invalidate(EInvalidateWidgetReason::Prepass)
282 Записывает в bNeedsSlowPath значение true
284 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
285   Вызывает FSlateDebugging::BroadcastInvalidationRootInvalidate(InvalidationRootWidget, Investigator, ESlateDebuggingInvalidateRootReason::ChildOrder)
287 Вызывает UE_TRACE_SLATE_ROOT_CHILDORDER_INVALIDATED(InvalidationRootWidget, Investigator)
```

<a id="sym-1565845"></a>

## FSlateInvalidationRoot::InvalidateRootLayout

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 290 · function

```
void FSlateInvalidationRoot::InvalidateRootLayout(const SWidget * Investigator)
```

AST · строки 290–299

```
292 Вызывает InvalidationRootWidget->Invalidate(EInvalidateWidgetReason::Prepass)
293 Записывает в bNeedsSlowPath значение true
295 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
296   Вызывает FSlateDebugging::BroadcastInvalidationRootInvalidate(InvalidationRootWidget, Investigator, ESlateDebuggingInvalidateRootReason::Root)
298 Вызывает UE_TRACE_SLATE_ROOT_INVALIDATED(InvalidationRootWidget, Investigator)
```

<a id="sym-1565846"></a>

## FSlateInvalidationRoot::InvalidateWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 301 · function

```
void FSlateInvalidationRoot::InvalidateWidget(FWidgetProxy & Proxy,EInvalidateWidgetReason InvalidateReason)
```

AST · строки 301–342

```
303 Вызывает ensureMsgf(bProcessingChildOrderInvalidation == false, TEXT("A widget got invalidated while building the childorder."))
305 Если (bProcessingAttributeUpdate)
307   Если (!FSlateAttributeBase::IsInvalidateWidgetReasonSupported(InvalidateReason))
309     Вызывает ensureMsgf(false, TEXT("An invalid invalidation occurred while processing the widget attributes. That may result in an infinite loop."))
310     Завершает вызов без значения
314 Если (!bNeedsSlowPath)
316   Обновляет Proxy.CurrentInvalidateReason операцией |= с InvalidateReason
317   Если (UE::Slate::Private::EInvalidateWidgetReason_HasPreUpdateFlag(InvalidateReason))
319     Вызывает WidgetsNeedingPreUpdate->HeapPushUnique(Proxy)
322   Если (!bProcessingPrepassUpdate && !bProcessingPostUpdate && EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Prepass))
324     Вызывает ensureMsgf(Proxy.GetWidget() && Proxy.GetWidget()->NeedsPrepass(), TEXT("A Prepass invalidation occurs and the widget doesn't have the NeedsPrepass flag."))
325     Вызывает ensureMsgf(EnumHasAnyFlags(InvalidateReason, EInvalidateWidgetReason::Layout), TEXT("The Prepass invalidation should include a Layout invalidation."))
326     Вызывает WidgetsNeedingPrepassUpdate->PushBackUnique(Proxy)
329   Если (UE::Slate::Private::EInvalidateWidgetReason_HasPostUpdateFlag(InvalidateReason))
331     Вызывает WidgetsNeedingPostUpdate->PushBackOrHeapUnique(Proxy)
335   Объявляет — SWidget* WidgetPtr = Proxy.GetWidget();
336   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
337     Вызывает FSlateDebugging::BroadcastWidgetInvalidate(WidgetPtr, nullptr, InvalidateReason)
339   Вызывает UE_TRACE_SLATE_WIDGET_INVALIDATED(WidgetPtr, nullptr, InvalidateReason)
```

<a id="sym-1565847"></a>

## FSlateInvalidationRoot::InvalidateScreenPosition

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 344 · function

```
void FSlateInvalidationRoot::InvalidateScreenPosition(const SWidget * Investigator)
```

AST · строки 344–351

```
346 Записывает в bNeedScreenPositionShift значение true
348 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
349   Вызывает FSlateDebugging::BroadcastInvalidationRootInvalidate(InvalidationRootWidget, Investigator, ESlateDebuggingInvalidateRootReason::ScreenPosition)
```

<a id="sym-1565848"></a>

## FSlateInvalidationRoot::GetFastPathWidgetListRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 353 · function

```
const TSharedPtr<SWidget> FSlateInvalidationRoot::GetFastPathWidgetListRoot() const
```

AST · строки 353–356

```
355 Возвращает GetFastPathWidgetList().GetRoot().Pin()
```

<a id="sym-1565849"></a>

## FSlateInvalidationRoot::PaintInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 358 · function

```
FSlateInvalidationResult FSlateInvalidationRoot::PaintInvalidationRoot(const FSlateInvalidationContext & Context)
```

AST · строки 358–465

```
360 Объявляет — const int32 LayerId = 0;
362 Вызывает check(InvalidationRootWidget)
363 Вызывает check(RootHittestGrid)
365 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
366   Вызывает SetLastPaintType(ESlateInvalidationPaintType::None)
369 Объявляет — FSlateInvalidationResult Result;
371 Если (Context.bAllowFastPathUpdate)
373   Вызывает Context.WindowElementList->PushCachedElementData(*CachedElementData)
376 Объявляет — TSharedRef<SWidget> RootWidget = GetRootWidget();
378 Если (bNeedScreenPositionShift)
380   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidateScreenPosition, FColor::Red)
381   Вызывает AdjustWidgetsDesktopGeometry(Context.PaintArgs->GetWindowToDesktopTransform())
382   Записывает в bNeedScreenPositionShift значение false
385 Объявляет — EFlowDirection NewFlowDirection = GSlateFlowDirection;
386 Если (RootWidget->GetFlowDirectionPreference() == EFlowDirectionPreference::Inherit)
388   Записывает в NewFlowDirection значение GSlateFlowDirectionShouldFollowCultureByDefault ? FLayoutLocalization::GetLocalizedLayoutDirection() : RootWidget->ComputeFlowDirection()
390 Объявляет — TGuardValue<EFlowDirection> FlowGuard(GSlateFlowDirection, NewFlowDirection);
391 Если (!Context.bAllowFastPathUpdate || bNeedsSlowPath || GSlateIsInInvalidationSlowPath)
393   Вызывает SCOPED_NAMED_EVENT(Slate_PaintSlowPath, FColor::Red)
396   Вызывает ClearAllFastPathData(!Context.bAllowFastPathUpdate)
398   Записывает в GSlateIsOnFastUpdatePath значение false
399   Записывает в bNeedsSlowPath значение false
401   Записывает в CachedViewOffset значение Context.ViewOffset
404   Если (Context.bAllowFastPathUpdate)
406     Объявляет — TGuardValue<bool> InSlowPathGuard(GSlateIsInInvalidationSlowPath, true);
408     Вызывает BuildFastPathWidgetList(RootWidget)
412   Записывает в CachedMaxLayerId значение PaintSlowPath(Context)
413   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
414     Вызывает SetLastPaintType(ESlateInvalidationPaintType::Slow)
418   Записывает в Result.bRepaintedWidgets значение true
420 Иначе
420   Если (!FastWidgetPathList->IsEmpty())
423     Вызывает check(RootWidget == FastWidgetPathList->GetRoot().Pin())
425     Записывает в Result.bRepaintedWidgets значение PaintFastPath(Context)
428 Ветка препроцессора — #if UE_SLATE_WITH_DYNAMIC_INVALIDATION
429   Если (!bNeedsSlowPath)
432     Записывает в bNeedsSlowPath значение !CanCacheThisFrame()
438 Если (!bNeedsSlowPath && WidgetsNeedingPreUpdate->Num() > 0)
440   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_PreUpdate, FColor::Blue)
441   Вызывает ProcessPreUpdate()
444 Если (Context.bAllowFastPathUpdate)
446   Вызывает Context.WindowElementList->PopCachedElementData()
449 Вызывает FinalUpdateList.Reset()
451 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
452   Если (GSlateInvalidationRootVerifyCachedElementDataList && !bNeedsSlowPath)
454     Вызывает VerifyCachedElementDataList(this)
456   Если (GSlateInvalidationRootVerifyHittestGrid && Context.bAllowFastPathUpdate)
458     Вызывает VerifyHittest(InvalidationRootWidget, GetFastPathWidgetList(), GetHittestGrid())
462 Записывает в Result.ViewOffset значение CachedViewOffset
463 Записывает в Result.MaxLayerIdPainted значение CachedMaxLayerId
464 Возвращает Result
```

<a id="sym-1565850"></a>

## FSlateInvalidationRoot::OnWidgetDestroyed

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 467 · function

```
void FSlateInvalidationRoot::OnWidgetDestroyed(const SWidget * Widget)
```

AST · строки 467–479

```
470 Объявляет — const FSlateInvalidationWidgetIndex ProxyIndex = Widget->GetProxyHandle().GetWidgetIndex();
471 Если (FastWidgetPathList->IsValidIndex(ProxyIndex))
473   Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& Proxy = (*FastWidgetPathList)[ProxyIndex];
474   Если (Proxy.IsSameWidget(Widget))
476     Вызывает Proxy.ResetWidget()
```

<a id="sym-1565851"></a>

## FSlateInvalidationRoot::PaintFastPath_AddUniqueSortedToFinalUpdateList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 481 · function

```
void FSlateInvalidationRoot::PaintFastPath_AddUniqueSortedToFinalUpdateList(const FSlateInvalidationWidgetIndex InvalidationWidgetIndex)
```

AST · строки 481–501

```
483 Объявляет — const FSlateInvalidationWidgetSortOrder SortIndex{ *FastWidgetPathList, InvalidationWidgetIndex };
484 Объявляет — int32 BackwardIndex = FinalUpdateList.Num() - 1;
485 Цикл — for (; BackwardIndex >= 0; --BackwardIndex)
487   Объявляет — const FSlateInvalidationWidgetHeapElement NextWidgetElement = FinalUpdateList[BackwardIndex];
488   Если (NextWidgetElement.GetWidgetIndex() == InvalidationWidgetIndex)
491     Завершает вызов без значения
494   Если (NextWidgetElement.GetWidgetSortOrder() > SortIndex)
496     Выходит из ближайшего цикла или switch — break;
500 Вызывает FinalUpdateList.EmplaceAt(BackwardIndex + 1, InvalidationWidgetIndex, SortIndex)
```

<a id="sym-1565852"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::FSlateInvalidationReindexHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 507 · prototype

```
UE::Slate::Private::FSlateInvalidationReindexHeap::FSlateInvalidationReindexHeap()
```

Явное объявление · строки 507–507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1565853"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::FWidgetOrderGreater::operator ()

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 511 · function

```
bool UE::Slate::Private::FSlateInvalidationReindexHeap::FWidgetOrderGreater::operator ()(const FSlateInvalidationWidgetHeapElement & A,const FSlateInvalidationWidgetHeapElement & B) const
```

AST · строки 511–514

```
513 Возвращает A.GetWidgetSortOrder() < B.GetWidgetSortOrder()
```

<a id="sym-1565854"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPush

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 517 · function

```
void UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPush(FSlateInvalidationWidgetHeapElement Element)
```

AST · строки 517–520

```
519 Вызывает Heap.HeapPush(Element, FWidgetOrderGreater())
```

<a id="sym-1565855"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPeek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 522 · function

```
FSlateInvalidationWidgetHeapElement UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPeek()
```

Возвращает результат Heap.HeapTop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает Heap.HeapTop()
```

<a id="sym-1565856"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPopDiscard

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 527 · function

```
void UE::Slate::Private::FSlateInvalidationReindexHeap::HeapPopDiscard()
```

AST · строки 527–530

```
529 Вызывает Heap.HeapPopDiscard(FWidgetOrderGreater(), EAllowShrinking::No)
```

<a id="sym-1565857"></a>

## UE::Slate::Private::FSlateInvalidationReindexHeap::IsEmpty

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 532 · function

```
bool UE::Slate::Private::FSlateInvalidationReindexHeap::IsEmpty() const
```

AST · строки 532–535

```
534 Возвращает Heap.Num() == 0
```

<a id="sym-1565858"></a>

## FSlateInvalidationRoot::PaintFastPath_FixupParentLayerId

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 547 · function

```
void FSlateInvalidationRoot::PaintFastPath_FixupParentLayerId(UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPathContext,const FWidgetProxy & InvalidationWidget,const int32 NewOutgoingLayerId)
```

AST · строки 547–563

```
550 Объявляет — const FSlateInvalidationWidgetIndex ParentInvalidationWidgetIndex = InvalidationWidget.ParentIndex;
551 Если (ParentInvalidationWidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
553   Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& ParentInvalidationWidget = (*FastWidgetPathList)[ParentInvalidationWidgetIndex];
554   Объявляет — SWidget* ParentWidgetPtr = ParentInvalidationWidget.GetWidget();
556   Вызывает check(ParentWidgetPtr)
557   Если (ParentWidgetPtr->GetPersistentState().OutgoingLayerId < NewOutgoingLayerId)
559     Записывает в const_cast<FSlateWidgetPersistentState&>(ParentWidgetPtr->GetPersistentState()).OutgoingLayerId значение NewOutgoingLayerId
560     Вызывает FastPathContext.ReindexUpdateList.HeapPush(FSlateInvalidationWidgetHeapElement{ ParentInvalidationWidgetIndex, FSlateInvalidationWidgetSortOrder{*FastWidgetPathList, ParentInvalidationWidgetIndex} })
```

<a id="sym-1565859"></a>

## FSlateInvalidationRoot::PaintFastPath_FixupLayerId

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 565 · function

```
void FSlateInvalidationRoot::PaintFastPath_FixupLayerId(UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPaintContext,const FWidgetProxy & InvalidationWidget,const int32 NewOutgoingLayerId)
```

AST · строки 565–665

```
568 Если (InvalidationWidget.GetWidget()->GetPersistentState().bDeferredPainting)
570   Завершает вызов без значения
579 Объявляет — bool bFoundAtLeastOneSibling = false;
580 Объявляет — bool bFixupParentLayerId = false;
581 Объявляет — const int32 LayerId = InvalidationWidget.GetWidget()->GetPersistentState().LayerId;
583 Объявляет — FSlateInvalidationWidgetList::FIndexRange ParentWidgetRange;
585 Если (InvalidationWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
587   Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& ParentInvalidationWidget = (*FastWidgetPathList)[InvalidationWidget.ParentIndex];
588   Записывает в ParentWidgetRange значение { *FastWidgetPathList, ParentInvalidationWidget.Index, ParentInvalidationWidget.LeafMostChildIndex }
592 Объявляет — FSlateInvalidationWidgetIndex NextSiblingIndex = FastWidgetPathList->FindNextSibling(InvalidationWidget.Index);
593 Цикл с условием — while (NextSiblingIndex != FSlateInvalidationWidgetIndex::Invalid)
595   Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& NextSiblingInvalidationWidget = (*FastWidgetPathList)[NextSiblingIndex];
596   Объявляет — SWidget* NextSiblingWidgetPtr = NextSiblingInvalidationWidget.GetWidget();
597   Если (NextSiblingInvalidationWidget.Visibility.IsVisible() && NextSiblingWidgetPtr)
600     Если (!NextSiblingWidgetPtr->GetPersistentState().bDeferredPainting)
602       Записывает в bFoundAtLeastOneSibling значение true
606       Объявляет — bool bNextSiblingWillBePainted = false;
607       Цикл — for (int32 BackwardIndex = FinalUpdateList.Num() - 1; BackwardIndex >= 0; --BackwardIndex)
609         Объявляет — const FSlateInvalidationWidgetHeapElement WidgetElement = FinalUpdateList[BackwardIndex];
610         Если (WidgetElement.GetWidgetIndex() == NextSiblingIndex)
612           Записывает в bNextSiblingWillBePainted значение NextSiblingWidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsRepaint | EWidgetUpdateFlags::NeedsVolatilePaint)
613           Выходит из ближайшего цикла или switch — break;
616         Если (ParentWidgetRange.IsValid() && !ParentWidgetRange.Include(WidgetElement.GetWidgetSortOrder()))
618           Выходит из ближайшего цикла или switch — break;
622       Если (bNextSiblingWillBePainted)
625         Если (NextSiblingWidgetPtr->GetPersistentState().LayerId == LayerId)
629         Иначе
629           Если (NextSiblingWidgetPtr->GetPersistentState().LayerId < NewOutgoingLayerId + 1)
633             Записывает в const_cast<FSlateWidgetPersistentState&>(NextSiblingWidgetPtr->GetPersistentState()).LayerId значение NewOutgoingLayerId + 1
635         Выходит из ближайшего цикла или switch — break;
637       Иначе
637         Если (NextSiblingWidgetPtr->GetPersistentState().LayerId == LayerId)
642         Иначе
642           Если (NextSiblingWidgetPtr->GetPersistentState().LayerId < NewOutgoingLayerId + 1)
647             Записывает в const_cast<FSlateWidgetPersistentState&>(NextSiblingWidgetPtr->GetPersistentState()).LayerId значение NewOutgoingLayerId + 1
648             Обновляет NextSiblingWidgetPtr->UpdateFlags операцией |= с EWidgetUpdateFlags::NeedsRepaint
650             Вызывает PaintFastPath_AddUniqueSortedToFinalUpdateList(NextSiblingIndex)
651             Выходит из ближайшего цикла или switch — break;
653           Иначе
656             Выходит из ближайшего цикла или switch — break;
660   Записывает в NextSiblingIndex значение FastWidgetPathList->FindNextSibling(NextSiblingIndex)
664 Вызывает PaintFastPath_FixupParentLayerId(FastPaintContext, InvalidationWidget, NewOutgoingLayerId)
```

<a id="sym-1565860"></a>

## FSlateInvalidationRoot::PaintFastPath_UpdateNextWidget

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 667 · function

```
bool FSlateInvalidationRoot::PaintFastPath_UpdateNextWidget(const FSlateInvalidationContext & Context,UE::Slate::Private::FSlateInvalidationPaintFastPathContext & FastPaintContext)
```

AST · строки 667–723

```
669 Объявляет — bool bNeedsPaint = false;
670 Объявляет — const FSlateInvalidationWidgetIndex MyIndex = FinalUpdateList.Pop(EAllowShrinking::No).GetWidgetIndex();
672 Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[MyIndex];
674 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
675   Если (GSlateInvalidationRootVerifyWidgetsAreUpdatedOnce)
677     Вызывает ensureAlwaysMsgf(!InvalidationWidget.bDebug_Updated, TEXT("VerifyWidgetsAreUpdatedOnce failed. Widget '%s' is going to be updated more than once"), *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget()))
682 Если (InvalidationWidget.Visibility.IsVisible() && InvalidationWidget.GetWidget())
684   Объявляет — const FWidgetProxy::FUpdateResult UpdateResult = InvalidationWidget.Update(*Context.PaintArgs, *Context.WindowElementList);
688   Если (UpdateResult.bPainted)
690     Записывает в bNeedsPaint значение true
694     Объявляет — FSlateInvalidationWidgetList::FIndexRange PaintedWidgetRange{ *FastWidgetPathList, InvalidationWidget.Index, InvalidationWidget.LeafMostChildIndex };
695     Цикл с условием — while (FinalUpdateList.Num() > 0)
697       Объявляет — const int32 LastIndex = FinalUpdateList.Num() - 1;
699       Если (!PaintedWidgetRange.Include(FinalUpdateList[LastIndex].GetWidgetSortOrder()))
701         Выходит из ближайшего цикла или switch — break;
705       Вызывает FinalUpdateList.RemoveAt(LastIndex, EAllowShrinking::No)
710     Если (UpdateResult.NewOutgoingLayerId > UpdateResult.PreviousOutgoingLayerId && GSlateInvalidationEnableReindexLayerId)
712       Если (InvalidationWidget.Visibility.IsVisible() && InvalidationWidget.GetWidget())
714         Вызывает PaintFastPath_FixupLayerId(FastPaintContext, InvalidationWidget, UpdateResult.NewOutgoingLayerId)
718     Записывает в CachedMaxLayerId значение FMath::Max(UpdateResult.NewOutgoingLayerId, CachedMaxLayerId)
722 Возвращает bNeedsPaint
```

<a id="sym-1565861"></a>

## FSlateInvalidationRoot::PaintFastPath

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 725 · function

```
bool FSlateInvalidationRoot::PaintFastPath(const FSlateInvalidationContext & Context)
```

AST · строки 725–852

```
727 Вызывает SCOPED_NAMED_EVENT(SWidget_FastPathUpdate, FColor::Green)
728 Вызывает CSV_SCOPED_TIMING_STAT(Slate, PaintFastPath)
730 Вызывает check(!bNeedsSlowPath)
732 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
733   Если (GSlateInvalidationRootDumpUpdateList || GSlateInvalidationRootDumpUpdateListOnce)
735     Вызывает DumpUpdateList(*FastWidgetPathList, FinalUpdateList)
738 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
739   Если (GSlateInvalidationRootVerifyWidgetsAreUpdatedOnce)
741     Вызывает FastWidgetPathList->ForEachInvalidationWidget([](FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget) { InvalidationWidget.bDebug_Updated = false; })
748 Объявляет — bool bWidgetsNeededRepaint = false;
750 Объявляет — TGuardValue<bool> OnFastPathGuard(GSlateIsOnFastUpdatePath, true);
753 Объявляет — UE::Slate::Private::FSlateInvalidationPaintFastPathContext FastPaintContext;
757 Объявляет — const FSlateInvalidationWidgetIndex FirstWidgetIndex = FastWidgetPathList->FirstIndex();
758 Если (FirstWidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
760   Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& FirstWidgetInvalidationWidget = (*FastWidgetPathList)[FirstWidgetIndex];
762   Если (FinalUpdateList.Num() == 0 || FinalUpdateList.Last().GetWidgetIndex() != FirstWidgetIndex)
764     Если (SWidget* FirstWidgetPtr = FirstWidgetInvalidationWidget.GetWidget())
767       Если (Context.IncomingLayerId > FirstWidgetPtr->GetPersistentState().LayerId)
770         Объявляет — const int32 LayerIdBuffer = 100;
771         Записывает в const_cast<FSlateWidgetPersistentState&>(FirstWidgetPtr->GetPersistentState()).LayerId значение Context.IncomingLayerId + LayerIdBuffer
772         Обновляет FirstWidgetPtr->UpdateFlags операцией |= с EWidgetUpdateFlags::NeedsRepaint
774         Объявляет — const FSlateInvalidationWidgetSortOrder FirstWidgetSortIndex{ *FastWidgetPathList, FirstWidgetIndex };
775         Вызывает FinalUpdateList.Emplace(FirstWidgetIndex, FirstWidgetSortIndex)
783 Цикл с условием — while (FinalUpdateList.Num() > 0 || !FastPaintContext.ReindexUpdateList.IsEmpty())
785   Если (FinalUpdateList.Num() > 0 && !FastPaintContext.ReindexUpdateList.IsEmpty())
787     Объявляет — const FSlateInvalidationWidgetIndex MyReindex = FastPaintContext.ReindexUpdateList.HeapPeek().GetWidgetIndex();
788     Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& ReindexInvalidationWidget = (*FastWidgetPathList)[MyReindex];
790     Объявляет — const FSlateInvalidationWidgetList::FIndexRange ReindexWidgetRange{ *FastWidgetPathList, ReindexInvalidationWidget.Index, ReindexInvalidationWidget.LeafMostChildIndex };
791     Если (ReindexWidgetRange.Include(FinalUpdateList[FinalUpdateList.Num() - 1].GetWidgetSortOrder()))
794       Объявляет — const bool bPainted = PaintFastPath_UpdateNextWidget(Context, FastPaintContext);
795       Записывает в bWidgetsNeededRepaint значение bWidgetsNeededRepaint || bPainted
796       Если (bNeedsSlowPath)
798         Выходит из ближайшего цикла или switch — break;
801     Иначе
804       Вызывает FastPaintContext.ReindexUpdateList.HeapPopDiscard()
805       Объявляет — SWidget* ReindexWidgetPtr = ReindexInvalidationWidget.GetWidget();
806       Если (ReindexInvalidationWidget.Visibility.IsVisible() && ReindexWidgetPtr)
808         Вызывает PaintFastPath_FixupLayerId(FastPaintContext, ReindexInvalidationWidget, ReindexWidgetPtr->GetPersistentState().OutgoingLayerId)
812   Иначе
812     Если (FinalUpdateList.Num() > 0)
814       Объявляет — const bool bPainted = PaintFastPath_UpdateNextWidget(Context, FastPaintContext);
815       Записывает в bWidgetsNeededRepaint значение bWidgetsNeededRepaint || bPainted
816       Если (bNeedsSlowPath)
818         Выходит из ближайшего цикла или switch — break;
821     Иначе
823       Объявляет — const FSlateInvalidationWidgetIndex MyReindex = FastPaintContext.ReindexUpdateList.HeapPeek().GetWidgetIndex();
824       Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& ReindexInvalidationWidget = (*FastWidgetPathList)[MyReindex];
826       Вызывает FastPaintContext.ReindexUpdateList.HeapPopDiscard()
827       Объявляет — SWidget* ReindexWidgetPtr = ReindexInvalidationWidget.GetWidget();
828       Если (ReindexInvalidationWidget.Visibility.IsVisible() && ReindexWidgetPtr)
830         Вызывает PaintFastPath_FixupLayerId(FastPaintContext, ReindexInvalidationWidget, ReindexWidgetPtr->GetPersistentState().OutgoingLayerId)
835 Вызывает FinalUpdateList.Reset()
838 Объявляет — bool bExecuteSlowPath = bNeedsSlowPath;
839 Если (bExecuteSlowPath)
841   Вызывает SCOPED_NAMED_EVENT(Slate_PaintSlowPath, FColor::Red)
842   Вызывает Context.WindowElementList->PopCachedElementData()
843   Вызывает ClearAllFastPathData(true)
844   Записывает в CachedMaxLayerId значение PaintSlowPath(Context)
847 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
848   Вызывает SetLastPaintType(bExecuteSlowPath ? ESlateInvalidationPaintType::Slow : ESlateInvalidationPaintType::Fast)
851 Возвращает bWidgetsNeededRepaint
```

<a id="sym-1565862"></a>

## FSlateInvalidationRoot::PaintFastPath::__anondb0a0de30202

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 742 · function

```
FSlateInvalidationRoot::PaintFastPath::__anondb0a0de30202(FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget)
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — []
743 Записывает в InvalidationWidget.bDebug_Updated значение false
```

<a id="sym-1565863"></a>

## FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 854 · function

```
void FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry(UE::Slate::FDeprecateVector2DParameter WindowToDesktopTransform)
```

AST · строки 854–863

```
856 Объявляет — FSlateLayoutTransform WindowToDesktop(WindowToDesktopTransform);
858 Вызывает FastWidgetPathList->ForEachWidget([WindowToDesktopTransform, &WindowToDesktop](SWidget& Widget) { Widget.PersistentState.DesktopGeometry = Widget.PersistentState.AllottedGeometry; Widget.PersistentState.DesktopGeometry.AppendTransform(WindowToDesktop); })
```

<a id="sym-1565864"></a>

## FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry::__anondb0a0de30302

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 859 · function

```
FSlateInvalidationRoot::AdjustWidgetsDesktopGeometry::__anondb0a0de30302(SWidget& Widget)
```

Лямбда AST · строки 859–862

```
858 Захват лямбды — [WindowToDesktopTransform, &WindowToDesktop]
860 Записывает в Widget.PersistentState.DesktopGeometry значение Widget.PersistentState.AllottedGeometry
861 Вызывает Widget.PersistentState.DesktopGeometry.AppendTransform(WindowToDesktop)
```

<a id="sym-1565865"></a>

## FSlateInvalidationRoot::BuildFastPathWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 865 · function

```
void FSlateInvalidationRoot::BuildFastPathWidgetList(const TSharedRef<SWidget> & RootWidget)
```

AST · строки 865–877

```
867 Объявляет — TGuardValue<bool> Tmp(bBuildingWidgetList, true);
870 Вызывает WidgetsNeedingPreUpdate->Reset(false)
871 Вызывает WidgetsNeedingPrepassUpdate->Reset(false)
872 Вызывает WidgetsNeedingPostUpdate->Reset(false)
873 Вызывает FinalUpdateList.Reset()
876 Вызывает FastWidgetPathList->BuildWidgetList(RootWidget)
```

<a id="sym-1565866"></a>

## FSlateInvalidationRoot::ProcessPreUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 879 · function

```
void FSlateInvalidationRoot::ProcessPreUpdate()
```

AST · строки 879–1090

```
881 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
882   Если (GSlateInvalidationRootVerifyWidgetsUpdateList)
884     Вызывает VerifyWidgetsUpdateList_BeforeProcessPreUpdate(GetRootWidget(), FastWidgetPathList.Get(), WidgetsNeedingPreUpdate.Get(), WidgetsNeedingPostUpdate.Get(), FinalUpdateList)
888 Объявляет — TGuardValue<bool> Tmp(bProcessingPreUpdate, true);
890 Объявляет — TSharedRef<SWidget> RootWidget = GetRootWidget();
891 Если (FastWidgetPathList->GetRoot().Pin() != RootWidget)
893   Вызывает BuildFastPathWidgetList(RootWidget)
896   Вызывает check(RootWidget->GetProxyHandle().IsValid(&RootWidget.Get()))
897   Вызывает WidgetsNeedingPostUpdate->Reset(true)
898   Вызывает RootWidget->Invalidate(EInvalidateWidgetReason::Prepass)
900 Иначе
903   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
904     Если (GSlateInvalidationRootDumpPreInvalidationList)
906       Вызывает UE_LOGF(LogSlate, Log, "Dumping Pre Invalidation List")
907       Вызывает UE_LOGF(LogSlate, Log, "-------------------")
912   Операция — struct FChildOrderInvalidationCallbackImpl : FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback { FChildOrderInvalidationCallbackImpl( const FSlateInvalidationWidgetList& InWidgetList , FSlateInvalidationWidgetPreHeap& InPreUpdate , FSlateInvalidationWidgetPrepassHeap& InPrepassUpdate , FSlateInvalidationWidgetPostHeap& InPostUpdate) : WidgetList(InWidgetList) , PreUpdate(InPreUpdate) , PrepassUpdate(InPrepassUpdate) , PostUpdate(InPostUpdate) {} virtual ~FChildOrderInvalidationCallbackImpl() = default; const FSlateInvalidationWidgetList& WidgetList; FSlateInvalidationWidgetPreHeap& PreUpdate; FSlateInvalidationWidgetPrepassHeap& PrepassUpdate; FSlateInvalidationWidgetPostHeap& PostUpdate; TArray<FSlateInvalidationWidgetPreHeap::FElement*, FConcurrentLinearArrayAllocator> WidgetToResort; virtual void PreChildRemove(const FSlateInvalidationWidgetList::FIndexRange& Range) override { // The widgets got removed from the list. There is no need to update them anymore. //Also, their index will not be valid after this function. PreUpdate.RemoveRange(Range); PostUpdate.RemoveRange(Range); PrepassUpdate.RemoveRange(Range); } using FReIndexOperation = FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation; virtual void ProxiesReIndexed(const FReIndexOperation& Operation) override { // Re-index in Pre and Post list (modify the index and the sort value) FChildOrderInvalidationCallbackImpl const* Self = this; auto ReIndexIfNeeded = [&Operation, Self](FSlateInvalidationWidgetPreHeap::FElement& Element) { if (Operation.GetRange().Include(Element.GetWidgetSortOrder())) { FSlateInvalidationWidgetIndex NewIndex = Operation.ReIndex(Element.GetWidgetIndex()); Element = FSlateInvalidationWidgetPreHeap::FElement{ NewIndex, FSlateInvalidationWidgetSortOrder{ Self->WidgetList, NewIndex } }; } }; PreUpdate.ForEachIndexes(ReIndexIfNeeded); PostUpdate.ForEachIndexes(ReIndexIfNeeded); PrepassUpdate.ForEachIndexes(ReIndexIfNeeded); } using FReSortOperation = FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReSortOperation; virtual void ProxiesPreResort(const FReSortOperation& Operation) override { // The sort order value will change but the order (operator<) is still valid. FChildOrderInvalidationCallbackImpl* Self = this; auto ReSortIfNeeded = [&Operation, Self](FSlateInvalidationWidgetPreHeap::FElement& Element) { if (Operation.GetRange().Include(Element.GetWidgetSortOrder())) { Self->WidgetToResort.Add(&Element); } }; PreUpdate.ForEachIndexes(ReSortIfNeeded); PostUpdate.ForEachIndexes(ReSortIfNeeded); PrepassUpdate.ForEachIndexes(ReSortIfNeeded); } virtual void ProxiesPostResort() { for (FSlateInvalidationWidgetPreHeap::FElement* Element : WidgetToResort) { FSlateInvalidationWidgetIndex Index = Element->GetWidgetIndex(); (*Element) = FSlateInvalidationWidgetPreHeap::FElement{ Index, FSlateInvalidationWidgetSortOrder{ WidgetList, Index } }; } WidgetToResort.Reset(); } }
983   Объявляет — FChildOrderInvalidationCallbackImpl ChildOrderInvalidationCallback{ *FastWidgetPathList, *WidgetsNeedingPreUpdate, *WidgetsNeedingPrepassUpdate, *WidgetsNeedingPostUpdate };
985   Цикл с условием — while(WidgetsNeedingPreUpdate->Num() > 0 && !bNeedsSlowPath)
989     Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = WidgetsNeedingPreUpdate->HeapPop();
990     Объявляет — SWidget* WidgetPtr = nullptr;
991     Объявляет — EInvalidateWidgetReason CurrentInvalidateReason = EInvalidateWidgetReason::None;
995     Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[WidgetIndex];
996     Записывает в WidgetPtr значение InvalidationWidget.GetWidget()
997     Записывает в CurrentInvalidateReason значение InvalidationWidget.CurrentInvalidateReason
1001     Если (WidgetPtr)
1003       Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1004         Если (GSlateInvalidationRootDumpPreInvalidationList)
1006           Вызывает LogPreInvalidationItem(*FastWidgetPathList, WidgetIndex)
1010       Объявляет — bool bIsInvalidationWidgetValid = true;
1011       Если (EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::ChildOrder))
1014         Ветка препроцессора — #if 0
1015           Объявляет — TArray<TTuple<FSlateInvalidationWidgetIndex, FSlateInvalidationWidgetSortOrder, TWeakPtr<SWidget>>, FConcurrentLinearArrayAllocator> PreviousPreUpdate;
1016           Объявляет — TArray<TTuple<FSlateInvalidationWidgetIndex, FSlateInvalidationWidgetSortOrder, TWeakPtr<SWidget>>, FConcurrentLinearArrayAllocator> PreviousPrepassUpdate;
1017           Объявляет — TArray<TTuple<FSlateInvalidationWidgetIndex, FSlateInvalidationWidgetSortOrder, TWeakPtr<SWidget>>, FConcurrentLinearArrayAllocator> PreviousPostUpdate;
1018           Вызывает PreviousPreUpdate.Reserve(WidgetsNeedingPreUpdate->Num())
1019           Вызывает PreviousPrepassUpdate.Reserve(WidgetsNeedingPrepassUpdate->Num())
1020           Вызывает PreviousPostUpdate.Reserve(WidgetsNeedingPostUpdate->Num())
1021           Перебор — for (const auto& Element : WidgetsNeedingPreUpdate->GetRaw())
1023             Вызывает ensureAlwaysMsgf(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()), TEXT("The element is invalid"))
1024             Вызывает PreviousPreUpdate.Emplace(Element.GetWidgetIndex(), Element.GetWidgetSortOrder(), (*FastWidgetPathList)[Element.GetWidgetIndex()].GetWidgetAsShared())
1026           Перебор — for (const auto& Element : WidgetsNeedingPrepassUpdate->GetRaw())
1028             Вызывает ensureAlwaysMsgf(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()), TEXT("The element is invalid."))
1029             Вызывает PreviousPrepassUpdate.Emplace(Element.GetWidgetIndex(), Element.GetWidgetSortOrder(), (*FastWidgetPathList)[Element.GetWidgetIndex()].GetWidgetAsShared())
1031           Перебор — for (const auto& Element : WidgetsNeedingPostUpdate->GetRaw())
1033             Вызывает ensureAlwaysMsgf(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()), TEXT("The element is invalid."))
1034             Вызывает PreviousPostUpdate.Emplace(Element.GetWidgetIndex(), Element.GetWidgetSortOrder(), (*FastWidgetPathList)[Element.GetWidgetIndex()].GetWidgetAsShared())
1038         Объявляет — TGuardValue<bool> ProcessChildOrderInvalidationGuardValue(bProcessingChildOrderInvalidation, true);
1039         Записывает в bIsInvalidationWidgetValid значение FastWidgetPathList->ProcessChildOrderInvalidation(WidgetIndex, ChildOrderInvalidationCallback)
1040         Если (bIsInvalidationWidgetValid)
1042           Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[WidgetIndex];
1043           Вызывает EnumRemoveFlags(InvalidationWidget.CurrentInvalidateReason, EInvalidateWidgetReason::ChildOrder)
1047       Если (bIsInvalidationWidgetValid && EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::AttributeRegistration))
1049         Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[WidgetIndex];
1051         Вызывает FastWidgetPathList->ProcessAttributeRegistrationInvalidation(InvalidationWidget)
1052         Вызывает EnumRemoveFlags(InvalidationWidget.CurrentInvalidateReason, EInvalidateWidgetReason::AttributeRegistration)
1055       Если (bIsInvalidationWidgetValid && EnumHasAnyFlags(CurrentInvalidateReason, EInvalidateWidgetReason::Visibility))
1057         Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[WidgetIndex];
1058         Вызывает WidgetPtr->UpdateFastPathVisibility(InvalidationWidget.Visibility.MimicAsParent(), GetHittestGrid())
1064         Вызывает EnumRemoveFlags(InvalidationWidget.CurrentInvalidateReason, EInvalidateWidgetReason::Visibility)
1065         Вызывает EnumAddFlags(InvalidationWidget.CurrentInvalidateReason, EInvalidateWidgetReason::RenderTransform)
1066         Вызывает WidgetsNeedingPostUpdate->PushBackOrHeapUnique(InvalidationWidget)
1074 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1075   Если (GSlateInvalidationRootVerifyWidgetList)
1077     Вызывает VerifyWidgetList(RootWidget, InvalidationRootHandle, GetFastPathWidgetList())
1080   Если (GSlateInvalidationRootVerifyWidgetsIndex)
1082     Вызывает ensureMsgf(FastWidgetPathList->VerifyWidgetsIndex(), TEXT("We failed to verify that every widgets has the correct index."))
1085   Если (GSlateInvalidationRootVerifyValidWidgets)
1087     Вызывает ensureMsgf(FastWidgetPathList->VerifyProxiesWidget(), TEXT("We failed to verify that every WidgetProxy has a valid SWidget"))
```

<a id="sym-1565867"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::FChildOrderInvalidationCallbackImpl

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 914 · function

```
FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::FChildOrderInvalidationCallbackImpl(const FSlateInvalidationWidgetList & InWidgetList,FSlateInvalidationWidgetPreHeap & InPreUpdate,FSlateInvalidationWidgetPrepassHeap & InPrepassUpdate,FSlateInvalidationWidgetPostHeap & InPostUpdate)
```

AST · строки 914–923

```
919 Инициализирует — : WidgetList(InWidgetList) , PreUpdate(InPreUpdate) , PrepassUpdate(InPrepassUpdate) , PostUpdate(InPostUpdate)
923 Пустое тело функции.
```

<a id="sym-1565868"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::~FChildOrderInvalidationCallbackImpl

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 924 · prototype

```
FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::~FChildOrderInvalidationCallbackImpl()
```

Явное объявление · строки 924–924

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1565869"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::PreChildRemove

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 931 · function

```
void FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::PreChildRemove(const FSlateInvalidationWidgetList::FIndexRange & Range)
```

AST · строки 931–938

```
935 Вызывает PreUpdate.RemoveRange(Range)
936 Вызывает PostUpdate.RemoveRange(Range)
937 Вызывает PrepassUpdate.RemoveRange(Range)
```

<a id="sym-1565870"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesReIndexed

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 940 · function

```
void FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesReIndexed(const FReIndexOperation & Operation)
```

AST · строки 940–955

```
943 Объявляет — FChildOrderInvalidationCallbackImpl const* Self = this;
944 Объявляет — auto ReIndexIfNeeded = [&Operation, Self](FSlateInvalidationWidgetPreHeap::FElement& Element) { if (Operation.GetRange().Include(Element.GetWidgetSortOrder())) { FSlateInvalidationWidgetIndex NewIndex = Operation.ReIndex(Element.GetWidgetIndex()); Element = FSlateInvalidationWidgetPreHeap::FElement{ NewIndex, FSlateInvalidationWidgetSortOrder{ Self->WidgetList, NewIndex } }; } };
952 Вызывает PreUpdate.ForEachIndexes(ReIndexIfNeeded)
953 Вызывает PostUpdate.ForEachIndexes(ReIndexIfNeeded)
954 Вызывает PrepassUpdate.ForEachIndexes(ReIndexIfNeeded)
```

<a id="sym-1565871"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesReIndexed::__anondb0a0de30402

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 945 · function

```
FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesReIndexed::__anondb0a0de30402(FSlateInvalidationWidgetPreHeap::FElement& Element)
```

Лямбда AST · строки 945–951

```
944 Захват лямбды — [&Operation, Self]
946 Если (Operation.GetRange().Include(Element.GetWidgetSortOrder()))
948   Объявляет — FSlateInvalidationWidgetIndex NewIndex = Operation.ReIndex(Element.GetWidgetIndex());
949   Записывает в Element значение FSlateInvalidationWidgetPreHeap::FElement{ NewIndex, FSlateInvalidationWidgetSortOrder{ Self->WidgetList, NewIndex } }
```

<a id="sym-1565872"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPreResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 957 · function

```
void FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPreResort(const FReSortOperation & Operation)
```

AST · строки 957–971

```
960 Объявляет — FChildOrderInvalidationCallbackImpl* Self = this;
961 Объявляет — auto ReSortIfNeeded = [&Operation, Self](FSlateInvalidationWidgetPreHeap::FElement& Element) { if (Operation.GetRange().Include(Element.GetWidgetSortOrder())) { Self->WidgetToResort.Add(&Element); } };
968 Вызывает PreUpdate.ForEachIndexes(ReSortIfNeeded)
969 Вызывает PostUpdate.ForEachIndexes(ReSortIfNeeded)
970 Вызывает PrepassUpdate.ForEachIndexes(ReSortIfNeeded)
```

<a id="sym-1565873"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPreResort::__anondb0a0de30502

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 962 · function

```
FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPreResort::__anondb0a0de30502(FSlateInvalidationWidgetPreHeap::FElement& Element)
```

Лямбда AST · строки 962–967

```
961 Захват лямбды — [&Operation, Self]
963 Если (Operation.GetRange().Include(Element.GetWidgetSortOrder()))
965   Вызывает Self->WidgetToResort.Add(&Element)
```

<a id="sym-1565874"></a>

## FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPostResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 972 · function

```
void FSlateInvalidationRoot::ProcessPreUpdate::FChildOrderInvalidationCallbackImpl::ProxiesPostResort()
```

AST · строки 972–980

```
974 Перебор — for (FSlateInvalidationWidgetPreHeap::FElement* Element : WidgetToResort)
976   Объявляет — FSlateInvalidationWidgetIndex Index = Element->GetWidgetIndex();
977   Записывает в (*Element) значение FSlateInvalidationWidgetPreHeap::FElement{ Index, FSlateInvalidationWidgetSortOrder{ WidgetList, Index } }
979 Вызывает WidgetToResort.Reset()
```

<a id="sym-1565875"></a>

## FSlateInvalidationRoot::ProcessAttributeUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1092 · function

```
void FSlateInvalidationRoot::ProcessAttributeUpdate()
```

AST · строки 1092–1160

```
1094 Объявляет — TGuardValue<bool> Tmp(bProcessingAttributeUpdate, true);
1096 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1097   Если (GSlateInvalidationRootVerifySlateAttribute)
1099     Вызывает VerifySlateAttribute_BeforeUpdate(*FastWidgetPathList)
1103 Объявляет — FSlateInvalidationWidgetList::FWidgetAttributeIterator AttributeItt = FastWidgetPathList->CreateWidgetAttributeIterator();
1104 Цикл с условием — while (AttributeItt.IsValid())
1106   Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[AttributeItt.GetCurrentIndex()];
1107   Объявляет — SWidget* WidgetPtr = InvalidationWidget.GetWidget();
1108   Если (ensureAlways(WidgetPtr))
1110     Если (!InvalidationWidget.Visibility.IsCollapseIndirectly())
1113       Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*WidgetPtr, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidation)
1114       Если (!InvalidationWidget.Visibility.IsCollapsed())
1116         Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1117           Вызывает ensureAlwaysMsgf(!GSlateInvalidationRootVerifySlateAttribute || InvalidationWidget.bDebug_AttributeUpdated == false, TEXT("Attribute should only be updated once per frame."))
1118           Записывает в InvalidationWidget.bDebug_AttributeUpdated значение true
1121         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1122           Объявляет — FSlateInvalidationWidgetVisibility PreviousVisibility = InvalidationWidget.Visibility;
1123           Объявляет — FSlateInvalidationWidgetIndex PreviousLeafMostChildIndex = InvalidationWidget.LeafMostChildIndex;
1126         Вызывает FSlateAttributeMetaData::UpdateExceptVisibilityAttributes(*WidgetPtr, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidation)
1127         Вызывает AttributeItt.Advance()
1129         Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1131           Вызывает ensureMsgf(PreviousVisibility == InvalidationWidget.Visibility, TEXT("The visibility of widget '%s' doesn't match the previous visibility after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1133           Вызывает ensureMsgf(PreviousLeafMostChildIndex == InvalidationWidget.LeafMostChildIndex, TEXT("The number of child of widget '%s' doesn't match the previous count after the attribute update."), *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1136       Иначе
1138         Вызывает FSlateAttributeMetaData::ApplyDelayedInvalidation(*WidgetPtr)
1139         Вызывает AttributeItt.Advance()
1142     Иначе
1144       Вызывает FSlateAttributeMetaData::ApplyDelayedInvalidation(*WidgetPtr)
1145       Вызывает AttributeItt.Advance()
1148   Иначе
1150     Вызывает AttributeItt.Advance()
1154 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1155   Если (GSlateInvalidationRootVerifySlateAttribute)
1157     Вызывает VerifySlateAttribute_AfterUpdate(*FastWidgetPathList)
```

<a id="sym-1565876"></a>

## FSlateInvalidationRoot::ProcessPrepassUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1162 · function

```
void FSlateInvalidationRoot::ProcessPrepassUpdate()
```

AST · строки 1162–1221

```
1164 Объявляет — TGuardValue<bool> Tmp(bProcessingPrepassUpdate, true);
1166 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1167   Если (GSlateInvalidationRootDumpPostInvalidationList)
1169     Вызывает UE_LOGF(LogSlate, Log, "Dumping Prepass Invalidation List")
1170     Вызывает UE_LOGF(LogSlate, Log, "-------------------")
1174 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1175   Если (GSlateInvalidationRootVerifyWidgetsUpdateList)
1177     Вызывает VerifyWidgetsUpdateList_ProcessPrepassUpdate(FastWidgetPathList.Get(), WidgetsNeedingPrepassUpdate.Get(), WidgetsNeedingPostUpdate.Get())
1181 Объявляет — FSlateInvalidationWidgetList::FIndexRange PreviousInvalidationWidgetRange;
1184 Цикл с условием — while (WidgetsNeedingPrepassUpdate->Num())
1186   Объявляет — const FSlateInvalidationWidgetPrepassHeap::FElement WidgetElement = WidgetsNeedingPrepassUpdate->HeapPop();
1187   Если (PreviousInvalidationWidgetRange.IsValid())
1190     Если (PreviousInvalidationWidgetRange.Include(WidgetElement.GetWidgetSortOrder()))
1192       Переходит к следующей итерации — continue;
1195   Объявляет — FWidgetProxy& WidgetProxy = (*FastWidgetPathList)[WidgetElement.GetWidgetIndex()];
1196   Записывает в PreviousInvalidationWidgetRange значение FSlateInvalidationWidgetList::FIndexRange(*FastWidgetPathList, WidgetProxy.Index, WidgetProxy.LeafMostChildIndex)
1199   Если (SWidget* WidgetPtr = WidgetProxy.GetWidget())
1201     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1202       Если (GSlateInvalidationRootDumpPrepassInvalidationList)
1204         Вызывает LogPrepassInvalidationItem(*FastWidgetPathList, WidgetElement.GetWidgetIndex())
1208     Если (!WidgetProxy.Visibility.IsCollapsed() && WidgetProxy.bIsVolatilePrepass)
1210       Вызывает WidgetPtr->MarkPrepassAsDirty()
1216     Вызывает WidgetProxy.ProcessPostInvalidation(*WidgetsNeedingPostUpdate, *FastWidgetPathList, *this)
1217     Вызывает EnumRemoveFlags(WidgetProxy.CurrentInvalidateReason, UE::Slate::Private::PostInvalidationReason)
1220 Вызывает WidgetsNeedingPrepassUpdate->Reset(true)
```

<a id="sym-1565877"></a>

## FSlateInvalidationRoot::ProcessPostUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1223 · function

```
bool FSlateInvalidationRoot::ProcessPostUpdate()
```

AST · строки 1223–1278

```
1225 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1226   Если (GSlateInvalidationRootVerifyWidgetsUpdateList)
1228     Вызывает VerifyWidgetsUpdateList_BeforeProcessPostUpdate(GetRootWidget(), FastWidgetPathList.Get(), WidgetsNeedingPreUpdate.Get(), WidgetsNeedingPostUpdate.Get(), FinalUpdateList)
1232 Объявляет — TGuardValue<bool> Tmp(bProcessingPostUpdate, true);
1233 Объявляет — bool bWidgetsNeedRepaint = false;
1235 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1236   Если (GSlateInvalidationRootDumpPostInvalidationList)
1238     Вызывает UE_LOGF(LogSlate, Log, "Dumping Post Invalidation List")
1239     Вызывает UE_LOGF(LogSlate, Log, "-------------------")
1244 Цикл с условием — while (WidgetsNeedingPostUpdate->Num() && !bNeedsSlowPath)
1246   Объявляет — const FSlateInvalidationWidgetPostHeap::FElement WidgetElement = WidgetsNeedingPostUpdate->HeapPop();
1247   Объявляет — FWidgetProxy& WidgetProxy = (*FastWidgetPathList)[WidgetElement.GetWidgetIndex()];
1250   Если (SWidget* WidgetPtr = WidgetProxy.GetWidget())
1252     Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1253       Если (GSlateInvalidationRootDumpPostInvalidationList)
1255         Вызывает LogPostInvalidationItem(*FastWidgetPathList, WidgetElement.GetWidgetIndex())
1259     Обновляет bWidgetsNeedRepaint операцией |= с WidgetProxy.ProcessPostInvalidation(*WidgetsNeedingPostUpdate, *FastWidgetPathList, *this)
1260     Вызывает EnumRemoveFlags(WidgetProxy.CurrentInvalidateReason, UE::Slate::Private::PostInvalidationReason)
1262     Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::AnyUpdate) && WidgetProxy.Visibility.IsVisible())
1264       Вызывает FinalUpdateList.Emplace(WidgetElement.GetWidgetIndex(), WidgetElement.GetWidgetSortOrder())
1268 Вызывает WidgetsNeedingPostUpdate->Reset(true)
1270 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1271   Если (GSlateInvalidationRootVerifyWidgetsUpdateList && !bNeedsSlowPath)
1273     Вызывает VerifyWidgetsUpdateList_AfterProcessPostUpdate(GetRootWidget(), FastWidgetPathList.Get(), WidgetsNeedingPreUpdate.Get(), WidgetsNeedingPostUpdate.Get(), FinalUpdateList)
1277 Возвращает bWidgetsNeedRepaint
```

<a id="sym-1565878"></a>

## FSlateInvalidationRoot::ProcessInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1280 · function

```
bool FSlateInvalidationRoot::ProcessInvalidation()
```

AST · строки 1280–1404

```
1282 Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing, FColor::Blue)
1283 Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1284   Записывает в PerformanceStat значение FPerformanceStat()
1285   Объявляет — FScopedDurationTimer TmpPerformance_ProcessInvalidation(PerformanceStat.InvalidationProcessing);
1288 Объявляет — TGuardValue<bool> OnFastPathGuard(GSlateIsOnFastProcessInvalidation, true);
1290 Объявляет — bool bWidgetsNeedRepaint = false;
1293 Если (!bNeedsSlowPath)
1295   Вызывает check(WidgetsNeedingPreUpdate)
1296   Вызывает check(WidgetsNeedingPrepassUpdate)
1297   Вызывает check(WidgetsNeedingPostUpdate)
1299   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_PreUpdate, FColor::Blue)
1300   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1301     Объявляет — FScopedDurationTimer TmpPerformance(PerformanceStat.WidgetsPreUpdate);
1304   Вызывает ProcessPreUpdate()
1308 Если (!bNeedsSlowPath)
1310   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_AttributeUpdate, FColor::Blue)
1311   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1312     Объявляет — FScopedDurationTimer TmpPerformance(PerformanceStat.WidgetsAttribute);
1315   Вызывает ProcessAttributeUpdate()
1319 Если (!bNeedsSlowPath && WidgetsNeedingPreUpdate->Num() > 0)
1321   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_PreUpdate, FColor::Blue)
1323   Вызывает ProcessPreUpdate()
1326 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1327   Если (GSlateInvalidationRootVerifyWidgetVisibility && !bNeedsSlowPath)
1329     Вызывает VerifyWidgetVisibility(GetFastPathWidgetList())
1333 Если (!bNeedsSlowPath)
1336   Вызывает WidgetsNeedingPrepassUpdate->Heapify()
1337   Вызывает WidgetsNeedingPostUpdate->Heapify()
1339   Цикл — for (FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator Iterator = FastWidgetPathList->CreateWidgetVolatileUpdateIterator(true) ; Iterator.IsValid() ; Iterator.Advance())
1343     Объявляет — FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Iterator.GetCurrentIndex()];
1344     Вызывает WidgetsNeedingPostUpdate->HeapPushUnique(InvalidationWidget)
1345     Если (InvalidationWidget.bIsVolatilePrepass)
1347       Обновляет InvalidationWidget.CurrentInvalidateReason операцией |= с EInvalidateWidgetReason::Layout
1348       Вызывает WidgetsNeedingPrepassUpdate->HeapPushUnique(InvalidationWidget)
1357 Если (!bNeedsSlowPath)
1359   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_PrepassUpdate, FColor::Blue)
1360   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1361     Объявляет — FScopedDurationTimer TmpPerformance(PerformanceStat.WidgetsPrepass);
1364   Вызывает ProcessPrepassUpdate()
1368 Если (!bNeedsSlowPath)
1370   Вызывает FinalUpdateList.Reset(WidgetsNeedingPostUpdate->Num())
1372   Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationProcessing_PostUpdate, FColor::Blue)
1373   Ветка препроцессора — #if WITH_SLATE_DEBUGGING
1374     Объявляет — FScopedDurationTimer TmpPerformance(PerformanceStat.WidgetsUpdate);
1377   Записывает в bWidgetsNeedRepaint значение ProcessPostUpdate()
1380 Если (bDeferInvalidateAllWidgetsAndClearResources.IsSet())
1382   Вызывает HandleInvalidateAllWidgets(bDeferInvalidateAllWidgetsAndClearResources.GetValue())
1383   Записывает в bDeferInvalidateAllWidgetsAndClearResources значение {}
1386 Если (bNeedsSlowPath)
1388   Вызывает WidgetsNeedingPreUpdate->Reset(true)
1389   Вызывает WidgetsNeedingPrepassUpdate->Reset(true)
1390   Вызывает WidgetsNeedingPostUpdate->Reset(true)
1391   Вызывает FinalUpdateList.Reset()
1392   Вызывает CachedElementData->Empty()
1393   Записывает в bWidgetsNeedRepaint значение true
1396 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
1397   Если (GSlateInvalidationRootVerifyWidgetVolatile && !bNeedsSlowPath)
1399     Вызывает VerifyWidgetVolatile(GetFastPathWidgetList(), FinalUpdateList)
1403 Возвращает bWidgetsNeedRepaint
```

<a id="sym-1565879"></a>

## FSlateInvalidationRoot::ClearAllFastPathData

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1406 · function

```
void FSlateInvalidationRoot::ClearAllFastPathData(bool bClearResourcesImmediately)
```

AST · строки 1406–1447

```
1408 Вызывает FastWidgetPathList->ForEachWidget([bClearResourcesImmediately](SWidget& Widget) { Widget.PersistentState.CachedElementHandle = FSlateCachedElementsHandle::Invalid; if (bClearResourcesImmediately) { Widget.FastPathProxyHandle = FWidgetProxyHandle(); } })
1416 Вызывает FastWidgetPathList->Reset()
1418 Ветка препроцессора — #if UE_SLATE_DEBUGGING_CLEAR_ALL_FAST_PATH_DATA
1419   Если (!bClearResourcesImmediately)
1421     Перебор — for (const FWidgetProxy& Proxy : FastWidgetPathList)
1423       Если (SWidget* Widget = Proxy.GetWidget())
1425         Если (Widget->FastPathProxyHandle.IsValid())
1427           Вызывает FastWidgetPathToClearedBecauseOfDelay.Add(Widget)
1432   Иначе
1434     Перебор — for (const FWidgetProxy& Proxy : FastWidgetPathList)
1436       Вызывает FastWidgetPathToClearedBecauseOfDelay.RemoveSingleSwap(Proxy.GetWidget())
1441 Вызывает WidgetsNeedingPreUpdate->Reset(false)
1442 Вызывает WidgetsNeedingPrepassUpdate->Reset(false)
1443 Вызывает WidgetsNeedingPostUpdate->Reset(false)
1444 Вызывает FastWidgetPathList->Empty()
1445 Вызывает CachedElementData->Empty()
1446 Вызывает FinalUpdateList.Empty()
```

<a id="sym-1565880"></a>

## FSlateInvalidationRoot::ClearAllFastPathData::__anondb0a0de30602

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1409 · function

```
FSlateInvalidationRoot::ClearAllFastPathData::__anondb0a0de30602(SWidget& Widget)
```

Лямбда AST · строки 1409–1415

```
1408 Захват лямбды — [bClearResourcesImmediately]
1410 Записывает в Widget.PersistentState.CachedElementHandle значение FSlateCachedElementsHandle::Invalid
1411 Если (bClearResourcesImmediately)
1413   Записывает в Widget.FastPathProxyHandle значение FWidgetProxyHandle()
```

<a id="sym-1565881"></a>

## FSlateInvalidationRoot::SetNeedsSlowPath

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1449 · function

```
void FSlateInvalidationRoot::SetNeedsSlowPath(bool InNeedsSlowPath)
```

Выполняет присваивание bNeedsSlowPath из InNeedsSlowPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1449–1452

```
1451 Записывает в bNeedsSlowPath значение InNeedsSlowPath
```

<a id="sym-1565882"></a>

## FSlateInvalidationRoot::HandleInvalidateAllWidgets

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1454 · function

```
void FSlateInvalidationRoot::HandleInvalidateAllWidgets(bool bClearResourcesImmediately)
```

AST · строки 1454–1465

```
1456 Если (bProcessingPreUpdate | bProcessingAttributeUpdate | bProcessingPrepassUpdate | bProcessingPostUpdate)
1458   Записывает в bDeferInvalidateAllWidgetsAndClearResources значение bClearResourcesImmediately
1460 Иначе
1462   Вызывает Advanced_ResetInvalidation(bClearResourcesImmediately)
1463   Вызывает OnRootInvalidated()
```

<a id="sym-1565883"></a>

## FSlateInvalidationRoot::Advanced_ResetInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1467 · function

```
void FSlateInvalidationRoot::Advanced_ResetInvalidation(bool bClearResourcesImmediately)
```

AST · строки 1467–1477

```
1469 Вызывает InvalidateRootChildOrder()
1471 Если (bClearResourcesImmediately)
1473   Вызывает ClearAllFastPathData(true)
1476 Записывает в bNeedsSlowPath значение true
```

<a id="sym-1565884"></a>

## DumpUpdateList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1480 · function

```
void DumpUpdateList(const FSlateInvalidationWidgetList & FastWidgetPathList,const TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

AST · строки 1480–1518

```
1482 Вызывает UE_LOGF(LogSlate, Log, "Dumping Update List")
1483 Вызывает UE_LOGF(LogSlate, Log, "-------------------")
1485 Цикл — for (int32 ListIndex = FinalUpdateList.Num() - 1; ListIndex >= 0; --ListIndex)
1487   Объявляет — const FSlateInvalidationWidgetIndex MyIndex = FinalUpdateList[ListIndex].GetWidgetIndex();
1489   Объявляет — const FWidgetProxy& WidgetProxy = FastWidgetPathList[MyIndex];
1490   Объявляет — const SWidget* WidgetPtr = WidgetProxy.GetWidget();
1491   Если (WidgetProxy.Visibility.IsVisible() && WidgetPtr)
1493     Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint))
1495       Вызывает UE_LOGF(LogSlate, Log, "Volatile Repaint %ls", *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1497     Иначе
1497       Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsRepaint))
1499         Вызывает UE_LOGF(LogSlate, Log, "Repaint %ls", *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1501       Иначе
1503         Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsActiveTimerUpdate))
1505           Вызывает UE_LOGF(LogSlate, Log, "ActiveTimer %ls", *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1508         Если (WidgetPtr->HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsTick))
1510           Вызывает UE_LOGF(LogSlate, Log, "Tick %ls", *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
1515 Вызывает UE_LOGF(LogSlate, Log, "-------------------")
1517 Записывает в GSlateInvalidationRootDumpUpdateListOnce значение false
```

<a id="sym-1565885"></a>

## LogPreInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1521 · function

```
void LogPreInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

AST · строки 1521–1537

```
1523 Объявляет — const FWidgetProxy& Proxy = FastWidgetPathList[WidgetIndex];
1525 Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::AttributeRegistration))
1527   Вызывает UE_LOGF(LogSlate, Log, "  AttributeRegistration %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1529 Иначе
1529   Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::ChildOrder))
1531     Вызывает UE_LOGF(LogSlate, Log, "  Child Order %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1533   Иначе
1535     Вызывает UE_LOGF(LogSlate, Log, "  [?] %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
```

<a id="sym-1565886"></a>

## LogPrepassInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1539 · function

```
void LogPrepassInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

AST · строки 1539–1543

```
1541 Объявляет — const FWidgetProxy& Proxy = FastWidgetPathList[WidgetIndex];
1542 Вызывает UE_LOGF(LogSlate, Log, "  Prepass %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
```

<a id="sym-1565887"></a>

## LogPostInvalidationItem

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1545 · function

```
void LogPostInvalidationItem(const FSlateInvalidationWidgetList & FastWidgetPathList,FSlateInvalidationWidgetIndex WidgetIndex)
```

AST · строки 1545–1573

```
1547 Объявляет — const FWidgetProxy& Proxy = FastWidgetPathList[WidgetIndex];
1549 Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::Layout))
1551   Вызывает UE_LOGF(LogSlate, Log, "  Layout %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1553 Иначе
1553   Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::Visibility))
1555     Вызывает UE_LOGF(LogSlate, Log, "  Visibility %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1557   Иначе
1557     Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::Volatility))
1559       Вызывает UE_LOGF(LogSlate, Log, "  Volatility %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1561     Иначе
1561       Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::RenderTransform))
1563         Вызывает UE_LOGF(LogSlate, Log, "  RenderTransform %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1565       Иначе
1565         Если (EnumHasAnyFlags(Proxy.CurrentInvalidateReason, EInvalidateWidgetReason::Paint))
1567           Вызывает UE_LOGF(LogSlate, Log, "  Paint %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
1569         Иначе
1569           Если (!Proxy.GetWidget()->HasAnyUpdateFlags(EWidgetUpdateFlags::AnyUpdate))
1571             Вызывает UE_LOGF(LogSlate, Log, "  [?] %ls", *FReflectionMetaData::GetWidgetDebugInfo(Proxy.GetWidget()))
```

<a id="sym-1565888"></a>

## VerifyWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1587 · function

```
void VerifyWidgetList(TSharedRef<SWidget> RootWidget,FSlateInvalidationRootHandle InvalidationRootHandle,FSlateInvalidationWidgetList & WidgetList)
```

AST · строки 1587–1601

```
1589 Объявляет — FSlateInvalidationWidgetList List(InvalidationRootHandle, FSlateInvalidationWidgetList::FArguments{ 128, 128, 1000, false });
1590 Вызывает List.BuildWidgetList(RootWidget)
1591 Объявляет — bool bIsIdentical = (List.DeepCompare(WidgetList));
1592 Если (!bIsIdentical)
1594   Вызывает UE_LOGF(LogSlate, Log, "**-- New Build List --**")
1595   Вызывает List.LogWidgetsList(true)
1596   Вызывает UE_LOGF(LogSlate, Log, "**-- Invaliation Root List --**")
1597   Вызывает WidgetList.LogWidgetsList(true)
1599   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(false, CVarSlateInvalidationRootVerifyWidgetList, TEXT("The updated list doesn't match a newly created list."))
```

<a id="sym-1565889"></a>

## VerifyHittest

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1603 · function

```
void VerifyHittest(SWidget * InvalidationRootWidget,FSlateInvalidationWidgetList & WidgetList,FHittestGrid * HittestGrid)
```

AST · строки 1603–1706

```
1605 Вызывает check(InvalidationRootWidget)
1606 Вызывает check(HittestGrid)
1608 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetList.VerifySortOrder() , CVarSlateInvalidationRootVerifyHittestGrid , TEXT("The array's sort order for InvalidationRoot '%s' is not respected.") , *FReflectionMetaData::GetWidgetPath(InvalidationRootWidget))
1613 Объявляет — TArray<FHittestGrid::FWidgetSortData> WeakHittestGridSortDatas = HittestGrid->GetAllWidgetSortDatas();
1615 Операция — struct FHittestWidgetSortData { const SWidget* Widget; int64 PrimarySort; FSlateInvalidationWidgetSortOrder SecondarySort; }
1622 Объявляет — TArray<FHittestWidgetSortData, FConcurrentLinearArrayAllocator> HittestGridSortDatas;
1623 Вызывает HittestGridSortDatas.Reserve(WeakHittestGridSortDatas.Num())
1626 Перебор — for (const FHittestGrid::FWidgetSortData& Data : WeakHittestGridSortDatas)
1628   Объявляет — TSharedPtr<SWidget> Widget = Data.WeakWidget.Pin();
1629   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget, CVarSlateInvalidationRootVerifyHittestGrid, TEXT("A widget is invalid in the HittestGrid"))
1631   Объявляет — FHittestWidgetSortData SortData = { Widget.Get(), Data.PrimarySort, Data.SecondarySort };
1632   Вызывает HittestGridSortDatas.Add(MoveTemp(SortData))
1637 Объявляет — FSlateInvalidationWidgetSortOrder PreviousSecondarySort;
1638 Объявляет — const SWidget* LastWidget = nullptr;
1639 Вызывает WidgetList.ForEachWidget([&HittestGridSortDatas, &PreviousSecondarySort, &LastWidget](const SWidget& Widget) { if (Widget.GetVisibility().IsHitTestVisible()) { // Is the widget in the hittestgrid const int32 FoundHittestIndex = HittestGridSortDatas.IndexOfByPredicate([&Widget](const FHittestWidgetSortData& HittestGrid) { return HittestGrid.Widget == &Widget; }); const bool bHasFoundWidget = HittestGridSortDatas.IsValidIndex(FoundHittestIndex); if (!bHasFoundWidget) { return; } UE_SLATE_LOG_ERROR_IF_FALSE(Widget.GetProxyHandle().GetWidgetSortOrder() == HittestGridSortDatas[FoundHittestIndex].SecondarySort , CVarSlateInvalidationRootVerifyHittestGrid , TEXT("The SecondarySort of widget '%s' doesn't match the SecondarySort inside the HittestGrid.") , *FReflectionMetaData::GetWidgetPath(Widget)); LastWidget = &Widget; PreviousSecondarySort = HittestGridSortDatas[FoundHittestIndex].SecondarySort; HittestGridSortDatas.RemoveAtSwap(FoundHittestIndex); } })
1666 Объявляет — const int32 FoundHittestIndex = HittestGridSortDatas.IndexOfByPredicate([InvalidationRootWidget](const FHittestWidgetSortData& HittestGrid) { return HittestGrid.Widget == InvalidationRootWidget; });
1670 Если (HittestGridSortDatas.IsValidIndex(FoundHittestIndex))
1672   Вызывает HittestGridSortDatas.RemoveAtSwap(FoundHittestIndex)
1677 Перебор — for (const FHittestWidgetSortData& HittestGridSortData : HittestGridSortDatas)
1679   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(HittestGridSortData.Widget != nullptr , CVarSlateInvalidationRootVerifyHittestGrid , TEXT("A widget in the HittestGrid is invalid and shouldn't be in the HittestGrid."))
1683   Если (!HittestGridSortData.Widget->GetProxyHandle().IsValid(HittestGridSortData.Widget))
1686     Объявляет — FSlateInvalidationWidgetIndex ParentWidetIndex = FSlateInvalidationWidgetIndex::Invalid;
1687     Объявляет — SWidget* ParentWidget = HittestGridSortData.Widget->GetParentWidget().Get();
1688     Цикл с условием — while(ParentWidget)
1690       Если (ParentWidget->GetProxyHandle().IsValid(ParentWidget))
1692         Записывает в ParentWidetIndex значение ParentWidget->GetProxyHandle().GetWidgetIndex()
1693         Выходит из ближайшего цикла или switch — break;
1695       Записывает в ParentWidget значение ParentWidget->GetParentWidget().Get()
1698     Если (ParentWidetIndex != FSlateInvalidationWidgetIndex::Invalid)
1700       Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetList.IsValidIndex(ParentWidetIndex) && EnumHasAllFlags(WidgetList[ParentWidetIndex].CurrentInvalidateReason, EInvalidateWidgetReason::ChildOrder) , CVarSlateInvalidationRootVerifyHittestGrid , TEXT("The parent widget doesn't have ChildOrder invalidation. The hittest grid has an invalid widget."))
```

<a id="sym-1565890"></a>

## VerifyHittest::__anondb0a0de30702

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1640 · function

```
VerifyHittest::__anondb0a0de30702(const SWidget& Widget)
```

Лямбда AST · строки 1640–1664

```
1639 Захват лямбды — [&HittestGridSortDatas, &PreviousSecondarySort, &LastWidget]
1641 Если (Widget.GetVisibility().IsHitTestVisible())
1644   Объявляет — const int32 FoundHittestIndex = HittestGridSortDatas.IndexOfByPredicate([&Widget](const FHittestWidgetSortData& HittestGrid) { return HittestGrid.Widget == &Widget; });
1648   Объявляет — const bool bHasFoundWidget = HittestGridSortDatas.IsValidIndex(FoundHittestIndex);
1649   Если (!bHasFoundWidget)
1651     Завершает вызов без значения
1654   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget.GetProxyHandle().GetWidgetSortOrder() == HittestGridSortDatas[FoundHittestIndex].SecondarySort , CVarSlateInvalidationRootVerifyHittestGrid , TEXT("The SecondarySort of widget '%s' doesn't match the SecondarySort inside the HittestGrid.") , *FReflectionMetaData::GetWidgetPath(Widget))
1659   Записывает в LastWidget значение &Widget
1660   Записывает в PreviousSecondarySort значение HittestGridSortDatas[FoundHittestIndex].SecondarySort
1662   Вызывает HittestGridSortDatas.RemoveAtSwap(FoundHittestIndex)
```

<a id="sym-1565891"></a>

## VerifyHittest::__anondb0a0de30702::__anondb0a0de30802

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1645 · function

```
VerifyHittest::__anondb0a0de30702::__anondb0a0de30802(const FHittestWidgetSortData& HittestGrid)
```

Лямбда AST · строки 1645–1647

```
1644 Захват лямбды — [&Widget]
1646 Возвращает HittestGrid.Widget == &Widget
```

<a id="sym-1565892"></a>

## VerifyHittest::__anondb0a0de30902

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1667 · function

```
VerifyHittest::__anondb0a0de30902(const FHittestWidgetSortData& HittestGrid)
```

Лямбда AST · строки 1667–1669

```
1666 Захват лямбды — [InvalidationRootWidget]
1668 Возвращает HittestGrid.Widget == InvalidationRootWidget
```

<a id="sym-1565893"></a>

## VerifyWidgetVisibility

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1708 · function

```
void VerifyWidgetVisibility(FSlateInvalidationWidgetList & WidgetList)
```

AST · строки 1708–1779

```
1710 Вызывает WidgetList.ForEachInvalidationWidget([&WidgetList](FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget) { if (SWidget* Widget = InvalidationWidget.GetWidget()) { { const EVisibility WidgetVisibility = Widget->GetVisibility(); bool bParentIsVisible = true; bool bParentIsCollapsed = false; const TSharedPtr<SWidget> ParentWidget = Widget->GetParentWidget(); if (InvalidationWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid) { // Confirm that we have the correct parent UE_SLATE_LOG_ERROR_IF_FALSE(WidgetList.IsValidIndex(InvalidationWidget.ParentIndex) , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent index is invalid.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); const FSlateInvalidationWidgetList::InvalidationWidgetType& ParentInvalidationWidget = WidgetList[InvalidationWidget.ParentIndex]; UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget.Get() == ParentInvalidationWidget.GetWidget() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent is not '%s'.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , *FReflectionMetaData::GetWidgetDebugInfo(ParentWidget.Get())); bParentIsVisible = ParentInvalidationWidget.Visibility.IsVisible(); bParentIsCollapsed = ParentInvalidationWidget.Visibility.IsCollapsed(); } else { UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget == nullptr || ParentWidget->Advanced_IsInvalidationRoot() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent is valid and is not an invalidation root.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.AreAncestorsVisible() == bParentIsVisible , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' AreAncestorsVisible flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsVisible() == (bParentIsVisible && WidgetVisibility.IsVisible()) , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsVisible flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsCollapsed() == bParentIsCollapsed || WidgetVisibility == EVisibility::Collapsed , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsCollapsed flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsCollapseIndirectly() == bParentIsCollapsed , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsCollapseIndirectly flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } { if (!InvalidationWidget.Visibility.IsVisible()) { UE_SLATE_LOG_ERROR_IF_FALSE(!Widget->GetPersistentState().CachedElementHandle.HasCachedElements() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' has cached element and is not visible.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } } { // Cache last frame visibility InvalidationWidget.bDebug_LastFrameVisible = InvalidationWidget.Visibility.IsVisible(); InvalidationWidget.bDebug_LastFrameVisibleSet = true; } } })
```

<a id="sym-1565894"></a>

## VerifyWidgetVisibility::__anondb0a0de30a02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1711 · function

```
VerifyWidgetVisibility::__anondb0a0de30a02(FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget)
```

Лямбда AST · строки 1711–1778

```
1710 Захват лямбды — [&WidgetList]
1712 Если (SWidget* Widget = InvalidationWidget.GetWidget())
1715   Объявляет — const EVisibility WidgetVisibility = Widget->GetVisibility();
1716   Объявляет — bool bParentIsVisible = true;
1717   Объявляет — bool bParentIsCollapsed = false;
1719   Объявляет — const TSharedPtr<SWidget> ParentWidget = Widget->GetParentWidget();
1720   Если (InvalidationWidget.ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
1723     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetList.IsValidIndex(InvalidationWidget.ParentIndex) , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent index is invalid.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1728     Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& ParentInvalidationWidget = WidgetList[InvalidationWidget.ParentIndex];
1729     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget.Get() == ParentInvalidationWidget.GetWidget() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent is not '%s'.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , *FReflectionMetaData::GetWidgetDebugInfo(ParentWidget.Get()))
1735     Записывает в bParentIsVisible значение ParentInvalidationWidget.Visibility.IsVisible()
1736     Записывает в bParentIsCollapsed значение ParentInvalidationWidget.Visibility.IsCollapsed()
1738   Иначе
1740     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget == nullptr || ParentWidget->Advanced_IsInvalidationRoot() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' Parent is valid and is not an invalidation root.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1746   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.AreAncestorsVisible() == bParentIsVisible , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' AreAncestorsVisible flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1750   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsVisible() == (bParentIsVisible && WidgetVisibility.IsVisible()) , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsVisible flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1754   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsCollapsed() == bParentIsCollapsed || WidgetVisibility == EVisibility::Collapsed , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsCollapsed flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1758   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.Visibility.IsCollapseIndirectly() == bParentIsCollapsed , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' IsCollapseIndirectly flag is wrong.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1764   Если (!InvalidationWidget.Visibility.IsVisible())
1766     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(!Widget->GetPersistentState().CachedElementHandle.HasCachedElements() , CVarSlateInvalidationRootVerifyWidgetVisibility , TEXT("Widget '%s' has cached element and is not visible.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1774   Записывает в InvalidationWidget.bDebug_LastFrameVisible значение InvalidationWidget.Visibility.IsVisible()
1775   Записывает в InvalidationWidget.bDebug_LastFrameVisibleSet значение true
```

<a id="sym-1565895"></a>

## VerifyWidgetVolatile

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1781 · function

```
void VerifyWidgetVolatile(FSlateInvalidationWidgetList & WidgetList,TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

AST · строки 1781–1837

```
1783 Объявляет — SWidget* Root = WidgetList.GetRoot().Pin().Get();
1784 Вызывает check(Root)
1785 Вызывает WidgetList.ForEachWidget([Root, &FinalUpdateList](SWidget& Widget) { if (&Widget != Root && GSlateInvalidationRootVerifyWidgetVolatile) { { const bool bWasVolatile = Widget.IsVolatile(); Widget.CacheVolatility(); const bool bIsVolatile = Widget.IsVolatile(); UE_SLATE_LOG_ERROR_IF_FALSE(bWasVolatile == bIsVolatile , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' volatily changed without an invalidation.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } const TSharedPtr<const SWidget> ParentWidget = Widget.GetParentWidget(); UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Parent widget of widget '%s' is invalid.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); { const bool bShouldBeVolatileIndirectly = ParentWidget->IsVolatileIndirectly() || ParentWidget->IsVolatile(); UE_SLATE_LOG_ERROR_IF_FALSE(Widget.IsVolatileIndirectly() == bShouldBeVolatileIndirectly , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' should be set as %s.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , (bShouldBeVolatileIndirectly ? TEXT("volatile indirectly") : TEXT("not volatile indirectly"))); } if (Widget.IsVolatile() && !Widget.IsVolatileIndirectly()) { UE_SLATE_LOG_ERROR_IF_FALSE(Widget.HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint) , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' is volatile but doesn't have the update flag NeedsVolatilePaint.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); if (Widget.GetProxyHandle().IsValid(Widget)) { const bool bIsVisible = Widget.GetProxyHandle().GetProxy().Visibility.IsVisible(); const FSlateInvalidationWidgetIndex WidgetIndex = Widget.GetProxyHandle().GetWidgetIndex(); const bool bIsContains = FinalUpdateList.ContainsByPredicate([WidgetIndex](const FSlateInvalidationWidgetHeapElement& Other) { return Other.GetWidgetIndex() == WidgetIndex; }); UE_SLATE_LOG_ERROR_IF_FALSE(bIsContains || !bIsVisible , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' is volatile but is not in the update list.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } } } })
```

<a id="sym-1565896"></a>

## VerifyWidgetVolatile::__anondb0a0de30b02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1786 · function

```
VerifyWidgetVolatile::__anondb0a0de30b02(SWidget& Widget)
```

Лямбда AST · строки 1786–1836

```
1785 Захват лямбды — [Root, &FinalUpdateList]
1787 Если (&Widget != Root && GSlateInvalidationRootVerifyWidgetVolatile)
1790   Объявляет — const bool bWasVolatile = Widget.IsVolatile();
1791   Вызывает Widget.CacheVolatility()
1792   Объявляет — const bool bIsVolatile = Widget.IsVolatile();
1793   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(bWasVolatile == bIsVolatile , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' volatily changed without an invalidation.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1799   Объявляет — const TSharedPtr<const SWidget> ParentWidget = Widget.GetParentWidget();
1800   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(ParentWidget , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Parent widget of widget '%s' is invalid.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1806   Объявляет — const bool bShouldBeVolatileIndirectly = ParentWidget->IsVolatileIndirectly() || ParentWidget->IsVolatile();
1807   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget.IsVolatileIndirectly() == bShouldBeVolatileIndirectly , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' should be set as %s.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget) , (bShouldBeVolatileIndirectly ? TEXT("volatile indirectly") : TEXT("not volatile indirectly")))
1814   Если (Widget.IsVolatile() && !Widget.IsVolatileIndirectly())
1816     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget.HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePaint) , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' is volatile but doesn't have the update flag NeedsVolatilePaint.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1821     Если (Widget.GetProxyHandle().IsValid(Widget))
1823       Объявляет — const bool bIsVisible = Widget.GetProxyHandle().GetProxy().Visibility.IsVisible();
1824       Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Widget.GetProxyHandle().GetWidgetIndex();
1825       Объявляет — const bool bIsContains = FinalUpdateList.ContainsByPredicate([WidgetIndex](const FSlateInvalidationWidgetHeapElement& Other) { return Other.GetWidgetIndex() == WidgetIndex; });
1829       Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(bIsContains || !bIsVisible , CVarSlateInvalidationRootVerifyWidgetVolatile , TEXT("Widget '%s' is volatile but is not in the update list.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
```

<a id="sym-1565897"></a>

## VerifyWidgetVolatile::__anondb0a0de30b02::__anondb0a0de30c02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1826 · function

```
VerifyWidgetVolatile::__anondb0a0de30b02::__anondb0a0de30c02(const FSlateInvalidationWidgetHeapElement& Other)
```

Лямбда AST · строки 1826–1828

```
1825 Захват лямбды — [WidgetIndex]
1827 Возвращает Other.GetWidgetIndex() == WidgetIndex
```

<a id="sym-1565898"></a>

## VerifyWidgetsUpdateList_BeforeProcessPreUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1839 · function

```
void VerifyWidgetsUpdateList_BeforeProcessPreUpdate(const TSharedRef<SWidget> & RootWidget,FSlateInvalidationWidgetList * FastWidgetPathList,FSlateInvalidationWidgetPreHeap * WidgetsNeedingPreUpdate,FSlateInvalidationWidgetPostHeap * WidgetsNeedingPostUpdate,TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

AST · строки 1839–1887

```
1845 Если (FastWidgetPathList->GetRoot().Pin() != RootWidget)
1847   Завершает вызов без значения
1850 Перебор — for (const FSlateInvalidationWidgetHeapElement& WidgetElement : FinalUpdateList)
1852   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(FastWidgetPathList->IsValidIndex(WidgetElement.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("A WidgetIndex is invalid. The Widget can be invalid (because it's not been processed yet)."))
1857 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPreUpdate->IsValidHeap_Debug() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The PreUpdate list need to stay a valid heap"))
1861 Вызывает WidgetsNeedingPreUpdate->ForEachIndexes([FastWidgetPathList](const FSlateInvalidationWidgetPreHeap::FElement& Element) { UE_SLATE_LOG_ERROR_IF_FALSE(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("An element is not valid.")); const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()]; if (SWidget* Widget = (*FastWidgetPathList)[Element.GetWidgetIndex()].GetWidget()) { UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetSortOrder() == Element.GetWidgetSortOrder() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The sort order of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetIndex() == Element.GetWidgetIndex() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget index of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } })
1880 Вызывает FastWidgetPathList->ForEachInvalidationWidget([WidgetsNeedingPreUpdate](FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget) { UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPreUpdate->Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPreHeap , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is or is not in the PreUpdate but the flag say otherwise.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget())); })
```

<a id="sym-1565899"></a>

## VerifyWidgetsUpdateList_BeforeProcessPreUpdate::__anondb0a0de30d02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1862 · function

```
VerifyWidgetsUpdateList_BeforeProcessPreUpdate::__anondb0a0de30d02(const FSlateInvalidationWidgetPreHeap::FElement& Element)
```

Лямбда AST · строки 1862–1878

```
1861 Захват лямбды — [FastWidgetPathList]
1863 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("An element is not valid."))
1866 Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()];
1867 Если (SWidget* Widget = (*FastWidgetPathList)[Element.GetWidgetIndex()].GetWidget())
1869   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetSortOrder() == Element.GetWidgetSortOrder() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The sort order of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1873   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetIndex() == Element.GetWidgetIndex() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget index of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
```

<a id="sym-1565900"></a>

## VerifyWidgetsUpdateList_BeforeProcessPreUpdate::__anondb0a0de30e02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1881 · function

```
VerifyWidgetsUpdateList_BeforeProcessPreUpdate::__anondb0a0de30e02(FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget)
```

Лямбда AST · строки 1881–1886

```
1880 Захват лямбды — [WidgetsNeedingPreUpdate]
1882 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPreUpdate->Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPreHeap , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is or is not in the PreUpdate but the flag say otherwise.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget()))
```

<a id="sym-1565901"></a>

## VerifyWidgetsUpdateList_ProcessPrepassUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1889 · function

```
void VerifyWidgetsUpdateList_ProcessPrepassUpdate(FSlateInvalidationWidgetList * FastWidgetPathList,FSlateInvalidationWidgetPrepassHeap * WidgetsNeedingPrepassUpdate,FSlateInvalidationWidgetPostHeap * WidgetsNeedingPostUpdate)
```

AST · строки 1889–1901

```
1892 Вызывает WidgetsNeedingPrepassUpdate->ForEachIndexes([FastWidgetPathList, WidgetsNeedingPostUpdate](const FSlateInvalidationWidgetPrepassHeap::FElement& Element) { const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()]; const SWidget* Widget = InvalidationWidget.GetWidget(); UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->Contains_Debug(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is in the WidgetsNeedingPrepassUpdate list but not in the WidgetsNeedingPostUpdate.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget())); })
```

<a id="sym-1565902"></a>

## VerifyWidgetsUpdateList_ProcessPrepassUpdate::__anondb0a0de30f02

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1893 · function

```
VerifyWidgetsUpdateList_ProcessPrepassUpdate::__anondb0a0de30f02(const FSlateInvalidationWidgetPrepassHeap::FElement& Element)
```

Лямбда AST · строки 1893–1900

```
1892 Захват лямбды — [FastWidgetPathList, WidgetsNeedingPostUpdate]
1894 Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()];
1895 Объявляет — const SWidget* Widget = InvalidationWidget.GetWidget();
1896 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->Contains_Debug(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is in the WidgetsNeedingPrepassUpdate list but not in the WidgetsNeedingPostUpdate.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget()))
```

<a id="sym-1565903"></a>

## VerifyWidgetsUpdateList_BeforeProcessPostUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1903 · function

```
void VerifyWidgetsUpdateList_BeforeProcessPostUpdate(const TSharedRef<SWidget> & RootWidget,FSlateInvalidationWidgetList * FastWidgetPathList,FSlateInvalidationWidgetPreHeap * WidgetsNeedingPreUpdate,FSlateInvalidationWidgetPostHeap * WidgetsNeedingPostUpdate,TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

AST · строки 1903–1958

```
1909 Если (FastWidgetPathList->GetRoot().Pin() != RootWidget)
1911   Завершает вызов без значения
1914 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->IsValidHeap_Debug() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The PostUpdate list need to stay a valid heap"))
1924 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(FinalUpdateList.Num() == 0 , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The Final Update list should be empty."))
1928 Вызывает WidgetsNeedingPostUpdate->ForEachIndexes([FastWidgetPathList](const FSlateInvalidationWidgetPreHeap::FElement& Element) { UE_SLATE_LOG_ERROR_IF_FALSE(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("An element is not valid.")); const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()]; const SWidget* Widget = InvalidationWidget.GetWidget(); // The widget was valid but a Custom Prepass could have destroyed the widget. if (Widget) { UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetSortOrder() == Element.GetWidgetSortOrder() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The sort order of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetIndex() == Element.GetWidgetIndex() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget index of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget)); } })
1951 Вызывает FastWidgetPathList->ForEachInvalidationWidget([WidgetsNeedingPostUpdate](FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget) { UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPostHeap , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is or is not in the PostUpdate but the flag say otherwise.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget())); })
```

<a id="sym-1565904"></a>

## VerifyWidgetsUpdateList_BeforeProcessPostUpdate::__anondb0a0de31002

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1929 · function

```
VerifyWidgetsUpdateList_BeforeProcessPostUpdate::__anondb0a0de31002(const FSlateInvalidationWidgetPreHeap::FElement& Element)
```

Лямбда AST · строки 1929–1949

```
1928 Захват лямбды — [FastWidgetPathList]
1930 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(FastWidgetPathList->IsValidIndex(Element.GetWidgetIndex()) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("An element is not valid."))
1934 Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[Element.GetWidgetIndex()];
1935 Объявляет — const SWidget* Widget = InvalidationWidget.GetWidget();
1938 Если (Widget)
1940   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetSortOrder() == Element.GetWidgetSortOrder() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The sort order of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1944   Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget->GetProxyHandle().GetWidgetIndex() == Element.GetWidgetIndex() , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget index of the widget '%s' do not matches what is in the heap.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
```

<a id="sym-1565905"></a>

## VerifyWidgetsUpdateList_BeforeProcessPostUpdate::__anondb0a0de31102

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1952 · function

```
VerifyWidgetsUpdateList_BeforeProcessPostUpdate::__anondb0a0de31102(FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget)
```

Лямбда AST · строки 1952–1957

```
1951 Захват лямбды — [WidgetsNeedingPostUpdate]
1953 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPostHeap , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("Widget '%s' is or is not in the PostUpdate but the flag say otherwise.") , *FReflectionMetaData::GetWidgetDebugInfo(InvalidationWidget.GetWidget()))
```

<a id="sym-1565906"></a>

## VerifyWidgetsUpdateList_AfterProcessPostUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1960 · function

```
void VerifyWidgetsUpdateList_AfterProcessPostUpdate(const TSharedRef<SWidget> & RootWidget,FSlateInvalidationWidgetList * FastWidgetPathList,FSlateInvalidationWidgetPreHeap * WidgetsNeedingPreUpdate,FSlateInvalidationWidgetPostHeap * WidgetsNeedingPostUpdate,TArray<FSlateInvalidationWidgetHeapElement> & FinalUpdateList)
```

AST · строки 1960–1994

```
1966 Если (FastWidgetPathList->GetRoot().Pin() != RootWidget)
1968   Завершает вызов без значения
1971 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetsNeedingPostUpdate->Num() == 0 , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The list of Post Update should already been processed."))
1975 Перебор — for(const FSlateInvalidationWidgetHeapElement& WidgetElement : FinalUpdateList)
1977   Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = WidgetElement.GetWidgetIndex();
1978   Объявляет — const FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget = (*FastWidgetPathList)[WidgetIndex];
1979   Объявляет — const SWidget* Widget = InvalidationWidget.GetWidget();
1982   Если (Widget)
1984     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(InvalidationWidget.CurrentInvalidateReason == EInvalidateWidgetReason::None , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget '%s' is in the update list and it still has a Invalidation Reason.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
1988     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(Widget->HasAnyUpdateFlags(EWidgetUpdateFlags::AnyUpdate) , CVarSlateInvalidationRootVerifyWidgetsUpdateList , TEXT("The widget '%s' is in the update list but doesn't have an update flag set.") , *FReflectionMetaData::GetWidgetDebugInfo(Widget))
```

<a id="sym-1565907"></a>

## VerifySlateAttribute_BeforeUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1996 · function

```
void VerifySlateAttribute_BeforeUpdate(FSlateInvalidationWidgetList & FastWidgetPathList)
```

AST · строки 1996–2002

```
1998 Вызывает FastWidgetPathList.ForEachInvalidationWidget([](FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget) { InvalidationWidget.bDebug_AttributeUpdated = false; })
```

<a id="sym-1565908"></a>

## VerifySlateAttribute_BeforeUpdate::__anondb0a0de31202

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 1999 · function

```
VerifySlateAttribute_BeforeUpdate::__anondb0a0de31202(FSlateInvalidationWidgetList::InvalidationWidgetType& InvalidationWidget)
```

Лямбда AST · строки 1999–2001

```
1998 Захват лямбды — []
2000 Записывает в InvalidationWidget.bDebug_AttributeUpdated значение false
```

<a id="sym-1565909"></a>

## VerifySlateAttribute_AfterUpdate

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 2004 · function

```
void VerifySlateAttribute_AfterUpdate(const FSlateInvalidationWidgetList & FastWidgetPathList)
```

AST · строки 2004–2010

```
2006 Объявляет — const bool bElementIndexListValid = FastWidgetPathList.VerifyElementIndexList();
2007 Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(bElementIndexListValid , CVarSlateInvalidationRootVerifySlateAttribute , TEXT("The VerifySlateAttribute failed in post."))
```

<a id="sym-1565910"></a>

## VerifyCachedElementDataList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 2012 · function

```
void VerifyCachedElementDataList(const FSlateInvalidationRoot * InvalidationRoot)
```

AST · строки 2012–2037

```
2014 Перебор — for (const TSharedPtr<FSlateCachedElementList>& CachedElementList : InvalidationRoot->GetCachedElements().GetCachedElementLists())
2016   Если (CachedElementList)
2018     Объявляет — const SWidget* WidgetPtr = CachedElementList->OwningWidget;
2019     Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetPtr , CVarSlateInvalidationRootVerifyCachedElementDataList , TEXT("A widget is invalid and should not be cached."))
2022     Если (WidgetPtr)
2024       Вызывает UE_SLATE_LOG_ERROR_IF_FALSE(WidgetPtr->GetProxyHandle().IsValid(WidgetPtr) , CVarSlateInvalidationRootVerifyCachedElementDataList , TEXT("The widget '%s' proxy is invalid and should not be cached.") , *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
2028       Вызывает UE_SLATE_LOG_ERROR_IF_FALSE((WidgetPtr->GetProxyHandle().GetWidgetVisibility(WidgetPtr).IsVisible() || WidgetPtr->GetProxyHandle().HasAllInvalidationReason(WidgetPtr, EInvalidateWidgetReason::Visibility) || CachedElementList->IsEmpty()) , CVarSlateInvalidationRootVerifyCachedElementDataList , TEXT("The widget '%s' proxy is not visible and should not be cached.") , *FReflectionMetaData::GetWidgetDebugInfo(WidgetPtr))
```

<a id="sym-1565911"></a>

## FSlateInvalidationRootHandle::FSlateInvalidationRootHandle

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 2045 · function

```
FSlateInvalidationRootHandle::FSlateInvalidationRootHandle()
```

AST · строки 2045–2050

```
2046 Инициализирует — : InvalidationRoot(nullptr) , UniqueId(INDEX_NONE)
2048 Пустое тело функции.
```

<a id="sym-1565912"></a>

## FSlateInvalidationRootHandle::FSlateInvalidationRootHandle

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 2052 · function

```
FSlateInvalidationRootHandle::FSlateInvalidationRootHandle(int32 InUniqueId)
```

AST · строки 2052–2056

```
2053 Инициализирует — : UniqueId(InUniqueId)
2055 Записывает в InvalidationRoot значение GSlateInvalidationRootListInstance.GetInvalidationRoot(UniqueId)
```

<a id="sym-1565913"></a>

## FSlateInvalidationRootHandle::GetInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRoot.cpp, строка 2058 · function

```
FSlateInvalidationRoot * FSlateInvalidationRootHandle::GetInvalidationRoot() const
```

Возвращает результат GSlateInvalidationRootListInstance.GetInvalidationRoot с аргументами UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2058–2061

```
2060 Возвращает GSlateInvalidationRootListInstance.GetInvalidationRoot(UniqueId)
```

<a id="sym-1565914"></a>

## FSlateInvalidationRootList::AddInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRootList.h, строка 15 · function

```
int32 FSlateInvalidationRootList::AddInvalidationRoot(FSlateInvalidationRoot * InvalidationRoot)
```

AST · строки 15–21

```
17 Операция — ++GenerationNumber
18 Вызывает check(GenerationNumber != INDEX_NONE)
19 Вызывает InvalidationRoots.Add(GenerationNumber, InvalidationRoot)
20 Возвращает GenerationNumber
```

<a id="sym-1565915"></a>

## FSlateInvalidationRootList::RemoveInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRootList.h, строка 23 · function

```
void FSlateInvalidationRootList::RemoveInvalidationRoot(int32 Id)
```

Передаёт управление InvalidationRoots.Remove с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает InvalidationRoots.Remove(Id)
```

<a id="sym-1565916"></a>

## FSlateInvalidationRootList::GetInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRootList.h, строка 28 · function

```
const FSlateInvalidationRoot * FSlateInvalidationRootList::GetInvalidationRoot(int32 UniqueId) const
```

AST · строки 28–36

```
30 Если (UniqueId != INDEX_NONE)
32   Объявляет — const FSlateInvalidationRoot* const * FoundElement = InvalidationRoots.Find(UniqueId);
33   Возвращает FoundElement ? *FoundElement : nullptr
35 Возвращает nullptr
```

<a id="sym-1565917"></a>

## FSlateInvalidationRootList::GetInvalidationRoot

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRootList.h, строка 38 · function

```
FSlateInvalidationRoot * FSlateInvalidationRootList::GetInvalidationRoot(int32 UniqueId)
```

AST · строки 38–41

```
40 Возвращает const_cast<FSlateInvalidationRoot*>(const_cast<const FSlateInvalidationRootList*>(this)->GetInvalidationRoot(UniqueId))
```

<a id="sym-1565918"></a>

## FSlateInvalidationRootList::GetInvalidationRoots

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationRootList.h, строка 43 · function

```
const TMap<int32,FSlateInvalidationRoot * > & FSlateInvalidationRootList::GetInvalidationRoots() const
```

Границы Ctags · строки 43–43

```
43 Возвращает InvalidationRoots
```

<a id="sym-1565919"></a>

## FSlateInvalidationWidgetPreHeap::FWidgetOrderLess::operator ()

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 31 · function

```
bool FSlateInvalidationWidgetPreHeap::FWidgetOrderLess::operator ()(const FElement & A,const FElement & B) const
```

AST · строки 31–34

```
33 Возвращает A.GetWidgetSortOrder() < B.GetWidgetSortOrder()
```

<a id="sym-1565920"></a>

## FSlateInvalidationWidgetPreHeap::FSlateInvalidationWidgetPreHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 41 · function

```
FSlateInvalidationWidgetPreHeap::FSlateInvalidationWidgetPreHeap(FSlateInvalidationWidgetList & InOwnerList)
```

AST · строки 41–43

```
42 Инициализирует — : OwnerList(InOwnerList)
43 Пустое тело функции.
```

<a id="sym-1565921"></a>

## FSlateInvalidationWidgetPreHeap::HeapPushUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 47 · function

```
void FSlateInvalidationWidgetPreHeap::HeapPushUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 47–57

```
49 Вызывает check(InvalidationWidget.Index != FSlateInvalidationWidgetIndex::Invalid)
50 Вызывает VerifyContainsFlag(InvalidationWidget)
52 Если (!InvalidationWidget.bContainedByWidgetPreHeap)
54   Записывает в InvalidationWidget.bContainedByWidgetPreHeap значение true
55   Вызывает Heap.HeapPush(FElement{ InvalidationWidget.Index, FSlateInvalidationWidgetSortOrder{OwnerList, InvalidationWidget.Index} }, SortPredicate())
```

<a id="sym-1565922"></a>

## FSlateInvalidationWidgetPreHeap::HeapPop

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 60 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetPreHeap::HeapPop()
```

AST · строки 60–67

```
62 Вызывает check(Heap.Num() > 0)
63 Объявляет — FSlateInvalidationWidgetIndex Result = Heap.HeapTop().GetWidgetIndex();
64 Вызывает Heap.HeapPopDiscard(SortPredicate(), EAllowShrinking::No)
65 Записывает в OwnerList[Result].bContainedByWidgetPreHeap значение false
66 Возвращает Result
```

<a id="sym-1565923"></a>

## FSlateInvalidationWidgetPreHeap::HeapPopDiscard

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 70 · function

```
void FSlateInvalidationWidgetPreHeap::HeapPopDiscard()
```

AST · строки 70–76

```
72 Вызывает check(Heap.Num() > 0)
73 Объявляет — FSlateInvalidationWidgetIndex Result = Heap.HeapTop().GetWidgetIndex();
74 Вызывает Heap.HeapPopDiscard(SortPredicate(), EAllowShrinking::No)
75 Записывает в OwnerList[Result].bContainedByWidgetPreHeap значение false
```

<a id="sym-1565924"></a>

## FSlateInvalidationWidgetPreHeap::HeapPeek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 79 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetPreHeap::HeapPeek() const
```

AST · строки 79–83

```
81 Вызывает check(Heap.Num() > 0)
82 Возвращает Heap.HeapTop().GetWidgetIndex()
```

<a id="sym-1565925"></a>

## FSlateInvalidationWidgetPreHeap::HeapPeekElement

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 86 · function

```
const FElement & FSlateInvalidationWidgetPreHeap::HeapPeekElement() const
```

Границы Ctags · строки 86–90

```
88 Вызывает check(Heap.Num() > 0)
89 Возвращает Heap.HeapTop()
```

<a id="sym-1565926"></a>

## FSlateInvalidationWidgetPreHeap::RemoveRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 93 · function

```
int32 FSlateInvalidationWidgetPreHeap::RemoveRange(const FSlateInvalidationWidgetList::FIndexRange & Range)
```

AST · строки 93–107

```
95 Объявляет — int32 RemoveCount = 0;
96 Цикл — for (int32 Index = 0; Index < Heap.Num(); ++Index)
98   Если (Range.Include(Heap[Index].GetWidgetSortOrder()))
100     Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Heap[Index].GetWidgetIndex();
101     Записывает в OwnerList[WidgetIndex].bContainedByWidgetPreHeap значение false
102     Вызывает Heap.HeapRemoveAt(Index, SortPredicate())
103     Записывает в Index значение INDEX_NONE
106 Возвращает RemoveCount
```

<a id="sym-1565927"></a>

## FSlateInvalidationWidgetPreHeap::Reset

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 110 · function

```
void FSlateInvalidationWidgetPreHeap::Reset(bool bResetContained)
```

AST · строки 110–122

```
112 Если (bResetContained)
114   Перебор — for (const FElement& Element : Heap)
116     Записывает в OwnerList[Element.GetWidgetIndex()].bContainedByWidgetPreHeap значение false
121 Вызывает Heap.Empty(NumberOfPreAllocatedElement)
```

<a id="sym-1565928"></a>

## FSlateInvalidationWidgetPreHeap::Num

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 125 · function

```
int32 FSlateInvalidationWidgetPreHeap::Num() const
```

Возвращает результат Heap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Heap.Num()
```

<a id="sym-1565929"></a>

## FSlateInvalidationWidgetPreHeap::Contains_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 131 · function

```
bool FSlateInvalidationWidgetPreHeap::Contains_Debug(const FSlateInvalidationWidgetIndex WidgetIndex) const
```

AST · строки 131–137

```
133 Возвращает Heap.ContainsByPredicate([WidgetIndex](const FElement& Element) { return Element.GetWidgetIndex() == WidgetIndex; })
```

<a id="sym-1565930"></a>

## FSlateInvalidationWidgetPreHeap::Contains_Debug::__anon8a0753460102

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 134 · function

```
FSlateInvalidationWidgetPreHeap::Contains_Debug::__anon8a0753460102(const FElement& Element)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [WidgetIndex]
135 Возвращает Element.GetWidgetIndex() == WidgetIndex
```

<a id="sym-1565931"></a>

## FSlateInvalidationWidgetPreHeap::IsValidHeap_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 140 · function

```
bool FSlateInvalidationWidgetPreHeap::IsValidHeap_Debug()
```

AST · строки 140–143

```
142 Возвращает Algo::IsHeap(Heap, SortPredicate())
```

<a id="sym-1565932"></a>

## FSlateInvalidationWidgetPreHeap::GetRaw

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 146 · function

```
const FElementContainer & FSlateInvalidationWidgetPreHeap::GetRaw() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Heap
```

<a id="sym-1565933"></a>

## FSlateInvalidationWidgetPreHeap::ForEachIndexes

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 153 · function

```
void FSlateInvalidationWidgetPreHeap::ForEachIndexes(Predicate Pred)
```

AST · строки 153–159

```
155 Перебор — for (FElement& Element : Heap)
157   Вызывает Pred(Element)
```

<a id="sym-1565934"></a>

## FSlateInvalidationWidgetPreHeap::VerifyContainsFlag

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 162 · function

```
void FSlateInvalidationWidgetPreHeap::VerifyContainsFlag(const FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 162–170

```
164 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETHEAP_DEBUGGING
165   Если (UE::Slate::Private::GSlateInvalidationWidgetHeapVerifyWidgetContains)
167     Вызывает check(Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPreHeap)
```

<a id="sym-1565935"></a>

## FSlateInvalidationWidgetPostHeap::FWidgetOrderGreater::operator ()

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 184 · function

```
bool FSlateInvalidationWidgetPostHeap::FWidgetOrderGreater::operator ()(const FElement & A,const FElement & B) const
```

AST · строки 184–187

```
186 Возвращает B.GetWidgetSortOrder() < A.GetWidgetSortOrder()
```

<a id="sym-1565936"></a>

## FSlateInvalidationWidgetPostHeap::FSlateInvalidationWidgetPostHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 194 · function

```
FSlateInvalidationWidgetPostHeap::FSlateInvalidationWidgetPostHeap(FSlateInvalidationWidgetList & InOwnerList)
```

AST · строки 194–198

```
195 Инициализирует — : OwnerList(InOwnerList) , WidgetCannotBeAdded(FSlateInvalidationWidgetIndex::Invalid) , bIsHeap(false)
198 Пустое тело функции.
```

<a id="sym-1565937"></a>

## FSlateInvalidationWidgetPostHeap::HeapPushUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 202 · function

```
void FSlateInvalidationWidgetPostHeap::HeapPushUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 202–213

```
204 Вызывает check(bIsHeap)
205 Вызывает check(InvalidationWidget.Index != FSlateInvalidationWidgetIndex::Invalid)
206 Вызывает VerifyContainsFlag(InvalidationWidget)
208 Если (!InvalidationWidget.bContainedByWidgetPostHeap)
210   Записывает в InvalidationWidget.bContainedByWidgetPostHeap значение true
211   Вызывает Heap.HeapPush(FElement{ InvalidationWidget.Index, FSlateInvalidationWidgetSortOrder{OwnerList, InvalidationWidget.Index} }, SortPredicate())
```

<a id="sym-1565938"></a>

## FSlateInvalidationWidgetPostHeap::PushBackUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 216 · function

```
void FSlateInvalidationWidgetPostHeap::PushBackUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 216–227

```
218 Вызывает check(bIsHeap == false)
219 Вызывает check(InvalidationWidget.Index != FSlateInvalidationWidgetIndex::Invalid)
220 Вызывает VerifyContainsFlag(InvalidationWidget)
222 Если (!InvalidationWidget.bContainedByWidgetPostHeap)
224   Записывает в InvalidationWidget.bContainedByWidgetPostHeap значение true
225   Вызывает Heap.Emplace(InvalidationWidget.Index, FSlateInvalidationWidgetSortOrder{OwnerList, InvalidationWidget.Index})
```

<a id="sym-1565939"></a>

## FSlateInvalidationWidgetPostHeap::PushBackOrHeapUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 230 · function

```
void FSlateInvalidationWidgetPostHeap::PushBackOrHeapUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 230–240

```
232 Если (bIsHeap)
234   Вызывает HeapPushUnique(InvalidationWidget)
236 Иначе
238   Вызывает PushBackUnique(InvalidationWidget)
```

<a id="sym-1565940"></a>

## FSlateInvalidationWidgetPostHeap::HeapPop

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 243 · function

```
FElement FSlateInvalidationWidgetPostHeap::HeapPop()
```

AST · строки 243–250

```
245 Вызывает check(bIsHeap == true)
246 Объявляет — FElement Result = Heap.HeapTop();
247 Вызывает Heap.HeapPopDiscard(SortPredicate(), EAllowShrinking::No)
248 Записывает в OwnerList[Result.GetWidgetIndex()].bContainedByWidgetPostHeap значение false
249 Возвращает Result
```

<a id="sym-1565941"></a>

## FSlateInvalidationWidgetPostHeap::RemoveRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 253 · function

```
int32 FSlateInvalidationWidgetPostHeap::RemoveRange(const FSlateInvalidationWidgetList::FIndexRange & Range)
```

AST · строки 253–269

```
255 Вызывает check(bIsHeap == false)
256 Объявляет — int32 RemoveCount = 0;
257 Цикл — for (int32 Index = Heap.Num() -1; Index >= 0 ; --Index)
259   Если (Range.Include(Heap[Index].GetWidgetSortOrder()))
261     Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Heap[Index].GetWidgetIndex();
262     Записывает в OwnerList[WidgetIndex].bContainedByWidgetPostHeap значение false
263     Вызывает Heap.RemoveAtSwap(Index)
264     Операция — ++RemoveCount
268 Возвращает RemoveCount
```

<a id="sym-1565942"></a>

## FSlateInvalidationWidgetPostHeap::Reset

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 272 · function

```
void FSlateInvalidationWidgetPostHeap::Reset(bool bResetContained)
```

AST · строки 272–285

```
274 Если (bResetContained)
276   Перебор — for (const FElement& Element : Heap)
278     Записывает в OwnerList[Element.GetWidgetIndex()].bContainedByWidgetPostHeap значение false
283 Вызывает Heap.Empty(NumberOfPreAllocatedElement)
284 Записывает в bIsHeap значение false
```

<a id="sym-1565943"></a>

## FSlateInvalidationWidgetPostHeap::Heapify

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 287 · function

```
void FSlateInvalidationWidgetPostHeap::Heapify()
```

AST · строки 287–292

```
289 Вызывает check(!bIsHeap)
290 Вызывает Heap.Heapify(SortPredicate())
291 Записывает в bIsHeap значение true
```

<a id="sym-1565944"></a>

## FSlateInvalidationWidgetPostHeap::Num

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 295 · function

```
int32 FSlateInvalidationWidgetPostHeap::Num() const
```

Возвращает результат Heap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает Heap.Num()
```

<a id="sym-1565945"></a>

## FSlateInvalidationWidgetPostHeap::IsHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 301 · function

```
bool FSlateInvalidationWidgetPostHeap::IsHeap() const
```

AST · строки 301–304

```
303 Возвращает bIsHeap
```

<a id="sym-1565946"></a>

## FSlateInvalidationWidgetPostHeap::Contains_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 307 · function

```
bool FSlateInvalidationWidgetPostHeap::Contains_Debug(const FSlateInvalidationWidgetIndex WidgetIndex) const
```

AST · строки 307–313

```
309 Возвращает Heap.ContainsByPredicate([WidgetIndex](const FElement& Element) { return Element.GetWidgetIndex() == WidgetIndex; })
```

<a id="sym-1565947"></a>

## FSlateInvalidationWidgetPostHeap::Contains_Debug::__anon8a0753460202

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 310 · function

```
FSlateInvalidationWidgetPostHeap::Contains_Debug::__anon8a0753460202(const FElement& Element)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [WidgetIndex]
311 Возвращает Element.GetWidgetIndex() == WidgetIndex
```

<a id="sym-1565948"></a>

## FSlateInvalidationWidgetPostHeap::IsValidHeap_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 316 · function

```
bool FSlateInvalidationWidgetPostHeap::IsValidHeap_Debug()
```

AST · строки 316–319

```
318 Возвращает Algo::IsHeap(Heap, SortPredicate())
```

<a id="sym-1565949"></a>

## FSlateInvalidationWidgetPostHeap::GetRaw

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 322 · function

```
const FElementContainer & FSlateInvalidationWidgetPostHeap::GetRaw() const
```

Границы Ctags · строки 322–325

```
324 Возвращает Heap
```

<a id="sym-1565950"></a>

## FSlateInvalidationWidgetPostHeap::ForEachIndexes

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 328 · function

```
void FSlateInvalidationWidgetPostHeap::ForEachIndexes(Predicate Pred)
```

AST · строки 328–334

```
330 Перебор — for (FElement& Element : Heap)
332   Вызывает Pred(Element)
```

<a id="sym-1565951"></a>

## FSlateInvalidationWidgetPostHeap::FScopeWidgetCannotBeAdded::FScopeWidgetCannotBeAdded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 339 · function

```
FSlateInvalidationWidgetPostHeap::FScopeWidgetCannotBeAdded::FScopeWidgetCannotBeAdded(FSlateInvalidationWidgetPostHeap & InHeap,FSlateInvalidationWidgetList::InvalidationWidgetType & InInvalidationWidget)
```

AST · строки 339–348

```
340 Инициализирует — : Heap(InHeap) , InvalidationWidget(InInvalidationWidget) , WidgetIndex(InvalidationWidget.Index)
344 Вызывает check(!InvalidationWidget.bContainedByWidgetPostHeap && Heap.WidgetCannotBeAdded == FSlateInvalidationWidgetIndex::Invalid)
346 Записывает в Heap.WidgetCannotBeAdded значение InvalidationWidget.Index
347 Записывает в InvalidationWidget.bContainedByWidgetPostHeap значение true
```

<a id="sym-1565952"></a>

## FSlateInvalidationWidgetPostHeap::FScopeWidgetCannotBeAdded::~FScopeWidgetCannotBeAdded

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 349 · function

```
FSlateInvalidationWidgetPostHeap::FScopeWidgetCannotBeAdded::~FScopeWidgetCannotBeAdded()
```

AST · строки 349–355

```
351 Записывает в Heap.WidgetCannotBeAdded значение FSlateInvalidationWidgetIndex::Invalid
352 Вызывает check(Heap.OwnerList.IsValidIndex(WidgetIndex))
353 Вызывает check(&Heap.OwnerList[WidgetIndex] == &InvalidationWidget)
354 Записывает в InvalidationWidget.bContainedByWidgetPostHeap значение false
```

<a id="sym-1565953"></a>

## FSlateInvalidationWidgetPostHeap::VerifyContainsFlag

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 362 · function

```
void FSlateInvalidationWidgetPostHeap::VerifyContainsFlag(const FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 362–371

```
364 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETHEAP_DEBUGGING
365   Если (UE::Slate::Private::GSlateInvalidationWidgetHeapVerifyWidgetContains)
367     Вызывает check(Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPostHeap || WidgetCannotBeAdded == InvalidationWidget.Index)
```

<a id="sym-1565954"></a>

## FSlateInvalidationWidgetPrepassHeap::FWidgetOrderGreater::operator ()

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 389 · function

```
bool FSlateInvalidationWidgetPrepassHeap::FWidgetOrderGreater::operator ()(const FElement & A,const FElement & B) const
```

AST · строки 389–392

```
391 Возвращает A.GetWidgetSortOrder() < B.GetWidgetSortOrder()
```

<a id="sym-1565955"></a>

## FSlateInvalidationWidgetPrepassHeap::FSlateInvalidationWidgetPrepassHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 399 · function

```
FSlateInvalidationWidgetPrepassHeap::FSlateInvalidationWidgetPrepassHeap(FSlateInvalidationWidgetList & InOwnerList)
```

AST · строки 399–402

```
400 Инициализирует — : OwnerList(InOwnerList) , bIsHeap(false)
402 Пустое тело функции.
```

<a id="sym-1565956"></a>

## FSlateInvalidationWidgetPrepassHeap::HeapPushUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 406 · function

```
void FSlateInvalidationWidgetPrepassHeap::HeapPushUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 406–417

```
408 Вызывает check(bIsHeap)
409 Вызывает check(InvalidationWidget.Index != FSlateInvalidationWidgetIndex::Invalid)
410 Вызывает VerifyContainsFlag(InvalidationWidget)
412 Если (!InvalidationWidget.bContainedByWidgetPrepassList)
414   Записывает в InvalidationWidget.bContainedByWidgetPrepassList значение true
415   Вызывает Heap.HeapPush(FElement{ InvalidationWidget.Index, FSlateInvalidationWidgetSortOrder{OwnerList, InvalidationWidget.Index} }, SortPredicate())
```

<a id="sym-1565957"></a>

## FSlateInvalidationWidgetPrepassHeap::PushBackUnique

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 420 · function

```
void FSlateInvalidationWidgetPrepassHeap::PushBackUnique(FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 420–431

```
422 Вызывает check(bIsHeap == false)
423 Вызывает check(InvalidationWidget.Index != FSlateInvalidationWidgetIndex::Invalid)
424 Вызывает VerifyContainsFlag(InvalidationWidget)
426 Если (!InvalidationWidget.bContainedByWidgetPrepassList)
428   Записывает в InvalidationWidget.bContainedByWidgetPrepassList значение true
429   Вызывает Heap.Emplace(InvalidationWidget.Index, FSlateInvalidationWidgetSortOrder{ OwnerList, InvalidationWidget.Index })
```

<a id="sym-1565958"></a>

## FSlateInvalidationWidgetPrepassHeap::HeapPop

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 434 · function

```
FElement FSlateInvalidationWidgetPrepassHeap::HeapPop()
```

AST · строки 434–441

```
436 Вызывает check(bIsHeap == true)
437 Объявляет — FElement Result = Heap.HeapTop();
438 Вызывает Heap.HeapPopDiscard(SortPredicate(), EAllowShrinking::No)
439 Записывает в OwnerList[Result.GetWidgetIndex()].bContainedByWidgetPrepassList значение false
440 Возвращает Result
```

<a id="sym-1565959"></a>

## FSlateInvalidationWidgetPrepassHeap::RemoveRange

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 444 · function

```
int32 FSlateInvalidationWidgetPrepassHeap::RemoveRange(const FSlateInvalidationWidgetList::FIndexRange & Range)
```

AST · строки 444–460

```
446 Вызывает check(bIsHeap == false)
447 Объявляет — int32 RemoveCount = 0;
448 Цикл — for (int32 Index = Heap.Num() - 1; Index >= 0; --Index)
450   Если (Range.Include(Heap[Index].GetWidgetSortOrder()))
452     Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Heap[Index].GetWidgetIndex();
453     Записывает в OwnerList[WidgetIndex].bContainedByWidgetPrepassList значение false
454     Вызывает Heap.RemoveAtSwap(Index)
455     Операция — ++RemoveCount
459 Возвращает RemoveCount
```

<a id="sym-1565960"></a>

## FSlateInvalidationWidgetPrepassHeap::Reset

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 463 · function

```
void FSlateInvalidationWidgetPrepassHeap::Reset(bool bResetContained)
```

AST · строки 463–476

```
465 Если (bResetContained)
467   Перебор — for (const FElement& Element : Heap)
469     Записывает в OwnerList[Element.GetWidgetIndex()].bContainedByWidgetPrepassList значение false
474 Вызывает Heap.Empty(NumberOfPreAllocatedElement)
475 Записывает в bIsHeap значение false
```

<a id="sym-1565961"></a>

## FSlateInvalidationWidgetPrepassHeap::Heapify

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 478 · function

```
void FSlateInvalidationWidgetPrepassHeap::Heapify()
```

AST · строки 478–483

```
480 Вызывает check(!bIsHeap)
481 Вызывает Heap.Heapify(SortPredicate())
482 Записывает в bIsHeap значение true
```

<a id="sym-1565962"></a>

## FSlateInvalidationWidgetPrepassHeap::Num

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 486 · function

```
int32 FSlateInvalidationWidgetPrepassHeap::Num() const
```

Возвращает результат Heap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает Heap.Num()
```

<a id="sym-1565963"></a>

## FSlateInvalidationWidgetPrepassHeap::IsHeap

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 492 · function

```
bool FSlateInvalidationWidgetPrepassHeap::IsHeap() const
```

AST · строки 492–495

```
494 Возвращает bIsHeap
```

<a id="sym-1565964"></a>

## FSlateInvalidationWidgetPrepassHeap::Contains_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 498 · function

```
bool FSlateInvalidationWidgetPrepassHeap::Contains_Debug(const FSlateInvalidationWidgetIndex WidgetIndex) const
```

AST · строки 498–504

```
500 Возвращает Heap.ContainsByPredicate([WidgetIndex](const FElement& Element) { return Element.GetWidgetIndex() == WidgetIndex; })
```

<a id="sym-1565965"></a>

## FSlateInvalidationWidgetPrepassHeap::Contains_Debug::__anon8a0753460302

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 501 · function

```
FSlateInvalidationWidgetPrepassHeap::Contains_Debug::__anon8a0753460302(const FElement& Element)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [WidgetIndex]
502 Возвращает Element.GetWidgetIndex() == WidgetIndex
```

<a id="sym-1565966"></a>

## FSlateInvalidationWidgetPrepassHeap::IsValidHeap_Debug

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 507 · function

```
bool FSlateInvalidationWidgetPrepassHeap::IsValidHeap_Debug()
```

AST · строки 507–510

```
509 Возвращает Algo::IsHeap(Heap, SortPredicate())
```

<a id="sym-1565967"></a>

## FSlateInvalidationWidgetPrepassHeap::GetRaw

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 513 · function

```
const FElementContainer & FSlateInvalidationWidgetPrepassHeap::GetRaw() const
```

Границы Ctags · строки 513–516

```
515 Возвращает Heap
```

<a id="sym-1565968"></a>

## FSlateInvalidationWidgetPrepassHeap::ForEachIndexes

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 519 · function

```
void FSlateInvalidationWidgetPrepassHeap::ForEachIndexes(Predicate Pred)
```

AST · строки 519–525

```
521 Перебор — for (FElement& Element : Heap)
523   Вызывает Pred(Element)
```

<a id="sym-1565969"></a>

## FSlateInvalidationWidgetPrepassHeap::VerifyContainsFlag

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetHeap.h, строка 528 · function

```
void FSlateInvalidationWidgetPrepassHeap::VerifyContainsFlag(const FSlateInvalidationWidgetList::InvalidationWidgetType & InvalidationWidget)
```

AST · строки 528–536

```
530 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETHEAP_DEBUGGING
531   Если (UE::Slate::Private::GSlateInvalidationWidgetHeapVerifyWidgetContains)
533     Вызывает check(Contains_Debug(InvalidationWidget.Index) == InvalidationWidget.bContainedByWidgetPrepassList)
```

<a id="sym-1565970"></a>

## FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::ReIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 29 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::IProcessChildOrderInvalidationCallback::FReIndexOperation::ReIndex(FSlateInvalidationWidgetIndex Index) const
```

Границы Ctags · строки 29–38

```
31 Если (Index.ArrayIndex == Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
33   Вызывает check(Range.GetInclusiveMinWidgetIndex().ArrayIndex == Range.GetInclusiveMaxWidgetIndex().ArrayIndex)
34   Объявляет — const IndexType NewElementIndex = Index.ElementIndex - Range.GetInclusiveMinWidgetIndex().ElementIndex + ReIndexTarget.ElementIndex;
35   Возвращает { ReIndexTarget.ArrayIndex, NewElementIndex }
37 Возвращает Index
```

<a id="sym-1565971"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 42 · function

```
FSlateInvalidationWidgetList::FWidgetAttributeIterator::FWidgetAttributeIterator(const FSlateInvalidationWidgetList & InWidgetList)
```

Границы Ctags · строки 42–66

```
50 Операция — ++WidgetList.NumberOfLock
52 Объявляет — int32 ArrayIndex = WidgetList.FirstArrayIndex;
53 Цикл с условием — while(ArrayIndex != INDEX_NONE)
55   Вызывает check(WidgetList.Data.IsValidIndex(ArrayIndex))
57   Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[ArrayIndex];
58   Если (ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.Num() > 0)
60     Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{(IndexType)ArrayIndex, ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute[0]}
61     Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{InWidgetList, CurrentWidgetIndex}
62     Выходит из ближайшего цикла или switch — break;
64   Записывает в ArrayIndex значение ArrayNode.NextArrayIndex
```

<a id="sym-1565972"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::~FWidgetAttributeIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 69 · function

```
FSlateInvalidationWidgetList::FWidgetAttributeIterator::~FWidgetAttributeIterator()
```

Границы Ctags · строки 69–73

```
71 Операция — --WidgetList.NumberOfLock
72 Вызывает check(WidgetList.NumberOfLock >= 0)
```

<a id="sym-1565973"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::PreChildRemove

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 76 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::PreChildRemove(const FIndexRange & Range)
```

Границы Ctags · строки 76–85

```
80 Если (CurrentWidgetSortOrder <= Range.GetInclusiveMaxWidgetSortOrder())
82   Записывает в MoveToWidgetIndexOnNextAdvance значение WidgetList.IncrementIndex(Range.GetInclusiveMaxWidgetIndex())
83   Записывает в bNeedsWidgetFixUp значение true
```

<a id="sym-1565974"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::ReIndexed

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 88 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::ReIndexed(const IProcessChildOrderInvalidationCallback::FReIndexOperation & Operation)
```

Границы Ctags · строки 88–102

```
90 Если (MoveToWidgetIndexOnNextAdvance != FSlateInvalidationWidgetIndex::Invalid)
92   Если (Operation.GetRange().Include(FSlateInvalidationWidgetSortOrder{ WidgetList, MoveToWidgetIndexOnNextAdvance }))
94     Записывает в MoveToWidgetIndexOnNextAdvance значение Operation.ReIndex(MoveToWidgetIndexOnNextAdvance)
97 Иначе
97   Если (CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
99     Записывает в CurrentWidgetIndex значение Operation.ReIndex(CurrentWidgetIndex)
100     Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex }
```

<a id="sym-1565975"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::PostResort

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 105 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::PostResort()
```

Границы Ctags · строки 105–111

```
107 Если (MoveToWidgetIndexOnNextAdvance != FSlateInvalidationWidgetIndex::Invalid && CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
109   Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex }
```

<a id="sym-1565976"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::ProxiesBuilt

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 114 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::ProxiesBuilt(const FIndexRange & Range)
```

Границы Ctags · строки 114–119

```
117 Записывает в MoveToWidgetIndexOnNextAdvance значение WidgetList.IncrementIndex(Range.GetInclusiveMaxWidgetIndex())
118 Записывает в bNeedsWidgetFixUp значение true
```

<a id="sym-1565977"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::FixCurrentWidgetIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 122 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::FixCurrentWidgetIndex()
```

Границы Ctags · строки 122–150

```
125 Если (MoveToWidgetIndexOnNextAdvance != FSlateInvalidationWidgetIndex::Invalid)
127   Объявляет — const int32 ArrayIndex = MoveToWidgetIndexOnNextAdvance.ArrayIndex;
128   Вызывает check(WidgetList.Data.IsValidIndex(ArrayIndex))
130   Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[ArrayIndex];
131   Записывает в AttributeIndex значение ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.FindLowerBound(MoveToWidgetIndexOnNextAdvance.ElementIndex)
132   Если (AttributeIndex == INDEX_NONE)
134     Объявляет — int32 NextArrayIndex = ArrayNode.NextArrayIndex;
135     Вызывает AdvanceArrayIndex(NextArrayIndex)
137   Иначе
139     Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)ArrayIndex, ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute[AttributeIndex] }
140     Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex }
143 Иначе
143   Если (bNeedsWidgetFixUp)
145     Вызывает Clear()
148 Записывает в MoveToWidgetIndexOnNextAdvance значение FSlateInvalidationWidgetIndex::Invalid
149 Записывает в bNeedsWidgetFixUp значение false
```

<a id="sym-1565978"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Seek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 153 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Seek(FSlateInvalidationWidgetIndex SeekTo)
```

Границы Ctags · строки 153–171

```
155 Вызывает check(SeekTo != FSlateInvalidationWidgetIndex::Invalid)
156 Вызывает check(WidgetList.Data.IsValidIndex(SeekTo.ArrayIndex))
158 Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[SeekTo.ArrayIndex];
159 Записывает в AttributeIndex значение ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.FindLowerBound(SeekTo.ElementIndex)
160 Если (AttributeIndex == INDEX_NONE)
162   Объявляет — int32 NextArrayIndex = ArrayNode.NextArrayIndex;
163   Вызывает AdvanceArrayIndex(NextArrayIndex)
165 Иначе
167   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)SeekTo.ArrayIndex, ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute[AttributeIndex] }
168   Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex }
169   Вызывает check(WidgetList.IsValidIndex(CurrentWidgetIndex))
```

<a id="sym-1565979"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 174 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Advance()
```

Границы Ctags · строки 174–194

```
176 Вызывает check(WidgetList.Data.IsValidIndex(CurrentWidgetIndex.ArrayIndex))
178 Операция — ++AttributeIndex
180 Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[CurrentWidgetIndex.ArrayIndex];
181 Если (AttributeIndex >= ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.Num())
183   Объявляет — int32 ArrayIndex = ArrayNode.NextArrayIndex;
184   Вызывает AdvanceArrayIndex(ArrayIndex)
186 Иначе
188   Объявляет — int32 ArrayIndex = CurrentWidgetIndex.ArrayIndex;
189   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)ArrayIndex, ArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute[AttributeIndex] }
190   Записывает в CurrentWidgetSortOrder значение (CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid) ? FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex } : FSlateInvalidationWidgetSortOrder::LimitMax()
```

<a id="sym-1565980"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextSibling

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 197 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextSibling()
```

Границы Ctags · строки 197–210

```
199 Вызывает check(MoveToWidgetIndexOnNextAdvance == FSlateInvalidationWidgetIndex::Invalid)
201 Объявляет — const FSlateInvalidationWidgetIndex SeekToIndex = WidgetList.IncrementIndex(WidgetList[CurrentWidgetIndex].LeafMostChildIndex);
202 Если (SeekToIndex != FSlateInvalidationWidgetIndex::Invalid)
204   Вызывает Seek(SeekToIndex)
206 Иначе
208   Вызывает Clear()
```

<a id="sym-1565981"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextParent

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 213 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceToNextParent()
```

Границы Ctags · строки 213–234

```
215 Вызывает check(MoveToWidgetIndexOnNextAdvance == FSlateInvalidationWidgetIndex::Invalid)
217 Объявляет — const FSlateInvalidationWidgetIndex ParentIndex = WidgetList[CurrentWidgetIndex].ParentIndex;
218 Если (ParentIndex != FSlateInvalidationWidgetIndex::Invalid)
220   Объявляет — const FSlateInvalidationWidgetIndex SeekToIndex = WidgetList.IncrementIndex(WidgetList[ParentIndex].LeafMostChildIndex);
221   Если (SeekToIndex != FSlateInvalidationWidgetIndex::Invalid)
223     Вызывает Seek(SeekToIndex)
225   Иначе
227     Вызывает Clear()
230 Иначе
232   Вызывает Clear()
```

<a id="sym-1565982"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceArrayIndex

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 237 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::AdvanceArrayIndex(int32 ArrayIndex)
```

Границы Ctags · строки 237–254

```
239 Вызывает Clear()
241 Цикл с условием — while (ArrayIndex != INDEX_NONE)
243   Вызывает check(WidgetList.Data.IsValidIndex(ArrayIndex))
245   Объявляет — const FArrayNode& NewArrayNode = WidgetList.Data[ArrayIndex];
246   Если (NewArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute.Num() > 0)
248     Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)ArrayIndex, NewArrayNode.ElementIndexList_WidgetWithRegisteredSlateAttribute[0] }
249     Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder{ WidgetList, CurrentWidgetIndex }
250     Выходит из ближайшего цикла или switch — break;
252   Записывает в ArrayIndex значение NewArrayNode.NextArrayIndex
```

<a id="sym-1565983"></a>

## FSlateInvalidationWidgetList::FWidgetAttributeIterator::Clear

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 257 · function

```
void FSlateInvalidationWidgetList::FWidgetAttributeIterator::Clear()
```

Границы Ctags · строки 257–262

```
259 Записывает в AttributeIndex значение 0
260 Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex::Invalid
261 Записывает в CurrentWidgetSortOrder значение FSlateInvalidationWidgetSortOrder::LimitMax()
```

<a id="sym-1565984"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::FWidgetVolatileUpdateIterator

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 266 · function

```
FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::FWidgetVolatileUpdateIterator(const FSlateInvalidationWidgetList & InWidgetList,bool bInSkipCollapsed)
```

Границы Ctags · строки 266–277

```
272 Вызывает AdvanceArray(WidgetList.FirstArrayIndex)
273 Если (bSkipCollapsed)
275   Вызывает SkipToNextExpend()
```

<a id="sym-1565985"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 279 · function

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Advance()
```

Границы Ctags · строки 279–286

```
281 Вызывает Internal_Advance()
282 Если (bSkipCollapsed)
284   Вызывает SkipToNextExpend()
```

<a id="sym-1565986"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Internal_Advance

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 289 · function

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Internal_Advance()
```

Границы Ctags · строки 289–307

```
291 Вызывает check(WidgetList.Data.IsValidIndex(CurrentWidgetIndex.ArrayIndex))
293 Операция — ++AttributeIndex
295 Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[CurrentWidgetIndex.ArrayIndex];
296 Если (AttributeIndex >= ArrayNode.ElementIndexList_VolatileUpdateWidget.Num())
298   Записывает в AttributeIndex значение 0
299   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex::Invalid
300   Вызывает AdvanceArray(ArrayNode.NextArrayIndex)
302 Иначе
304   Объявляет — int32 ArrayIndex = CurrentWidgetIndex.ArrayIndex;
305   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)ArrayIndex, ArrayNode.ElementIndexList_VolatileUpdateWidget[AttributeIndex] }
305   Операция — ;
```

<a id="sym-1565987"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::SkipToNextExpend

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 310 · function

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::SkipToNextExpend()
```

Границы Ctags · строки 310–326

```
312 Цикл с условием — while (CurrentWidgetIndex != FSlateInvalidationWidgetIndex::Invalid && WidgetList[CurrentWidgetIndex].Visibility.IsCollapsed())
314   Объявляет — const FSlateInvalidationWidgetIndex SeekToIndex = WidgetList.IncrementIndex(WidgetList[CurrentWidgetIndex].LeafMostChildIndex);
315   Если (SeekToIndex != FSlateInvalidationWidgetIndex::Invalid)
317     Вызывает Seek(SeekToIndex)
319   Иначе
321     Записывает в AttributeIndex значение 0
322     Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex::Invalid
323     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1565988"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Seek

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 329 · function

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::Seek(FSlateInvalidationWidgetIndex SeekTo)
```

Границы Ctags · строки 329–346

```
331 Вызывает check(SeekTo != FSlateInvalidationWidgetIndex::Invalid)
332 Вызывает check(WidgetList.Data.IsValidIndex(SeekTo.ArrayIndex))
334 Объявляет — const FArrayNode& ArrayNode = WidgetList.Data[SeekTo.ArrayIndex];
335 Записывает в AttributeIndex значение ArrayNode.ElementIndexList_VolatileUpdateWidget.FindLowerBound(SeekTo.ElementIndex)
336 Если (AttributeIndex == INDEX_NONE)
338   Записывает в AttributeIndex значение 0
339   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex::Invalid
340   Вызывает AdvanceArray(ArrayNode.NextArrayIndex)
342 Иначе
344   Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)SeekTo.ArrayIndex, ArrayNode.ElementIndexList_VolatileUpdateWidget[AttributeIndex] }
```

<a id="sym-1565989"></a>

## FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::AdvanceArray

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 349 · function

```
void FSlateInvalidationWidgetList::FWidgetVolatileUpdateIterator::AdvanceArray(int32 ArrayIndex)
```

Границы Ctags · строки 349–363

```
351 Цикл с условием — while (ArrayIndex != INDEX_NONE)
353   Вызывает check(WidgetList.Data.IsValidIndex(ArrayIndex))
355   Объявляет — const FArrayNode& NewArrayNode = WidgetList.Data[ArrayIndex];
356   Если (NewArrayNode.ElementIndexList_VolatileUpdateWidget.Num() > 0)
358     Записывает в CurrentWidgetIndex значение FSlateInvalidationWidgetIndex{ (IndexType)ArrayIndex, NewArrayNode.ElementIndexList_VolatileUpdateWidget[0] }
359     Выходит из ближайшего цикла или switch — break;
361   Записывает в ArrayIndex значение NewArrayNode.NextArrayIndex
```

<a id="sym-1565990"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 367 · function

```
void FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan(IndexType ElementIndex)
```

Границы Ctags · строки 367–379

```
369 Объявляет — auto RemoveLowerBound = [ElementIndex](WidgetListType& ListType) { const int32 FoundIndex = ListType.FindLowerBound(ElementIndex); if (ListType.IsValidIndex(FoundIndex)) { ListType.RemoveAt(FoundIndex, ListType.Num() - FoundIndex); } };
377 Вызывает RemoveLowerBound(ElementIndexList_WidgetWithRegisteredSlateAttribute)
378 Вызывает RemoveLowerBound(ElementIndexList_VolatileUpdateWidget)
```

<a id="sym-1565991"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan::__anon385eba3f0102

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 370 · function

```
FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBiggerOrEqualThan::__anon385eba3f0102(WidgetListType& ListType)
```

Лямбда AST · строки 370–376

```
369 Захват лямбды — [ElementIndex]
371 Объявляет — const int32 FoundIndex = ListType.FindLowerBound(ElementIndex);
372 Если (ListType.IsValidIndex(FoundIndex))
374   Вызывает ListType.RemoveAt(FoundIndex, ListType.Num() - FoundIndex)
```

<a id="sym-1565992"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 381 · function

```
void FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan(IndexType StartElementIndex,IndexType EndElementIndex)
```

Границы Ctags · строки 381–401

```
383 Объявляет — auto RemoveBound = [StartElementIndex, EndElementIndex](WidgetListType& ListType) { const int32 StartFoundIndex = ListType.FindLowerBound(StartElementIndex); if (ListType.IsValidIndex(StartFoundIndex)) { const int32 EndFoundIndex = ListType.FindUpperBound(EndElementIndex); if (ListType.IsValidIndex(EndFoundIndex)) { ListType.RemoveAt(StartFoundIndex, EndFoundIndex - StartFoundIndex); } else { ListType.RemoveAt(StartFoundIndex, ListType.Num() - StartFoundIndex); } } };
399 Вызывает RemoveBound(ElementIndexList_WidgetWithRegisteredSlateAttribute)
400 Вызывает RemoveBound(ElementIndexList_VolatileUpdateWidget)
```

<a id="sym-1565993"></a>

## FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan::__anon385eba3f0202

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 384 · function

```
FSlateInvalidationWidgetList::FArrayNode::RemoveElementIndexBetweenOrEqualThan::__anon385eba3f0202(WidgetListType& ListType)
```

Лямбда AST · строки 384–398

```
383 Захват лямбды — [StartElementIndex, EndElementIndex]
385 Объявляет — const int32 StartFoundIndex = ListType.FindLowerBound(StartElementIndex);
386 Если (ListType.IsValidIndex(StartFoundIndex))
388   Объявляет — const int32 EndFoundIndex = ListType.FindUpperBound(EndElementIndex);
389   Если (ListType.IsValidIndex(EndFoundIndex))
391     Вызывает ListType.RemoveAt(StartFoundIndex, EndFoundIndex - StartFoundIndex)
393   Иначе
395     Вызывает ListType.RemoveAt(StartFoundIndex, ListType.Num() - StartFoundIndex)
```

<a id="sym-1565994"></a>

## FSlateInvalidationWidgetList::FSlateInvalidationWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 405 · function

```
FSlateInvalidationWidgetList::FSlateInvalidationWidgetList(FSlateInvalidationRootHandle InOwner,const FArguments & Args)
```

AST · строки 405–420

```
406 Инициализирует — : Owner(InOwner) , WidgetListConfig(Args)
409 Если (WidgetListConfig.PreferedElementsNum <= 1 || WidgetListConfig.PreferedElementsNum > FArguments::MaxPreferedElementsNum || WidgetListConfig.SortOrderPaddingBetweenArray <= WidgetListConfig.PreferedElementsNum || WidgetListConfig.SortOrderPaddingBetweenArray > FArguments::MaxSortOrderPaddingBetweenArray)
414   Вызывает ensureMsgf(false, TEXT("The PreferedElementsNum or SortOrderPaddingBetweenArray have incorrect values. '%d,%d'. Reset to default value.") , WidgetListConfig.PreferedElementsNum , WidgetListConfig.SortOrderPaddingBetweenArray)
417   Записывает в const_cast<FArguments&>(WidgetListConfig).PreferedElementsNum значение FArguments().PreferedElementsNum
418   Записывает в const_cast<FArguments&>(WidgetListConfig).SortOrderPaddingBetweenArray значение FArguments().SortOrderPaddingBetweenArray
```

<a id="sym-1565995"></a>

## FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 423 · function

```
FSlateInvalidationWidgetIndex FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive(SWidget & Widget,FSlateInvalidationWidgetIndex ParentIndex,IndexType & LastestIndex,FSlateInvalidationWidgetVisibility ParentVisibility,bool bParentVolatile)
```

AST с фрагментами · строки 423–506

```
425 Объявляет — const bool bIsEmpty = IsEmpty();
426 Объявляет — const FSlateInvalidationWidgetIndex NewIndex = EmplaceInsertAfter(LastestIndex, Widget);
427 Записывает в LastestIndex значение NewIndex.ArrayIndex
429 Объявляет — FSlateInvalidationWidgetIndex LeafMostChildIndex = NewIndex;
430 Объявляет — FSlateInvalidationWidgetVisibility NewVisibility {ParentVisibility, Widget.GetVisibility()};
432 Если (ShouldBeAddedToAttributeList(Widget))
435   Вызывает Data[LastestIndex].ElementIndexList_WidgetWithRegisteredSlateAttribute.AddUnsorted(NewIndex.ElementIndex)
439   Если (!NewVisibility.IsCollapseIndirectly())
441     Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(Widget, FSlateAttributeMetaData::EInvalidationPermission::DenyAndClearDelayedInvalidation)
442     Вызывает NewVisibility.SetVisibility(ParentVisibility, Widget.GetVisibility())
447 Если (ShouldBeAddedToVolatileUpdateList(Widget))
450   Вызывает Data[LastestIndex].ElementIndexList_VolatileUpdateWidget.AddUnsorted(NewIndex.ElementIndex)
453 Объявляет — const bool bIsInvalidationRoot = Widget.Advanced_IsInvalidationRoot();
456 Объявляет — InvalidationWidgetType& WidgetProxy = (*this)[NewIndex];
457 Записывает в WidgetProxy.Index значение NewIndex
458 Записывает в WidgetProxy.ParentIndex значение ParentIndex
459 Записывает в WidgetProxy.LeafMostChildIndex значение LeafMostChildIndex
460 Записывает в WidgetProxy.Visibility значение NewVisibility
461 Записывает в WidgetProxy.bIsInvalidationRoot значение bIsInvalidationRoot
462 Записывает в WidgetProxy.bIsVolatilePrepass значение Widget.HasAnyUpdateFlags(EWidgetUpdateFlags::NeedsVolatilePrepass)
465 Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_DEBUGGING
466   Если (WidgetListConfig.bAssignedWidgetIndex)
466     Операция — 
469 Объявляет — const FSlateInvalidationWidgetSortOrder SortIndex = { *this, NewIndex };
470 Вызывает Widget.SetFastPathProxyHandle(FWidgetProxyHandle{ Owner, NewIndex, SortIndex }, NewVisibility, bParentVolatile)
473 Объявляет — const bool bParentOrSelfVolatile = bParentVolatile || Widget.IsVolatile();
477 Объявляет — const bool bDoRecursion = !bIsInvalidationRoot || bIsEmpty;
478 Если (bDoRecursion)
480   Вызывает Widget.GetAllChildren()->ForEachWidget([&, this](SWidget& NewWidget) { const bool bShouldAdd = ShouldBeAdded(NewWidget); if (bShouldAdd) { if (NewWidget.GetParentWidget().Get() != &Widget) { TStringBuilder<512> Builder; Builder << TEXT("The widget '") << FReflectionMetaData::GetWidgetDebugInfo(NewWidget) << TEXT("' has the widget '") << FReflectionMetaData::GetWidgetPath(NewWidget.GetParentWidget().Get()) << TEXT("' as parent, but is also a child of widget '") << FReflectionMetaData::GetWidgetPath(Widget) << ("' This is not supported and may eventually crash. Please fix."); #if UE_BUILD_SHIPPING UE_LOGF(LogSlate, Error, "%ls", Builder.ToString()); #else UE_LOGF(LogSlate, Fatal, "%ls", Builder.ToString()); #endif } LeafMostChildIndex = Internal_BuildWidgetList_Recursive(NewWidget, NewIndex, LastestIndex, NewVisibility, bParentOrSelfVolatile); } })
501   Объявляет — InvalidationWidgetType& WidgetProxy = (*this)[NewIndex];
502   Записывает в WidgetProxy.LeafMostChildIndex значение LeafMostChildIndex
505 Возвращает LeafMostChildIndex
```

<a id="sym-1565996"></a>

## FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive::__anon385eba3f0302

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 481 · function

```
FSlateInvalidationWidgetList::Internal_BuildWidgetList_Recursive::__anon385eba3f0302(SWidget& NewWidget)
```

Лямбда AST · строки 481–499

```
480 Захват лямбды — [&, this]
482 Объявляет — const bool bShouldAdd = ShouldBeAdded(NewWidget);
483 Если (bShouldAdd)
485   Если (NewWidget.GetParentWidget().Get() != &Widget)
487     Объявляет — TStringBuilder<512> Builder;
488     Операция — Builder << TEXT("The widget '") << FReflectionMetaData::GetWidgetDebugInfo(NewWidget) << TEXT("' has the widget '") << FReflectionMetaData::GetWidgetPath(NewWidget.GetParentWidget().Get()) << TEXT("' as parent, but is also a child of widget '") << FReflectionMetaData::GetWidgetPath(Widget) << ("' This is not supported and may eventually crash. Please fix.")
491     Ветка препроцессора — #if UE_BUILD_SHIPPING
492       Вызывает UE_LOGF(LogSlate, Error, "%ls", Builder.ToString())
493       Ветка препроцессора — #else
494         Вызывает UE_LOGF(LogSlate, Fatal, "%ls", Builder.ToString())
497   Записывает в LeafMostChildIndex значение Internal_BuildWidgetList_Recursive(NewWidget, NewIndex, LastestIndex, NewVisibility, bParentOrSelfVolatile)
```

<a id="sym-1565997"></a>

## FSlateInvalidationWidgetList::BuildWidgetList

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 509 · function

```
void FSlateInvalidationWidgetList::BuildWidgetList(const TSharedRef<SWidget> & InRoot)
```

AST · строки 509–528

```
511 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
512 Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationList_ProcessBuild, FColorList::Blue)
514 Вызывает Reset()
515 Записывает в Root значение InRoot
516 Объявляет — const bool bShouldAdd = ShouldBeAdded(InRoot);
517 Если (bShouldAdd)
519   Объявляет — FSlateInvalidationWidgetVisibility ParentVisibility = EVisibility::Visible;
520   Если (const TSharedPtr<SWidget> Parent = InRoot->GetParentWidget())
522     Записывает в ParentVisibility значение Parent->GetVisibility()
524   Объявляет — const bool bParentVolatile = false;
525   Объявляет — IndexType LatestArrayIndex = FSlateInvalidationWidgetIndex::Invalid.ArrayIndex;
526   Вызывает Internal_BuildWidgetList_Recursive(InRoot.Get(), FSlateInvalidationWidgetIndex::Invalid, LatestArrayIndex, ParentVisibility, bParentVolatile)
```

<a id="sym-1565998"></a>

## FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 531 · function

```
void FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree(SWidget & Widget,int32 ChildAtIndex)
```

AST · строки 531–567

```
533 Объявляет — const bool bShouldAddWidget = ShouldBeAdded(Widget);
534 Объявляет — FChildren* ParentChildren = Widget.GetAllChildren();
535 Объявляет — const FSlateInvalidationWidgetIndex WidgetIndex = Widget.GetProxyHandle().GetWidgetIndex();
536 Если (bShouldAddWidget && ChildAtIndex < ParentChildren->Num() && WidgetIndex != FSlateInvalidationWidgetIndex::Invalid)
539   Объявляет — const InvalidationWidgetType& CurrentInvalidationWidget = (*this)[WidgetIndex];
540   Вызывает ensure(CurrentInvalidationWidget.GetWidget() == &Widget)
541   Объявляет — FSlateInvalidationWidgetIndex PreviousLeafIndex = CurrentInvalidationWidget.LeafMostChildIndex;
542   Объявляет — FSlateInvalidationWidgetIndex NewLeafIndex = PreviousLeafIndex;
543   Объявляет — IndexType LastestArrayIndex = PreviousLeafIndex.ArrayIndex;
544   Объявляет — const bool bDoRecursion = ShouldDoRecursion(Widget);
545   Если (bDoRecursion)
547     Объявляет — const FSlateInvalidationWidgetVisibility CurrentVisibility = CurrentInvalidationWidget.Visibility;
548     Объявляет — const bool bParentVolatile = Widget.IsVolatileIndirectly() || Widget.IsVolatile();
549     Вызывает ParentChildren->ForEachWidget([&, this](SWidget& ChildWidget) { const bool bShouldAddChild = ShouldBeAdded(ChildWidget); if (bShouldAddChild) { check(ChildWidget.GetParentWidget().Get() == &Widget); NewLeafIndex = Internal_BuildWidgetList_Recursive(ChildWidget, WidgetIndex, LastestArrayIndex, CurrentVisibility, bParentVolatile); } })
560   Если (NewLeafIndex != PreviousLeafIndex)
562     Объявляет — InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
563     Записывает в InvalidationWidget.LeafMostChildIndex значение NewLeafIndex
564     Вызывает UpdateParentLeafIndex(InvalidationWidget, PreviousLeafIndex, NewLeafIndex)
```

<a id="sym-1565999"></a>

## FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree::__anon385eba3f0402

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 550 · function

```
FSlateInvalidationWidgetList::Internal_RebuildWidgetListTree::__anon385eba3f0402(SWidget& ChildWidget)
```

Лямбда AST · строки 550–557

```
549 Захват лямбды — [&, this]
551 Объявляет — const bool bShouldAddChild = ShouldBeAdded(ChildWidget);
552 Если (bShouldAddChild)
554   Вызывает check(ChildWidget.GetParentWidget().Get() == &Widget)
555   Записывает в NewLeafIndex значение Internal_BuildWidgetList_Recursive(ChildWidget, WidgetIndex, LastestArrayIndex, CurrentVisibility, bParentVolatile)
```

<a id="sym-1566000"></a>

## FSlateInvalidationWidgetList::ProcessChildOrderInvalidation

Source/Runtime/SlateCore/Private/FastUpdate/SlateInvalidationWidgetList.cpp, строка 570 · function

```
bool FSlateInvalidationWidgetList::ProcessChildOrderInvalidation(FSlateInvalidationWidgetIndex WidgetIndex,IProcessChildOrderInvalidationCallback & Callback)
```

AST · строки 570–732

```
572 Вызывает ensureMsgf(NumberOfLock == 0, TEXT("You are not allowed to modify the list while iterating on it."))
573 Вызывает SCOPE_CYCLE_COUNTER(STAT_WidgetList_ProcessChildOrderInvalidation)
575 Объявляет — bool bIsInvalidationWidgetStillValid = true;
576 Объявляет — TGuardValue<IProcessChildOrderInvalidationCallback*> TmpGuard(CurrentInvalidationCallback, &Callback);
578 Объявляет — SWidget* WidgetPtr = nullptr;
579 Объявляет — int32 StartChildIndex = INDEX_NONE;
580 Объявляет — enum class EOperation : uint8 { Remove, Cut, None } CurrentOperation = EOperation::None;
584 Объявляет — const InvalidationWidgetType& InvalidationWidget = (*this)[WidgetIndex];
585 Записывает в WidgetPtr значение InvalidationWidget.GetWidget()
586 Вызывает check(WidgetPtr)
588 Объявляет — const bool bWidgetIndexMatches = WidgetPtr->GetProxyHandle().GetWidgetIndex() == InvalidationWidget.Index;
589 Если (!bWidgetIndexMatches)
591   Вызывает ensureMsgf(false, TEXT("The widget index doesn't match the index in the InvalidationWidgetList"))
592   Возвращает false
596 Объявляет — FIndexRange ChildToRemoveRange;
599 Если (!ShouldBeAdded(*WidgetPtr))
602   Записывает в bIsInvalidationWidgetStillValid значение false
604   Записывает в ChildToRemoveRange значение { *this, InvalidationWidget.Index, InvalidationWidget.LeafMostChildIndex }
605   Записывает в CurrentOperation значение EOperation::Remove
610 Иначе
610   Если (!ShouldDoRecursion(*WidgetPtr))
612     Если (InvalidationWidget.Index != InvalidationWidget.LeafMostChildIndex)
615       Записывает в ChildToRemoveRange значение { *this, IncrementIndex(InvalidationWidget.Index), InvalidationWidget.LeafMostChildIndex }
616       Записывает в CurrentOperation значение EOperation::Remove
622   Иначе
622     Если (InvalidationWidget.Index != InvalidationWidget.LeafMostChildIndex)
624       Ветка препроцессора — #if UE_SLATE_WITH_WIDGETLIST_UPDATEONLYWHATISNEEDED
626         Объявляет — TArray<FFindChildrenElement, FConcurrentLinearArrayAllocator> PreviousChildrenWidget;
627         Вызывает Internal_FindChildren(InvalidationWidget.Index, PreviousChildrenWidget)
629         Объявляет — FChildren* InvalidatedChildren = WidgetPtr->GetAllChildren();
630         Вызывает check(InvalidatedChildren)
633         Объявляет — int32 InvalidatedChildrenIndex = 0;
635         Объявляет — const int32 InvalidatedChildrenNum = InvalidatedChildren->Num();
636         Объявляет — const int32 PreviousChildrenNum = PreviousChildrenWidget.Num();
637         Объявляет — int32 PreviousIndex = 0;
638         Цикл — for (; InvalidatedChildrenIndex < InvalidatedChildrenNum && PreviousIndex < PreviousChildrenNum; ++InvalidatedChildrenIndex)
640           Объявляет — TSharedRef<SWidget> NewWidget = InvalidatedChildren->GetChildAt(InvalidatedChildrenIndex);
641           Если (ShouldBeAdded(NewWidget))
643             Если (&NewWidget.Get() != PreviousChildrenWidget[PreviousIndex].Get<0>())
645               Выходит из ближайшего цикла или switch — break;
648             Операция — ++PreviousIndex
652         Если (InvalidatedChildrenIndex >= InvalidatedChildrenNum && PreviousIndex >= PreviousChildrenNum)
657         Иначе
657           Если (PreviousIndex >= PreviousChildrenNum)
662             Записывает в StartChildIndex значение InvalidatedChildrenIndex
663             Записывает в CurrentOperation значение EOperation::Cut
665           Иначе
667             Вызывает check(PreviousIndex < PreviousChildrenNum && PreviousChildrenNum != 0)
668             Объявляет — const FIndexRange Range = { *this, PreviousChildrenWidget[PreviousIndex].Get<1>(), PreviousChildrenWidget.Last().Get<1>() };
669             Записывает в ChildToRemoveRange значение Range
670             Записывает в StartChildIndex значение InvalidatedChildrenIndex
671             Записывает в CurrentOperation значение EOperation::Remove
673         Ветка препроцессора — #else
675           Записывает в ChildToRemoveRange значение { *this, IncrementIndex(InvalidationWidget.Index), InvalidationWidget.LeafMostChildIndex }
676           Записывает в StartChildIndex значение 0
677           Записывает в CurrentOperation значение EOperation::Remove
681     Иначе
686       Записывает в StartChildIndex значение 0
687       Записывает в CurrentOperation значение EOperation::Cut
692 Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationList_ProcessRemove, FColorList::Blue)
693 Если (CurrentOperation == EOperation::Remove)
695   Вызывает ensureMsgf(ChildToRemoveRange.IsValid(), TEXT("The ChildToRemoveRange should be valid at this point."))
696   Вызывает Callback.PreChildRemove(ChildToRemoveRange)
697   Вызывает Internal_RemoveRangeFromSameParent(ChildToRemoveRange)
699 Иначе
699   Если (CurrentOperation == EOperation::Cut)
701     Вызывает CutArray(InvalidationWidget.LeafMostChildIndex)
707 Если (StartChildIndex != INDEX_NONE)
709   Вызывает check(WidgetPtr)
710   Объявляет — FChildren* InvalidatedChildren = WidgetPtr->GetAllChildren();
711   Вызывает check(InvalidatedChildren)
712   Если (InvalidatedChildren->Num() > 0)
714     Вызывает SCOPED_NAMED_EVENT(Slate_InvalidationList_ProcessRebuild, FColorList::Blue)
715     Вызывает Internal_RebuildWidgetListTree(*WidgetPtr, StartChildIndex)
717     Ветка препроцессора — #if UE_SLATE_WITH_INVALIDATIONWIDGETLIST_CHILDORDERCHECK
718       Объявляет — FSlateInvalidationWidgetIndex NewWidgetIndex = WidgetPtr->GetProxyHandle().GetWidgetIndex();
719       Объявляет — const InvalidationWidgetType& NewInvalidationWidget = (*this)[NewWidgetIndex];
720       Объявляет — const FIndexRange BuiltRange = (NewInvalidationWidget.LeafMostChildIndex == NewWidgetIndex) ? FIndexRange{ *this, NewWidgetIndex, NewInvalidationWidget.LeafMostChildIndex } : FIndexRange{ *this, IncrementIndex(NewWidgetIndex), NewInvalidationWidget.LeafMostChildIndex };
723       Если (BuiltRange.IsValid())
725         Вызывает Callback.ProxiesBuilt(BuiltRange)
731 Возвращает bIsInvalidationWidgetStillValid
```


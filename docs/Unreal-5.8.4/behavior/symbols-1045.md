# Записи 1044001–1045000

[По модулям](README.md) · [Предыдущий том](symbols-1044.md) · [Следующий том](symbols-1046.md)

<a id="sym-1044001"></a>

## FParentLineItem::GetTooltipText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2707 · function

```
FText FParentLineItem::GetTooltipText() const
```

AST · строки 2707–2723

```
2709 Если (const UObject* Object = ObjectRef.Get())
2711   Если (UWorld* World = Object->GetTypedOuter<UWorld>())
2713     Объявляет — FText WorldName = FText::FromString(GetDebugStringForWorld(World));
2715     Возвращает FText::FormatNamed(LOCTEXT("ParentLineTooltip", "{ObjectFullPath}\nWorld: {WorldFullPath}\nWorld Type: {WorldType}"), TEXT("ObjectFullPath"), FText::FromString(Object->GetPathName()), TEXT("WorldFullPath"), FText::FromString(World->GetPathName()), TEXT("WorldType"), WorldName)
2722 Возвращает GetDisplayName()
```

<a id="sym-1044002"></a>

## FTraceStackChildItem::FTraceStackChildItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2734 · function

```
FTraceStackChildItem::FTraceStackChildItem(int32 InStackIndex)
```

AST · строки 2734–2738

```
2735 Инициализирует — : FDebugLineItem(DLT_TraceStackChild)
2737 Записывает в StackIndex значение InStackIndex
```

<a id="sym-1044003"></a>

## FTraceStackChildItem::GenerateNameWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2739 · function

```
TSharedRef<SWidget> FTraceStackChildItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 2739–2751

```
2741 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FTraceStackChildItem::GetDisplayName) .HighlightText(this, &FTraceStackChildItem::GetHighlightText, InSearchString) [ SNew(SHyperlink) .Text(this, &FTraceStackChildItem::GetDisplayName) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .ToolTipText(LOCTEXT("NavigateToDebugTraceLocationHyperlink_ToolTip", "Navigate to the trace location")) .OnNavigate(this, &FTraceStackChildItem::OnNavigateToNode) ]
```

<a id="sym-1044004"></a>

## FTraceStackChildItem::GenerateValueWidget

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2754 · function

```
TSharedRef<SWidget> FTraceStackChildItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 2754–2777

```
2756 Возвращает SNew(PropertyInfoViewStyle::STextHighlightOverlay) .FullText(this, &FTraceStackChildItem::GetDescription) .HighlightText(this, &FTraceStackChildItem::GetHighlightText, InSearchString) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHyperlink) .Text(this, &FTraceStackChildItem::GetContextObjectName) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .ToolTipText(LOCTEXT("SelectActor_Tooltip", "Select this actor")) .OnNavigate(this, &FTraceStackChildItem::OnSelectContextObject) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &FTraceStackChildItem::GetVisitTime) ] ]
```

<a id="sym-1044005"></a>

## FTraceStackChildItem::GetNameIcon

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2779 · function

```
TSharedRef<SWidget> FTraceStackChildItem::GetNameIcon()
```

AST · строки 2779–2787

```
2781 Возвращает SNew(SImage) .Image(FAppStyle::GetBrush( (StackIndex > 0) ? TEXT("Kismet.Trace.PreviousIndex") : TEXT("Kismet.Trace.CurrentIndex")) )
```

<a id="sym-1044006"></a>

## FTraceStackChildItem::GetDescription

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2789 · function

```
FText FTraceStackChildItem::GetDescription() const
```

AST · строки 2789–2792

```
2791 Возвращает FText::FromString(GetContextObjectName().ToString() + GetVisitTime().ToString())
```

<a id="sym-1044007"></a>

## FTraceStackChildItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2795 · function

```
FDebugLineItem * FTraceStackChildItem::Duplicate() const
```

AST · строки 2795–2799

```
2797 Вызывает check(false)
2798 Возвращает nullptr
```

<a id="sym-1044008"></a>

## FTraceStackChildItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2801 · function

```
bool FTraceStackChildItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 2801–2805

```
2803 Вызывает check(false)
2804 Возвращает false
```

<a id="sym-1044009"></a>

## FTraceStackChildItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2807 · function

```
uint32 FTraceStackChildItem::GetHash() const
```

AST · строки 2807–2811

```
2809 Вызывает check(false)
2810 Возвращает 0
```

<a id="sym-1044010"></a>

## FTraceStackChildItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2813 · function

```
FText FTraceStackChildItem::GetDisplayName() const
```

AST · строки 2813–2824

```
2815 Объявляет — UEdGraphNode* Node = GetNode();
2816 Если (Node != nullptr)
2818   Возвращает Node->GetNodeTitle(ENodeTitleType::ListView)
2820 Иначе
2822   Возвращает LOCTEXT("Unknown", "(unknown)")
```

<a id="sym-1044011"></a>

## FTraceStackChildItem::GetNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2826 · function

```
UEdGraphNode * FTraceStackChildItem::GetNode() const
```

AST · строки 2826–2846

```
2828 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
2829 Если (StackIndex < TraceStack.Num())
2831   Объявляет — const FKismetTraceSample& Sample = TraceStack(StackIndex);
2832   Объявляет — UObject* ObjectContext = Sample.Context.Get();
2834   Объявляет — FString ContextName = (ObjectContext != nullptr) ? ObjectContext->GetName() : LOCTEXT("ObjectDoesNotExist", "(object no longer exists)").ToString();
2835   Объявляет — FString NodeName = TEXT(" ");
2837   Если (ObjectContext != nullptr)
2840     Объявляет — UEdGraphNode* Node = FKismetDebugUtilities::FindSourceNodeForCodeLocation(ObjectContext, Sample.Function.Get(), Sample.Offset);
2841     Возвращает Node
2845 Возвращает nullptr
```

<a id="sym-1044012"></a>

## FTraceStackChildItem::GetVisitTime

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2848 · function

```
FText FTraceStackChildItem::GetVisitTime() const
```

AST · строки 2848–2860

```
2850 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
2851 Если (StackIndex < TraceStack.Num())
2853   Объявляет — static const FNumberFormattingOptions TimeFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
2856   Возвращает FText::Format(LOCTEXT("VisitTimeFmt", " @ {0} s"), FText::AsNumber(TraceStack(StackIndex).ObservationTime - GStartTime, &TimeFormatOptions))
2859 Возвращает FText::GetEmpty()
```

<a id="sym-1044013"></a>

## FTraceStackChildItem::GetContextObjectName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2862 · function

```
FText FTraceStackChildItem::GetContextObjectName() const
```

AST · строки 2862–2869

```
2864 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
2866 Объявляет — UObject* ObjectContext = (StackIndex < TraceStack.Num()) ? TraceStack(StackIndex).Context.Get() : nullptr;
2868 Возвращает (ObjectContext != nullptr) ? FText::FromString(ObjectContext->GetName()) : LOCTEXT("ObjectDoesNotExist", "(object no longer exists)")
```

<a id="sym-1044014"></a>

## FTraceStackChildItem::OnNavigateToNode

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2871 · function

```
void FTraceStackChildItem::OnNavigateToNode()
```

AST · строки 2871–2877

```
2873 Если (UEdGraphNode* Node = GetNode())
2875   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Node)
```

<a id="sym-1044015"></a>

## FTraceStackChildItem::OnSelectContextObject

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2879 · function

```
void FTraceStackChildItem::OnSelectContextObject()
```

AST · строки 2879–2894

```
2881 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
2883 Объявляет — UObject* ObjectContext = (StackIndex < TraceStack.Num()) ? TraceStack(StackIndex).Context.Get() : nullptr;
2886 Если (AActor* Actor = Cast<AActor>(ObjectContext))
2888   Вызывает GEditor->SelectActor(Actor, true, true, true)
2890 Иначе
2892   Вызывает UE_LOGF(LogBlueprintDebugTreeView, Warning, "Cannot select the non-actor object '%ls'", (ObjectContext != nullptr) ? *ObjectContext->GetName() : TEXT("(nullptr)"))
```

<a id="sym-1044016"></a>

## FTraceStackParentItem::FTraceStackParentItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2903 · function

```
FTraceStackParentItem::FTraceStackParentItem()
```

AST · строки 2903–2906

```
2904 Инициализирует — : FLineItemWithChildren(DLT_TraceStackParent)
2905 Пустое тело функции.
```

<a id="sym-1044017"></a>

## FTraceStackParentItem::HasChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2908 · function

```
bool FTraceStackParentItem::HasChildren() const
```

AST · строки 2908–2911

```
2910 Возвращает !ChildrenMirrorsArr.IsEmpty()
```

<a id="sym-1044018"></a>

## FTraceStackParentItem::Duplicate

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2914 · function

```
FDebugLineItem * FTraceStackParentItem::Duplicate() const
```

AST · строки 2914–2918

```
2916 Вызывает check(false)
2917 Возвращает nullptr
```

<a id="sym-1044019"></a>

## FTraceStackParentItem::Compare

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2920 · function

```
bool FTraceStackParentItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 2920–2924

```
2922 Вызывает check(false)
2923 Возвращает false
```

<a id="sym-1044020"></a>

## FTraceStackParentItem::GetHash

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2926 · function

```
uint32 FTraceStackParentItem::GetHash() const
```

AST · строки 2926–2930

```
2928 Вызывает check(false)
2929 Возвращает 0
```

<a id="sym-1044021"></a>

## FTraceStackParentItem::GetDisplayName

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2932 · function

```
FText FTraceStackParentItem::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ExecutionTrace", "Execution Trace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2932–2935

```
2934 Возвращает LOCTEXT("ExecutionTrace", "Execution Trace")
```

<a id="sym-1044022"></a>

## FTraceStackParentItem::GatherChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2937 · function

```
void FTraceStackParentItem::GatherChildren(TArray<FDebugTreeItemPtr> & OutChildren,const FString & InSearchString,bool bRespectSearch)
```

AST · строки 2937–2956

```
2940 Вызывает UpdateSearch(InSearchString, SF_RootNode)
2942 Объявляет — const TSimpleRingBuffer<FKismetTraceSample>& TraceStack = FKismetDebugUtilities::GetTraceStack();
2943 Объявляет — const int32 NumVisible = TraceStack.Num();
2946 Цикл — for (int32 i = ChildrenMirrorsArr.Num(); i < NumVisible; ++i)
2948   Вызывает ChildrenMirrorsArr.Add(MakeShareable(new FTraceStackChildItem(i)))
2952 Цикл — for (int32 i = 0; i < NumVisible; ++i)
2954   Вызывает OutChildren.Add(ChildrenMirrorsArr[i])
```

<a id="sym-1044023"></a>

## SDebugLineItem::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2971 · function

```
SDebugLineItem::SLATE_BEGIN_ARGS(SDebugLineItem)
```

AST · строки 2971–2971

```
2971 Пустое тело функции.
```

<a id="sym-1044024"></a>

## SDebugLineItem::SLATE_END_ARGS

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2972 · function

```
SDebugLineItem::SLATE_END_ARGS()
```

Границы Ctags · строки 2972–3050

```
2976 Объявляет — TSharedPtr<SWidget> ColumnContent = nullptr;
2977 Если (ColumnName == SKismetDebugTreeView::ColumnId_Name)
2979   Операция — SAssignNew(ColumnContent, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(PropertyInfoViewStyle::SIndent, SharedThis(this)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(PropertyInfoViewStyle::SExpanderArrow, SharedThis(this)) .HasChildren_Lambda([ItemToEdit = ItemToEdit]() { const bool HasChildren = ItemToEdit->HasChildren(); return HasChildren; }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ItemToEdit->GetNameIcon() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) [ ItemToEdit->GenerateNameWidget(SearchString) ]
3015 Иначе
3015   Если (ColumnName == SKismetDebugTreeView::ColumnId_Value)
3017     Операция — SAssignNew(ColumnContent, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ItemToEdit->GetValueIcon() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(.5f, 1.f) [ ItemToEdit->GenerateValueWidget(SearchString) ]
3031   Иначе
3033     Вызывает SAssignNew(ColumnContent, STextBlock) .Text(LOCTEXT("Error", "Error"))
3037 Возвращает SNew(SBox) .Padding(FMargin(0.5f, 0.5f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor_Static( PropertyInfoViewStyle::GetRowBackgroundColor, static_cast<ITableRow*>(this) ) [ ColumnContent.ToSharedRef() ] ]
```

<a id="sym-1044025"></a>

## SDebugLineItem::SLATE_END_ARGS::__anon4a0a141f0d02

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 2994 · function

```
SDebugLineItem::SLATE_END_ARGS::__anon4a0a141f0d02()
```

Лямбда AST · строки 2994–2997

```
2993 Захват лямбды — [ItemToEdit = ItemToEdit]
2995 Объявляет — const bool HasChildren = ItemToEdit->HasChildren();
2996 Возвращает HasChildren
```

<a id="sym-1044026"></a>

## SDebugLineItem::Construct

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3052 · function

```
void SDebugLineItem::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,FDebugTreeItemPtr InItemToEdit,TSharedPtr<FString> InSearchString)
```

AST · строки 3052–3057

```
3054 Записывает в ItemToEdit значение InItemToEdit
3055 Записывает в SearchString значение InSearchString
3056 Вызывает SMultiColumnTableRow<FDebugTreeItemPtr>::Construct(FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-1044027"></a>

## SDebugLineItem::ComputeDesiredSize

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3061 · function

```
FVector2D SDebugLineItem::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 3061–3072

```
3063 Объявляет — const TSharedRef<SWidget>* NameWidget = GetWidgetFromColumnId(SKismetDebugTreeView::ColumnId_Name);
3064 Объявляет — const TSharedRef<SWidget>* ValWidget = GetWidgetFromColumnId(SKismetDebugTreeView::ColumnId_Value);
3066 Если (NameWidget && ValWidget)
3068   Возвращает FVector2D::Max((*NameWidget)->GetDesiredSize(), (*ValWidget)->GetDesiredSize()) * FVector2D(2.0f, 1.0f)
3071 Возвращает STableRow<FDebugTreeItemPtr>::ComputeDesiredSize(LayoutScaleMultiplier)
```

<a id="sym-1044028"></a>

## SKismetDebugTreeView::Construct

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3078 · function

```
void SKismetDebugTreeView::Construct(const FArguments & InArgs)
```

AST · строки 3078–3097

```
3080 Записывает в bFilteredItemsDirty значение false
3081 Записывает в bInDebuggerTab значение InArgs._InDebuggerTab
3082 Записывает в SearchString значение MakeShared<FString>()
3083 Записывает в SearchMessageItem значение MakeMessageItem(LOCTEXT("NoItemsMatchSearch", "No entries match the search text").ToString())
3085 Операция — ChildSlot [ SAssignNew(TreeView, STreeView< FDebugTreeItemPtr >) .TreeItemsSource(&FilteredTreeRoots) .SelectionMode(InArgs._SelectionMode) .OnGetChildren(this, &SKismetDebugTreeView::OnGetChildren) .OnGenerateRow(this, &SKismetDebugTreeView::OnGenerateRow) .OnExpansionChanged(InArgs._OnExpansionChanged) .OnContextMenuOpening(this, &SKismetDebugTreeView::OnMakeContextMenu) .TreeViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("PropertyTable.InViewport.ListView")) .HeaderRow(InArgs._HeaderRow) ]
```

<a id="sym-1044029"></a>

## SKismetDebugTreeView::Tick

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3099 · function

```
void SKismetDebugTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 3099–3106

```
3101 Если (bFilteredItemsDirty)
3103   Вызывает UpdateFilteredItems()
3104   Записывает в bFilteredItemsDirty значение false
```

<a id="sym-1044030"></a>

## SKismetDebugTreeView::AddTreeItemUnique

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3108 · function

```
void SKismetDebugTreeView::AddTreeItemUnique(const FDebugTreeItemPtr & Item)
```

AST · строки 3108–3112

```
3110 Вызывает RootTreeItems.AddUnique(Item)
3111 Вызывает RequestUpdateFilteredItems()
```

<a id="sym-1044031"></a>

## SKismetDebugTreeView::RemoveTreeItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3114 · function

```
bool SKismetDebugTreeView::RemoveTreeItem(const FDebugTreeItemPtr & Item)
```

AST · строки 3114–3123

```
3116 Если (RootTreeItems.Remove(Item) != 0)
3118   Вызывает RequestUpdateFilteredItems()
3119   Возвращает true
3122 Возвращает false
```

<a id="sym-1044032"></a>

## SKismetDebugTreeView::ClearTreeItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3125 · function

```
void SKismetDebugTreeView::ClearTreeItems()
```

AST · строки 3125–3132

```
3127 Если (!RootTreeItems.IsEmpty())
3129   Вызывает RootTreeItems.Empty()
3130   Вызывает RequestUpdateFilteredItems()
```

<a id="sym-1044033"></a>

## SKismetDebugTreeView::SetSearchText

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3134 · function

```
void SKismetDebugTreeView::SetSearchText(const FText & InSearchText)
```

AST · строки 3134–3138

```
3136 Записывает в *SearchString значение InSearchText.ToString()
3137 Вызывает RequestUpdateFilteredItems()
```

<a id="sym-1044034"></a>

## SKismetDebugTreeView::RequestUpdateFilteredItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3140 · function

```
void SKismetDebugTreeView::RequestUpdateFilteredItems()
```

Выполняет присваивание bFilteredItemsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3140–3143

```
3142 Записывает в bFilteredItemsDirty значение true
```

<a id="sym-1044035"></a>

## SKismetDebugTreeView::GetRootTreeItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3145 · function

```
const TArray<FDebugTreeItemPtr> & SKismetDebugTreeView::GetRootTreeItems() const
```

Границы Ctags · строки 3145–3148

```
3147 Возвращает RootTreeItems
```

<a id="sym-1044036"></a>

## SKismetDebugTreeView::GetSelectedItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3150 · function

```
int32 SKismetDebugTreeView::GetSelectedItems(TArray<FDebugTreeItemPtr> & OutItems)
```

Возвращает результат TreeView->GetSelectedItems с аргументами OutItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3150–3153

```
3152 Возвращает TreeView->GetSelectedItems(OutItems)
```

<a id="sym-1044037"></a>

## SKismetDebugTreeView::ClearExpandedItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3155 · function

```
void SKismetDebugTreeView::ClearExpandedItems()
```

Передаёт управление TreeView->ClearExpandedItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3155–3158

```
3157 Вызывает TreeView->ClearExpandedItems()
```

<a id="sym-1044038"></a>

## SKismetDebugTreeView::IsScrolling

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3160 · function

```
bool SKismetDebugTreeView::IsScrolling() const
```

Возвращает результат TreeView->IsScrolling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3160–3163

```
3162 Возвращает TreeView->IsScrolling()
```

<a id="sym-1044039"></a>

## SKismetDebugTreeView::SetItemExpansion

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3165 · function

```
void SKismetDebugTreeView::SetItemExpansion(FDebugTreeItemPtr InItem,bool bInShouldExpandItem)
```

Передаёт управление TreeView->SetItemExpansion с аргументами InItem, bInShouldExpandItem. Сам вызов записан как отдельная инструкция.

AST · строки 3165–3168

```
3167 Вызывает TreeView->SetItemExpansion(InItem, bInShouldExpandItem)
```

<a id="sym-1044040"></a>

## SKismetDebugTreeView::UpdateFilteredItems

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3170 · function

```
void SKismetDebugTreeView::UpdateFilteredItems()
```

AST · строки 3170–3202

```
3172 Вызывает FilteredTreeRoots.Empty()
3173 Перебор — for (FDebugTreeItemPtr Item : RootTreeItems)
3175   Если (Item.IsValid())
3177     Если (Item->CanHaveChildren())
3179       Объявляет — FLineItemWithChildren* ItemWithChildren = StaticCast<FLineItemWithChildren*>(Item.Get());
3180       Если (SearchString->IsEmpty() || ItemWithChildren->SearchRecursive(*SearchString, TreeView))
3182         Вызывает FilteredTreeRoots.Add(Item)
3185     Иначе
3187       Вызывает Item->UpdateSearch(*SearchString, FDebugLineItem::SF_RootNode)
3188       Если (SearchString->IsEmpty() || Item->IsVisible())
3190         Вызывает FilteredTreeRoots.Add(Item)
3196 Если (FilteredTreeRoots.IsEmpty())
3198   Вызывает FilteredTreeRoots.Add(SearchMessageItem)
3201 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1044041"></a>

## SKismetDebugTreeView::OnGenerateRow

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3204 · function

```
TSharedRef<ITableRow> SKismetDebugTreeView::OnGenerateRow(FDebugTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SDebugLineItem, OwnerTable, InItem, SearchString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3204–3207

```
3206 Возвращает SNew(SDebugLineItem, OwnerTable, InItem, SearchString)
```

<a id="sym-1044042"></a>

## SKismetDebugTreeView::OnGetChildren

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3209 · function

```
void SKismetDebugTreeView::OnGetChildren(FDebugTreeItemPtr InParent,TArray<FDebugTreeItemPtr> & OutChildren)
```

Передаёт управление InParent->GatherChildrenBase с аргументами OutChildren, *SearchString. Сам вызов записан как отдельная инструкция.

AST · строки 3209–3212

```
3211 Вызывает InParent->GatherChildrenBase(OutChildren, *SearchString)
```

<a id="sym-1044043"></a>

## SKismetDebugTreeView::OnMakeContextMenu

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3214 · function

```
TSharedPtr<SWidget> SKismetDebugTreeView::OnMakeContextMenu() const
```

AST · строки 3214–3231

```
3216 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
3218 Вызывает MenuBuilder.BeginSection("DebugActions", LOCTEXT("DebugActionsMenuHeading", "Debug Actions"))
3220 Объявляет — TArray<FDebugTreeItemPtr> SelectedItems;
3221 Вызывает TreeView->GetSelectedItems(SelectedItems)
3223 Перебор — for (FDebugTreeItemPtr& Item : SelectedItems)
3225   Вызывает Item->MakeMenu(MenuBuilder, bInDebuggerTab)
3228 Вызывает MenuBuilder.EndSection()
3230 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1044044"></a>

## SKismetDebugTreeView::MakeTraceStackParentItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3233 · function

```
FDebugTreeItemPtr SKismetDebugTreeView::MakeTraceStackParentItem()
```

AST · строки 3233–3236

```
3235 Возвращает MakeShared<FTraceStackParentItem>()
```

<a id="sym-1044045"></a>

## SKismetDebugTreeView::MakeBreakpointParentItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3238 · function

```
FDebugTreeItemPtr SKismetDebugTreeView::MakeBreakpointParentItem(TWeakObjectPtr<UBlueprint> InBlueprint)
```

AST · строки 3238–3241

```
3240 Возвращает MakeShared<FBreakpointParentItem>(InBlueprint)
```

<a id="sym-1044046"></a>

## SKismetDebugTreeView::MakeMessageItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3243 · function

```
FDebugTreeItemPtr SKismetDebugTreeView::MakeMessageItem(const FString & InMessage)
```

AST · строки 3243–3246

```
3245 Возвращает MakeShared<FMessageLineItem>(InMessage)
```

<a id="sym-1044047"></a>

## SKismetDebugTreeView::MakeParentItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3248 · function

```
FDebugTreeItemPtr SKismetDebugTreeView::MakeParentItem(UObject * InObject)
```

AST · строки 3248–3251

```
3250 Возвращает MakeShared<FParentLineItem>(InObject)
```

<a id="sym-1044048"></a>

## SKismetDebugTreeView::MakeWatchLineItem

Source/Editor/Kismet/Private/Debugging/SKismetDebugTreeView.cpp, строка 3253 · function

```
FDebugTreeItemPtr SKismetDebugTreeView::MakeWatchLineItem(const UEdGraphPin * InPinRef,UObject * InDebugObject)
```

AST · строки 3253–3256

```
3255 Возвращает MakeShared<FWatchLineItem>(InPinRef, InDebugObject)
```

<a id="sym-1044049"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 63 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintDebuggingView,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1044050"></a>

## KismetDebugViewConstants::ColumnText_DebugKey

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 71 · prototype

```
const FText KismetDebugViewConstants::ColumnText_DebugKey(FText::GetEmpty ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1044051"></a>

## SKismetDebuggingView::GetDebugLineTypeToggle

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 81 · function

```
TSharedRef<SHorizontalBox> SKismetDebuggingView::GetDebugLineTypeToggle(FDebugLineItem::EDebugLineType Type,const FText & Text)
```

AST · строки 81–99

```
83 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Static(&FDebugLineItem::OnDebugLineTypeActiveChanged, Type) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 10.0f, 0.0f) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text(Text) ]
```

<a id="sym-1044052"></a>

## SKismetDebuggingView::OnSearchTextChanged

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 102 · function

```
void SKismetDebuggingView::OnSearchTextChanged(const FText & Text)
```

AST · строки 102–108

```
104 Вызывает DebugTreeView->ClearExpandedItems()
105 Вызывает OtherTreeView->ClearExpandedItems()
106 Вызывает DebugTreeView->SetSearchText(Text)
107 Вызывает OtherTreeView->SetSearchText(Text)
```

<a id="sym-1044053"></a>

## SKismetDebuggingView::GetTabLabel

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 110 · function

```
FText SKismetDebuggingView::GetTabLabel() const
```

AST · строки 110–115

```
112 Возвращает BlueprintToWatchPtr.IsValid() ? FText::FromString(BlueprintToWatchPtr->GetName()) : NSLOCTEXT("BlueprintExecutionFlow", "TabTitle", "Data Flow")
```

<a id="sym-1044054"></a>

## SKismetDebuggingView::TryRegisterDebugToolbar

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 117 · function

```
void SKismetDebuggingView::TryRegisterDebugToolbar()
```

AST · строки 117–126

```
119 Объявляет — static const FName ToolbarName = "Kismet.DebuggingViewToolBar";
120 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
122   Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
123   Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Debug");
124   Вызывает FPlayWorldCommands::BuildToolbar(Section)
```

<a id="sym-1044055"></a>

## SKismetDebuggingView::GetTopText

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 128 · function

```
FText SKismetDebuggingView::GetTopText() const
```

Возвращает результат LOCTEXT с аргументами "ShowDebugForActors", "Showing debug info for instances of the blueprint:". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает LOCTEXT("ShowDebugForActors", "Showing debug info for instances of the blueprint:")
```

<a id="sym-1044056"></a>

## SKismetDebuggingView::GetToggleAllBreakpointsText

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 133 · function

```
FText SKismetDebuggingView::GetToggleAllBreakpointsText() const
```

AST · строки 133–148

```
135 Объявляет — const FBlueprintBreakpoint* EnabledBreakpoint = FKismetDebugUtilities::FindBreakpointByPredicate(BlueprintToWatchPtr.Get(), [](const FBlueprintBreakpoint& Breakpoint) { return Breakpoint.IsEnabled(); });
140 Если (EnabledBreakpoint)
142   Возвращает LOCTEXT("DisableAllBreakPoints", "Disable All Breakpoints")
144 Иначе
146   Возвращает LOCTEXT("EnableAllBreakPoints", "Enable All Breakpoints")
```

<a id="sym-1044057"></a>

## SKismetDebuggingView::GetToggleAllBreakpointsText::__anon492f9f340102

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 136 · function

```
SKismetDebuggingView::GetToggleAllBreakpointsText::__anon492f9f340102(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает Breakpoint.IsEnabled()
```

<a id="sym-1044058"></a>

## SKismetDebuggingView::CanToggleAllBreakpoints

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 150 · function

```
bool SKismetDebuggingView::CanToggleAllBreakpoints() const
```

AST · строки 150–157

```
152 Если (BlueprintToWatchPtr.IsValid())
154   Возвращает FKismetDebugUtilities::BlueprintHasBreakpoints(BlueprintToWatchPtr.Get())
156 Возвращает false
```

<a id="sym-1044059"></a>

## SKismetDebuggingView::OnToggleAllBreakpointsClicked

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 159 · function

```
FReply SKismetDebuggingView::OnToggleAllBreakpointsClicked()
```

AST · строки 159–183

```
161 Если (UBlueprint* Blueprint = BlueprintToWatchPtr.Get())
163   Объявляет — const FBlueprintBreakpoint* EnabledBreakpoint = FKismetDebugUtilities::FindBreakpointByPredicate(BlueprintToWatchPtr.Get(), [](const FBlueprintBreakpoint& Breakpoint) { return Breakpoint.IsEnabled(); });
168   Объявляет — bool bHasAnyEnabledBreakpoint = EnabledBreakpoint != nullptr;
169   Если (BlueprintToWatchPtr.IsValid())
171     Вызывает FKismetDebugUtilities::ForeachBreakpoint(BlueprintToWatchPtr.Get(), [bHasAnyEnabledBreakpoint](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, !bHasAnyEnabledBreakpoint); } )
179   Возвращает FReply::Handled()
182 Возвращает FReply::Unhandled()
```

<a id="sym-1044060"></a>

## SKismetDebuggingView::OnToggleAllBreakpointsClicked::__anon492f9f340202

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 164 · function

```
SKismetDebuggingView::OnToggleAllBreakpointsClicked::__anon492f9f340202(const FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает Breakpoint.IsEnabled()
```

<a id="sym-1044061"></a>

## SKismetDebuggingView::OnToggleAllBreakpointsClicked::__anon492f9f340302

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 173 · function

```
SKismetDebuggingView::OnToggleAllBreakpointsClicked::__anon492f9f340302(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [bHasAnyEnabledBreakpoint]
174 Вызывает FKismetDebugUtilities::SetBreakpointEnabled(Breakpoint, !bHasAnyEnabledBreakpoint)
```

<a id="sym-1044062"></a>

## FBlueprintFilter::FBlueprintFilter

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 188 · prototype

```
FBlueprintFilter::FBlueprintFilter()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1044063"></a>

## FBlueprintFilter::IsClassAllowed

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 190 · function

```
bool FBlueprintFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 190–194

```
192 Возвращает InClass && !InClass->HasAnyClassFlags(CLASS_Deprecated) && InClass->HasAllClassFlags(CLASS_CompiledFromBlueprint)
```

<a id="sym-1044064"></a>

## FBlueprintFilter::IsUnloadedClassAllowed

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 196 · function

```
bool FBlueprintFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 196–200

```
198 Возвращает !InUnloadedClassData->HasAnyClassFlags(CLASS_Deprecated) && InUnloadedClassData->HasAllClassFlags(CLASS_CompiledFromBlueprint)
```

<a id="sym-1044065"></a>

## SKismetDebuggingView::OnBlueprintClassPicked

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 203 · function

```
void SKismetDebuggingView::OnBlueprintClassPicked(UClass * PickedClass)
```

AST · строки 203–217

```
205 Если (PickedClass)
207   Записывает в BlueprintToWatchPtr значение Cast<UBlueprint>(PickedClass->ClassGeneratedBy)
209 Иначе
212   Вызывает BlueprintToWatchPtr.Reset()
215 Вызывает FDebugLineItem::SetBreakpointParentItemBlueprint(BreakpointParentItem, BlueprintToWatchPtr)
216 Вызывает DebugClassComboButton->SetIsOpen(false)
```

<a id="sym-1044066"></a>

## SKismetDebuggingView::ConstructBlueprintClassPicker

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 219 · function

```
TSharedRef<SWidget> SKismetDebuggingView::ConstructBlueprintClassPicker()
```

AST · строки 219–238

```
221 Объявляет — FClassViewerInitializationOptions Options;
222 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
223 Записывает в Options.bShowBackgroundBorder значение false
224 Вызывает Options.ClassFilters.Add(MakeShared<FBlueprintFilter>())
225 Записывает в Options.bIsBlueprintBaseOnly значение true
226 Записывает в Options.bShowUnloadedBlueprints значение false
227 Записывает в Options.bShowNoneOption значение true
229 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
231 Объявляет — FOnClassPicked OnClassPicked;
232 Вызывает OnClassPicked.BindRaw(this, &SKismetDebuggingView::OnBlueprintClassPicked)
233 Возвращает SNew(SBox) .HeightOverride(500.f) [ ClassViewerModule.CreateClassViewer(Options, OnClassPicked) ]
```

<a id="sym-1044067"></a>

## SKismetDebuggingView::Construct

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 240 · function

```
void SKismetDebuggingView::Construct(const FArguments & InArgs)
```

AST · строки 240–391

```
242 Записывает в BlueprintToWatchPtr значение InArgs._BlueprintToWatch
245 Объявляет — static const FName ToolbarName = "Kismet.DebuggingViewToolBar";
246 Вызывает TryRegisterDebugToolbar()
247 Объявляет — FToolMenuContext MenuContext(FPlayWorldCommands::GlobalPlayWorldActions);
248 Объявляет — TSharedRef<SWidget> ToolbarWidget = UToolMenus::Get()->GenerateWidget(ToolbarName, MenuContext);
250 Записывает в DebugClassComboButton значение SNew(SComboButton) .OnGetMenuContent_Raw(this, &SKismetDebuggingView::ConstructBlueprintClassPicker) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([&BlueprintToWatchPtr = BlueprintToWatchPtr]() { return BlueprintToWatchPtr.IsValid()? FText::FromString(BlueprintToWatchPtr->GetName()) : LOCTEXT("SelectBlueprint", "Select Blueprint"); }) ]
264 Вызывает FBlueprintContextTracker::OnEnterScriptContext.AddLambda( [](const FBlueprintContextTracker& ContextTracker, const UObject* ContextObject, const UFunction* ContextFunction) { CurrentActiveObject = ContextObject; } )
271 Вызывает FBlueprintContextTracker::OnExitScriptContext.AddLambda( [](const FBlueprintContextTracker& ContextTracker) { CurrentActiveObject = nullptr; } )
279 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("NoBorder") ) ) [ ToolbarWidget ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text( this, &SKismetDebuggingView::GetTopText ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .HAlign( HAlign_Left ) [ SNew(SBox) .WidthOverride(400.f) [ DebugClassComboButton.ToSharedRef() ] ] + SHorizontalBox::Slot() .HAlign( HAlign_Right ) [ SNew( SButton ) .IsEnabled( this, &SKismetDebuggingView::CanToggleAllBreakpoints ) .Text( this, &SKismetDebuggingView::GetToggleAllBreakpointsText ) .OnClicked( this, &SKismetDebuggingView::OnToggleAllBreakpointsClicked ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SKismetDebuggingView::OnSearchTextChanged) ] ] +SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() [ SAssignNew( DebugTreeView, SKismetDebugTreeView ) .InDebuggerTab(true) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Name) .DefaultLabel(KismetDebugViewConstants::ColumnText_Name) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Value) .DefaultLabel(KismetDebugViewConstants::ColumnText_Value) ) ] +SSplitter::Slot() [ SAssignNew( OtherTreeView, SKismetDebugTreeView ) .InDebuggerTab(true) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Name) .DefaultLabel(KismetDebugViewConstants::ColumnText_DebugKey) + SHeaderRow::Column(SKismetDebugTreeView::ColumnId_Value) .DefaultLabel(KismetDebugViewConstants::ColumnText_Info) ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ GetDebugLineTypeToggle(FDebugLineItem::DLT_Watch, LOCTEXT("Watchpoints", "Watchpoints")) ] + SHorizontalBox::Slot() .AutoWidth() [ GetDebugLineTypeToggle(FDebugLineItem::DLT_LatentAction, LOCTEXT("LatentActions", "Latent Actions")) ] + SHorizontalBox::Slot() .AutoWidth() [ GetDebugLineTypeToggle(FDebugLineItem::DLT_BreakpointParent, LOCTEXT("Breakpoints", "Breakpoints")) ] + SHorizontalBox::Slot() .AutoWidth() [ GetDebugLineTypeToggle(FDebugLineItem::DLT_TraceStackParent, LOCTEXT("ExecutionTrace", "Execution Trace")) ] ] ]
389 Записывает в TraceStackItem значение SKismetDebugTreeView::MakeTraceStackParentItem()
390 Записывает в BreakpointParentItem значение SKismetDebugTreeView::MakeBreakpointParentItem(BlueprintToWatchPtr)
```

<a id="sym-1044068"></a>

## SKismetDebuggingView::Construct::__anon492f9f340402

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 257 · function

```
SKismetDebuggingView::Construct::__anon492f9f340402()
```

Лямбда AST · строки 257–261

```
256 Захват лямбды — [&BlueprintToWatchPtr = BlueprintToWatchPtr]
258 Возвращает BlueprintToWatchPtr.IsValid()? FText::FromString(BlueprintToWatchPtr->GetName()) : LOCTEXT("SelectBlueprint", "Select Blueprint")
```

<a id="sym-1044069"></a>

## SKismetDebuggingView::Construct::__anon492f9f340502

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 266 · function

```
SKismetDebuggingView::Construct::__anon492f9f340502(const FBlueprintContextTracker& ContextTracker, const UObject* ContextObject, const UFunction* ContextFunction)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — []
267 Записывает в CurrentActiveObject значение ContextObject
```

<a id="sym-1044070"></a>

## SKismetDebuggingView::Construct::__anon492f9f340602

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 273 · function

```
SKismetDebuggingView::Construct::__anon492f9f340602(const FBlueprintContextTracker& ContextTracker)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — []
274 Записывает в CurrentActiveObject значение nullptr
```

<a id="sym-1044071"></a>

## SKismetDebuggingView::Tick

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 393 · function

```
void SKismetDebuggingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 393–539

```
396 Если (DebugTreeView->IsScrolling() || OtherTreeView->IsScrolling())
398   Завершает вызов без значения
402 Объявляет — const bool bIsDebugging = GEditor->PlayWorld != nullptr;
403 Если (!bIsDebugging && DebugTreeView->GetRootTreeItems().Num() > 0)
405   Вызывает DebugTreeView->ClearTreeItems()
406   Завершает вызов без значения
410 Обновляет TreeUpdateTimer операцией += с InDeltaTime
411 Если (TreeUpdateTimer < UpdateInterval)
413   Завершает вызов без значения
415 Записывает в TreeUpdateTimer значение 0.f
418 Объявляет — TSet<UObject*> OldRootSet;
419 Перебор — for (const FDebugTreeItemPtr& Item : DebugTreeView->GetRootTreeItems())
421   Если (UObject* OldObject = Item->GetParentObject())
423     Вызывает OldRootSet.Add(OldObject)
428 Объявляет — TSet<UObject*> NewRootSet;
430 Объявляет — const auto TryAddBlueprintToNewRootSet = [&NewRootSet](UBlueprint* InBlueprint) { for (FThreadSafeObjectIterator Iter(InBlueprint->GeneratedClass, /*bOnlyGCedObjects =*/ false, /*AdditionalExclusionFlags =*/ RF_ArchetypeObject | RF_ClassDefaultObject); Iter; ++Iter) { UObject* Instance = *Iter; if (!Instance) { continue; } // only include instances of objects in a PIE world if (UWorld* World = Instance->GetTypedOuter<UWorld>()) { if (!World || World->WorldType != EWorldType::PIE) { continue; } } NewRootSet.Add(Instance); } };
453 Если (bIsDebugging)
455   Если (BlueprintToWatchPtr.IsValid())
458     Вызывает TryAddBlueprintToNewRootSet(BlueprintToWatchPtr.Get())
460   Иначе
463     Цикл — for (FThreadSafeObjectIterator BlueprintIter(UBlueprint::StaticClass(), /*bOnlyGCedObjects =*/ false, /*AdditionalExclusionFlags =*/ RF_ArchetypeObject | RF_ClassDefaultObject); BlueprintIter; ++BlueprintIter)
465       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(*BlueprintIter);
466       Если (Blueprint && FKismetDebugUtilities::BlueprintHasPinWatches(Blueprint))
468         Вызывает TryAddBlueprintToNewRootSet(Blueprint)
475 Вызывает DebugTreeView->ClearTreeItems()
476 Перебор — for (UObject* ObjectToAdd : NewRootSet)
478   Объявляет — TWeakObjectPtr<UObject> WeakObject = ObjectToAdd;
482   Если (!WeakObject.Get())
484     Переходит к следующей итерации — continue;
487   Если (OldRootSet.Contains(ObjectToAdd))
489     Вызывает OldRootSet.Remove(ObjectToAdd)
491     Объявляет — const TSharedPtr<FDebugLineItem>& Item = ObjectToTreeItemMap.FindChecked(ObjectToAdd);
492     Вызывает DebugTreeView->AddTreeItemUnique(Item)
494   Иначе
496     Объявляет — FDebugTreeItemPtr NewPtr = SKismetDebugTreeView::MakeParentItem(ObjectToAdd);
497     Вызывает ObjectToTreeItemMap.Add(ObjectToAdd, NewPtr)
498     Вызывает DebugTreeView->AddTreeItemUnique(NewPtr)
503 Перебор — for (UObject* ObjectToRemove : OldRootSet)
505   Вызывает ObjectToTreeItemMap.Remove(ObjectToRemove)
509 Если (DebugTreeView->GetRootTreeItems().Num() == 0)
511   Вызывает DebugTreeView->AddTreeItemUnique(SKismetDebugTreeView::MakeMessageItem( bIsDebugging ? LOCTEXT("NoInstances", "No instances of this blueprint in existence").ToString() : LOCTEXT("NoPIEorSIE", "run PIE or SIE to see instance debug info").ToString() ))
519 Если (FDebugLineItem::IsDebugLineTypeActive(FDebugLineItem::DLT_BreakpointParent))
521   Вызывает OtherTreeView->AddTreeItemUnique(BreakpointParentItem)
523 Иначе
525   Вызывает OtherTreeView->RemoveTreeItem(BreakpointParentItem)
529 Если (bIsDebugging && FDebugLineItem::IsDebugLineTypeActive(FDebugLineItem::DLT_TraceStackParent))
531   Вызывает OtherTreeView->AddTreeItemUnique(TraceStackItem)
533 Иначе
535   Вызывает OtherTreeView->RemoveTreeItem(TraceStackItem)
538 Вызывает OtherTreeView->RequestUpdateFilteredItems()
```

<a id="sym-1044072"></a>

## SKismetDebuggingView::Tick::__anon492f9f340702

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 431 · function

```
SKismetDebuggingView::Tick::__anon492f9f340702(UBlueprint* InBlueprint)
```

Лямбда AST · строки 431–451

```
430 Захват лямбды — [&NewRootSet]
432 Цикл — for (FThreadSafeObjectIterator Iter(InBlueprint->GeneratedClass, /*bOnlyGCedObjects =*/ false, /*AdditionalExclusionFlags =*/ RF_ArchetypeObject | RF_ClassDefaultObject); Iter; ++Iter)
434   Объявляет — UObject* Instance = *Iter;
435   Если (!Instance)
437     Переходит к следующей итерации — continue;
441   Если (UWorld* World = Instance->GetTypedOuter<UWorld>())
443     Если (!World || World->WorldType != EWorldType::PIE)
445       Переходит к следующей итерации — continue;
449   Вызывает NewRootSet.Add(Instance)
```

<a id="sym-1044073"></a>

## SKismetDebuggingView::SetBlueprintToWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.cpp, строка 541 · function

```
void SKismetDebuggingView::SetBlueprintToWatch(TWeakObjectPtr<UBlueprint> InBlueprintToWatch)
```

AST · строки 541–545

```
543 Записывает в BlueprintToWatchPtr значение InBlueprintToWatch
544 Вызывает FDebugLineItem::SetBreakpointParentItemBlueprint(BreakpointParentItem, BlueprintToWatchPtr)
```

<a id="sym-1044074"></a>

## SKismetDebuggingView::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 31 · function

```
SKismetDebuggingView::SLATE_BEGIN_ARGS(SKismetDebuggingView)
```

AST · строки 31–33

```
32 Инициализирует — : _BlueprintToWatch()
33 Пустое тело функции.
```

<a id="sym-1044075"></a>

## SKismetDebuggingView::Construct

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 38 · prototype

```
void SKismetDebuggingView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044067)

<a id="sym-1044076"></a>

## SKismetDebuggingView::Tick

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 41 · prototype

```
void SKismetDebuggingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044071)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1044077"></a>

## SKismetDebuggingView::GetTabLabel

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 47 · prototype

```
FText SKismetDebuggingView::GetTabLabel() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044053)

<a id="sym-1044078"></a>

## SKismetDebuggingView::TryRegisterDebugToolbar

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 50 · prototype

```
void SKismetDebuggingView::TryRegisterDebugToolbar()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044054)

Комментарий исходника

```
Registers the Kismet.DebuggingViewToolBar if it hasn't already been registered
```

<a id="sym-1044079"></a>

## SKismetDebuggingView::SetBlueprintToWatch

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 52 · prototype

```
void SKismetDebuggingView::SetBlueprintToWatch(TWeakObjectPtr<UBlueprint> InBlueprintToWatch)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044073)

<a id="sym-1044080"></a>

## SKismetDebuggingView::GetTopText

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 54 · prototype

```
FText SKismetDebuggingView::GetTopText() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044055)

<a id="sym-1044081"></a>

## SKismetDebuggingView::CanToggleAllBreakpoints

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 55 · prototype

```
bool SKismetDebuggingView::CanToggleAllBreakpoints() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044058)

<a id="sym-1044082"></a>

## SKismetDebuggingView::GetToggleAllBreakpointsText

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 56 · prototype

```
FText SKismetDebuggingView::GetToggleAllBreakpointsText() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044056)

<a id="sym-1044083"></a>

## SKismetDebuggingView::OnToggleAllBreakpointsClicked

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 57 · prototype

```
FReply SKismetDebuggingView::OnToggleAllBreakpointsClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044059)

<a id="sym-1044084"></a>

## SKismetDebuggingView::OnBlueprintClassPicked

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 59 · prototype

```
void SKismetDebuggingView::OnBlueprintClassPicked(UClass * PickedClass)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044065)

<a id="sym-1044085"></a>

## SKismetDebuggingView::ConstructBlueprintClassPicker

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 60 · prototype

```
TSharedRef<SWidget> SKismetDebuggingView::ConstructBlueprintClassPicker()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044066)

<a id="sym-1044086"></a>

## SKismetDebuggingView::GetDebugLineTypeToggle

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 62 · prototype

```
TSharedRef<SHorizontalBox> SKismetDebuggingView::GetDebugLineTypeToggle(FDebugLineItem::EDebugLineType Type,const FText & Text)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044051)

<a id="sym-1044087"></a>

## SKismetDebuggingView::OnSearchTextChanged

Source/Editor/Kismet/Private/Debugging/SKismetDebuggingView.h, строка 65 · prototype

```
void SKismetDebuggingView::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044052)

Комментарий исходника

```
called when SearchBox query is changed by user
```

<a id="sym-1044088"></a>

## FDetailsDiff::FDetailsDiff

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 32 · function

```
FDetailsDiff::FDetailsDiff(const UObject * InObject,bool bScrollbarOnLeft)
```

AST · строки 32–38

```
33 Инициализирует — : DisplayedObject( InObject )
35 Записывает в ScrollBar значение SNew(SLinkableScrollBar)
36 Записывает в DetailsView значение CreateDetailsView(InObject, ScrollBar, bScrollbarOnLeft)
37 Записывает в DisplayedProperties значение DetailsView->GetPropertiesInOrderDisplayed()
```

<a id="sym-1044089"></a>

## FDetailsDiff::FDetailsDiff

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 41 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDetailsDiff::FDetailsDiff(const UObject * InObject,FDetailsDiff::FOnDisplayedPropertiesChanged InOnDisplayedPropertiesChanged,bool bScrollbarOnLeft)
```

AST · строки 41–44

```
42 Инициализирует — : FDetailsDiff(InObject, bScrollbarOnLeft)
43 Пустое тело функции.
```

<a id="sym-1044090"></a>

## DOBPDetailsCustomization::DOBPDetailsCustomization

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 50 · function

```
DOBPDetailsCustomization::DOBPDetailsCustomization(UBlueprint * InBlueprint)
```

AST · строки 50–51

```
50 Инициализирует — : Blueprint(InBlueprint)
51 Пустое тело функции.
```

<a id="sym-1044091"></a>

## DOBPDetailsCustomization::Make

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 53 · function

```
TSharedRef<IDetailCustomization> DOBPDetailsCustomization::Make(UBlueprint * Blueprint)
```

AST · строки 53–56

```
55 Возвращает MakeShared<DOBPDetailsCustomization>(Blueprint)
```

<a id="sym-1044092"></a>

## DOBPDetailsCustomization::CustomizeDetails

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 58 · function

```
void DOBPDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 58–98

```
60 Если (!Blueprint.IsValid())
62   Завершает вызов без значения
65 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("ClassOptions", LOCTEXT("ClassOptions", "Class Options"));
68 Вызывает Category.SetSortOrder(0)
71 Объявляет — const TSharedPtr<IPropertyHandle> ParentClassProperty = DetailLayout.AddObjectPropertyData({Blueprint.Get()}, TEXT("ParentClass"));
73 Вызывает Category.AddCustomRow( LOCTEXT("ClassOptions", "Class Options") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintDetails_ParentClass", "Parent Class")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ParentClassComboButton, SComboButton) .IsEnabled(this, &DOBPDetailsCustomization::CanReparent) .OnGetMenuContent(this, &DOBPDetailsCustomization::GetParentClassMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &DOBPDetailsCustomization::GetParentClassName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] .PropertyHandleList({ParentClassProperty})
```

<a id="sym-1044093"></a>

## DOBPDetailsCustomization::CanReparent

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 100 · function

```
bool DOBPDetailsCustomization::CanReparent() const
```

AST · строки 100–104

```
103 Возвращает Blueprint.IsValid() && !FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint.Get()) && (BPTYPE_FunctionLibrary != Blueprint->BlueprintType)
```

<a id="sym-1044094"></a>

## DOBPDetailsCustomization::GetParentClassMenuContent

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 106 · function

```
TSharedRef<SWidget> DOBPDetailsCustomization::GetParentClassMenuContent() const
```

AST · строки 106–129

```
108 Если (!Blueprint.IsValid())
110   Возвращает SNew(SBox)
113 Объявляет — TArray<UBlueprint*> Blueprints;
114 Вызывает Blueprints.Add(Blueprint.Get())
115 Объявляет — const TSharedRef<SWidget> ClassPicker = FBlueprintEditorUtils::ConstructBlueprintParentClassPicker(Blueprints, FOnClassPicked::CreateSP(this, &DOBPDetailsCustomization::OnClassPicked));
118 Возвращает SNew(SBox) .WidthOverride(350.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(400.0f) .AutoHeight() [ ClassPicker ] ]
```

<a id="sym-1044095"></a>

## DOBPDetailsCustomization::GetParentClassName

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 131 · function

```
FText DOBPDetailsCustomization::GetParentClassName() const
```

AST · строки 131–135

```
133 Объявляет — const UClass* ParentClass = Blueprint.IsValid() ? Blueprint->ParentClass : nullptr;
134 Возвращает ParentClass ? ParentClass->GetDisplayNameText() : FText::FromName(NAME_None)
```

<a id="sym-1044096"></a>

## DOBPDetailsCustomization::OnClassPicked

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 137 · function

```
void DOBPDetailsCustomization::OnClassPicked(UClass * PickedClass) const
```

AST · строки 137–141

```
139 Вызывает ParentClassComboButton->SetIsOpen(false)
140 Вызывает UBlueprintEditorLibrary::ReparentBlueprint(Blueprint.Get(), PickedClass)
```

<a id="sym-1044097"></a>

## FDetailsDiff::CreateDetailsView

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 149 · function

```
TSharedRef<IDetailsView> FDetailsDiff::CreateDetailsView(const UObject * InObject,TSharedPtr<SScrollBar> ExternalScrollbar,bool bScrollbarOnLeft)
```

AST · строки 149–191

```
151 Объявляет — FDetailsViewArgs DetailsViewArgs;
152 Записывает в DetailsViewArgs.bShowDifferingPropertiesOption значение true
153 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
154 Записывает в DetailsViewArgs.ExternalScrollbar значение ExternalScrollbar
155 Записывает в DetailsViewArgs.ScrollbarAlignment значение bScrollbarOnLeft ? HAlign_Left : HAlign_Right
157 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
158 Объявляет — TSharedRef<IDetailsView> DetailsView = EditModule.CreateDetailView(DetailsViewArgs);
159 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([]{return false; }))
160 Если (InObject && InObject->IsA<UBlueprint>())
162   Объявляет — TWeakObjectPtr<UBlueprint> ForCapture = const_cast<UBlueprint*>(Cast<UBlueprint>(InObject));
164   Объявляет — const FOnGetDetailCustomizationInstance LayoutOptionDetails = FOnGetDetailCustomizationInstance::CreateStatic( &FBlueprintGlobalOptionsDetails::MakeInstanceForDiff, ForCapture );
168   Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UBlueprint::StaticClass(), LayoutOptionDetails)
171 Если (InObject && Cast<UObject>(InObject->GetClass())->IsA<UBlueprintGeneratedClass>() )
173   Объявляет — UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(InObject->GetClass());
174   Если (Class->GetDefaultObject() == InObject)
176     Объявляет — const FOnGetDetailCustomizationInstance LayoutOptionDetails = FOnGetDetailCustomizationInstance::CreateStatic( &DOBPDetailsCustomization::Make, Cast<UBlueprint>(Class->ClassGeneratedBy) );
180     Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(Class, LayoutOptionDetails)
185 Вызывает DetailsView->ShowAllAdvancedProperties()
188 Вызывает DetailsView->SetObject(const_cast<UObject*>(InObject))
190 Возвращает DetailsView
```

<a id="sym-1044098"></a>

## FDetailsDiff::CreateDetailsView::__anone1530eb10102

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 159 · function

```
FDetailsDiff::CreateDetailsView::__anone1530eb10102
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает false
```

<a id="sym-1044099"></a>

## FDetailsDiff::HighlightProperty

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 193 · function

```
void FDetailsDiff::HighlightProperty(const FPropertySoftPath & PropertyName)
```

AST · строки 193–198

```
196 Объявляет — const FPropertyPath ResolvedProperty = PropertyName.ResolvePath(DisplayedObject);
197 Вызывает DetailsView->HighlightProperty(ResolvedProperty)
```

<a id="sym-1044100"></a>

## FDetailsDiff::DetailsWidget

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 200 · function

```
TSharedRef<IDetailsView> FDetailsDiff::DetailsWidget() const
```

Возвращает результат DetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-1044101"></a>

## FDetailsDiff::GetDisplayedProperties

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 205 · function

```
TArray<FPropertySoftPath> FDetailsDiff::GetDisplayedProperties() const
```

AST · строки 205–210

```
207 Объявляет — TArray<FPropertySoftPath> Ret;
208 Вызывает Algo::Copy(DisplayedProperties, Ret)
209 Возвращает Ret
```

<a id="sym-1044102"></a>

## FDetailsDiff::DiffAgainst

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 212 · function

```
void FDetailsDiff::DiffAgainst(const FDetailsDiff & Newer,TArray<FSingleObjectDiffEntry> & OutDifferences,bool bSortByDisplayOrder) const
```

AST · строки 212–369

```
214 Если (!DisplayedObject || !Newer.DisplayedObject)
216   Завершает вызов без значения
219 Объявляет — TSharedPtr< class IDetailsView > OldDetailsView = DetailsView;
220 Объявляет — TSharedPtr< class IDetailsView > NewDetailsView = Newer.DetailsView;
222 Объявляет — const TArray<TWeakObjectPtr<UObject>>& OldSelectedObjects = OldDetailsView->GetSelectedObjects();
223 Объявляет — const TArray<TWeakObjectPtr<UObject>>& NewSelectedObjects = NewDetailsView->GetSelectedObjects();
225 Объявляет — const TArray<FPropertyPath> OldProperties = OldDetailsView->GetPropertiesInOrderDisplayed();
226 Объявляет — const TArray<FPropertyPath> NewProperties = NewDetailsView->GetPropertiesInOrderDisplayed();
228 Объявляет — TSet<FPropertySoftPath> OldPropertiesSet;
229 Объявляет — TSet<FPropertySoftPath> NewPropertiesSet;
231 Вызывает Algo::Transform(OldProperties, OldPropertiesSet, [](const FPropertyPath& Entry) { return FPropertySoftPath(Entry); })
232 Вызывает Algo::Transform(NewProperties, NewPropertiesSet, [](const FPropertyPath& Entry) { return FPropertySoftPath(Entry); })
235 Объявляет — const TSet<FPropertySoftPath> RemovedProperties = OldPropertiesSet.Difference(NewPropertiesSet);
236 Перебор — for (const FPropertySoftPath& RemovedProperty : RemovedProperties)
239   Объявляет — FSingleObjectDiffEntry Entry(RemovedProperty, EPropertyDiffType::PropertyAddedToA);
240   Вызывает OutDifferences.Push(Entry)
244 Объявляет — const TSet<FPropertySoftPath> AddedProperties = NewPropertiesSet.Difference(OldPropertiesSet);
245 Перебор — for (const FPropertySoftPath& AddedProperty : AddedProperties)
247   Объявляет — FSingleObjectDiffEntry Entry(AddedProperty, EPropertyDiffType::PropertyAddedToB);
248   Вызывает OutDifferences.Push(Entry)
252 Объявляет — const TSet<FPropertySoftPath> CommonProperties = NewPropertiesSet.Intersect(OldPropertiesSet);
253 Перебор — for (const FPropertySoftPath& CommonProperty : CommonProperties)
256   Вызывает check(NewSelectedObjects.Num() == 1)
257   Объявляет — FResolvedProperty OldProperty = CommonProperty.Resolve(OldSelectedObjects[0].Get());
258   Объявляет — FResolvedProperty NewProperty = CommonProperty.Resolve(NewSelectedObjects[0].Get());
259   Объявляет — const UPackage* OldPackage = OldSelectedObjects[0]->GetPackage();
260   Объявляет — const UPackage* NewPackage = NewSelectedObjects[0]->GetPackage();
262   Объявляет — TArray<FPropertySoftPath> DifferingSubProperties;
264   Если (!DiffUtils::Identical(OldProperty, NewProperty, OldPackage, NewPackage, DiffUtils::FDiffParameters(CommonProperty), DifferingSubProperties))
266     Перебор — for (const FPropertySoftPath& DifferingSubProperty : DifferingSubProperties)
268       Вызывает OutDifferences.Push(FSingleObjectDiffEntry(DifferingSubProperty, EPropertyDiffType::PropertyValueChanged))
273 Если (bSortByDisplayOrder)
275   Объявляет — TArray<FSingleObjectDiffEntry> AllDifferingProperties = OutDifferences;
276   Вызывает OutDifferences.Reset()
279   Объявляет — TArray< const FSingleObjectDiffEntry* > OrderedProperties;
282   Объявляет — TArray<FPropertySoftPath> SoftOldProperties = GetDisplayedProperties();
283   Объявляет — TArray<FPropertySoftPath> SoftNewProperties = Newer.GetDisplayedProperties();
285   Объявляет — const auto FindAndPushDiff = [&OrderedProperties, &AllDifferingProperties](const FPropertySoftPath& PropertyIdentifier) -> bool { bool bDiffers = false; for (const auto& Difference : AllDifferingProperties) { if (Difference.Identifier == PropertyIdentifier) { bDiffers = true; // if there are any nested differences associated with PropertyIdentifier, add those // as well: OrderedProperties.AddUnique(&Difference); } else if (Difference.Identifier.IsSubPropertyMatch(PropertyIdentifier)) { bDiffers = true; OrderedProperties.AddUnique(&Difference); } } return bDiffers; };
308   Объявляет — int IterOld = 0;
309   Объявляет — int IterNew = 0;
310   Цикл с условием — while (IterOld < SoftOldProperties.Num() || IterNew < SoftNewProperties.Num())
312     Объявляет — const bool bOldIterValid = IterOld < SoftOldProperties.Num();
313     Объявляет — const bool bNewIterValid = IterNew < SoftNewProperties.Num();
317     Если (bOldIterValid && !bNewIterValid)
319       Вызывает FindAndPushDiff(SoftOldProperties[IterOld])
320       Операция — ++IterOld
324     Иначе
324       Если (!bOldIterValid && bNewIterValid)
326         Вызывает FindAndPushDiff(SoftNewProperties[IterNew])
327         Операция — ++IterNew
329       Иначе
332         Если (SoftOldProperties[IterOld] == SoftNewProperties[IterNew])
334           Вызывает FindAndPushDiff(SoftOldProperties[IterOld])
335           Операция — ++IterNew
336           Операция — ++IterOld
338         Иначе
342           Если (FindAndPushDiff(SoftOldProperties[IterOld]))
344             Операция — ++IterOld
348           Иначе
348             Если (FindAndPushDiff(SoftNewProperties[IterNew]))
350               Операция — ++IterNew
354             Иначе
356               Операция — ++IterOld
357               Операция — ++IterNew
364   Перебор — for (const FSingleObjectDiffEntry* Difference : OrderedProperties)
366     Вызывает OutDifferences.Add(*Difference)
```

<a id="sym-1044103"></a>

## FDetailsDiff::DiffAgainst::__anone1530eb10202

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 231 · function

```
FDetailsDiff::DiffAgainst::__anone1530eb10202(const FPropertyPath& Entry)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает FPropertySoftPath(Entry)
```

<a id="sym-1044104"></a>

## FDetailsDiff::DiffAgainst::__anone1530eb10302

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 232 · function

```
FDetailsDiff::DiffAgainst::__anone1530eb10302(const FPropertyPath& Entry)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает FPropertySoftPath(Entry)
```

<a id="sym-1044105"></a>

## FDetailsDiff::DiffAgainst::__anone1530eb10402

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 286 · function

```
bool FDetailsDiff::DiffAgainst::__anone1530eb10402(const FPropertySoftPath& PropertyIdentifier)
```

Лямбда AST · строки 286–304

```
285 Захват лямбды — [&OrderedProperties, &AllDifferingProperties]
287 Объявляет — bool bDiffers = false;
288 Перебор — for (const auto& Difference : AllDifferingProperties)
290   Если (Difference.Identifier == PropertyIdentifier)
292     Записывает в bDiffers значение true
295     Вызывает OrderedProperties.AddUnique(&Difference)
297   Иначе
297     Если (Difference.Identifier.IsSubPropertyMatch(PropertyIdentifier))
299       Записывает в bDiffers значение true
300       Вызывает OrderedProperties.AddUnique(&Difference)
303 Возвращает bDiffers
```

<a id="sym-1044106"></a>

## FDetailsDiff::LinkScrolling

Source/Editor/Kismet/Private/DetailsDiff.cpp, строка 371 · function

```
void FDetailsDiff::LinkScrolling(FDetailsDiff & LeftPanel,FDetailsDiff & RightPanel,const TAttribute<TArray<FVector2f>> & ScrollRate)
```

AST · строки 371–375

```
374 Вызывает SLinkableScrollBar::LinkScrollBars(LeftPanel.ScrollBar.ToSharedRef(), RightPanel.ScrollBar.ToSharedRef(), ScrollRate)
```

<a id="sym-1044107"></a>

## UE::DiffControl::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Kismet/Private/DiffControl.cpp, строка 29 · prototype

```
UE::DiffControl::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCommentPosted,const FReviewComment &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCommentPosted,const FReviewComment &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1044108"></a>

## CalculateLCSTable

Source/Editor/Kismet/Private/DiffControl.cpp, строка 35 · function

```
TArray<TArray<int32>> CalculateLCSTable(const RangeType & Range1,const RangeType & Range2,ComparePredicate Comparison)
```

AST · строки 35–60

```
37 Объявляет — TArray<TArray<int32>> LCS;
38 Вызывает LCS.SetNum(Range1.Num() + 1)
39 Цикл — for (int32 I = 0; I <= Range1.Num(); I++)
41   Вызывает LCS[I].SetNum(Range2.Num() + 1)
42   Если (I == 0)
44     Переходит к следующей итерации — continue;
47   Цикл — for (int32 J = 1; J <= Range2.Num(); J++)
49     Если (Comparison(Range1[I - 1], Range2[J - 1]))
51       Записывает в LCS[I][J] значение LCS[I - 1][J - 1] + 1
53     Иначе
55       Записывает в LCS[I][J] значение FMath::Max(LCS[I - 1][J], LCS[I][J - 1])
59 Возвращает LCS
```

<a id="sym-1044109"></a>

## IDiffControl::GenerateSimpleDiffWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 67 · function

```
TSharedRef<SWidget> IDiffControl::GenerateSimpleDiffWidget(FText DiffText)
```

AST · строки 67–73

```
69 Возвращает SNew(STextBlock) .Text(DiffText) .ToolTipText(DiffText) .ColorAndOpacity(DiffViewUtils::Differs())
```

<a id="sym-1044110"></a>

## IDiffControl::GenerateObjectDiffWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 75 · function

```
TSharedRef<SWidget> IDiffControl::GenerateObjectDiffWidget(FSingleObjectDiffEntry DiffEntry,FText ObjectName)
```

AST · строки 75–81

```
77 Возвращает SNew(STextBlock) .Text(DiffViewUtils::PropertyDiffMessage(DiffEntry, ObjectName)) .ToolTipText(DiffViewUtils::PropertyDiffMessage(DiffEntry, ObjectName)) .ColorAndOpacity(DiffViewUtils::Differs())
```

<a id="sym-1044111"></a>

## IDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 83 · function

```
void IDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const UObject * OldObject,const UObject * NewObject)
```

AST · строки 83–89

```
86 Объявляет — const UPackage* Package = OldObject ? OldObject->GetPackage() : NewObject->GetPackage();
87 Объявляет — const FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(Package->GetName());
88 Записывает в ReviewCommentsDiffControl значение MakeShared<FReviewCommentsDiffControl>(PackagePath.GetLocalFullPath(), TreeView)
```

<a id="sym-1044112"></a>

## IDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 91 · function

```
void IDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<const UObject * > & Objects)
```

AST · строки 91–106

```
93 Перебор — for (const UObject* Object : Objects)
95   Если (!ensure(Object))
97     Переходит к следующей итерации — continue;
99   Если (const UPackage* Package = Object->GetPackage())
101     Объявляет — const FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(Package->GetName());
102     Записывает в ReviewCommentsDiffControl значение MakeShared<FReviewCommentsDiffControl>(PackagePath.GetLocalFullPath(), TreeView)
103     Завершает вызов без значения
```

<a id="sym-1044113"></a>

## IDiffControl::GenerateCategoryCommentTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 108 · function

```
void IDiffControl::GenerateCategoryCommentTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutChildrenEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences,FString CategoryKey)
```

AST · строки 108–116

```
111 Если (ReviewCommentsDiffControl)
113   Вызывает ReviewCommentsDiffControl->SetCategory(CategoryKey)
114   Вызывает ReviewCommentsDiffControl->GenerateTreeEntries(OutChildrenEntries, OutRealDifferences)
```

<a id="sym-1044114"></a>

## FMyBlueprintDiffControl::FMyBlueprintDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 122 · function

```
FMyBlueprintDiffControl::FMyBlueprintDiffControl(const UBlueprint * InOldBlueprint,const UBlueprint * InNewBlueprint,FOnDiffEntryFocused InSelectionCallback)
```

AST · строки 122–126

```
123 Инициализирует — : SelectionCallback(MoveTemp(InSelectionCallback)) , OldBlueprint(InOldBlueprint) , NewBlueprint(InNewBlueprint)
126 Пустое тело функции.
```

<a id="sym-1044115"></a>

## FMyBlueprintDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 128 · function

```
void FMyBlueprintDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 128–216

```
130 Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
132 Если (OldBlueprint && OldBlueprint->SkeletonGeneratedClass && NewBlueprint && NewBlueprint->SkeletonGeneratedClass)
134   Цикл — for (TFieldIterator<FProperty> PropertyIt(OldBlueprint->SkeletonGeneratedClass); PropertyIt; ++PropertyIt)
136     Объявляет — FProperty* OldProperty = *PropertyIt;
137     Объявляет — FProperty* NewProperty = NewBlueprint->SkeletonGeneratedClass->FindPropertyByName(OldProperty->GetFName());
139     Объявляет — FText PropertyText = FText::FromString(OldProperty->GetAuthoredName());
141     Если (NewProperty)
143       Объявляет — const int32 OldVarIndex = FBlueprintEditorUtils::FindNewVariableIndex(OldBlueprint, OldProperty->GetFName());
144       Объявляет — const int32 NewVarIndex = FBlueprintEditorUtils::FindNewVariableIndex(NewBlueprint, OldProperty->GetFName());
146       Если (OldVarIndex != INDEX_NONE && NewVarIndex != INDEX_NONE)
148         Объявляет — TArray<FSingleObjectDiffEntry> DifferingProperties;
149         Объявляет — static const UStruct* Struct = FBPVariableDescription::StaticStruct();
150         Объявляет — const void* OldVal = &OldBlueprint->NewVariables[OldVarIndex];
151         Объявляет — const void* NewVal = &NewBlueprint->NewVariables[NewVarIndex];
152         Объявляет — const UPackage* OldPackage = OldBlueprint->GetPackage();
153         Объявляет — const UPackage* NewPackage = NewBlueprint->GetPackage();
154         Вызывает DiffUtils::CompareUnrelatedStructs(Struct, OldVal, OldPackage, Struct, NewVal, NewPackage, DifferingProperties)
155         Перебор — for (const FSingleObjectDiffEntry& Difference : DifferingProperties)
157           Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( SelectionCallback, FGenerateDiffEntryWidget::CreateStatic(&GenerateObjectDiffWidget, Difference, PropertyText));
160           Вызывает Children.Push(Entry)
161           Вызывает OutRealDifferences.Push(Entry)
165     Иначе
167       Объявляет — FText DiffText = FText::Format(LOCTEXT("VariableRemoved", "Removed Variable {0}"), PropertyText);
169       Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( SelectionCallback, FGenerateDiffEntryWidget::CreateStatic(&GenerateSimpleDiffWidget, DiffText));
173       Вызывает Children.Push(Entry)
174       Вызывает OutRealDifferences.Push(Entry)
178   Цикл — for (TFieldIterator<FProperty> PropertyIt(NewBlueprint->SkeletonGeneratedClass); PropertyIt; ++PropertyIt)
180     Объявляет — FProperty* NewProperty = *PropertyIt;
181     Объявляет — FProperty* OldProperty = OldBlueprint->SkeletonGeneratedClass->FindPropertyByName(NewProperty->GetFName());
183     Если (!OldProperty)
185       Объявляет — FText DiffText = FText::Format(LOCTEXT("VariableAdded", "Added Variable {0}"), FText::FromString(NewProperty->GetAuthoredName()));
187       Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( SelectionCallback, FGenerateDiffEntryWidget::CreateStatic(&GenerateSimpleDiffWidget, DiffText));
191       Вызывает Children.Push(Entry)
192       Вызывает OutRealDifferences.Push(Entry)
196 Объявляет — const bool bHasDifferences = Children.Num() != 0;
197 Если (!bHasDifferences)
200   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
203 Объявляет — static const FText MyBlueprintLabel = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "MyBlueprintLabel", "My Blueprint");
204 Объявляет — static const FText MyBlueprintTooltip = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "MyBlueprintTooltip", "The list of changes made to blueprint structure in the My Blueprint panel");
205 Вызывает OutTreeEntries.Push(FBlueprintDifferenceTreeEntry::CreateCategoryEntry( MyBlueprintLabel, MyBlueprintTooltip, SelectionCallback, Children, bHasDifferences ))
214 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, TEXT("My Blueprint"))
```

<a id="sym-1044116"></a>

## FMyBlueprintDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 218 · function

```
void FMyBlueprintDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

Передаёт управление IDiffControl::EnableComments с аргументами TreeView, OldBlueprint, NewBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает IDiffControl::EnableComments(TreeView, OldBlueprint, NewBlueprint)
```

<a id="sym-1044117"></a>

## FSCSDiffControl::FSCSDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 227 · function

```
FSCSDiffControl::FSCSDiffControl(const UBlueprint * InOldBlueprint,const UBlueprint * InNewBlueprint,FOnDiffEntryFocused InSelectionCallback)
```

AST · строки 227–232

```
228 Инициализирует — : SelectionCallback(InSelectionCallback) , OldSCS(InOldBlueprint) , NewSCS(InNewBlueprint)
231 Пустое тело функции.
```

<a id="sym-1044118"></a>

## FSCSDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 234 · function

```
void FSCSDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 234–291

```
236 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> Children;
237 Если (OldSCS.GetBlueprint() && NewSCS.GetBlueprint())
239   Объявляет — const TArray< FSCSResolvedIdentifier > OldHierarchy = OldSCS.GetDisplayedHierarchy();
240   Объявляет — const TArray< FSCSResolvedIdentifier > NewHierarchy = NewSCS.GetDisplayedHierarchy();
241   Вызывает DiffUtils::CompareUnrelatedSCS(OldSCS.GetBlueprint(), OldHierarchy, NewSCS.GetBlueprint(), NewHierarchy, DifferingProperties)
243   Объявляет — const auto FocusSCSDifferenceEntry = [](FSCSDiffEntry Entry, FOnDiffEntryFocused InSelectionCallback, FSCSDiffControl* Owner) { InSelectionCallback.ExecuteIfBound(); if (Entry.TreeIdentifier.Name != NAME_None) { Owner->OldSCS.HighlightProperty(Entry.TreeIdentifier.Name, FPropertyPath()); Owner->NewSCS.HighlightProperty(Entry.TreeIdentifier.Name, FPropertyPath()); } };
253   Объявляет — const auto CreateSCSDifferenceWidget = [](FSCSDiffEntry Entry, FText ObjectName) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(DiffViewUtils::SCSDiffMessage(Entry, ObjectName)) .ColorAndOpacity(Entry.DiffType == ETreeDiffType::NODE_CORRUPTED ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs() ); };
263   Перебор — for (const FSCSDiffEntry& Difference : DifferingProperties.Entries)
265     Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateStatic(FocusSCSDifferenceEntry, Difference, SelectionCallback, this), FGenerateDiffEntryWidget::CreateStatic(CreateSCSDifferenceWidget, Difference, RightRevision));
268     Вызывает Children.Push(Entry)
269     Вызывает OutRealDifferences.Push(Entry)
272 Объявляет — const bool bHasDifferences = Children.Num() != 0;
273 Если (!bHasDifferences)
276   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
279 Объявляет — static const FText SCSLabel = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SCSLabel", "Components");
280 Объявляет — static const FText SCSTooltip = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SCSTooltip", "The list of changes made in the Components panel");
281 Вызывает OutTreeEntries.Push(FBlueprintDifferenceTreeEntry::CreateCategoryEntry( SCSLabel, SCSTooltip, SelectionCallback, Children, bHasDifferences ))
290 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, TEXT("Components"))
```

<a id="sym-1044119"></a>

## FSCSDiffControl::GenerateTreeEntries::__anon7c5fe76c0102

Source/Editor/Kismet/Private/DiffControl.cpp, строка 244 · function

```
FSCSDiffControl::GenerateTreeEntries::__anon7c5fe76c0102(FSCSDiffEntry Entry, FOnDiffEntryFocused InSelectionCallback, FSCSDiffControl* Owner)
```

Лямбда AST · строки 244–251

```
243 Захват лямбды — []
245 Вызывает InSelectionCallback.ExecuteIfBound()
246 Если (Entry.TreeIdentifier.Name != NAME_None)
248   Вызывает Owner->OldSCS.HighlightProperty(Entry.TreeIdentifier.Name, FPropertyPath())
249   Вызывает Owner->NewSCS.HighlightProperty(Entry.TreeIdentifier.Name, FPropertyPath())
```

<a id="sym-1044120"></a>

## FSCSDiffControl::GenerateTreeEntries::__anon7c5fe76c0202

Source/Editor/Kismet/Private/DiffControl.cpp, строка 254 · function

```
TSharedRef<SWidget> FSCSDiffControl::GenerateTreeEntries::__anon7c5fe76c0202(FSCSDiffEntry Entry, FText ObjectName)
```

Лямбда AST · строки 254–261

```
253 Захват лямбды — []
255 Возвращает SNew(STextBlock) .Text(DiffViewUtils::SCSDiffMessage(Entry, ObjectName)) .ColorAndOpacity(Entry.DiffType == ETreeDiffType::NODE_CORRUPTED ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs() )
```

<a id="sym-1044121"></a>

## FSCSDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 293 · function

```
void FSCSDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

AST · строки 293–296

```
295 Вызывает IDiffControl::EnableComments(TreeView, OldSCS.GetBlueprint(), NewSCS.GetBlueprint())
```

<a id="sym-1044122"></a>

## FDetailsDiffControl::FDetailsDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 298 · function

```
FDetailsDiffControl::FDetailsDiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback,bool bPopulateOutTreeEntries)
```

AST · строки 298–311

```
300 Инициализирует — : SelectionCallback(InSelectionCallback) , bPopulateOutTreeEntries(bPopulateOutTreeEntries)
303 Если (InOldObject)
305   Вызывает InsertObject(InOldObject, true)
307 Если (InNewObject)
309   Вызывает InsertObject(InNewObject, false)
```

<a id="sym-1044123"></a>

## FDetailsDiffControl::~FDetailsDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 313 · function

```
FDetailsDiffControl::~FDetailsDiffControl()
```

AST · строки 313–319

```
315 Перебор — for(const TPair<const UObject*, FDetailsDiff>& Pair : DetailsDiffs)
317   Вызывает Pair.Value.DetailsWidget()->SetOnDisplayedPropertiesChanged(FOnDisplayedPropertiesChanged())
```

<a id="sym-1044124"></a>

## FDetailsDiffControl::Tick

Source/Editor/Kismet/Private/DiffControl.cpp, строка 321 · function

```
void FDetailsDiffControl::Tick()
```

AST · строки 321–331

```
323 Перебор — for (auto& [Object, PropertyTreeDiffs] : PropertyTreeDifferences)
325   Если (PropertyTreeDiffs.Left)
327     Объявляет — constexpr float MaxTickTimeMs = 0.01f;
328     Вызывает PropertyTreeDiffs.Left->Tick(MaxTickTimeMs)
```

<a id="sym-1044125"></a>

## FDetailsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 333 · function

```
void FDetailsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 333–339

```
335 Вызывает GenerateTreeEntriesWithoutComments(OutTreeEntries, OutRealDifferences)
338 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries, OutRealDifferences, TEXT("Details"))
```

<a id="sym-1044126"></a>

## FDetailsDiffControl::GenerateTreeEntriesWithoutComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 341 · function

```
void FDetailsDiffControl::GenerateTreeEntriesWithoutComments(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 341–419

```
345 Объявляет — TArray<FSingleObjectDiffEntry> DifferingProperties;
347 Цикл — for (int32 LeftIndex = 0; LeftIndex < ObjectDisplayOrder.Num() - 1; ++LeftIndex)
349   Объявляет — const UObject* LeftObject = ObjectDisplayOrder[LeftIndex];
350   Если (!ensure(LeftObject))
352     Переходит к следующей итерации — continue;
354   Объявляет — const TSharedPtr<FAsyncDetailViewDiff> Diff = PropertyTreeDifferences[LeftObject].Right;
355   Вызывает Diff->FlushQueue()
356   Вызывает Diff->GetPropertyDifferences(DifferingProperties)
359 Перебор — for (auto&[Object, DetailsDiff] : DetailsDiffs)
361   Вызывает Algo::Transform(DifferingProperties, PropertyAllowList, [&InObject = Object](const FSingleObjectDiffEntry& DiffEntry) { return DiffEntry.Identifier.ResolvePath(InObject); })
367   Вызывает DetailsDiff.DetailsWidget()->UpdatePropertyAllowList(PropertyAllowList)
370 Если (GenerateCustomEntriesCallback.IsBound())
372   Объявляет — TArray<FSingleObjectDiffEntry> CustomEntries;
373   Вызывает GenerateCustomEntriesCallback.Execute(CustomEntries)
374   Вызывает DifferingProperties.Append(CustomEntries)
377 Объявляет — auto GenerateDiffEntry = [&](const FSingleObjectDiffEntry& Difference) { return MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(TSharedFromThis<FDetailsDiffControl>::AsShared(), &FDetailsDiffControl::OnSelectDiffEntry, Difference.Identifier), FGenerateDiffEntryWidget::CreateStatic(&GenerateObjectDiffWidget, Difference, RightRevision)); };
384 Если (OrganizeEntriesCallback.IsBound())
386   Объявляет — auto GenerateCategoryEntry = [&](FText& CategoryName) { return MakeShared<FBlueprintDifferenceTreeEntry>( /*InOnFocus*/nullptr, FGenerateDiffEntryWidget::CreateStatic(&GenerateSimpleDiffWidget, CategoryName)); };
393   Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> Entries;
394   Вызывает OrganizeEntriesCallback.Execute(Entries, DifferingProperties, GenerateDiffEntry, GenerateCategoryEntry)
396   Перебор — for (const TSharedPtr<FBlueprintDifferenceTreeEntry>& Entry : Entries)
398     Вызывает Children.Push(Entry)
399     Вызывает OutRealDifferences.Push(Entry)
400     Если (bPopulateOutTreeEntries)
402       Вызывает OutTreeEntries.Push(Entry)
406 Иначе
408   Перебор — for (const FSingleObjectDiffEntry& Difference : DifferingProperties)
410     Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = GenerateDiffEntry(Difference);
411     Вызывает Children.Push(Entry)
412     Вызывает OutRealDifferences.Push(Entry)
413     Если (bPopulateOutTreeEntries)
415       Вызывает OutTreeEntries.Push(Entry)
```

<a id="sym-1044127"></a>

## FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0302

Source/Editor/Kismet/Private/DiffControl.cpp, строка 363 · function

```
FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0302(const FSingleObjectDiffEntry& DiffEntry)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&InObject = Object]
364 Возвращает DiffEntry.Identifier.ResolvePath(InObject)
```

<a id="sym-1044128"></a>

## FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0402

Source/Editor/Kismet/Private/DiffControl.cpp, строка 378 · function

```
FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0402(const FSingleObjectDiffEntry& Difference)
```

Лямбда AST · строки 378–382

```
377 Захват лямбды — [&]
379 Возвращает MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(TSharedFromThis<FDetailsDiffControl>::AsShared(), &FDetailsDiffControl::OnSelectDiffEntry, Difference.Identifier), FGenerateDiffEntryWidget::CreateStatic(&GenerateObjectDiffWidget, Difference, RightRevision))
```

<a id="sym-1044129"></a>

## FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0502

Source/Editor/Kismet/Private/DiffControl.cpp, строка 387 · function

```
FDetailsDiffControl::GenerateTreeEntriesWithoutComments::__anon7c5fe76c0502(FText& CategoryName)
```

Лямбда AST · строки 387–391

```
386 Захват лямбды — [&]
388 Возвращает MakeShared<FBlueprintDifferenceTreeEntry>( /*InOnFocus*/nullptr, FGenerateDiffEntryWidget::CreateStatic(&GenerateSimpleDiffWidget, CategoryName))
```

<a id="sym-1044130"></a>

## FDetailsDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 421 · function

```
void FDetailsDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

Передаёт управление IDiffControl::EnableComments с аргументами TreeView, ObjectDisplayOrder. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает IDiffControl::EnableComments(TreeView, ObjectDisplayOrder)
```

<a id="sym-1044131"></a>

## FDetailsDiffControl::InsertObject

Source/Editor/Kismet/Private/DiffControl.cpp, строка 426 · function

```
TSharedRef<IDetailsView> FDetailsDiffControl::InsertObject(const UObject * Object,bool bScrollbarOnLeft,int32 Index)
```

AST · строки 426–470

```
428 Объявляет — FDetailsDiff DetailsDiff(Object, bScrollbarOnLeft);
429 Объявляет — const TSharedRef<IDetailsView> DetailsView = DetailsDiff.DetailsWidget();
430 Вызывает DetailsView->UpdatePropertyAllowList(PropertyAllowList)
433 Вызывает DetailsView->SetOnDisplayedPropertiesChanged( ::FOnDisplayedPropertiesChanged::CreateRaw(this, &FDetailsDiffControl::HandlePropertiesChanged) )
435 Если (Index == INDEX_NONE)
437   Записывает в Index значение ObjectDisplayOrder.Num()
440 Вызывает DetailsDiffs.Add(Object, DetailsDiff)
441 Вызывает ObjectDisplayOrder.Insert(Object, Index)
442 Вызывает PropertyTreeDifferences.Add(Object, {})
445 Если (ObjectDisplayOrder.IsValidIndex(Index - 1))
447   Объявляет — const UObject* OtherObject = ObjectDisplayOrder[Index - 1];
448   Объявляет — FDetailsDiff& OtherDetailsDiff = DetailsDiffs[OtherObject];
449   Объявляет — const TSharedRef<IDetailsView> OtherDetailsView = OtherDetailsDiff.DetailsWidget();
450   Объявляет — const auto ScrollRate = GetLinkedScrollRateAttribute(OtherDetailsView, DetailsView);
451   Вызывает FDetailsDiff::LinkScrolling(OtherDetailsDiff, DetailsDiff, ScrollRate)
453   Записывает в PropertyTreeDifferences[OtherObject].Right значение MakeShared<FAsyncDetailViewDiff>(OtherDetailsView, DetailsView)
454   Записывает в PropertyTreeDifferences[Object].Left значение PropertyTreeDifferences[OtherObject].Right
457 Если (ObjectDisplayOrder.IsValidIndex(Index + 1))
459   Объявляет — const UObject* OtherObject = ObjectDisplayOrder[Index + 1];
460   Объявляет — FDetailsDiff& OtherDetailsDiff = DetailsDiffs[OtherObject];
461   Объявляет — const TSharedRef<IDetailsView> OtherDetailsView = OtherDetailsDiff.DetailsWidget();
462   Объявляет — const auto ScrollRate = GetLinkedScrollRateAttribute(DetailsView, OtherDetailsView);
463   Вызывает FDetailsDiff::LinkScrolling(DetailsDiff, OtherDetailsDiff, ScrollRate)
465   Записывает в PropertyTreeDifferences[OtherObject].Left значение MakeShared<FAsyncDetailViewDiff>(DetailsView, OtherDetailsView)
466   Записывает в PropertyTreeDifferences[Object].Right значение PropertyTreeDifferences[OtherObject].Left
469 Возвращает DetailsView
```

<a id="sym-1044132"></a>

## FDetailsDiffControl::GetDetailsWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 472 · function

```
TSharedRef<IDetailsView> FDetailsDiffControl::GetDetailsWidget(const UObject * Object) const
```

AST · строки 472–475

```
474 Возвращает DetailsDiffs[Object].DetailsWidget()
```

<a id="sym-1044133"></a>

## FDetailsDiffControl::TryGetDetailsWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 477 · function

```
TSharedPtr<IDetailsView> FDetailsDiffControl::TryGetDetailsWidget(const UObject * Object) const
```

AST · строки 477–484

```
479 Если (const FDetailsDiff* Found = DetailsDiffs.Find(Object))
481   Возвращает Found->DetailsWidget()
483 Возвращает nullptr
```

<a id="sym-1044134"></a>

## FDetailsDiffControl::GetDifferencesWithLeft

Source/Editor/Kismet/Private/DiffControl.cpp, строка 486 · function

```
TSharedPtr<FAsyncDetailViewDiff> FDetailsDiffControl::GetDifferencesWithLeft(const UObject * Object) const
```

AST · строки 486–489

```
488 Возвращает PropertyTreeDifferences[Object].Left
```

<a id="sym-1044135"></a>

## FDetailsDiffControl::GetDifferencesWithRight

Source/Editor/Kismet/Private/DiffControl.cpp, строка 491 · function

```
TSharedPtr<FAsyncDetailViewDiff> FDetailsDiffControl::GetDifferencesWithRight(const UObject * Object) const
```

AST · строки 491–494

```
493 Возвращает PropertyTreeDifferences[Object].Right
```

<a id="sym-1044136"></a>

## FDetailsDiffControl::IndexOfObject

Source/Editor/Kismet/Private/DiffControl.cpp, строка 496 · function

```
int32 FDetailsDiffControl::IndexOfObject(const UObject * Object) const
```

Возвращает результат ObjectDisplayOrder.IndexOfByKey с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает ObjectDisplayOrder.IndexOfByKey(Object)
```

<a id="sym-1044137"></a>

## FDetailsDiffControl::OnSelectDiffEntry

Source/Editor/Kismet/Private/DiffControl.cpp, строка 501 · function

```
void FDetailsDiffControl::OnSelectDiffEntry(FPropertySoftPath PropertyName)
```

AST · строки 501–508

```
503 Вызывает SelectionCallback.ExecuteIfBound()
504 Перебор — for (auto&[Object, DetailsDiff] : DetailsDiffs)
506   Вызывает DetailsDiff.HighlightProperty(PropertyName)
```

<a id="sym-1044138"></a>

## FDetailsDiffControl::GetLinkedScrollRateAttribute

Source/Editor/Kismet/Private/DiffControl.cpp, строка 510 · function

```
TAttribute<TArray<FVector2f>> FDetailsDiffControl::GetLinkedScrollRateAttribute(const TSharedRef<IDetailsView> & OldDetailsView,const TSharedRef<IDetailsView> & NewDetailsView)
```

AST · строки 510–513

```
512 Возвращает TAttribute<TArray<FVector2f>>::CreateRaw(this, &FDetailsDiffControl::GetLinkedScrollRate, OldDetailsView, NewDetailsView)
```

<a id="sym-1044139"></a>

## FDetailsDiffControl::GetLinkedScrollRate

Source/Editor/Kismet/Private/DiffControl.cpp, строка 515 · function

```
TArray<FVector2f> FDetailsDiffControl::GetLinkedScrollRate(TSharedRef<IDetailsView> LeftDetailsView,TSharedRef<IDetailsView> RightDetailsView) const
```

AST · строки 515–519

```
517 Объявляет — const UObject* LeftObject = LeftDetailsView->GetSelectedObjects()[0].Get();
518 Возвращает PropertyTreeDifferences[LeftObject].Right->GenerateScrollSyncRate()
```

<a id="sym-1044140"></a>

## FDetailsDiffControl::HandlePropertiesChanged

Source/Editor/Kismet/Private/DiffControl.cpp, строка 521 · function

```
void FDetailsDiffControl::HandlePropertiesChanged()
```

AST · строки 521–541

```
524 Если (ObjectDisplayOrder.Num() != 2)
526   Завершает вызов без значения
529 Объявляет — const UObject* Object = ObjectDisplayOrder[0];
530 Объявляет — const UObject* OtherObject = ObjectDisplayOrder[1];
532 Если (!Object || !OtherObject)
534   Завершает вызов без значения
537 Объявляет — const TSharedRef<IDetailsView> DetailsView = GetDetailsWidget(Object);
538 Объявляет — const TSharedRef<IDetailsView> OtherDetailsView = GetDetailsWidget(OtherObject);
539 Записывает в PropertyTreeDifferences[OtherObject].Left значение MakeShared<FAsyncDetailViewDiff>(DetailsView, OtherDetailsView)
540 Записывает в PropertyTreeDifferences[Object].Right значение PropertyTreeDifferences[OtherObject].Left
```

<a id="sym-1044141"></a>

## FCDODiffControl::FCDODiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 547 · function

```
FCDODiffControl::FCDODiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback)
```

AST · строки 547–550

```
548 Инициализирует — : FDetailsDiffControl(InOldObject, InNewObject, InSelectionCallback, false)
549 Пустое тело функции.
```

<a id="sym-1044142"></a>

## FCDODiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 552 · function

```
void FCDODiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 552–576

```
554 Вызывает FDetailsDiffControl::GenerateTreeEntriesWithoutComments(OutTreeEntries, OutRealDifferences)
556 Объявляет — const bool bHasDifferences = Children.Num() != 0;
557 Если (!bHasDifferences)
560   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
563 Объявляет — static const FText DefaultsLabel = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "DefaultsLabel", "Defaults");
564 Объявляет — static const FText DefaultsTooltip = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "DefaultsTooltip", "The list of changes made in the Defaults panel");
565 Вызывает OutTreeEntries.Push(FBlueprintDifferenceTreeEntry::CreateCategoryEntry( DefaultsLabel, DefaultsTooltip, SelectionCallback, Children, bHasDifferences ))
574 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, TEXT("Defaults"))
575 Записывает в Children значение OutTreeEntries.Last()->Children
```

<a id="sym-1044143"></a>

## FClassSettingsDiffControl::FClassSettingsDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 581 · function

```
FClassSettingsDiffControl::FClassSettingsDiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback)
```

AST · строки 581–584

```
582 Инициализирует — : FDetailsDiffControl(InOldObject, InNewObject, InSelectionCallback, false)
583 Пустое тело функции.
```

<a id="sym-1044144"></a>

## FClassSettingsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 586 · function

```
void FClassSettingsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 586–610

```
588 Вызывает FDetailsDiffControl::GenerateTreeEntriesWithoutComments(OutTreeEntries, OutRealDifferences)
590 Объявляет — const bool bHasDifferences = Children.Num() != 0;
591 Если (!bHasDifferences)
594   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
597 Объявляет — static const FText SettingsLabel = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SettingsLabel", "Class Settings");
598 Объявляет — static const FText SettingsTooltip = NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SettingsTooltip", "The list of changes made in the Class Settings panel");
599 Вызывает OutTreeEntries.Push(FBlueprintDifferenceTreeEntry::CreateCategoryEntry( SettingsLabel, SettingsTooltip, SelectionCallback, Children, bHasDifferences ))
608 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, TEXT("Class Settings"))
609 Записывает в Children значение OutTreeEntries.Last()->Children
```

<a id="sym-1044145"></a>

## FBlueprintTypeDiffControl::FBlueprintTypeDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 616 · function

```
FBlueprintTypeDiffControl::FBlueprintTypeDiffControl(const UBlueprint * InBlueprintOld,const UBlueprint * InBlueprintNew,FOnDiffEntryFocused InSelectionCallback)
```

AST · строки 616–623

```
617 Инициализирует — : BlueprintOld(InBlueprintOld) , BlueprintNew(InBlueprintNew) , SelectionCallback(InSelectionCallback) , bDiffSucceeded(false)
622 Вызывает check(InBlueprintNew || InBlueprintOld)
```

<a id="sym-1044146"></a>

## FBlueprintTypeDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 625 · function

```
void FBlueprintTypeDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 625–707

```
627 Вызывает BuildDiffSourceArray()
629 Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
631 Объявляет — bool bHasRealChange = false;
634 Перебор — for (const TSharedPtr<FDiffResultItem>& Difference : DiffListSource)
636   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ChildEntry = MakeShared<FBlueprintDifferenceTreeEntry>( SelectionCallback, FGenerateDiffEntryWidget::CreateSP(Difference.ToSharedRef(), &FDiffResultItem::GenerateWidget));
639   Вызывает Children.Push(ChildEntry)
640   Вызывает OutRealDifferences.Push(ChildEntry)
642   Если (Difference->Result.IsRealDifference())
644     Записывает в bHasRealChange значение true
648 Если (Children.Num() == 0)
651   Если (bDiffSucceeded)
653     Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
655   Иначе
657     Вызывает Children.Push(FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry())
661 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> CategoryEntry = MakeShared<FBlueprintDifferenceTreeEntry>( SelectionCallback, FGenerateDiffEntryWidget::CreateSP(AsShared(), &FBlueprintTypeDiffControl::GenerateCategoryWidget, bHasRealChange), Children);
665 Вызывает OutTreeEntries.Push(CategoryEntry)
668 Объявляет — const FString CommentCategoryKey = (BlueprintNew ? BlueprintNew : BlueprintOld)->GetClass()->GetName();
669 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, CommentCategoryKey)
672 Перебор — for (const TSharedPtr<FSubObjectDiff>& SubObjectDiff : SubObjectDiffs)
674   Вызывает Children.Reset()
676   Вызывает Children.Append(SubObjectDiff->Diffs)
677   Вызывает OutRealDifferences.Append(SubObjectDiff->Diffs)
679   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> SubObjectEntry = FBlueprintDifferenceTreeEntry::CreateCategoryEntry( SubObjectDiff->SourceResult.DisplayString, SubObjectDiff->SourceResult.ToolTip, FOnDiffEntryFocused::CreateSP(AsShared(), &FBlueprintTypeDiffControl::OnSelectSubobjectDiff, FPropertySoftPath(), SubObjectDiff), Children, true);
685   Вызывает OutTreeEntries.Push(SubObjectEntry)
688   Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, SubObjectDiff->SourceResult.OwningObjectPath)
692 Перебор — for (const TSharedPtr<FDiffCustomObject>& DiffCustomObject : DiffCustomObjects)
694   Вызывает Children.Reset()
696   Вызывает Children.Append(DiffCustomObject->Diffs)
697   Вызывает OutRealDifferences.Append(DiffCustomObject->Diffs)
699   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> CustomObjectEntry = FBlueprintDifferenceTreeEntry::CreateCategoryEntry( DiffCustomObject->SourceResult.DisplayString, DiffCustomObject->SourceResult.ToolTip, FOnDiffEntryFocused::CreateSP(AsShared(), &FBlueprintTypeDiffControl::OnSelectDiffCustomObject, TSharedPtr<IDiffCustomProperty>(), DiffCustomObject), Children, true);
705   Вызывает OutTreeEntries.Push(CustomObjectEntry)
```

<a id="sym-1044147"></a>

## FBlueprintTypeDiffControl::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 709 · function

```
void FBlueprintTypeDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

Передаёт управление IDiffControl::EnableComments с аргументами TreeView, BlueprintOld, BlueprintNew. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает IDiffControl::EnableComments(TreeView, BlueprintOld, BlueprintNew)
```

<a id="sym-1044148"></a>

## FBlueprintTypeDiffControl::GenerateCategoryWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 714 · function

```
TSharedRef<SWidget> FBlueprintTypeDiffControl::GenerateCategoryWidget(bool bHasRealDiffs)
```

AST · строки 714–732

```
716 Объявляет — FLinearColor Color = FLinearColor::White;
718 Если (bHasRealDiffs)
720   Записывает в Color значение DiffViewUtils::Differs()
723 Объявляет — const FText Label = (BlueprintNew ? BlueprintNew : BlueprintOld)->GetClass()->GetDisplayNameText();
725 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(Color) .Text(Label) ]
```

<a id="sym-1044149"></a>

## FBlueprintTypeDiffControl::BuildDiffSourceArray

Source/Editor/Kismet/Private/DiffControl.cpp, строка 734 · function

```
void FBlueprintTypeDiffControl::BuildDiffSourceArray()
```

AST · строки 734–824

```
736 Если (!BlueprintNew || !BlueprintOld)
738   Записывает в bDiffSucceeded значение true
739   Завершает вызов без значения
742 Объявляет — TArray<FDiffSingleResult> BlueprintDiffResults;
743 Объявляет — FDiffResults BlueprintDiffs(&BlueprintDiffResults);
744 Если (BlueprintNew->FindDiffs(BlueprintOld, BlueprintDiffs))
746   Записывает в bDiffSucceeded значение true
749   Перебор — for (const FDiffSingleResult& CurrentDiff : BlueprintDiffResults)
751     Если (CurrentDiff.Diff == EDiffType::OBJECT_REQUEST_DIFF)
756       Объявляет — TSharedPtr<FSubObjectDiff> SubObjectDiff = MakeShared<FSubObjectDiff>(CurrentDiff, CurrentDiff.Object2, CurrentDiff.Object1);
758       Объявляет — TArray<FSingleObjectDiffEntry> DifferingProperties;
759       Вызывает SubObjectDiff->OldDetails.DiffAgainst(SubObjectDiff->NewDetails, DifferingProperties, true)
761       Если (DifferingProperties.Num() > 0)
764         Вызывает SubObjectDiffs.Add(SubObjectDiff)
766         Перебор — for (const FSingleObjectDiffEntry& Difference : DifferingProperties)
768           Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(AsShared(), &FBlueprintTypeDiffControl::OnSelectSubobjectDiff, Difference.Identifier, SubObjectDiff), FGenerateDiffEntryWidget::CreateStatic(&GenerateObjectDiffWidget, Difference, RightRevision));
771           Вызывает SubObjectDiff->Diffs.Push(Entry)
775     Иначе
775       Если (CurrentDiff.Diff == EDiffType::CUSTOM_OBJECT)
778         Если (!CurrentDiff.CustomObject.IsValid())
780           Переходит к следующей итерации — continue;
784         Объявляет — TSharedPtr<FDiffCustomObject> DiffCustomObject = MakeShared<FDiffCustomObject>(CurrentDiff, CurrentDiff.CustomObject);
787         Перебор — for (const FDiffSingleResult& OtherDiff : BlueprintDiffResults)
790           Если (OtherDiff.Object1 != CurrentDiff.Object1 || OtherDiff.Object2 != CurrentDiff.Object2)
792             Переходит к следующей итерации — continue;
795           Если (OtherDiff.CustomProperty.IsValid())
797             Объявляет — FGenerateDiffEntryWidget CreateEntryWidget = FGenerateDiffEntryWidget::CreateSPLambda(this, [this](const FDiffSingleResult& Diff) { return SNew(STextBlock) .Text(Diff.DisplayString) .ToolTipText(Diff.ToolTip) .ColorAndOpacity(Diff.GetDisplayColor()); }, OtherDiff);
804             Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(AsShared(), &FBlueprintTypeDiffControl::OnSelectDiffCustomObject, OtherDiff.CustomProperty, DiffCustomObject), CreateEntryWidget);
807             Вызывает DiffCustomObject->Diffs.Push(Entry)
811         Если (!DiffCustomObject->Diffs.IsEmpty())
813           Вызывает DiffCustomObjects.Add(DiffCustomObject)
816       Иначе
818         Вызывает DiffListSource.Add(MakeShared<FDiffResultItem>(CurrentDiff))
822   Вызывает Algo::SortBy(DiffListSource, [](const TSharedPtr<FDiffResultItem>& Data) { return Data->Result.Diff; })
```

<a id="sym-1044150"></a>

## FBlueprintTypeDiffControl::BuildDiffSourceArray::__anon7c5fe76c0602

Source/Editor/Kismet/Private/DiffControl.cpp, строка 797 · function

```
FBlueprintTypeDiffControl::BuildDiffSourceArray::__anon7c5fe76c0602(const FDiffSingleResult& Diff)
```

Лямбда AST · строки 797–802

```
797 Захват лямбды — [this]
798 Возвращает SNew(STextBlock) .Text(Diff.DisplayString) .ToolTipText(Diff.ToolTip) .ColorAndOpacity(Diff.GetDisplayColor())
```

<a id="sym-1044151"></a>

## FBlueprintTypeDiffControl::BuildDiffSourceArray::__anon7c5fe76c0702

Source/Editor/Kismet/Private/DiffControl.cpp, строка 822 · function

```
FBlueprintTypeDiffControl::BuildDiffSourceArray::__anon7c5fe76c0702(const TSharedPtr<FDiffResultItem>& Data)
```

Лямбда AST · строки 822–822

```
822 Захват лямбды — []
822 Возвращает Data->Result.Diff
```

<a id="sym-1044152"></a>

## FBlueprintTypeDiffControl::OnSelectSubobjectDiff

Source/Editor/Kismet/Private/DiffControl.cpp, строка 826 · function

```
void FBlueprintTypeDiffControl::OnSelectSubobjectDiff(FPropertySoftPath Identifier,TSharedPtr<FSubObjectDiff> SubObjectDiff)
```

AST · строки 826–839

```
829 Вызывает SelectionCallback.ExecuteIfBound()
831 Если (SubObjectDiff.IsValid())
833   Вызывает SubObjectDiff->OldDetails.HighlightProperty(Identifier)
834   Вызывает SubObjectDiff->NewDetails.HighlightProperty(Identifier)
836   Вызывает OldDetailsBox->SetContent(SubObjectDiff->OldDetails.DetailsWidget())
837   Вызывает NewDetailsBox->SetContent(SubObjectDiff->NewDetails.DetailsWidget())
```

<a id="sym-1044153"></a>

## FBlueprintTypeDiffControl::OnSelectDiffCustomObject

Source/Editor/Kismet/Private/DiffControl.cpp, строка 841 · function

```
void FBlueprintTypeDiffControl::OnSelectDiffCustomObject(TSharedPtr<IDiffCustomProperty> CustomProperty,TSharedPtr<FDiffCustomObject> DiffCustomObject)
```

AST · строки 841–870

```
844 Вызывает SelectionCallback.ExecuteIfBound()
846 Если (DiffCustomObject.IsValid())
848   Если (TSharedPtr<IDiffCustomObject> DiffWidget = DiffCustomObject->DiffWidget)
850     Если (CustomProperty.IsValid())
852       Вызывает CustomProperty->HighlightProperty(DiffWidget)
855     Если (DiffWidget->GetOldWidget().IsValid())
857       Вызывает OldDetailsBox->SetContent(DiffWidget->GetOldWidget().ToSharedRef())
859     Если (DiffWidget->GetNewWidget().IsValid())
861       Вызывает NewDetailsBox->SetContent(DiffWidget->GetNewWidget().ToSharedRef())
864   Иначе
866     Вызывает OldDetailsBox->SetContent(SNullWidget::NullWidget)
867     Вызывает NewDetailsBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1044154"></a>

## FGraphToDiff::FGraphToDiff

Source/Editor/Kismet/Private/DiffControl.cpp, строка 875 · function

```
FGraphToDiff::FGraphToDiff(SBlueprintDiff * InDiffWidget,UEdGraph * InGraphOld,UEdGraph * InGraphNew,const FRevisionInfo & InRevisionOld,const FRevisionInfo & InRevisionNew)
```

AST · строки 875–887

```
876 Инициализирует — : FoundDiffs(MakeShared<TArray<FDiffSingleResult>>()), DiffWidget(InDiffWidget), GraphOld(InGraphOld), GraphNew(InGraphNew), RevisionOld(InRevisionOld), RevisionNew(InRevisionNew)
878 Вызывает check(InGraphOld || InGraphNew)
881 Если (InGraphNew)
883   Записывает в OnGraphChangedDelegateHandle значение InGraphNew->AddOnGraphChangedHandler( FOnGraphChanged::FDelegate::CreateRaw(this, &FGraphToDiff::OnGraphChanged))
886 Вызывает BuildDiffSourceArray()
```

<a id="sym-1044155"></a>

## FGraphToDiff::~FGraphToDiff

Source/Editor/Kismet/Private/DiffControl.cpp, строка 889 · function

```
FGraphToDiff::~FGraphToDiff()
```

AST · строки 889–895

```
891 Если (GraphNew)
893   Вызывает GraphNew->RemoveOnGraphChangedHandler( OnGraphChangedDelegateHandle)
```

<a id="sym-1044156"></a>

## FGraphToDiff::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 897 · function

```
void FGraphToDiff::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 897–941

```
899 Если (!DiffListSource.IsEmpty())
901   Записывает в RealDifferencesStartIndex значение OutRealDifferences.Num()
904 Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
905 Перебор — for (const TSharedPtr<FDiffResultItem>& Difference : DiffListSource)
907   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ChildEntry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateRaw(DiffWidget, &SBlueprintDiff::OnDiffListSelectionChanged, Difference), FGenerateDiffEntryWidget::CreateSP(Difference.ToSharedRef(), &FDiffResultItem::GenerateWidget));
910   Вызывает Children.Push(ChildEntry)
911   Вызывает OutRealDifferences.Push(ChildEntry)
914 Если (Children.Num() == 0)
917   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
920 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateRaw(DiffWidget, &SBlueprintDiff::OnGraphSelectionChanged, TSharedPtr<FGraphToDiff>(AsShared()), ESelectInfo::Direct), FGenerateDiffEntryWidget::CreateSP(AsShared(), &FGraphToDiff::GenerateCategoryWidget), Children);
924 Вызывает OutTreeEntries.Push(Entry)
927 Объявляет — FString GraphName;
928 Объявляет — const UEdGraph* Graph = GraphOld ? GraphOld : GraphNew;
929 Если (const UEdGraphSchema* Schema = Graph->GetSchema())
931   Объявляет — FGraphDisplayInfo DisplayInfo;
932   Вызывает Schema->GetGraphDisplayInformation(*Graph, DisplayInfo)
934   Записывает в GraphName значение DisplayInfo.DisplayName.ToString()
936 Иначе
938   Записывает в GraphName значение Graph->GetFName().ToString()
940 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, GraphName)
```

<a id="sym-1044157"></a>

## FGraphToDiff::GetGraphOld

Source/Editor/Kismet/Private/DiffControl.cpp, строка 943 · function

```
UEdGraph * FGraphToDiff::GetGraphOld() const
```

AST · строки 943–946

```
945 Возвращает GraphOld
```

<a id="sym-1044158"></a>

## FGraphToDiff::GetGraphNew

Source/Editor/Kismet/Private/DiffControl.cpp, строка 948 · function

```
UEdGraph * FGraphToDiff::GetGraphNew() const
```

AST · строки 948–951

```
950 Возвращает GraphNew
```

<a id="sym-1044159"></a>

## FGraphToDiff::EnableComments

Source/Editor/Kismet/Private/DiffControl.cpp, строка 953 · function

```
void FGraphToDiff::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

AST · строки 953–956

```
955 Вызывает IDiffControl::EnableComments(TreeView, GetGraphOld(), GetGraphNew())
```

<a id="sym-1044160"></a>

## FGraphToDiff::GetToolTip

Source/Editor/Kismet/Private/DiffControl.cpp, строка 958 · function

```
FText FGraphToDiff::GetToolTip()
```

AST · строки 958–985

```
960 Если (GraphOld && GraphNew)
962   Если (DiffListSource.Num() > 0)
964     Возвращает LOCTEXT("ContainsDifferences", "Revisions are different")
966   Иначе
968     Возвращает LOCTEXT("GraphsIdentical", "Revisions appear to be identical")
971 Иначе
973   Объявляет — UEdGraph* GoodGraph = GraphOld ? GraphOld : GraphNew;
974   Вызывает check(GoodGraph)
975   Объявляет — const FRevisionInfo& Revision = GraphNew ? RevisionOld : RevisionNew;
976   Объявляет — FText RevisionText = LOCTEXT("CurrentRevision", "Current Revision");
978   Если (!Revision.Revision.IsEmpty())
980     Записывает в RevisionText значение FText::Format(LOCTEXT("Revision Number", "Revision {0}"), FText::FromString(Revision.Revision))
983   Возвращает FText::Format(LOCTEXT("MissingGraph", "Graph '{0}' missing from {1}"), FText::FromString(GoodGraph->GetName()), RevisionText)
```

<a id="sym-1044161"></a>

## FGraphToDiff::GenerateCategoryWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 987 · function

```
TSharedRef<SWidget> FGraphToDiff::GenerateCategoryWidget()
```

AST · строки 987–1024

```
989 Объявляет — const UEdGraph* Graph = GraphOld ? GraphOld : GraphNew;
990 Вызывает check(Graph)
992 Объявляет — FLinearColor Color = (GraphOld && GraphNew) ? DiffViewUtils::Identical() : FLinearColor(0.3f,0.3f,1.f);
994 Объявляет — const bool bHasDiffs = DiffListSource.Num() > 0;
996 Если (bHasDiffs)
998   Записывает в Color значение DiffViewUtils::Differs()
1001 Объявляет — FText GraphName;
1002 Если (const UEdGraphSchema* Schema = Graph->GetSchema())
1004   Объявляет — FGraphDisplayInfo DisplayInfo;
1005   Вызывает Schema->GetGraphDisplayInformation(*Graph, DisplayInfo)
1007   Записывает в GraphName значение DisplayInfo.DisplayName
1009 Иначе
1011   Записывает в GraphName значение FText::FromName(Graph->GetFName())
1014 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(Color) .Text(GraphName) .ToolTipText(GetToolTip()) ] + DiffViewUtils::Box( GraphOld != nullptr, Color ) + DiffViewUtils::Box( GraphNew != nullptr, Color )
```

<a id="sym-1044162"></a>

## FGraphToDiff::BuildDiffSourceArray

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1026 · function

```
void FGraphToDiff::BuildDiffSourceArray()
```

AST · строки 1026–1038

```
1028 Вызывает FoundDiffs->Empty()
1029 Вызывает FGraphDiffControl::DiffGraphs(GraphOld, GraphNew, *FoundDiffs)
1031 Вызывает Algo::SortBy(*FoundDiffs, &FDiffSingleResult::Diff)
1033 Вызывает DiffListSource.Empty()
1034 Перебор — for (const FDiffSingleResult& Diff : *FoundDiffs)
1036   Вызывает DiffListSource.Add(MakeShared<FDiffResultItem>(Diff))
```

<a id="sym-1044163"></a>

## FGraphToDiff::OnGraphChanged

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1040 · function

```
void FGraphToDiff::OnGraphChanged(const FEdGraphEditAction & Action)
```

Передаёт управление DiffWidget->OnGraphChanged с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1040–1043

```
1042 Вызывает DiffWidget->OnGraphChanged(this)
```

<a id="sym-1044164"></a>

## AreCommentsEnabled

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1046 · function

```
bool AreCommentsEnabled(FString File)
```

AST · строки 1046–1053

```
1048 Если (UE::DiffControl::GIsFileInReview)
1050   Возвращает UE::DiffControl::GIsFileInReview(File)
1052 Возвращает false
```

<a id="sym-1044165"></a>

## FCommentTreeEntry::FCommentTreeEntry

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1055 · function

```
FCommentTreeEntry::FCommentTreeEntry(TWeakPtr<FReviewCommentsDiffControl> InCommentsControl,const FReviewComment & InComment,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & InChildren)
```

AST · строки 1055–1059

```
1056 Инициализирует — : FBlueprintDifferenceTreeEntry({}, FGenerateDiffEntryWidget::CreateRaw(this, &FCommentTreeEntry::CreateWidget), InChildren) , Comment(InComment) , CommentsControl(InCommentsControl)
1059 Пустое тело функции.
```

<a id="sym-1044166"></a>

## FCommentTreeEntry::~FCommentTreeEntry

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1061 · function

```
FCommentTreeEntry::~FCommentTreeEntry()
```

AST · строки 1061–1067

```
1063 Если (OnCommentPostedHandle.IsValid())
1065   Вызывает UE::DiffControl::GOnCommentPosted.Remove(OnCommentPostedHandle)
```

<a id="sym-1044167"></a>

## FCommentTreeEntry::Make

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1069 · function

```
TSharedRef<FCommentTreeEntry> FCommentTreeEntry::Make(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,const FReviewComment & Comment,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children)
```

AST · строки 1069–1073

```
1072 Возвращает MakeShared<FCommentTreeEntry>(CommentsControl, Comment, Children)
```

<a id="sym-1044168"></a>

## FCommentTreeEntry::GetCommentIDChecked

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1075 · function

```
int32 FCommentTreeEntry::GetCommentIDChecked() const
```

AST · строки 1075–1078

```
1077 Возвращает *Comment.CommentID
```

<a id="sym-1044169"></a>

## FCommentTreeEntry::AwaitCommentPost

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1080 · function

```
void FCommentTreeEntry::AwaitCommentPost()
```

AST · строки 1080–1083

```
1082 Записывает в OnCommentPostedHandle значение UE::DiffControl::GOnCommentPosted.AddSP(this, &FCommentTreeEntry::OnCommentPosted)
```

<a id="sym-1044170"></a>

## FCommentTreeEntry::CreateWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1085 · function

```
TSharedRef<SWidget> FCommentTreeEntry::CreateWidget()
```

AST · строки 1085–1255

```
1088 Если (!Comment.ReadBy.IsSet())
1090   Записывает в Comment.ReadBy значение TSet<FString>()
1092 Объявляет — const FString Username = UE::DiffControl::GGetReviewerUsername();
1093 Если (!Comment.ReadBy->Find(Username))
1095   Вызывает Comment.ReadBy->Add(Username)
1097   Объявляет — FReviewComment ReadByEdit;
1098   Записывает в ReadByEdit.CommentID значение Comment.CommentID
1099   Записывает в ReadByEdit.ReadBy значение Comment.ReadBy
1100   Вызывает UE::DiffControl::GEditReviewComment(ReadByEdit)
1103 Объявляет — FDateTime DateTime = FDateTime::UtcNow();
1104 Если (Comment.EditedTime.IsSet())
1106   Записывает в DateTime значение *Comment.EditedTime
1108 Иначе
1108   Если (Comment.CreatedTime.IsSet())
1110     Записывает в DateTime значение *Comment.CreatedTime
1112 Объявляет — FText DateText;
1113 Если (DateTime.GetDay() == FDateTime::UtcNow().GetDay())
1115   Записывает в DateText значение FText::AsTime(DateTime, EDateTimeStyle::Short)
1117 Иначе
1119   Записывает в DateText значение FText::AsDate(DateTime, EDateTimeStyle::Short)
1123 Объявляет — auto MakeCommentOptionButton = [](const FText &Text) { const FLinearColor HoveredColor = FStyleColors::AccentBlue.GetSpecifiedColor(); const FLinearColor UnhoveredColor = HoveredColor.Desaturate(0.2f); TSharedRef<SButton> Button = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(UnhoveredColor) .Text(Text); Button->SetOnHovered(FSimpleDelegate::CreateLambda([ButtonWeak = Button.ToWeakPtr(), HoveredColor]() { if (const TSharedPtr<SButton> Button = ButtonWeak.Pin()) { Button->SetForegroundColor(HoveredColor); } })); Button->SetOnUnhovered(FSimpleDelegate::CreateLambda([ButtonWeak = Button.ToWeakPtr(), UnhoveredColor]() { if (const TSharedPtr<SButton> Button = ButtonWeak.Pin()) { Button->SetForegroundColor(UnhoveredColor); } })); return Button; };
1150 Объявляет — const TSharedPtr<SButton> ReplyButton = MakeCommentOptionButton(LOCTEXT("ReplyToComment","Reply"));
1151 Вызывает ReplyButton->SetOnClicked(FOnClicked::CreateSP(this, &FCommentTreeEntry::OnClickReply))
1153 Объявляет — const TSharedPtr<SButton> EditButton = MakeCommentOptionButton(LOCTEXT("EditComment","Edit"));
1154 Вызывает EditButton->SetOnClicked(FOnClicked::CreateSP(this, &FCommentTreeEntry::OnClickEdit))
1155 Вызывает EditButton->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &FCommentTreeEntry::GetEditButtonVisibility))
1157 Объявляет — FLinearColor BorderColor = FStyleColors::Recessed.GetSpecifiedColor();
1158 Записывает в BorderColor.A значение 0.95f
1160 Возвращает SAssignNew(Content, SBorder) .IsEnabled_Static(&AreCommentsEnabled, *Comment.Context.File) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .BorderBackgroundColor(BorderColor) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(this, &FCommentTreeEntry::GetUsernameColor) .Text(FText::FromString(Comment.User.Get(TEXT("[Unknown User]")))) .Font(FAppStyle::GetFontStyle(TEXT("BoldFont"))) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1) .Padding(10.f,0.f,0.f,0.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(DateText) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(CommentTextBox, SMultiLineEditableTextBox) .Text(FText::FromString(GetCommentString())) .AutoWrapText(true) .IsReadOnly(this, &FCommentTreeEntry::IsCommentTextBoxReadonly) ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(EditReplyButtonGroup, SHorizontalBox) .Visibility(this, &FCommentTreeEntry::GetEditReplyButtonGroupVisibility) +SHorizontalBox::Slot() .AutoWidth() [ ReplyButton.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() [ EditButton.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FCommentTreeEntry::OnLikeToggle) .ToolTipText(this, &FCommentTreeEntry::GetLikeTooltip) .ContentScale(0.8f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FCommentTreeEntry::GetLikeIcon) .ColorAndOpacity(this, &FCommentTreeEntry::GetLikeIconColor) ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(SubmitCancelButtonGroup, SHorizontalBox) .Visibility(this, &FCommentTreeEntry::GetSubmitCancelButtonGroupVisibility) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SubmitEdit","Submit")) .IsEnabled(this, &FCommentTreeEntry::IsSubmitButtonEnabled) .OnClicked(this, &FCommentTreeEntry::OnEditSubmitClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelEdit","Cancel")) .OnClicked(this, &FCommentTreeEntry::OnEditCancelClicked) ] ] ]
```

<a id="sym-1044171"></a>

## FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1124 · function

```
FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802(const FText &Text)
```

Лямбда AST · строки 1124–1148

```
1123 Захват лямбды — []
1125 Объявляет — const FLinearColor HoveredColor = FStyleColors::AccentBlue.GetSpecifiedColor();
1126 Объявляет — const FLinearColor UnhoveredColor = HoveredColor.Desaturate(0.2f);
1127 Объявляет — TSharedRef<SButton> Button = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(UnhoveredColor) .Text(Text);
1132 Вызывает Button->SetOnHovered(FSimpleDelegate::CreateLambda([ButtonWeak = Button.ToWeakPtr(), HoveredColor]() { if (const TSharedPtr<SButton> Button = ButtonWeak.Pin()) { Button->SetForegroundColor(HoveredColor); } }))
1140 Вызывает Button->SetOnUnhovered(FSimpleDelegate::CreateLambda([ButtonWeak = Button.ToWeakPtr(), UnhoveredColor]() { if (const TSharedPtr<SButton> Button = ButtonWeak.Pin()) { Button->SetForegroundColor(UnhoveredColor); } }))
1147 Возвращает Button
```

<a id="sym-1044172"></a>

## FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802::__anon7c5fe76c0902

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1133 · function

```
FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802::__anon7c5fe76c0902()
```

Лямбда AST · строки 1133–1138

```
1132 Захват лямбды — [ButtonWeak = Button.ToWeakPtr(), HoveredColor]
1134 Если (const TSharedPtr<SButton> Button = ButtonWeak.Pin())
1136   Вызывает Button->SetForegroundColor(HoveredColor)
```

<a id="sym-1044173"></a>

## FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802::__anon7c5fe76c0a02

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1141 · function

```
FCommentTreeEntry::CreateWidget::__anon7c5fe76c0802::__anon7c5fe76c0a02()
```

Лямбда AST · строки 1141–1146

```
1140 Захват лямбды — [ButtonWeak = Button.ToWeakPtr(), UnhoveredColor]
1142 Если (const TSharedPtr<SButton> Button = ButtonWeak.Pin())
1144   Вызывает Button->SetForegroundColor(UnhoveredColor)
```

<a id="sym-1044174"></a>

## FCommentTreeEntry::IsCommentTextBoxReadonly

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1257 · function

```
bool FCommentTreeEntry::IsCommentTextBoxReadonly() const
```

AST · строки 1257–1260

```
1259 Возвращает !IsEditMode()
```

<a id="sym-1044175"></a>

## FCommentTreeEntry::OnClickReply

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1262 · function

```
FReply FCommentTreeEntry::OnClickReply()
```

AST · строки 1262–1270

```
1264 Если (const TSharedPtr<FReviewCommentsDiffControl> Control = CommentsControl.Pin())
1266   Вызывает Control->DraftReply(AsShared())
1267   Возвращает FReply::Handled()
1269 Возвращает FReply::Unhandled()
```

<a id="sym-1044176"></a>

## FCommentTreeEntry::OnClickEdit

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1272 · function

```
FReply FCommentTreeEntry::OnClickEdit()
```

AST · строки 1272–1276

```
1274 Вызывает SetEditMode(true)
1275 Возвращает FReply::Handled()
```

<a id="sym-1044177"></a>

## FCommentTreeEntry::OnLikeToggle

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1278 · function

```
FReply FCommentTreeEntry::OnLikeToggle()
```

AST · строки 1278–1300

```
1280 Если (!Comment.Likes.IsSet())
1282   Записывает в Comment.Likes значение TSet<FString>{}
1284 Объявляет — const FString Username = UE::DiffControl::GGetReviewerUsername();
1285 Если (Comment.Likes->Contains(Username))
1287   Вызывает Comment.Likes->Remove(Username)
1289 Иначе
1291   Вызывает Comment.Likes->Add(Username)
1294 Объявляет — FReviewComment LikeEdit;
1295 Записывает в LikeEdit.CommentID значение Comment.CommentID
1296 Записывает в LikeEdit.Likes значение Comment.Likes
1297 Вызывает UE::DiffControl::GEditReviewComment(LikeEdit)
1299 Возвращает FReply::Handled()
```

<a id="sym-1044178"></a>

## RangeAsText

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1308 · function

```
FText RangeAsText(RangeType && Range,const FText & Delimiter,const FText & Conjunction,PredicateType Transformer)
```

AST · строки 1308–1341

```
1310 Объявляет — TArray<FText> ItemsAsText;
1311 Объявляет — int32 Index = 0;
1312 Объявляет — const int32 LastIndex = Range.Num() - 1;
1313 Если (Range.Num() == 1)
1315   Возвращает Invoke(Transformer, *Range.begin())
1317 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
1319   Объявляет — FText ElementText = Invoke(Transformer, Elem);
1320   Если (Index == LastIndex && !Conjunction.IsEmpty())
1323     Вызывает ItemsAsText.Add(FText::FormatNamed( LOCTEXT("ListLastElement", "{Conjunction} {Element}"), TEXT("Conjunction"), Conjunction, TEXT("Element"), Invoke(Transformer, Elem) ))
1329   Иначе
1331     Вызывает ItemsAsText.Add(Invoke(Transformer, Elem))
1333   Операция — ++Index
1335 Если (Range.Num() == 2)
1338   Возвращает FText::Join(LOCTEXT("Space"," "), ItemsAsText)
1340 Возвращает FText::Join(FText::Format(LOCTEXT("DelimeterWithSpace","{0} "), Delimiter), ItemsAsText)
```

<a id="sym-1044179"></a>

## FCommentTreeEntry::GetLikeTooltip

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1343 · function

```
FText FCommentTreeEntry::GetLikeTooltip() const
```

AST · строки 1343–1352

```
1345 Если (Comment.Likes.IsSet() && !Comment.Likes->IsEmpty())
1347   Объявляет — FText(* const StringToText)(const FString&) = &FText::FromString;
1348   Объявляет — const FText LikesListText = RangeAsText(*Comment.Likes, LOCTEXT("ListDelimeter",","), LOCTEXT("ConjunctionAnd","and"), StringToText);
1349   Возвращает FText::Format(LOCTEXT("LikedBy", "Liked By: {0}"), LikesListText)
1351 Возвращает LOCTEXT("NoLikes","No Likes")
```

<a id="sym-1044180"></a>

## FCommentTreeEntry::GetLikeIcon

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1354 · function

```
const FSlateBrush * FCommentTreeEntry::GetLikeIcon() const
```

AST · строки 1354–1361

```
1356 Если (Comment.Likes.IsSet() && !Comment.Likes->IsEmpty())
1358   Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Heart"))
1360 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.HollowHeart"))
```

<a id="sym-1044181"></a>

## FCommentTreeEntry::GetUsernameColor

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1363 · function

```
FSlateColor FCommentTreeEntry::GetUsernameColor() const
```

AST · строки 1363–1371

```
1365 Объявляет — const FString Username = UE::DiffControl::GGetReviewerUsername();
1366 Если (Comment.User == Username)
1368   Возвращает FStyleColors::AccentBlue
1370 Возвращает FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.2f)
```

<a id="sym-1044182"></a>

## FCommentTreeEntry::GetLikeIconColor

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1373 · function

```
FSlateColor FCommentTreeEntry::GetLikeIconColor() const
```

AST · строки 1373–1384

```
1375 Объявляет — const FString Username = UE::DiffControl::GGetReviewerUsername();
1376 Если (Comment.Likes.IsSet())
1378   Если (Comment.Likes->Contains(Username))
1380     Возвращает FSlateColor::UseForeground()
1383 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1044183"></a>

## FCommentTreeEntry::GetEditReplyButtonGroupVisibility

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1386 · function

```
EVisibility FCommentTreeEntry::GetEditReplyButtonGroupVisibility() const
```

AST · строки 1386–1398

```
1388 Если (IsEditMode())
1390   Возвращает EVisibility::Collapsed
1393 Если (!Comment.CommentID.IsSet())
1395   Возвращает EVisibility::Hidden
1397 Возвращает Content->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1044184"></a>

## FCommentTreeEntry::GetEditButtonVisibility

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1400 · function

```
EVisibility FCommentTreeEntry::GetEditButtonVisibility() const
```

AST · строки 1400–1408

```
1402 Объявляет — const FString Reviewer = UE::DiffControl::GGetReviewerUsername();
1403 Если (Reviewer == Comment.User)
1405   Возвращает EVisibility::Visible
1407 Возвращает EVisibility::Collapsed
```

<a id="sym-1044185"></a>

## FCommentTreeEntry::GetSubmitCancelButtonGroupVisibility

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1410 · function

```
EVisibility FCommentTreeEntry::GetSubmitCancelButtonGroupVisibility() const
```

AST · строки 1410–1413

```
1412 Возвращает IsEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1044186"></a>

## FCommentTreeEntry::IsSubmitButtonEnabled

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1415 · function

```
bool FCommentTreeEntry::IsSubmitButtonEnabled() const
```

AST · строки 1415–1419

```
1418 Возвращает !CommentTextBox->GetText().ToString().TrimEnd().IsEmpty()
```

<a id="sym-1044187"></a>

## FCommentTreeEntry::OnEditSubmitClicked

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1421 · function

```
FReply FCommentTreeEntry::OnEditSubmitClicked()
```

AST · строки 1421–1434

```
1423 Если (HasCommentStringChanged())
1425   Вызывает SetCommentString(CommentTextBox->GetText().ToString())
1426   Объявляет — FReviewComment BodyEdit;
1427   Записывает в BodyEdit.CommentID значение Comment.CommentID
1428   Записывает в BodyEdit.Body значение Comment.Body
1429   Вызывает UE::DiffControl::GEditReviewComment(BodyEdit)
1431 Вызывает CommentTextBox->SetText(FText::FromString(GetCommentString()))
1432 Вызывает SetEditMode(false)
1433 Возвращает FReply::Handled()
```

<a id="sym-1044188"></a>

## FCommentTreeEntry::OnEditCancelClicked

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1436 · function

```
FReply FCommentTreeEntry::OnEditCancelClicked()
```

AST · строки 1436–1441

```
1438 Вызывает CommentTextBox->SetText(FText::FromString(GetCommentString()))
1439 Вызывает SetEditMode(false)
1440 Возвращает FReply::Handled()
```

<a id="sym-1044189"></a>

## FCommentTreeEntry::OnCommentPosted

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1443 · function

```
void FCommentTreeEntry::OnCommentPosted(const FReviewComment & InComment)
```

AST · строки 1443–1454

```
1445 Если (InComment.Body != Comment.Body)
1447   Завершает вызов без значения
1449 Если (InComment.User == Comment.User)
1451   Записывает в Comment значение InComment
1452   Вызывает UE::DiffControl::GOnCommentPosted.Remove(OnCommentPostedHandle)
```

<a id="sym-1044190"></a>

## FCommentTreeEntry::GetCommentString

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1456 · function

```
FString FCommentTreeEntry::GetCommentString() const
```

AST · строки 1456–1459

```
1458 Возвращает Comment.Body.Get(TEXT("[Missing Comment Body]")).TrimEnd()
```

<a id="sym-1044191"></a>

## FCommentTreeEntry::SetCommentString

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1461 · function

```
void FCommentTreeEntry::SetCommentString(const FString & NewComment)
```

AST · строки 1461–1464

```
1463 Записывает в Comment.Body значение NewComment.TrimEnd()
```

<a id="sym-1044192"></a>

## FCommentTreeEntry::HasCommentStringChanged

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1466 · function

```
bool FCommentTreeEntry::HasCommentStringChanged() const
```

AST · строки 1466–1471

```
1468 Объявляет — const FString EditedCommentString = CommentTextBox->GetText().ToString().TrimEnd();
1469 Объявляет — const FString CommentString = GetCommentString();
1470 Возвращает EditedCommentString != CommentString
```

<a id="sym-1044193"></a>

## FCommentTreeEntry::IsEditMode

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1473 · function

```
bool FCommentTreeEntry::IsEditMode() const
```

AST · строки 1473–1485

```
1475 Если (bExpectedEditMode)
1478   Если (!CommentTextBox->HasKeyboardFocus() && !HasCommentStringChanged())
1480     Вызывает CommentTextBox->SetText(FText::FromString(GetCommentString()))
1481     Возвращает false
1484 Возвращает bExpectedEditMode
```

<a id="sym-1044194"></a>

## FCommentTreeEntry::SetEditMode

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1487 · function

```
void FCommentTreeEntry::SetEditMode(bool bIsEditMode)
```

AST · строки 1487–1494

```
1489 Если (bIsEditMode)
1491   Вызывает FSlateApplication::Get().SetKeyboardFocus(CommentTextBox)
1493 Записывает в bExpectedEditMode значение bIsEditMode
```

<a id="sym-1044195"></a>

## FCommentDraftTreeEntry::FCommentDraftTreeEntry

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1496 · function

```
FCommentDraftTreeEntry::FCommentDraftTreeEntry(TWeakPtr<FReviewCommentsDiffControl> InCommentsControl,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * InSiblings,int32 InReplyID)
```

AST · строки 1496–1501

```
1497 Инициализирует — : FBlueprintDifferenceTreeEntry({}, FGenerateDiffEntryWidget::CreateRaw(this, &FCommentDraftTreeEntry::CreateWidget), {}) , CommentsControl(InCommentsControl) , Siblings(InSiblings) , ReplyID(InReplyID)
1501 Пустое тело функции.
```

<a id="sym-1044196"></a>

## FCommentDraftTreeEntry::MakeCommentDraft

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1503 · function

```
TSharedRef<FCommentDraftTreeEntry> FCommentDraftTreeEntry::MakeCommentDraft(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * Siblings)
```

AST · строки 1503–1506

```
1505 Возвращает MakeShared<FCommentDraftTreeEntry>(CommentsControl, Siblings)
```

<a id="sym-1044197"></a>

## FCommentDraftTreeEntry::MakeReplyDraft

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1508 · function

```
TSharedRef<FCommentDraftTreeEntry> FCommentDraftTreeEntry::MakeReplyDraft(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,TSharedPtr<FCommentTreeEntry> InParent)
```

AST · строки 1508–1511

```
1510 Возвращает MakeShared<FCommentDraftTreeEntry>(CommentsControl, &InParent->Children, InParent->GetCommentIDChecked())
```

<a id="sym-1044198"></a>

## FCommentDraftTreeEntry::ReassignSiblings

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1513 · function

```
void FCommentDraftTreeEntry::ReassignSiblings(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * InSiblings,int32 InReplyID)
```

AST · строки 1513–1522

```
1515 Объявляет — const int32 MyIndex = Siblings->Find(AsShared());
1516 Если (MyIndex != INDEX_NONE)
1518   Вызывает Siblings->RemoveAt(MyIndex)
1520 Записывает в Siblings значение InSiblings
1521 Записывает в ReplyID значение InReplyID
```

<a id="sym-1044199"></a>

## FCommentDraftTreeEntry::ReassignReplyParent

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1524 · function

```
void FCommentDraftTreeEntry::ReassignReplyParent(TSharedPtr<FCommentTreeEntry> InParent)
```

AST · строки 1524–1527

```
1526 Вызывает ReassignSiblings(&InParent->Children, InParent->GetCommentIDChecked())
```

<a id="sym-1044200"></a>

## FCommentDraftTreeEntry::IsReply

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1529 · function

```
bool FCommentDraftTreeEntry::IsReply() const
```

Результат определяет оператор != для левого операнда ReplyID и правого операнда -1.

AST · строки 1529–1532

```
1531 Возвращает ReplyID != -1
```

<a id="sym-1044201"></a>

## FCommentDraftTreeEntry::CreateWidget

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1534 · function

```
TSharedRef<SWidget> FCommentDraftTreeEntry::CreateWidget()
```

AST · строки 1534–1598

```
1536 Объявляет — FLinearColor BorderColor = FStyleColors::Recessed.GetSpecifiedColor();
1537 Записывает в BorderColor.A значение 0.95f
1539 Объявляет — FString FilePath;
1540 Если (const TSharedPtr<FReviewCommentsDiffControl> Control = CommentsControl.Pin())
1542   Записывает в FilePath значение Control->GetCommentFilePath()
1545 Операция — SAssignNew(Content, SBorder) .IsEnabled_Static(&AreCommentsEnabled, FilePath) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .BorderBackgroundColor(BorderColor) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SBox) .MinDesiredHeight(50.f) [ SAssignNew(CommentTextBox, SMultiLineEditableTextBox) .HintText(IsReply()? LOCTEXT("AddReply", "Reply...") : LOCTEXT("AddAComment", "Add a comment")) .ForegroundColor(FStyleColors::White) .AutoWrapText(true) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(0.f, 0.f, 0.f, 20.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f,0.f,10.f,0.f) [ SNew(SButton) .Text(LOCTEXT("PostComment","Post")) .IsEnabled(this, &FCommentDraftTreeEntry::IsPostButtonEnabled) .OnClicked(this, &FCommentDraftTreeEntry::OnCommentPostClicked) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f,0.f,10.f,0.f) [ SAssignNew(FlagAsTaskCheckBox, SCheckBox) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FlagCommentAsTask","Flag as Task")) ] ] ]
1597 Возвращает Content.ToSharedRef()
```

<a id="sym-1044202"></a>

## FCommentDraftTreeEntry::IsPostButtonEnabled

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1600 · function

```
bool FCommentDraftTreeEntry::IsPostButtonEnabled() const
```

AST · строки 1600–1604

```
1603 Возвращает !CommentTextBox->GetText().ToString().TrimEnd().IsEmpty()
```

<a id="sym-1044203"></a>

## FCommentDraftTreeEntry::OnCommentPostClicked

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1606 · function

```
FReply FCommentDraftTreeEntry::OnCommentPostClicked()
```

AST · строки 1606–1641

```
1608 Если (const TSharedPtr<FReviewCommentsDiffControl> Control = CommentsControl.Pin())
1610   Объявляет — const FString& CommentCategory = Control->GetCommentCategory();
1611   Объявляет — const FString& CommentFilePath = Control->GetCommentFilePath();
1613   Объявляет — FReviewComment Comment;
1614   Записывает в Comment.Body значение CommentTextBox->GetText().ToString().TrimEnd()
1615   Записывает в Comment.Context.File значение CommentFilePath
1616   Записывает в Comment.ReadBy значение TSet<FString>{UE::DiffControl::GGetReviewerUsername()}
1618   Если (!CommentCategory.IsEmpty())
1620     Записывает в Comment.Context.Category значение CommentCategory
1622   Если (IsReply())
1624     Записывает в Comment.Context.ReplyTo значение ReplyID
1627   Объявляет — const bool bIsTask = FlagAsTaskCheckBox->GetCheckedState() == ECheckBoxState::Checked;
1628   Записывает в Comment.TaskState значение bIsTask ? EReviewCommentTaskState::Open : EReviewCommentTaskState::Comment
1630   Объявляет — const int32 InsertIndex = Siblings->Find(AsShared());
1631   Вызывает check(InsertIndex != INDEX_NONE)
1633   Вызывает Control->PostComment(Comment)
1634   Объявляет — const TSharedRef<FCommentTreeEntry> CommentEntry = FCommentTreeEntry::Make(Control, Comment);
1635   Вызывает CommentEntry->AwaitCommentPost()
1636   Вызывает Siblings->Insert(CommentEntry, InsertIndex)
1638   Возвращает FReply::Handled()
1640 Возвращает FReply::Unhandled()
```

<a id="sym-1044204"></a>

## FReviewCommentsDiffControl::FReviewCommentsDiffControl

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1643 · function

```
FReviewCommentsDiffControl::FReviewCommentsDiffControl(const FString & InCommentFilePath,TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

AST · строки 1643–1647

```
1644 Инициализирует — : CommentFilePath(InCommentFilePath) , CommentsTreeView(TreeView)
1646 Пустое тело функции.
```

<a id="sym-1044205"></a>

## FReviewCommentsDiffControl::GenerateCommentThreadRecursive

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1649 · function

```
void FReviewCommentsDiffControl::GenerateCommentThreadRecursive(const FReviewComment & Comment,const TMap<int32,TArray<const FReviewComment * >> & CommentReplyMap,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries)
```

AST · строки 1649–1668

```
1653 Если (Comment.bIsClosed)
1655   Завершает вызов без значения
1658 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> Children;
1659 Если (const TArray<const FReviewComment*>* Replies = CommentReplyMap.Find(*Comment.CommentID))
1661   Перебор — for (const FReviewComment* Reply : *Replies)
1663     Вызывает GenerateCommentThreadRecursive(*Reply, CommentReplyMap, Children)
1667 Вызывает OutTreeEntries.Push(FCommentTreeEntry::Make(AsShared(), Comment, Children))
```

<a id="sym-1044206"></a>

## FReviewCommentsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1670 · function

```
void FReviewCommentsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 1670–1726

```
1673 Если (!AreCommentsEnabled(GetCommentFilePath()))
1675   Завершает вызов без значения
1679 Объявляет — TMap<int32, TArray<const FReviewComment*>> CommentReplyMap;
1680 Объявляет — TArray<const FReviewComment*> HeadComments;
1681 Если (const TArray<FReviewComment>* FileComments = UE::DiffControl::GGetReviewCommentsForFile(CommentFilePath))
1683   Перебор — for (const FReviewComment& Comment : *FileComments)
1685     Если (Comment.Context.ReplyTo.IsSet())
1687       Вызывает CommentReplyMap.FindOrAdd(*Comment.Context.ReplyTo, {}).Add(&Comment)
1688       Переходит к следующей итерации — continue;
1690     Если (Comment.Context.Category.Get({}) != CommentCategory)
1692       Переходит к следующей итерации — continue;
1695     Вызывает HeadComments.Add(&Comment)
1700 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> PaddingEntry = TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( {} , FGenerateDiffEntryWidget::CreateLambda([]() { return SNew(SBox) .Padding(0.f, 20.f, 0.f, 10.f) .HAlign(HAlign_Fill) [ SNew(SImage) .DesiredSizeOverride(FVector2D{100.0, 2.0}) .Image(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .ColorAndOpacity(FStyleColors::White25) ]; }) , {} ));
1717 Вызывает OutTreeEntries.Push(PaddingEntry)
1719 Перебор — for (const FReviewComment* Comment : HeadComments)
1722   Вызывает GenerateCommentThreadRecursive(*Comment, CommentReplyMap, OutTreeEntries)
1725 Вызывает OutTreeEntries.Push(FCommentDraftTreeEntry::MakeCommentDraft(AsShared(), &OutTreeEntries))
```

<a id="sym-1044207"></a>

## FReviewCommentsDiffControl::GenerateTreeEntries::__anon7c5fe76c0b02

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1703 · function

```
FReviewCommentsDiffControl::GenerateTreeEntries::__anon7c5fe76c0b02()
```

Лямбда AST · строки 1703–1714

```
1702 Захват лямбды — []
1704 Возвращает SNew(SBox) .Padding(0.f, 20.f, 0.f, 10.f) .HAlign(HAlign_Fill) [ SNew(SImage) .DesiredSizeOverride(FVector2D{100.0, 2.0}) .Image(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .ColorAndOpacity(FStyleColors::White25) ]
```

<a id="sym-1044208"></a>

## FReviewCommentsDiffControl::SetCategory

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1728 · function

```
void FReviewCommentsDiffControl::SetCategory(const FString & CategoryKey)
```

Выполняет присваивание CommentCategory из CategoryKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1728–1731

```
1730 Записывает в CommentCategory значение CategoryKey
```

<a id="sym-1044209"></a>

## FReviewCommentsDiffControl::PostComment

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1733 · function

```
void FReviewCommentsDiffControl::PostComment(FReviewComment & Comment)
```

AST · строки 1733–1740

```
1735 Вызывает UE::DiffControl::GPostReviewComment(Comment)
1736 Если (const TSharedPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView = CommentsTreeView.Pin())
1738   Вызывает TreeView->RebuildList()
```

<a id="sym-1044210"></a>

## DeferredCallback

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1742 · function

```
void DeferredCallback(TSharedPtr<SWidget> Widget,int32 FramesToSkip,TFunction<void (void)> Callback)
```

AST · строки 1742–1756

```
1744 Вызывает Widget->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [Callback, FramesToSkip, FrameCount = 0](double, float) mutable { if (++FrameCount < FramesToSkip) { return EActiveTimerReturnType::Continue; } Callback(); return EActiveTimerReturnType::Stop; } ) )
```

<a id="sym-1044211"></a>

## DeferredCallback::__anon7c5fe76c0c02

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1746 · function

```
DeferredCallback::__anon7c5fe76c0c02(double, float)
```

Лямбда AST · строки 1746–1753

```
1745 Захват лямбды — [Callback, FramesToSkip, FrameCount = 0]
1747 Если (++FrameCount < FramesToSkip)
1749   Возвращает EActiveTimerReturnType::Continue
1751 Вызывает Callback()
1752 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1044212"></a>

## FReviewCommentsDiffControl::DraftReply

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1760 · function

```
void FReviewCommentsDiffControl::DraftReply(TSharedPtr<FCommentTreeEntry> ParentComment)
```

AST · строки 1760–1787

```
1762 Если (const TSharedPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView = CommentsTreeView.Pin())
1764   Объявляет — TSharedPtr<FCommentDraftTreeEntry> DraftEntry = ReplyDraftEntry.Pin();
1765   Если (DraftEntry)
1767     Вызывает DraftEntry->ReassignReplyParent(ParentComment)
1769   Иначе
1771     Записывает в DraftEntry значение FCommentDraftTreeEntry::MakeReplyDraft(AsShared(), ParentComment)
1772     Записывает в ReplyDraftEntry значение DraftEntry
1774   Вызывает ParentComment->Children.Push(DraftEntry)
1775   Вызывает TreeView->SetItemExpansion(ParentComment, true)
1776   Вызывает TreeView->RebuildList()
1779   Вызывает DeferredCallback(TreeView, 2, [DraftEntryWeak = TWeakPtr<FCommentDraftTreeEntry>(DraftEntry)]() { if (const TSharedPtr<FCommentDraftTreeEntry> DraftEntry = DraftEntryWeak.Pin()) { FSlateApplication::Get().SetKeyboardFocus(DraftEntry->GetCommentTextBox()); } })
```

<a id="sym-1044213"></a>

## FReviewCommentsDiffControl::DraftReply::__anon7c5fe76c0d02

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1780 · function

```
FReviewCommentsDiffControl::DraftReply::__anon7c5fe76c0d02()
```

Лямбда AST · строки 1780–1785

```
1779 Захват лямбды — [DraftEntryWeak = TWeakPtr<FCommentDraftTreeEntry>(DraftEntry)]
1781 Если (const TSharedPtr<FCommentDraftTreeEntry> DraftEntry = DraftEntryWeak.Pin())
1783   Вызывает FSlateApplication::Get().SetKeyboardFocus(DraftEntry->GetCommentTextBox())
```

<a id="sym-1044214"></a>

## FReviewCommentsDiffControl::RebuildListView

Source/Editor/Kismet/Private/DiffControl.cpp, строка 1789 · function

```
void FReviewCommentsDiffControl::RebuildListView() const
```

AST · строки 1789–1795

```
1791 Если (const TSharedPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView = CommentsTreeView.Pin())
1793   Вызывает TreeView->RebuildList()
```

<a id="sym-1044215"></a>

## FFiBToken::FFiBToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 26 · function

```
FFiBToken::FFiBToken(bool bInValue)
```

AST · строки 26–29

```
27 Инициализирует — : bValue(bInValue)
28 Пустое тело функции.
```

<a id="sym-1044216"></a>

## FFiBToken::FFiBToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 31 · function

```
FFiBToken::FFiBToken(bool bInValue,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 31–35

```
32 Инициализирует — : MatchingSearchComponents(MoveTemp(InMatchingSearchComponents)) , bValue(bInValue)
34 Пустое тело функции.
```

<a id="sym-1044217"></a>

## FFiBToken::FFiBToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 37 · function

```
FFiBToken::FFiBToken(bool bInValue,TArray<const FImaginaryFiBData * > & InMatchesSearchQuery)
```

AST · строки 37–41

```
38 Инициализирует — : MatchesSearchQuery(InMatchesSearchQuery) , bValue(bInValue)
40 Пустое тело функции.
```

<a id="sym-1044218"></a>

## FFiBToken::FFiBToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 43 · function

```
FFiBToken::FFiBToken(const FFiBToken & Other)
```

AST · строки 43–48

```
44 Инициализирует — : MatchesSearchQuery(Other.MatchesSearchQuery) , MatchingSearchComponents(Other.MatchingSearchComponents) , bValue(Other.bValue)
47 Пустое тело функции.
```

<a id="sym-1044219"></a>

## FFiBToken::FFiBToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 50 · function

```
FFiBToken::FFiBToken(FFiBToken && Other)
```

AST · строки 50–55

```
51 Инициализирует — : MatchesSearchQuery(MoveTemp(Other.MatchesSearchQuery)) , MatchingSearchComponents(MoveTemp(Other.MatchingSearchComponents)) , bValue(Other.bValue)
54 Пустое тело функции.
```

<a id="sym-1044220"></a>

## FFiBToken::operator =

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 57 · function

```
FFiBToken & FFiBToken::operator =(const FFiBToken & Other)
```

Границы Ctags · строки 57–62

```
59 Записывает в MatchesSearchQuery значение Other.MatchesSearchQuery
60 Записывает в bValue значение Other.bValue
61 Возвращает *this
```

<a id="sym-1044221"></a>

## FFiBToken::operator =

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 64 · function

```
FFiBToken & FFiBToken::operator =(FFiBToken && Other)
```

Границы Ctags · строки 64–69

```
66 Записывает в MatchesSearchQuery значение MoveTemp(Other.MatchesSearchQuery)
67 Записывает в bValue значение Other.bValue
68 Возвращает *this
```

<a id="sym-1044222"></a>

## FFiBToken::CombineToken

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 72 · function

```
void FFiBToken::CombineToken(const FFiBToken & InToken)
```

AST · строки 72–76

```
74 Вызывает MergeMatchesSearchQuery(InToken.MatchesSearchQuery)
75 Вызывает MergeMatchingSearchComponents(InToken.MatchingSearchComponents)
```

<a id="sym-1044223"></a>

## FFiBToken::MergeMatchesSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 79 · function

```
void FFiBToken::MergeMatchesSearchQuery(const TArray<const FImaginaryFiBData * > & InMatchesSearchQuery)
```

AST · строки 79–85

```
81 Перебор — for (const FImaginaryFiBData* MatchesItem : InMatchesSearchQuery)
83   Вызывает MatchesSearchQuery.AddUnique(MatchesItem)
```

<a id="sym-1044224"></a>

## FFiBToken::MergeMatchingSearchComponents

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 88 · function

```
void FFiBToken::MergeMatchingSearchComponents(const TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 88–94

```
90 Перебор — for (auto& MatchesItem : InMatchingSearchComponents)
92   Вызывает MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
```

<a id="sym-1044225"></a>

## FFiBContextHelper::FFiBContextHelper

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 118 · function

```
FFiBContextHelper::FFiBContextHelper()
```

AST · строки 118–121

```
119 Пустое тело функции.
```

<a id="sym-1044226"></a>

## FFiBContextHelper::FFiBContextHelper

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 123 · function

```
FFiBContextHelper::FFiBContextHelper(FImaginaryFiBDataWeakPtr InContext)
```

AST · строки 123–126

```
124 Инициализирует — : Context(InContext)
125 Пустое тело функции.
```

<a id="sym-1044227"></a>

## FFiBContextHelper::TestBasicStringExpression

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 128 · function

```
bool FFiBContextHelper::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 128–136

```
130 Если (Context.IsValid())
132   Возвращает Context.Pin()->TestBasicStringExpression(InValue, InTextComparisonMode, MatchingSearchComponents)
135 Возвращает false
```

<a id="sym-1044228"></a>

## FFiBContextHelper::TestComplexExpression

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 138 · function

```
bool FFiBContextHelper::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 138–146

```
140 Если (Context.IsValid())
142   Возвращает Context.Pin()->TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode, MatchingSearchComponents)
145 Возвращает false
```

<a id="sym-1044229"></a>

## FFiBSearchInstance::StartSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 158 · function

```
FSearchResult FFiBSearchInstance::StartSearchQuery(const FString & InSearchString,FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 158–164

```
160 Вызывает PendingSearchables.Add(InImaginaryBlueprintRoot)
161 Вызывает DoSearchQuery(InSearchString)
163 Возвращает GetSearchResults(InImaginaryBlueprintRoot)
```

<a id="sym-1044230"></a>

## FFiBSearchInstance::MakeSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 166 · function

```
void FFiBSearchInstance::MakeSearchQuery(const FString & InSearchString,FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 166–170

```
168 Вызывает PendingSearchables.Add(InImaginaryBlueprintRoot)
169 Вызывает DoSearchQuery(InSearchString)
```

<a id="sym-1044231"></a>

## FFiBSearchInstance::GetSearchResults

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 172 · function

```
FSearchResult FFiBSearchInstance::GetSearchResults(FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 172–176

```
174 Объявляет — FSearchResult CachedSearchResult = FImaginaryFiBData::CreateSearchTree(nullptr, InImaginaryBlueprintRoot, MatchesSearchQuery, MatchingSearchComponents);
175 Возвращает MatchesSearchQuery.Num() > 0? CachedSearchResult : nullptr
```

<a id="sym-1044232"></a>

## FFiBSearchInstance::DoSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 178 · function

```
bool FFiBSearchInstance::DoSearchQuery(const FString & InSearchString,bool bInComplete)
```

AST · строки 178–223

```
180 Объявляет — TSharedPtr< FFindInBlueprintExpressionEvaluator> ExpressionEvaluator(new FFindInBlueprintExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex, this));
183 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("All"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::AllFilter))
184 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Blueprint"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::BlueprintFilter))
185 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Graphs"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::GraphsFilter))
186 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("EventGraphs"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::UberGraphsFilter))
187 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Functions"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::FunctionsFilter))
188 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Macros"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::MacrosFilter))
189 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Properties"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::PropertiesFilter))
190 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Variables"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::PropertiesFilter))
191 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Components"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::ComponentsFilter))
192 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Nodes"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::NodesFilter))
193 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Pins"), FTokenFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterFunction, ESearchQueryFilter::PinsFilter))
194 Вызывает ExpressionEvaluator->SetDefaultFunctionHandler(FTokenDefaultFunctionHandler::CreateRaw(this, &FFiBSearchInstance::OnFilterDefaultFunction))
195 Вызывает ExpressionEvaluator->SetFilterText(FText::FromString(InSearchString))
197 Цикл — for (int SearchableIdx = 0; SearchableIdx < PendingSearchables.Num(); ++SearchableIdx)
199   Записывает в CurrentSearchable значение PendingSearchables[SearchableIdx]
200   Объявляет — FImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
201   Вызывает CurrentSearchablePinned->ParseAllChildData()
202   Если (ExpressionEvaluator->TestTextFilter(*CurrentSearchablePinned.Get()))
204     Вызывает MatchesSearchQuery.AddUnique(CurrentSearchablePinned.Get())
207   Если (bInComplete || CurrentSearchablePinned->IsCategory())
210     Объявляет — TArray<FImaginaryFiBDataSharedPtr> Children = CurrentSearchablePinned->GetAllParsedChildData();
211     Перебор — for (FImaginaryFiBDataSharedPtr Child : Children)
213       Если (!Child->IsTagAndValueCategory())
215         Вызывает PendingSearchables.Add(Child)
220 Вызывает CurrentSearchable.Reset()
222 Возвращает MatchesSearchQuery.Num() > 0
```

<a id="sym-1044233"></a>

## FFiBSearchInstance::CreateFilteredResultsListFromTree

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 225 · function

```
void FFiBSearchInstance::CreateFilteredResultsListFromTree(ESearchQueryFilter InSearchQueryFilter,TArray<FImaginaryFiBDataSharedPtr> & InOutValidSearchResults)
```

AST · строки 225–235

```
227 Перебор — for (const FImaginaryFiBData* ImaginaryDataPtr : MatchesSearchQuery)
229   Если (!ImaginaryDataPtr->IsCategory() && ImaginaryDataPtr->IsCompatibleWithFilter(InSearchQueryFilter))
231     Объявляет — FImaginaryFiBData* NonCastImaginaryDataPtr = const_cast<FImaginaryFiBData*>(ImaginaryDataPtr);
232     Вызывает InOutValidSearchResults.Add(NonCastImaginaryDataPtr->AsShared())
```

<a id="sym-1044234"></a>

## FFiBSearchInstance::BuildFunctionTargets

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 237 · function

```
void FFiBSearchInstance::BuildFunctionTargets(FImaginaryFiBDataSharedPtr InRootData,ESearchQueryFilter InSearchQueryFilter,TArray<FImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

AST · строки 237–251

```
239 Перебор — for (FImaginaryFiBDataSharedPtr ChildData : InRootData->GetAllParsedChildData())
241   Если (!ChildData->IsCategory() && ChildData->IsCompatibleWithFilter(InSearchQueryFilter))
243     Вызывает OutTargetPendingSearchables.Add(ChildData)
245   Иначе
245     Если (ChildData->IsCategory() || ChildData->CanCallFilter(InSearchQueryFilter))
247       Вызывает ChildData->ParseAllChildData()
248       Вызывает BuildFunctionTargets(ChildData, InSearchQueryFilter, OutTargetPendingSearchables)
```

<a id="sym-1044235"></a>

## FFiBSearchInstance::BuildFunctionTargetsByName

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 253 · function

```
void FFiBSearchInstance::BuildFunctionTargetsByName(FImaginaryFiBDataSharedPtr InRootData,FString InTagName,TArray<FImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

AST · строки 253–270

```
255 Перебор — for (FImaginaryFiBDataSharedPtr ChildData : InRootData->GetAllParsedChildData())
257   Если (ChildData->IsCategory())
259     Объявляет — FCategorySectionHelper* CategoryData = static_cast<FCategorySectionHelper*>(ChildData.Get());
260     Если (CategoryData->GetCategoryFunctionName().Equals(InTagName, ESearchCase::IgnoreCase))
262       Вызывает OutTargetPendingSearchables.Add(ChildData)
264     Иначе
264       Если (CategoryData->IsTagAndValueCategory())
266         Вызывает BuildFunctionTargetsByName(ChildData, InTagName, OutTargetPendingSearchables)
```

<a id="sym-1044236"></a>

## FFiBSearchInstance::OnFilterFunction

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 272 · function

```
bool FFiBSearchInstance::OnFilterFunction(const FTextFilterString & A,ESearchQueryFilter InSearchQueryFilter)
```

AST · строки 272–330

```
274 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, OnFilterFunction)
276 Если (CurrentSearchable.IsValid())
278   Объявляет — TSharedPtr< FFiBSearchInstance > SubSearchInstance(new FFiBSearchInstance);
279   Объявляет — bool bSearchSuccess = false;
281   Объявляет — FImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
282   Если (CurrentSearchablePinned->CanCallFilter(InSearchQueryFilter))
284     Вызывает CurrentSearchablePinned->ParseAllChildData()
285     Вызывает BuildFunctionTargets(CurrentSearchablePinned, InSearchQueryFilter, SubSearchInstance->PendingSearchables)
287   Иначе
287     Если (InSearchQueryFilter == ESearchQueryFilter::BlueprintFilter && CurrentSearchablePinned->IsCompatibleWithFilter(ESearchQueryFilter::BlueprintFilter))
290       Вызывает SubSearchInstance->PendingSearchables.Add(CurrentSearchable)
294   Если (SubSearchInstance->PendingSearchables.Num() > 0)
297     Объявляет — TSet<FImaginaryFiBData*> InitialResultsCopy;
298     Перебор — for (const FImaginaryFiBDataWeakPtr& ResultCopy : SubSearchInstance->PendingSearchables)
300       Если (ResultCopy.IsValid())
302         Вызывает InitialResultsCopy.Add(ResultCopy.Pin().Get())
306     Записывает в bSearchSuccess значение SubSearchInstance->DoSearchQuery(A.AsString(), InSearchQueryFilter == ESearchQueryFilter::AllFilter)
307     Если (bSearchSuccess)
309       Перебор — for (const FImaginaryFiBData* MatchesItem : SubSearchInstance->MatchesSearchQuery)
311         Если (InitialResultsCopy.Contains(MatchesItem))
313           Вызывает LastFunctionResultMatchesSearchQuery.AddUnique(MatchesItem)
317       Перебор — for (const TPair<const FImaginaryFiBData*, FComponentUniqueDisplay>& MatchesItem : SubSearchInstance->MatchingSearchComponents)
319         Если (InitialResultsCopy.Contains(MatchesItem.Key))
321           Вызывает LastFunctionMatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
326   Возвращает bSearchSuccess
329 Возвращает false
```

<a id="sym-1044237"></a>

## FFiBSearchInstance::OnFilterDefaultFunction

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 332 · function

```
bool FFiBSearchInstance::OnFilterDefaultFunction(const FTextFilterString & InFunctionName,const FTextFilterString & InFunctionParams)
```

AST · строки 332–366

```
334 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, OnFilterDefaultFunction)
336 Если (CurrentSearchable.IsValid())
338   Объявляет — TSharedPtr< FFiBSearchInstance > SubSearchInstance(new FFiBSearchInstance);
339   Объявляет — bool bSearchSuccess = false;
341   Объявляет — FImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
342   Вызывает CurrentSearchablePinned->ParseAllChildData()
343   Вызывает BuildFunctionTargetsByName(CurrentSearchablePinned, InFunctionName.AsString(), SubSearchInstance->PendingSearchables)
346   Если (SubSearchInstance->PendingSearchables.Num() > 0)
348     Записывает в bSearchSuccess значение SubSearchInstance->DoSearchQuery(InFunctionParams.AsString(), true)
349     Если (bSearchSuccess)
351       Перебор — for (auto& MatchesItem : SubSearchInstance->MatchesSearchQuery)
353         Вызывает LastFunctionResultMatchesSearchQuery.AddUnique(MatchesItem)
356       Перебор — for (auto& MatchesItem : SubSearchInstance->MatchingSearchComponents)
358         Вызывает LastFunctionMatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
362   Возвращает bSearchSuccess
365 Возвращает false
```

<a id="sym-1044238"></a>

## FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 371 · function

```
bool FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

AST · строки 371–424

```
373 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, EvaluateCompiledExpression)
375 Объявляет — using namespace TextFilterExpressionParser;
376 Объявляет — using TextFilterExpressionParser::FTextToken;
378 Если (InCompiledResult.IsValid())
380   Объявляет — auto EvalResult = ExpressionParser::Evaluate(InCompiledResult.GetValue(), JumpTable, &InContext);
381   Если (EvalResult.IsValid())
383     Если (const bool* BoolResult = EvalResult.GetValue().Cast<bool>())
385       Возвращает *BoolResult
387     Иначе
387       Если (const FTextToken* TextResult = EvalResult.GetValue().Cast<FTextToken>())
389         Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
390         Объявляет — bool bResult = TextResult->EvaluateAsBasicStringExpression(&ContextHelper);
391         Если (bResult)
393           Перебор — for (auto& MatchesItem : ContextHelper.MatchingSearchComponents)
395             Вызывает SearchInstance->MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
398         Возвращает bResult
400       Иначе
400         Если (const FFiBToken* FiBToken = EvalResult.GetValue().Cast<FFiBToken>())
402           Если (FiBToken->bValue)
404             Перебор — for (auto& MatchesItem : FiBToken->MatchesSearchQuery)
406               Вызывает SearchInstance->MatchesSearchQuery.AddUnique(MatchesItem)
409             Перебор — for (auto& MatchesItem : FiBToken->MatchingSearchComponents)
411               Вызывает SearchInstance->MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
414           Возвращает FiBToken->bValue
417   Иначе
417     Если (OutErrorText)
419       Записывает в *OutErrorText значение EvalResult.GetError().Text
423 Возвращает false
```

<a id="sym-1044239"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 426 · function

```
void FFindInBlueprintExpressionEvaluator::MapBasicJumps()
```

AST · строки 426–492

```
428 Объявляет — using namespace TextFilterExpressionParser;
429 Объявляет — using TextFilterExpressionParser::FTextToken;
431 Вызывает JumpTable.MapBinary<FLessOrEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::LessOrEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
439 Вызывает JumpTable.MapBinary<FLess>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Less); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
447 Вызывает JumpTable.MapBinary<FGreaterOrEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
455 Вызывает JumpTable.MapBinary<FGreater>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Greater); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
463 Вызывает JumpTable.MapBinary<FNotEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::NotEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
471 Вызывает JumpTable.MapBinary<FEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Equal); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
479 Вызывает JumpTable.MapPreUnary<FNot>( [this](const FTextToken& V, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = !V.EvaluateAsBasicStringExpression(&ContextHelper); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
487 Вызывает JumpTable.MapPreUnary<FNot>( [](bool V, const ITextFilterExpressionContext* InContext) { return !V; })
```

<a id="sym-1044240"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0102

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 433 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0102(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 433–437

```
432 Захват лямбды — [this]
434 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
435 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::LessOrEqual);
436 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044241"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0202

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 441 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0202(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 441–445

```
440 Захват лямбды — [this]
442 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
443 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Less);
444 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044242"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0302

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 449 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0302(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 449–453

```
448 Захват лямбды — [this]
450 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
451 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual);
452 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044243"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0402

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 457 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0402(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 457–461

```
456 Захват лямбды — [this]
458 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
459 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Greater);
460 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044244"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0502

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 465 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0502(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 465–469

```
464 Захват лямбды — [this]
466 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
467 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::NotEqual);
468 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044245"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0602

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 473 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0602(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 473–477

```
472 Захват лямбды — [this]
474 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
475 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Equal);
476 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044246"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0702

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 481 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0702(const FTextToken& V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 481–485

```
480 Захват лямбды — [this]
482 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
483 Объявляет — bool bResult = !V.EvaluateAsBasicStringExpression(&ContextHelper);
484 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-1044247"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0802

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 489 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anond600d2ee0802(bool V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — []
490 Возвращает !V
```

<a id="sym-1044248"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 494 · function

```
void FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps()
```

AST · строки 494–661

```
496 Объявляет — using namespace TextFilterExpressionParser;
499 Вызывает JumpTable.MapBinary<FOr>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelperA(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelperA); FFiBContextHelper ContextHelperB(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelperB); bool bResult = bAResult || bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); if (bAResult) { ResultToken.MergeMatchingSearchComponents(ContextHelperA.MatchingSearchComponents); } if (bBResult) { ResultToken.MergeMatchingSearchComponents(ContextHelperB.MatchingSearchComponents); } } return ResultToken; })
527 Вызывает JumpTable.MapBinary<FOr>( [this](const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult || B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); if (bAResult) { ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } } return ResultToken; })
547 Вызывает JumpTable.MapBinary<FOr>( [this](bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A || bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); if (bBResult) { ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } } return ResultToken; })
567 Вызывает JumpTable.MapBinary<FOr>( [this](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A || B; })
574 Вызывает JumpTable.MapBinary<FOr>( [](const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue || B.bValue; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
591 Вызывает JumpTable.MapBinary<FOr>( [](const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue || B; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (B) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); } return ResultToken; })
607 Вызывает JumpTable.MapBinary<FOr>( [](bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A || B.bValue; FFiBToken ResultToken(bResult); if (A) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
624 Вызывает JumpTable.MapBinary<FOr>( [this](const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A.bValue || bBResult; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (bBResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
642 Вызывает JumpTable.MapBinary<FOr>( [this](TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult || B.bValue; FFiBToken ResultToken(bResult); if (bAResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
```

<a id="sym-1044249"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0902

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 501 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0902(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 501–525

```
500 Захват лямбды — [this]
502 Объявляет — FFiBContextHelper ContextHelperA(SearchInstance->CurrentSearchable);
503 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelperA);
505 Объявляет — FFiBContextHelper ContextHelperB(SearchInstance->CurrentSearchable);
506 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelperB);
507 Объявляет — bool bResult = bAResult || bBResult;
509 Объявляет — FFiBToken ResultToken(bResult);
510 Если (bResult)
512   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
514   Если (bAResult)
516     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelperA.MatchingSearchComponents)
519   Если (bBResult)
521     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelperB.MatchingSearchComponents)
524 Возвращает ResultToken
```

<a id="sym-1044250"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0a02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 529 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0a02(const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 529–545

```
528 Захват лямбды — [this]
530 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
531 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
532 Объявляет — bool bResult = bAResult || B;
534 Объявляет — FFiBToken ResultToken(bResult);
535 Если (bResult)
537   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
539   Если (bAResult)
541     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
544 Возвращает ResultToken
```

<a id="sym-1044251"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0b02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 549 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0b02(bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 549–565

```
548 Захват лямбды — [this]
550 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
551 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
552 Объявляет — bool bResult = A || bBResult;
554 Объявляет — FFiBToken ResultToken(bResult);
555 Если (bResult)
557   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
559   Если (bBResult)
561     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
564 Возвращает ResultToken
```

<a id="sym-1044252"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0c02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 569 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0c02(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [this]
570 Возвращает A || B
```

<a id="sym-1044253"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0d02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 576 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0d02(const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 576–590

```
575 Захват лямбды — []
577 Объявляет — bool bResult = A.bValue || B.bValue;
578 Объявляет — FFiBToken ResultToken(bResult);
580 Если (A.bValue)
582   Вызывает ResultToken.CombineToken(A)
585 Если (B.bValue)
587   Вызывает ResultToken.CombineToken(B)
589 Возвращает ResultToken
```

<a id="sym-1044254"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0e02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 593 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0e02(const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 593–606

```
592 Захват лямбды — []
594 Объявляет — bool bResult = A.bValue || B;
596 Объявляет — FFiBToken ResultToken(bResult);
597 Если (A.bValue)
599   Вызывает ResultToken.CombineToken(A)
601 Если (B)
603   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
605 Возвращает ResultToken
```

<a id="sym-1044255"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0f02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 609 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee0f02(bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 609–623

```
608 Захват лямбды — []
610 Объявляет — bool bResult = A || B.bValue;
612 Объявляет — FFiBToken ResultToken(bResult);
614 Если (A)
616   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
618 Если (B.bValue)
620   Вызывает ResultToken.CombineToken(B)
622 Возвращает ResultToken
```

<a id="sym-1044256"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee1002

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 626 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee1002(const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 626–641

```
625 Захват лямбды — [this]
627 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
628 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
629 Объявляет — bool bResult = A.bValue || bBResult;
630 Объявляет — FFiBToken ResultToken(bResult);
631 Если (A.bValue)
633   Вызывает ResultToken.CombineToken(A)
635 Если (bBResult)
637   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
638   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
640 Возвращает ResultToken
```

<a id="sym-1044257"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee1102

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 644 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anond600d2ee1102(TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 644–660

```
643 Захват лямбды — [this]
645 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
646 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
647 Объявляет — bool bResult = bAResult || B.bValue;
648 Объявляет — FFiBToken ResultToken(bResult);
650 Если (bAResult)
652   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
653   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
655 Если (B.bValue)
657   Вызывает ResultToken.CombineToken(B)
659 Возвращает ResultToken
```

<a id="sym-1044258"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 663 · function

```
void FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps()
```

AST · строки 663–798

```
665 Объявляет — using namespace TextFilterExpressionParser;
668 Вызывает JumpTable.MapBinary<FAnd>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B.EvaluateAsBasicStringExpression(&ContextHelper); FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
683 Вызывает JumpTable.MapBinary<FAnd>( [this](const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
698 Вызывает JumpTable.MapBinary<FAnd>( [this](bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A && B.EvaluateAsBasicStringExpression(&ContextHelper); FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
713 Вызывает JumpTable.MapBinary<FAnd>( [](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A && B; })
720 Вызывает JumpTable.MapBinary<FAnd>( [](const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue && B.bValue; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); ResultToken.CombineToken(B); } return ResultToken; })
732 Вызывает JumpTable.MapBinary<FAnd>( [](const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue && B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); } if (B) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); } return ResultToken; })
747 Вызывает JumpTable.MapBinary<FAnd>( [](bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A && B.bValue; FFiBToken ResultToken(bResult); if (A) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); } if (bResult) { ResultToken.CombineToken(B); } return ResultToken; })
762 Вызывает JumpTable.MapBinary<FAnd>( [this](const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A.bValue && bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); } if (bBResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
780 Вызывает JumpTable.MapBinary<FAnd>( [this](TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult && B.bValue; FFiBToken ResultToken(bResult); if (bAResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } if (bResult) { ResultToken.CombineToken(B); } return ResultToken; })
```

<a id="sym-1044259"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1202

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 670 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1202(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 670–681

```
669 Захват лямбды — [this]
671 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
672 Объявляет — bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B.EvaluateAsBasicStringExpression(&ContextHelper);
674 Объявляет — FFiBToken ResultToken(bResult);
675 Если (bResult)
677   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
678   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
680 Возвращает ResultToken
```

<a id="sym-1044260"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1302

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 685 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1302(const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 685–696

```
684 Захват лямбды — [this]
686 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
687 Объявляет — bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B;
689 Объявляет — FFiBToken ResultToken(bResult);
690 Если (bResult)
692   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
693   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
695 Возвращает ResultToken
```

<a id="sym-1044261"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1402

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 700 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1402(bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 700–711

```
699 Захват лямбды — [this]
701 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
702 Объявляет — bool bResult = A && B.EvaluateAsBasicStringExpression(&ContextHelper);
704 Объявляет — FFiBToken ResultToken(bResult);
705 Если (bResult)
707   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
708   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
710 Возвращает ResultToken
```

<a id="sym-1044262"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1502

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 715 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1502(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — []
716 Возвращает A && B
```

<a id="sym-1044263"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1602

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 722 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1602(const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 722–731

```
721 Захват лямбды — []
723 Объявляет — bool bResult = A.bValue && B.bValue;
724 Объявляет — FFiBToken ResultToken(bResult);
725 Если (bResult)
727   Вызывает ResultToken.CombineToken(A)
728   Вызывает ResultToken.CombineToken(B)
730 Возвращает ResultToken
```

<a id="sym-1044264"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1702

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 734 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1702(const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 734–746

```
733 Захват лямбды — []
735 Объявляет — bool bResult = A.bValue && B;
736 Объявляет — FFiBToken ResultToken(bResult);
737 Если (bResult)
739   Вызывает ResultToken.CombineToken(A)
741 Если (B)
743   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
745 Возвращает ResultToken
```

<a id="sym-1044265"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1802

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 749 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1802(bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 749–761

```
748 Захват лямбды — []
750 Объявляет — bool bResult = A && B.bValue;
751 Объявляет — FFiBToken ResultToken(bResult);
752 Если (A)
754   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
756 Если (bResult)
758   Вызывает ResultToken.CombineToken(B)
760 Возвращает ResultToken
```

<a id="sym-1044266"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1902

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 764 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1902(const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 764–779

```
763 Захват лямбды — [this]
765 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
766 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
767 Объявляет — bool bResult = A.bValue && bBResult;
768 Объявляет — FFiBToken ResultToken(bResult);
769 Если (bResult)
771   Вызывает ResultToken.CombineToken(A)
773 Если (bBResult)
775   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
776   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
778 Возвращает ResultToken
```

<a id="sym-1044267"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1a02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 782 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anond600d2ee1a02(TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 782–797

```
781 Захват лямбды — [this]
783 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
784 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
785 Объявляет — bool bResult = bAResult && B.bValue;
786 Объявляет — FFiBToken ResultToken(bResult);
787 Если (bAResult)
789   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FImaginaryFiBData*>(InContext))
790   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
792 Если (bResult)
794   Вызывает ResultToken.CombineToken(B)
796 Возвращает ResultToken
```

<a id="sym-1044268"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 800 · function

```
void FFindInBlueprintExpressionEvaluator::ConstructExpressionParser()
```

AST · строки 800–825

```
802 Вызывает SetupGrammar()
803 Вызывает MapBasicJumps()
804 Вызывает MapOrBinaryJumps()
805 Вызывает MapAndBinaryJumps()
807 Объявляет — using namespace TextFilterExpressionParser;
809 Вызывает JumpTable.MapBinary<TextFilterExpressionParser::FFunction>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = false; if (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString())) { bResult = FunctionCallback->Execute(B.GetString()); } else { bResult = DefaultFunctionHandler.Execute(A.GetString(), B.GetString()); } FFiBToken Result(bResult, SearchInstance->LastFunctionResultMatchesSearchQuery); Result.MatchingSearchComponents = SearchInstance->LastFunctionMatchingSearchComponents; return Result; })
```

<a id="sym-1044269"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser::__anond600d2ee1b02

Source/Editor/Kismet/Private/FiBSearchInstance.cpp, строка 811 · function

```
FFindInBlueprintExpressionEvaluator::ConstructExpressionParser::__anond600d2ee1b02(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 811–824

```
810 Захват лямбды — [this]
812 Объявляет — bool bResult = false;
813 Если (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString()))
815   Записывает в bResult значение FunctionCallback->Execute(B.GetString())
817 Иначе
819   Записывает в bResult значение DefaultFunctionHandler.Execute(A.GetString(), B.GetString())
821 Объявляет — FFiBToken Result(bResult, SearchInstance->LastFunctionResultMatchesSearchQuery);
822 Записывает в Result.MatchingSearchComponents значение SearchInstance->LastFunctionMatchingSearchComponents
823 Возвращает Result
```

<a id="sym-1044270"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FTokenDefaultFunctionHandler,const FTextFilterString &,const FTextFilterString &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTokenDefaultFunctionHandler,const FTextFilterString &,const FTextFilterString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1044271"></a>

## FFindInBlueprintExpressionEvaluator::FFindInBlueprintExpressionEvaluator

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 26 · function

```
FFindInBlueprintExpressionEvaluator::FFindInBlueprintExpressionEvaluator(const ETextFilterExpressionEvaluatorMode InMode,FFiBSearchInstance * InSearchInstance)
```

AST · строки 26–31

```
27 Инициализирует — : FTextFilterExpressionEvaluator(InMode) , SearchInstance(InSearchInstance)
30 Вызывает ConstructExpressionParser()
```

<a id="sym-1044272"></a>

## FFindInBlueprintExpressionEvaluator::SetDefaultFunctionHandler

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 34 · function

```
void FFindInBlueprintExpressionEvaluator::SetDefaultFunctionHandler(FTokenDefaultFunctionHandler InFunctionHandler)
```

Выполняет присваивание DefaultFunctionHandler из InFunctionHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в DefaultFunctionHandler значение InFunctionHandler
```

<a id="sym-1044273"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 41 · prototype

```
void FFindInBlueprintExpressionEvaluator::ConstructExpressionParser()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044268)

Комментарий исходника

```
FTextFilterExpressionEvaluator Interface
```

<a id="sym-1044274"></a>

## FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 42 · prototype

```
bool FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044238)

<a id="sym-1044275"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 46 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapBasicJumps()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044239)

Комментарий исходника

```
Helper function to make a mapping of all basic jump operations
```

<a id="sym-1044276"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 49 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044248)

Комментарий исходника

```
Helper function to make a mapping of all "Or" binary jump operations
```

<a id="sym-1044277"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 52 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044258)

Комментарий исходника

```
Helper function to make a mapping of all "And" binary jump operations
```

<a id="sym-1044278"></a>

## FFiBSearchInstance::StartSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 73 · prototype

```
FSearchResult FFiBSearchInstance::StartSearchQuery(const FString & InSearchString,FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044229)

Комментарий исходника

```
Starts a search query given a string and an imaginary Blueprint

@param InSearchString				The string to search using
@param InImaginaryBlueprintRoot		The imaginary Blueprint to search through
@return								Search result shared pointer, can be used for display in the search results window
```

<a id="sym-1044279"></a>

## FFiBSearchInstance::MakeSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 81 · prototype

```
void FFiBSearchInstance::MakeSearchQuery(const FString & InSearchString,FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044230)

Комментарий исходника

```
Starts a search query given a string and an imaginary Blueprint

@param InSearchString				The string to search using
@param InImaginaryBlueprintRoot		The imaginary Blueprint to search through
```

<a id="sym-1044280"></a>

## FFiBSearchInstance::DoSearchQuery

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 90 · prototype

```
bool FFiBSearchInstance::DoSearchQuery(const FString & InSearchString,bool bInComplete=true)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044232)

Комментарий исходника

```
Runs a search query on any pending imaginary data

@param InSearchString		The string to search using
@param bInComplete			TRUE if a complete search of all child items should also be done, this should be FALSE when you only want to compare the string against the immediate items and not their children
@return						TRUE if the search was successful.
```

<a id="sym-1044281"></a>

## FFiBSearchInstance::BuildFunctionTargets

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 99 · prototype

```
void FFiBSearchInstance::BuildFunctionTargets(FImaginaryFiBDataSharedPtr InRootData,ESearchQueryFilter InSearchQueryFilter,TArray<FImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044234)

Комментарий исходника

```
Builds a list of imaginary items that can be targeted by a function

@param InRootData						Item to find the child imaginary data that can have be sub-searched for the function
@param InSearchQueryFilter				A filter to decide if the imaginary item is compatible with the function
@param OutTargetPendingSearchables		List of pending imaginary items that will be sub-searched, this gets filled out by the function
```

<a id="sym-1044282"></a>

## FFiBSearchInstance::BuildFunctionTargetsByName

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 108 · prototype

```
void FFiBSearchInstance::BuildFunctionTargetsByName(FImaginaryFiBDataSharedPtr InRootData,FString InTagName,TArray<FImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044235)

Комментарий исходника

```
Builds a list of imaginary items, using their names, that can be targeted by a function

@param InRootData						Item to find the child imaginary data that can have be sub-searched for the function
@param InTagName							The name of objects to find
@param OutTargetPendingSearchables		List of pending imaginary items that will be sub-searched, this gets filled out by the function
```

<a id="sym-1044283"></a>

## FFiBSearchInstance::OnFilterFunction

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 117 · prototype

```
bool FFiBSearchInstance::OnFilterFunction(const FTextFilterString & A,ESearchQueryFilter InSearchQueryFilter)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044236)

Комментарий исходника

```
Callback when a function is called by the evaluator

@param InParameterString		The parameter string to sub-search using
@param InSearchQueryFilter	Effectively this is the function being called, the filter is used to determine if the current item can have the function called on it and whether it's sub items can have it called on them
@return						TRUE if the function was successful at finding valid results
```

<a id="sym-1044284"></a>

## FFiBSearchInstance::OnFilterDefaultFunction

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 126 · prototype

```
bool FFiBSearchInstance::OnFilterDefaultFunction(const FTextFilterString & InFunctionName,const FTextFilterString & InFunctionParams)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044237)

Комментарий исходника

```
Callback when a default/generic function is called by the evaluator

@param InFunctionName		The function name to call, will query for sub-objects with this name to do a sub-search on
@param InFunctionParams		The parameter string to sub-search using
@return						TRUE if the function was successful at finding valid results
```

<a id="sym-1044285"></a>

## FFiBSearchInstance::CreateFilteredResultsListFromTree

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 129 · prototype

```
void FFiBSearchInstance::CreateFilteredResultsListFromTree(ESearchQueryFilter InSearchQueryFilter,TArray<FImaginaryFiBDataSharedPtr> & InOutValidSearchResults)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044233)

Комментарий исходника

```
Builds a list of search results in their imaginary data form, filtered by an object type
```

<a id="sym-1044286"></a>

## FFiBSearchInstance::GetSearchResults

Source/Editor/Kismet/Private/FiBSearchInstance.h, строка 132 · prototype

```
FSearchResult FFiBSearchInstance::GetSearchResults(FImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044231)

Комментарий исходника

```
Helper function to return search results given an imaginary Blueprint root
```

<a id="sym-1044287"></a>

## SPaletteItemFunctionFieldNotifyToggle::Construct

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 48 · function

```
void SPaletteItemFunctionFieldNotifyToggle::Construct(const FArguments & InArgs,TWeakPtr<FEdGraphSchemaAction> ActionPtrIn,TWeakPtr<FBlueprintEditor> InBlueprintEditor,UBlueprint * InBlueprint)
```

AST · строки 48–107

```
50 Записывает в ActionPtr значение ActionPtrIn
51 Записывает в BlueprintEditorPtr значение InBlueprintEditor
52 Записывает в BlueprintObjPtr значение InBlueprint
53 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtrIn.Pin();
54 Объявляет — TSharedPtr<SWidget> ChildContent;
55 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
57 Записывает в FieldNotifyOnIcon значение FAppStyle::GetBrush("Kismet.VariableList.FieldNotify")
58 Записывает в FieldNotifyOffIcon значение FAppStyle::GetBrush("Kismet.VariableList.NotFieldNotify")
60 Если (BlueprintEditorPtr.IsValid() && PaletteAction.IsValid())
62   Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId() && BlueprintObj)
64     Если (UFunction* Function = StaticCastSharedPtr<FEdGraphSchemaAction_K2Graph>(PaletteAction)->GetFunction())
66       Записывает в FunctionPtr значение Function
67       Если (UEdGraph* FunctionGraphPtr = StaticCastSharedPtr<FEdGraphSchemaAction_K2Graph>(PaletteAction)->EdGraph)
69         Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
70         Вызывает FunctionGraphPtr->GetNodesOfClass(EntryNodes)
71         Если (EntryNodes.Num())
73           Записывает в FunctionEntryNodePtr значение EntryNodes[0]
76         Объявляет — TArray<UK2Node_FunctionResult*> ResultNodes;
77         Вызывает FunctionGraphPtr->GetNodesOfClass(ResultNodes)
78         Если (ResultNodes.Num())
80           Записывает в FunctionResultNodePtr значение ResultNodes[0]
87 Операция — this->ChildSlot [ SNew(SBorder) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) .Visibility(FunctionEntryNodePtr.IsValid() && FunctionPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) .IsEnabled(this, &SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleEnabled) [ SNew(SCheckBox) .ToolTipText(this, &SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleToolTip) .OnCheckStateChanged(this, &SPaletteItemFunctionFieldNotifyToggle::OnFieldNotifyToggleFlipped) .IsChecked(this, &SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleState) .Style(FAppStyle::Get(), "TransparentCheckBox") [ SNew(SImage) .Image(this, &SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1044288"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleEnabled

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 109 · function

```
bool SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleEnabled() const
```

AST · строки 109–120

```
111 Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryNodePtr.Get();
112 Объявляет — UK2Node_FunctionResult* FunctionResult = FunctionResultNodePtr.Get();
113 Объявляет — UFunction* Function = FunctionPtr.Get();
115 Если (FunctionEntry != nullptr && FunctionResult != nullptr)
117   Возвращает Function != nullptr && IsConstFunction() && IsPureFunction() && FunctionEntry->GetAllPins().Num() == 1 && FunctionResult->GetAllPins().Num() == 2 ? true : false
119 Возвращает false
```

<a id="sym-1044289"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleState

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 122 · function

```
ECheckBoxState SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleState() const
```

AST · строки 122–149

```
124 Объявляет — UFunction* Function = FunctionPtr.Get();
125 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
126 Если (Function == nullptr || BlueprintObj == nullptr)
128   Возвращает ECheckBoxState::Undetermined
131 Объявляет — const FName FuncName = Function->GetFName();
133 Если (BlueprintObj && GetFieldNotifyToggleEnabled())
135   Если (!FuncName.IsNone())
137     Возвращает GetMetadataBlock()->HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
139   Иначе
139     Если (BlueprintObj->GeneratedClass && BlueprintObj->GeneratedClass->GetDefaultObject())
141       Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = BlueprintObj->GeneratedClass->GetDefaultObject();
142       Возвращает DefaultObject->GetFieldNotificationDescriptor().GetField(BlueprintObj->GeneratedClass, FuncName).IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
146 Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, FuncName)
147 Вызывает GetMetadataBlock()->RemoveMetaData(FBlueprintMetadata::MD_FieldNotify)
148 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1044290"></a>

## SPaletteItemFunctionFieldNotifyToggle::OnFieldNotifyToggleFlipped

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 151 · function

```
void SPaletteItemFunctionFieldNotifyToggle::OnFieldNotifyToggleFlipped(ECheckBoxState InNewState)
```

AST · строки 151–172

```
153 Объявляет — UFunction* Function = FunctionPtr.Get();
154 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
155 Если (!BlueprintEditorPtr.IsValid() || Function == nullptr || BlueprintObj == nullptr)
157   Завершает вызов без значения
160 Объявляет — FName FuncName = Function->GetFName();
161 Объявляет — const bool bFuncIsFieldNotify = InNewState == ECheckBoxState::Checked;
163 Если (bFuncIsFieldNotify)
165   Вызывает GetMetadataBlock()->SetMetaData(FBlueprintMetadata::MD_FieldNotify, FString())
167 Иначе
169   Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, FuncName)
170   Вызывает GetMetadataBlock()->RemoveMetaData(FBlueprintMetadata::MD_FieldNotify)
```

<a id="sym-1044291"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyIcon

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 174 · function

```
const FSlateBrush * SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyIcon() const
```

AST · строки 174–178

```
176 Возвращает GetFieldNotifyToggleState() == ECheckBoxState::Checked ? FieldNotifyOnIcon : FieldNotifyOffIcon
```

<a id="sym-1044292"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleToolTip

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 180 · function

```
FText SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleToolTip() const
```

AST · строки 180–184

```
182 Возвращает (GetFieldNotifyToggleState() != ECheckBoxState::Checked) ? LOCTEXT("Function_not_fieldnotify_Tooltip", "Function is not Field Notify. Enable this to broadcast changes in its value.") : LOCTEXT("Function_is_fieldnotify_Tooltip", "Function is Field Notify. Any changes to its value will be broadcasted to listeners.")
```

<a id="sym-1044293"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetMetadataBlock

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 186 · function

```
FKismetUserDeclaredFunctionMetadata * SPaletteItemFunctionFieldNotifyToggle::GetMetadataBlock() const
```

AST · строки 186–190

```
188 Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryNodePtr.Get();
189 Возвращает (FunctionEntry != nullptr) ? &(FunctionEntry->MetaData) : nullptr
```

<a id="sym-1044294"></a>

## SPaletteItemFunctionFieldNotifyToggle::IsConstFunction

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 192 · function

```
bool SPaletteItemFunctionFieldNotifyToggle::IsConstFunction() const
```

AST · строки 192–196

```
194 Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryNodePtr.Get();
195 Возвращает (FunctionEntry != nullptr) ? (FunctionEntry->GetFunctionFlags() & FUNC_Const) != 0 : false
```

<a id="sym-1044295"></a>

## SPaletteItemFunctionFieldNotifyToggle::IsPureFunction

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 198 · function

```
bool SPaletteItemFunctionFieldNotifyToggle::IsPureFunction() const
```

AST · строки 198–202

```
200 Объявляет — UK2Node_FunctionEntry* FunctionEntry = FunctionEntryNodePtr.Get();
201 Возвращает (FunctionEntry != nullptr) ? (FunctionEntry->GetFunctionFlags() & FUNC_BlueprintPure) != 0 : false
```

<a id="sym-1044296"></a>

## SPaletteItemVarFieldNotifyToggle::Construct

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 209 · function

```
void SPaletteItemVarFieldNotifyToggle::Construct(const FArguments & InArgs,TWeakPtr<FEdGraphSchemaAction> ActionPtrIn,TWeakPtr<FBlueprintEditor> InBlueprintEditor,UBlueprint * InBlueprint)
```

AST · строки 209–252

```
211 Записывает в ActionPtr значение ActionPtrIn
212 Записывает в BlueprintEditorPtr значение InBlueprintEditor
213 Записывает в BlueprintObjPtr значение InBlueprint
214 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtrIn.Pin();
215 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
217 Записывает в FieldNotifyOnIcon значение FAppStyle::GetBrush("Kismet.VariableList.FieldNotify")
218 Записывает в FieldNotifyOffIcon значение FAppStyle::GetBrush("Kismet.VariableList.NotFieldNotify")
219 Объявляет — bool bShouldHaveAFieldNotifyToggle = false;
220 Если (BlueprintEditorPtr.IsValid() && PaletteAction.IsValid())
222   Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() && BlueprintObj)
224     Объявляет — FProperty* VariableProp = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction)->GetProperty();
225     Объявляет — FObjectProperty* VariableObjProp = CastField<FObjectProperty>(VariableProp);
227     Объявляет — UStruct* VarSourceScope = (VariableProp ? CastChecked<UStruct>(VariableProp->GetOwner<UObject>()) : nullptr);
228     Объявляет — const bool bIsBlueprintVariable = (VarSourceScope == BlueprintObj->SkeletonGeneratedClass);
229     Записывает в bShouldHaveAFieldNotifyToggle значение bIsBlueprintVariable && VariableProp && FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VariableProp->GetFName()) != INDEX_NONE
233 Операция — this->ChildSlot [ SNew(SBorder) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) .IsEnabled(bShouldHaveAFieldNotifyToggle ? true : false) [ SNew(SCheckBox) .ToolTipText(this, &SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleToolTip) .OnCheckStateChanged(this, &SPaletteItemVarFieldNotifyToggle::OnFieldNotifyToggleFlipped) .IsChecked(this, &SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleState) .Style(FAppStyle::Get(), "TransparentCheckBox") [ SNew(SImage) .Image(this, &SPaletteItemVarFieldNotifyToggle::GetFieldNotifyIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1044297"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleState

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 254 · function

```
ECheckBoxState SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleState() const
```

AST · строки 254–278

```
256 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
257 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
258 Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() && BlueprintObj)
260   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> VarAction = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction);
261   Если (FProperty* VariableProperty = VarAction->GetProperty())
263     Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(BlueprintObj, VarAction->GetVariableName());
264     Если (VarIndex != INDEX_NONE)
266       Возвращает VariableProperty->HasMetaData(FBlueprintMetadata::MD_FieldNotify) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
268     Иначе
268       Если (BlueprintObj->GeneratedClass && BlueprintObj->GeneratedClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()) && BlueprintObj->GeneratedClass->GetDefaultObject())
270         Объявляет — TScriptInterface<INotifyFieldValueChanged> DefaultObject = BlueprintObj->GeneratedClass->GetDefaultObject();
271         Возвращает DefaultObject->GetFieldNotificationDescriptor().GetField(BlueprintObj->GeneratedClass, VarAction->GetVariableName()).IsValid() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
277 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1044298"></a>

## SPaletteItemVarFieldNotifyToggle::OnFieldNotifyToggleFlipped

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 280 · function

```
void SPaletteItemVarFieldNotifyToggle::OnFieldNotifyToggleFlipped(ECheckBoxState InNewState)
```

AST · строки 280–307

```
282 Если (!BlueprintEditorPtr.IsValid())
284   Завершает вызов без значения
287 Объявляет — UBlueprint* BlueprintObj = BlueprintObjPtr.Get();
288 Объявляет — TSharedPtr<FEdGraphSchemaAction> PaletteAction = ActionPtr.Pin();
289 Если (PaletteAction->GetTypeId() == FEdGraphSchemaAction_K2Var::StaticGetTypeId() && BlueprintObj)
291   Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Var> VarAction = StaticCastSharedPtr<FEdGraphSchemaAction_K2Var>(PaletteAction);
292   Объявляет — const bool bVariableIsFieldNotify = InNewState == ECheckBoxState::Checked;
294   Объявляет — bool IsLocalVariable = VarAction->GetProperty() && (VarAction->GetProperty()->GetOwner<UFunction>() != NULL);
295   Вызывает ensure(!IsLocalVariable)
297   Если (bVariableIsFieldNotify)
299     Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(BlueprintObj, VarAction->GetVariableName(), NULL, FBlueprintMetadata::MD_FieldNotify, TEXT(""))
301   Иначе
303     Вызывает FBlueprintEditorUtils::RemoveFieldNotifyFromAllMetadata(BlueprintObj, VarAction->GetVariableName())
304     Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(BlueprintObj, VarAction->GetVariableName(), NULL, FBlueprintMetadata::MD_FieldNotify)
```

<a id="sym-1044299"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyIcon

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 309 · function

```
const FSlateBrush * SPaletteItemVarFieldNotifyToggle::GetFieldNotifyIcon() const
```

AST · строки 309–313

```
311 Возвращает GetFieldNotifyToggleState() == ECheckBoxState::Checked ? FieldNotifyOnIcon : FieldNotifyOffIcon
```

<a id="sym-1044300"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleToolTip

Source/Editor/Kismet/Private/FieldNotifyToggle.cpp, строка 315 · function

```
FText SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleToolTip() const
```

AST · строки 315–320

```
317 Возвращает (GetFieldNotifyToggleState() != ECheckBoxState::Checked) ? LOCTEXT("Variable_not_fieldnotify_Tooltip", "Variable is not Field Notify. Enable this to broadcast changes in its value.") : LOCTEXT("Variable_is_fieldnotify_Tooltip", "Variable is Field Notify. Any changes to its value will be broadcasted to listeners.")
```

<a id="sym-1044301"></a>

## SPaletteItemFunctionFieldNotifyToggle::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 24 · function

```
SPaletteItemFunctionFieldNotifyToggle::SLATE_BEGIN_ARGS(SPaletteItemFunctionFieldNotifyToggle)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1044302"></a>

## SPaletteItemFunctionFieldNotifyToggle::SLATE_END_ARGS

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 25 · prototype

```
SPaletteItemFunctionFieldNotifyToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1044303"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleEnabled

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 37 · prototype

```
bool SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleEnabled() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044288)

<a id="sym-1044304"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleState

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 38 · prototype

```
ECheckBoxState SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleState() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044289)

<a id="sym-1044305"></a>

## SPaletteItemFunctionFieldNotifyToggle::OnFieldNotifyToggleFlipped

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 39 · prototype

```
void SPaletteItemFunctionFieldNotifyToggle::OnFieldNotifyToggleFlipped(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044290)

<a id="sym-1044306"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyIcon

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 40 · prototype

```
const FSlateBrush * SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044291)

<a id="sym-1044307"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleToolTip

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 41 · prototype

```
FText SPaletteItemFunctionFieldNotifyToggle::GetFieldNotifyToggleToolTip() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044292)

<a id="sym-1044308"></a>

## SPaletteItemFunctionFieldNotifyToggle::GetMetadataBlock

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 43 · prototype

```
FKismetUserDeclaredFunctionMetadata * SPaletteItemFunctionFieldNotifyToggle::GetMetadataBlock() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044293)

<a id="sym-1044309"></a>

## SPaletteItemFunctionFieldNotifyToggle::IsConstFunction

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 44 · prototype

```
bool SPaletteItemFunctionFieldNotifyToggle::IsConstFunction() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044294)

<a id="sym-1044310"></a>

## SPaletteItemFunctionFieldNotifyToggle::IsPureFunction

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 45 · prototype

```
bool SPaletteItemFunctionFieldNotifyToggle::IsPureFunction() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044295)

<a id="sym-1044311"></a>

## SPaletteItemVarFieldNotifyToggle::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 81 · function

```
SPaletteItemVarFieldNotifyToggle::SLATE_BEGIN_ARGS(SPaletteItemVarFieldNotifyToggle)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1044312"></a>

## SPaletteItemVarFieldNotifyToggle::SLATE_END_ARGS

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 82 · prototype

```
SPaletteItemVarFieldNotifyToggle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1044313"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleState

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 95 · prototype

```
ECheckBoxState SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleState() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044297)

<a id="sym-1044314"></a>

## SPaletteItemVarFieldNotifyToggle::OnFieldNotifyToggleFlipped

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 96 · prototype

```
void SPaletteItemVarFieldNotifyToggle::OnFieldNotifyToggleFlipped(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044298)

<a id="sym-1044315"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyIcon

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 97 · prototype

```
const FSlateBrush * SPaletteItemVarFieldNotifyToggle::GetFieldNotifyIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044299)

<a id="sym-1044316"></a>

## SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleToolTip

Source/Editor/Kismet/Private/FieldNotifyToggle.h, строка 98 · prototype

```
FText SPaletteItemVarFieldNotifyToggle::GetFieldNotifyToggleToolTip() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044300)

<a id="sym-1044317"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 62 · prototype

```
DEFINE_LOG_CATEGORY(LogFindInBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1044318"></a>

## CSV_DEFINE_CATEGORY

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 63 · prototype

```
CSV_DEFINE_CATEGORY(FindInBlueprint,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1044319"></a>

## GetAssetObject

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 125 · function

```
UObject * GetAssetObject(UObject * InObject)
```

AST · строки 125–133

```
127 Объявляет — UObject* AssetObject = InObject;
128 Цикл с условием — while (AssetObject && !AssetObject->GetOuter()->IsA<UPackage>())
130   Записывает в AssetObject значение AssetObject->GetOuter()
132 Возвращает AssetObject
```

<a id="sym-1044320"></a>

## FSearchDataVersionInfo::Current

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 137 · function

```
FSearchDataVersionInfo FSearchDataVersionInfo::Current()
```

AST · строки 137–144

```
139 Возвращает { .FiBDataVersion = EFiBVersion::FIB_VER_LATEST, .CustomVersions = FCurrentCustomVersions::GetAll() }
```

<a id="sym-1044321"></a>

## FStreamSearch::FStreamSearch

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 149 · function

```
FStreamSearch::FStreamSearch(const FString & InSearchValue,const FStreamSearchOptions & InSearchOptions)
```

AST · строки 149–162

```
150 Инициализирует — : SearchValue(InSearchValue) , SearchOptions(InSearchOptions) , BlueprintCountBelowVersion(0) , bThreadCompleted(false) , StopTaskCounter(0)
157 Объявляет — static int32 GlobalSearchCounter = 0;
158 Записывает в SearchId значение GlobalSearchCounter++
161 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create( this, *FString::Printf(TEXT("FStreamSearch_%d"), SearchId), 0, TPri_BelowNormal ))
```

<a id="sym-1044322"></a>

## FStreamSearch::Init

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 164 · function

```
bool FStreamSearch::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–167

```
166 Возвращает true
```

<a id="sym-1044323"></a>

## FStreamSearch::Run

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 169 · function

```
uint32 FStreamSearch::Run()
```

AST · строки 169–223

```
171 Объявляет — const double StartTime = FPlatformTime::Seconds();
172 Вызывает CSV_EVENT(FindInBlueprint, TEXT("FStreamSearch_%d START"), SearchId)
174 Вызывает FFindInBlueprintSearchManager::Get().BeginSearchQuery(this)
176 Объявляет — TFunction<void(const FSearchResult&)> OnResultReady = [this](const FSearchResult& Result) { FScopeLock ScopeLock(&SearchCriticalSection); ItemsFound.Add(Result); };
182 Объявляет — FSearchData QueryResult;
183 Цикл с условием — while (FFindInBlueprintSearchManager::Get().ContinueSearchQuery(this, QueryResult))
185   Если (QueryResult.ImaginaryBlueprint.IsValid())
188     Если (QueryResult.VersionInfo.FiBDataVersion < SearchOptions.MinimiumVersionRequirement)
190       Операция — ++BlueprintCountBelowVersion
193     Объявляет — TSharedPtr< FFiBSearchInstance > SearchInstance(new FFiBSearchInstance);
194     Объявляет — FSearchResult SearchResult;
195     Если (SearchOptions.ImaginaryDataFilter != ESearchQueryFilter::AllFilter)
197       Вызывает SearchInstance->MakeSearchQuery(*SearchValue, QueryResult.ImaginaryBlueprint)
198       Вызывает SearchInstance->CreateFilteredResultsListFromTree(SearchOptions.ImaginaryDataFilter, FilteredImaginaryResults)
199       Записывает в SearchResult значение SearchInstance->GetSearchResults(QueryResult.ImaginaryBlueprint)
201     Иначе
203       Записывает в SearchResult значение SearchInstance->StartSearchQuery(*SearchValue, QueryResult.ImaginaryBlueprint)
207     Если (SearchResult.IsValid() && SearchResult->Children.Num() != 0)
209       Вызывает OnResultReady(SearchResult)
215 Вызывает FFindInBlueprintSearchManager::Get().EnsureSearchQueryEnds(this)
217 Записывает в bThreadCompleted значение true
219 Вызывает CSV_EVENT(FindInBlueprint, TEXT("FStreamSearch_%d END"), SearchId)
220 Вызывает UE_LOGF(LogFindInBlueprint, Log, "Search completed in %0.2f seconds.", FPlatformTime::Seconds() - StartTime)
222 Возвращает 0
```

<a id="sym-1044324"></a>

## FStreamSearch::Run::__anon335d7d7a0102

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 176 · function

```
FStreamSearch::Run::__anon335d7d7a0102(const FSearchResult& Result)
```

Лямбда AST · строки 176–179

```
176 Захват лямбды — [this]
177 Объявляет — FScopeLock ScopeLock(&SearchCriticalSection);
178 Вызывает ItemsFound.Add(Result)
```

<a id="sym-1044325"></a>

## FStreamSearch::Stop

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 225 · function

```
void FStreamSearch::Stop()
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает StopTaskCounter.Increment()
```

<a id="sym-1044326"></a>

## FStreamSearch::Exit

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 230 · function

```
void FStreamSearch::Exit()
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-1044327"></a>

## FStreamSearch::EnsureCompletion

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 235 · function

```
void FStreamSearch::EnsureCompletion()
```

AST · строки 235–258

```
238 Объявляет — FScopeLock CritSectionLock(&SearchCriticalSection);
239 Вызывает ItemsFound.Empty()
243 Вызывает Stop()
246 Цикл с условием — while (!IsComplete())
250   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(FTaskGraphInterface::Get().GetCurrentThreadIfKnown())
253   Вызывает FPlatformProcess::Sleep(0.1f)
257 Вызывает Thread->WaitForCompletion()
```

<a id="sym-1044328"></a>

## FStreamSearch::IsComplete

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 260 · function

```
bool FStreamSearch::IsComplete() const
```

AST · строки 260–263

```
262 Возвращает bThreadCompleted
```

<a id="sym-1044329"></a>

## FStreamSearch::WasStopped

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 265 · function

```
bool FStreamSearch::WasStopped() const
```

AST · строки 265–268

```
267 Возвращает StopTaskCounter.GetValue() > 0
```

<a id="sym-1044330"></a>

## FStreamSearch::GetFilteredItems

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 270 · function

```
void FStreamSearch::GetFilteredItems(TArray<FSearchResult> & OutItemsFound)
```

AST · строки 270–275

```
272 Объявляет — FScopeLock ScopeLock(&SearchCriticalSection);
273 Вызывает OutItemsFound.Append(ItemsFound)
274 Вызывает ItemsFound.Empty()
```

<a id="sym-1044331"></a>

## FStreamSearch::GetPercentComplete

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 277 · function

```
float FStreamSearch::GetPercentComplete() const
```

AST · строки 277–280

```
279 Возвращает FFindInBlueprintSearchManager::Get().GetPercentComplete(this)
```

<a id="sym-1044332"></a>

## FStreamSearch::GetFilteredImaginaryResults

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 282 · function

```
void FStreamSearch::GetFilteredImaginaryResults(TArray<FImaginaryFiBDataSharedPtr> & OutFilteredImaginaryResults)
```

AST · строки 282–285

```
284 Записывает в OutFilteredImaginaryResults значение MoveTemp(FilteredImaginaryResults)
```

<a id="sym-1044333"></a>

## FTemporarilyUseFriendlyNodeTitles::FTemporarilyUseFriendlyNodeTitles

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 290 · function

```
FTemporarilyUseFriendlyNodeTitles::FTemporarilyUseFriendlyNodeTitles()
```

AST · строки 290–299

```
292 Объявляет — UEditorStyleSettings* EditorSettings = GetMutableDefault<UEditorStyleSettings>();
295 Записывает в bCacheShowFriendlyNames значение EditorSettings->bShowFriendlyNames
297 Записывает в EditorSettings->bShowFriendlyNames значение true
298 Вызывает ForceVisualizationCacheClear()
```

<a id="sym-1044334"></a>

## FTemporarilyUseFriendlyNodeTitles::~FTemporarilyUseFriendlyNodeTitles

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 301 · function

```
FTemporarilyUseFriendlyNodeTitles::~FTemporarilyUseFriendlyNodeTitles()
```

AST · строки 301–306

```
303 Объявляет — UEditorStyleSettings* EditorSettings = GetMutableDefault<UEditorStyleSettings>();
304 Записывает в EditorSettings->bShowFriendlyNames значение bCacheShowFriendlyNames
305 Вызывает ForceVisualizationCacheClear()
```

<a id="sym-1044335"></a>

## FTemporarilyUseFriendlyNodeTitles::ForceVisualizationCacheClear

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 309 · function

```
void FTemporarilyUseFriendlyNodeTitles::ForceVisualizationCacheClear()
```

AST · строки 309–320

```
312 Если (!bCacheShowFriendlyNames)
315   Цикл — for ( TObjectIterator<UEdGraphSchema> SchemaIt(RF_NoFlags); SchemaIt; ++SchemaIt)
317     Вызывает SchemaIt->ForceVisualizationCacheClear()
```

<a id="sym-1044336"></a>

## FiBSerializationHelpers::Serialize

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 339 · function

```
const FString FiBSerializationHelpers::Serialize(Type & InValue,bool bInIncludeSize)
```

AST · строки 339–359

```
341 Объявляет — TArray<uint8> SerializedData;
342 Объявляет — FMemoryWriter Ar(SerializedData);
344 Операция — Ar << InValue
345 Вызывает Ar.Close()
346 Объявляет — FString Result = BytesToString(SerializedData.GetData(), SerializedData.Num());
349 Если (bInIncludeSize)
351   Вызывает SerializedData.Empty()
352   Объявляет — FMemoryWriter ArWithLength(SerializedData);
353   Объявляет — int32 Length = Result.Len();
354   Операция — ArWithLength << Length
356   Записывает в Result значение BytesToString(SerializedData.GetData(), SerializedData.Num()) + Result
358 Возвращает Result
```

<a id="sym-1044337"></a>

## FiBSerializationHelpers::DecodeFromStream

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 362 · function

```
void FiBSerializationHelpers::DecodeFromStream(FBufferReader & InStream,int32 InBytes,TArray<uint8> & OutDerivedData)
```

AST · строки 362–374

```
365 Объявляет — FString SizeOfDataAsHex;
366 Вызывает SizeOfDataAsHex.GetCharArray().AddUninitialized(InBytes + 1)
367 Записывает в SizeOfDataAsHex.GetCharArray()[InBytes] значение TEXT('\0')
368 Вызывает InStream.Serialize((char*)SizeOfDataAsHex.GetCharArray().GetData(), sizeof(TCHAR) * InBytes)
371 Вызывает OutDerivedData.Empty()
372 Вызывает OutDerivedData.AddUninitialized(InBytes)
373 Вызывает StringToBytes(SizeOfDataAsHex, OutDerivedData.GetData(), InBytes)
```

<a id="sym-1044338"></a>

## FiBSerializationHelpers::Deserialize

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 378 · function

```
Type FiBSerializationHelpers::Deserialize(FBufferReader & InStream)
```

AST · строки 378–389

```
380 Объявляет — TArray<uint8> DerivedData;
381 Вызывает DecodeFromStream(InStream, sizeof(Type), DerivedData)
383 Объявляет — FMemoryReader SizeOfDataAr(DerivedData);
384 Вызывает SizeOfDataAr.SetCustomVersions(InStream.GetCustomVersions())
386 Объявляет — Type ReturnValue;
387 Операция — SizeOfDataAr << ReturnValue
388 Возвращает ReturnValue
```

<a id="sym-1044339"></a>

## FiBSerializationHelpers::Deserialize

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 393 · function

```
Type FiBSerializationHelpers::Deserialize(FBufferReader & InStream,int32 InBytes)
```

AST · строки 393–404

```
395 Объявляет — TArray<uint8> DerivedData;
396 Вызывает DecodeFromStream(InStream, InBytes, DerivedData)
398 Объявляет — FMemoryReader SizeOfDataAr(DerivedData);
399 Вызывает SizeOfDataAr.SetCustomVersions(InStream.GetCustomVersions())
401 Объявляет — Type ReturnValue;
402 Операция — SizeOfDataAr << ReturnValue
403 Возвращает ReturnValue
```

<a id="sym-1044340"></a>

## FiBSerializationHelpers::ValidateSearchDataVersionInfo

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 407 · function

```
bool FiBSerializationHelpers::ValidateSearchDataVersionInfo(const FSearchDataVersionInfo & InVersionInfo)
```

AST · строки 407–410

```
409 Возвращает InVersionInfo.FiBDataVersion != EFiBVersion::FIB_VER_NONE && InVersionInfo.CustomVersions.GetAllVersions().Num() > 0
```

<a id="sym-1044341"></a>

## FiBSerializationHelpers::ValidateSearchDataVersionInfo

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 413 · function

```
bool FiBSerializationHelpers::ValidateSearchDataVersionInfo(const FString & InAssetPath,const FString & InFiBData,FSearchDataVersionInfo & InOutVersionInfo)
```

AST · строки 413–453

```
415 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, ValidateSearchDataVersionInfo)
417 Если (InOutVersionInfo.FiBDataVersion == EFiBVersion::FIB_VER_NONE)
420   Объявляет — const int32 FiBDataLength = InFiBData.Len();
421   Если (ensureMsgf(FiBDataLength > 0, TEXT("Versioned search data was zero length!")))
423     Объявляет — FBufferReader ReaderStream((void*)*InFiBData, FiBDataLength * sizeof(TCHAR), false);
424     Записывает в InOutVersionInfo.FiBDataVersion значение FiBSerializationHelpers::Deserialize<int32>(ReaderStream)
428 Если (InOutVersionInfo.CustomVersions.GetAllVersions().Num() == 0)
431   Объявляет — FString PackageFilename;
432   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
433   Если (ensureMsgf(FPackageName::DoesPackageExist(PackageName, &PackageFilename), TEXT("FiB: Failed to map package to filename.")))
436     Объявляет — FArchive* PackageFile = IFileManager::Get().CreateFileReader(*PackageFilename);
437     Если (ensureMsgf(PackageFile != nullptr, TEXT("FiB: Unable to open package to read file summary.")))
440       Объявляет — FPackageFileSummary PackageFileSummary;
441       Операция — *PackageFile << PackageFileSummary
444       Операция — delete PackageFile
447       Записывает в InOutVersionInfo.CustomVersions значение PackageFileSummary.GetCustomVersionContainer()
452 Возвращает ValidateSearchDataVersionInfo(InOutVersionInfo)
```

<a id="sym-1044342"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::TFindInBlueprintJsonStringWriter

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 476 · function

```
BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::TFindInBlueprintJsonStringWriter(FString * const InOutString,int32 InFormatVersion)
```

AST · строки 476–480

```
477 Инициализирует — : TJsonStringWriter<PrintPolicy>(InOutString, 0) , CachedFormatVersion(InFormatVersion)
479 Пустое тело функции.
```

<a id="sym-1044343"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::GetFormatVersion

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 484 · function

```
const int32 & BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::GetFormatVersion() const
```

Границы Ctags · строки 484–487

```
486 Возвращает CachedFormatVersion
```

<a id="sym-1044344"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteObjectStart

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 489 · function

```
void BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteObjectStart(const FText & Identifier)
```

AST · строки 489–500

```
491 Вызывает check( this->Stack.Top() == EJson::Object )
492 Вызывает WriteIdentifier( Identifier )
494 Вызывает PrintPolicy::WriteLineTerminator(this->Stream)
495 Вызывает PrintPolicy::WriteTabs(this->Stream, this->IndentLevel)
496 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR('{'))
497 Операция — ++(this->IndentLevel)
498 Вызывает this->Stack.Push( EJson::Object )
499 Записывает в this->PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-1044345"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteArrayStart

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 502 · function

```
void BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteArrayStart(const FText & Identifier)
```

AST · строки 502–512

```
504 Вызывает check( this->Stack.Top() == EJson::Object )
505 Вызывает WriteIdentifier( Identifier )
507 Вызывает PrintPolicy::WriteSpace( this->Stream )
508 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR('['))
509 Операция — ++(this->IndentLevel)
510 Вызывает this->Stack.Push( EJson::Array )
511 Записывает в this->PreviousTokenWritten значение EJsonToken::SquareOpen
```

<a id="sym-1044346"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteValueOnly

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 516 · function

```
EJsonToken BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteValueOnly(const FText & Value)
```

AST · строки 516–520

```
518 Вызывает WriteTextValue(Value)
519 Возвращает EJsonToken::String
```

<a id="sym-1044347"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteValue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 523 · function

```
void BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteValue(const FText & Identifier,FValue Value)
```

AST · строки 523–530

```
525 Вызывает check( this->Stack.Top() == EJson::Object )
526 Вызывает WriteIdentifier( Identifier )
528 Вызывает PrintPolicy::WriteSpace(this->Stream)
529 Записывает в this->PreviousTokenWritten значение this->WriteValueOnly( Value )
```

<a id="sym-1044348"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteTextValue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 533 · function

```
void BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteTextValue(const FText & Text)
```

AST · строки 533–536

```
535 Вызывает TJsonStringWriter<PrintPolicy>::WriteStringValue(Text.ToString())
```

<a id="sym-1044349"></a>

## BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteIdentifier

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 538 · function

```
void BlueprintSearchMetaDataHelpers::TFindInBlueprintJsonStringWriter::WriteIdentifier(const FText & Identifier)
```

AST · строки 538–547

```
540 Вызывает this->WriteCommaIfNeeded()
541 Вызывает PrintPolicy::WriteLineTerminator(this->Stream)
543 Вызывает PrintPolicy::WriteTabs(this->Stream, this->IndentLevel)
545 Вызывает WriteTextValue( Identifier )
546 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR(':'))
```

<a id="sym-1044350"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FFindInBlueprintJsonWriter

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 562 · function

```
BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FFindInBlueprintJsonWriter(FString * const InOutString,int32 InFormatVersion)
```

AST · строки 562–566

```
563 Инициализирует — :TFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>(InOutString, InFormatVersion) ,JsonOutput(InOutString)
565 Пустое тело функции.
```

<a id="sym-1044351"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::Close

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 568 · function

```
bool BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::Close()
```

AST · строки 568–580

```
571 Объявляет — bool bResult = TFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::Close();
574 Объявляет — int32 DataVersion = GetFormatVersion();
575 Записывает в *JsonOutput значение FiBSerializationHelpers::Serialize(DataVersion, false) + FiBSerializationHelpers::Serialize(LookupTable, true) + MoveTemp(*JsonOutput)
579 Возвращает bResult
```

<a id="sym-1044352"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteStringValue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 583 · function

```
void BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteStringValue(const FString & String)
```

AST · строки 583–587

```
586 Вызывает WriteTextValue(FText::FromString(String))
```

<a id="sym-1044353"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteStringValue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 589 · function

```
void BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteStringValue(FStringView String)
```

AST · строки 589–593

```
592 Вызывает WriteTextValue(FText::FromStringView(String))
```

<a id="sym-1044354"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteTextValue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 595 · function

```
void BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::WriteTextValue(const FText & Text)
```

AST · строки 595–612

```
598 Если (int32* TableLookupValuePtr = ReverseLookupTable.Find(Text))
600   Вызывает TFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::WriteStringValue(FString::FromInt(*TableLookupValuePtr))
602 Иначе
605   Объявляет — int32 TableLookupValue = LookupTable.Num();
607   Вызывает LookupTable.Add(TableLookupValue, Text)
608   Вызывает ReverseLookupTable.Add(Text, TableLookupValue)
610   Вызывает TFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::WriteStringValue(FString::FromInt(TableLookupValue))
```

<a id="sym-1044355"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetSourceString

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 625 · function

```
const FString & BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetSourceString(const FText & InText)
```

Границы Ctags · строки 625–630

```
627 Объявляет — const FString* SourceString = FTextInspector::GetSourceString(InText);
628 Вызывает check(SourceString)
629 Возвращает *SourceString
```

<a id="sym-1044356"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetSetKey

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 631 · function

```
const FText & BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetSetKey(const TPair<FText,int32> & Element)
```

Границы Ctags · строки 631–634

```
633 Возвращает Element.Key
```

<a id="sym-1044357"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::Matches

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 635 · function

```
bool BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::Matches(const FText & A,const FText & B)
```

AST · строки 635–638

```
637 Возвращает GetSourceString(A).Equals(GetSourceString(B), ESearchCase::CaseSensitive)
```

<a id="sym-1044358"></a>

## BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetKeyHash

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 639 · function

```
uint32 BlueprintSearchMetaDataHelpers::FFindInBlueprintJsonWriter::FTextKeyMapFuncs::GetKeyHash(const FText & Key)
```

AST · строки 639–642

```
641 Возвращает FLocKey::ProduceHash(GetSourceString(Key))
```

<a id="sym-1044359"></a>

## BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 653 · function

```
bool BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable(TSharedPtr<FJsonValue> InJsonValue,const FBPVariableDescription & InVariableDescription)
```

AST · строки 653–723

```
662 Объявляет — bool bValidPropertyValue = true;
663 Если (InJsonValue->Type == EJson::Boolean || InJsonValue->Type == EJson::None || InJsonValue->Type == EJson::Null)
665   Записывает в bValidPropertyValue значение false
667 Иначе
667   Если (InJsonValue->Type == EJson::String)
669     Объявляет — FString temp = InJsonValue->AsString();
670     Если (InJsonValue->AsString().IsEmpty())
672       Записывает в bValidPropertyValue значение false
675   Иначе
675     Если (InJsonValue->Type == EJson::Number)
677       Если (InJsonValue->AsNumber() == 0.0)
679         Записывает в bValidPropertyValue значение false
682     Иначе
682       Если (InJsonValue->Type == EJson::Array)
684         Объявляет — const TArray<TSharedPtr<FJsonValue>>& JsonArray = InJsonValue->AsArray();
685         Если (JsonArray.Num() > 0)
689           Если (JsonArray[0]->Type != EJson::Array && JsonArray[0]->Type != EJson::String && JsonArray[0]->Type != EJson::Number && JsonArray[0]->Type != EJson::Object)
691             Записывает в bValidPropertyValue значение false
695       Иначе
695         Если (InJsonValue->Type == EJson::Object)
698           Записывает в bValidPropertyValue значение false
701           Объявляет — const TSharedPtr<FJsonObject>& JsonObject = InJsonValue->AsObject();
702           Цикл — for(TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::TIterator Iter = JsonObject->Values.CreateIterator(); Iter; ++Iter)
706             Объявляет — const bool bIsMapVariable = InVariableDescription.VarType.ContainerType == EPinContainerType::Map;
709             Если (!bIsMapVariable && !CheckIfJsonValueIsSearchable(Iter->Value, InVariableDescription))
712               Вызывает Iter.RemoveCurrent()
714             Иначе
716               Записывает в bValidPropertyValue значение true
722 Возвращает bValidPropertyValue
```

<a id="sym-1044360"></a>

## BlueprintSearchMetaDataHelpers::SavePinTypeToJson

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 732 · function

```
void BlueprintSearchMetaDataHelpers::SavePinTypeToJson(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const FEdGraphPinType & InPinType)
```

AST · строки 732–753

```
736 Если (!InPinType.PinCategory.IsNone())
738   Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_PinCategory, InPinType.PinCategory.ToString())
741 Если (!InPinType.PinSubCategory.IsNone())
743   Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_PinSubCategory, InPinType.PinSubCategory.ToString())
746 Если (InPinType.PinSubCategoryObject.IsValid())
749   Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_ObjectClass, FText::FromString(InPinType.PinSubCategoryObject->GetPathName()))
751 Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_IsArray, InPinType.IsArray())
752 Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_IsReference, InPinType.bIsReference)
```

<a id="sym-1044361"></a>

## BlueprintSearchMetaDataHelpers::SaveVariableDescriptionToJson

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 763 · function

```
void BlueprintSearchMetaDataHelpers::SaveVariableDescriptionToJson(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint,const FBPVariableDescription & InVariableDescription)
```

AST · строки 763–799

```
765 Объявляет — FEdGraphPinType VariableType = InVariableDescription.VarType;
767 Вызывает InWriter->WriteObjectStart()
769 Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Name, InVariableDescription.FriendlyName)
772 Объявляет — FString TooltipResult;
774 Если (InVariableDescription.HasMetaData(FBlueprintMetadata::MD_Tooltip))
776   Записывает в TooltipResult значение InVariableDescription.GetMetaData(FBlueprintMetadata::MD_Tooltip)
778 Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Tooltip, TooltipResult)
781 Вызывает SavePinTypeToJson(InWriter, VariableType)
784 Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(InBlueprint->GeneratedClass, InVariableDescription.VarName);
785 Если (VariableProperty)
787   Объявляет — const uint8* PropData = VariableProperty->ContainerPtrToValuePtr<uint8>(InBlueprint->GeneratedClass->GetDefaultObject());
788   Объявляет — auto JsonValue = FJsonObjectConverter::UPropertyToJsonValue(VariableProperty, PropData, 0, 0);
791   Если (BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable(JsonValue, InVariableDescription))
793     Объявляет — TSharedRef< FJsonValue > JsonValueAsSharedRef = JsonValue.ToSharedRef();
794     Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, FFindInBlueprintSearchTags::FiB_DefaultValue.ToString(), InWriter, false )
798 Вызывает InWriter->WriteObjectEnd()
```

<a id="sym-1044362"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchableProperties

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 818 · prototype

```
void BlueprintSearchMetaDataHelpers::GatherSearchableProperties(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType=SEARCHABLE_AS_DESIRED)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044364)

Комментарий исходника

```
Gathers all searchable properties in a UObject and writes them out to Json

@param InWriter				Json writer
@param InValue				Value of the Object to serialize
@param InStruct				Struct or class that represent the UObject's layout
@param InSearchableType		Informs the system how it should examine the properties to determine if they are searchable. All sub-properties of searchable properties are automatically gathered unless marked as not being searchable
```

<a id="sym-1044363"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchablesFromProperty

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 829 · function

```
void BlueprintSearchMetaDataHelpers::GatherSearchablesFromProperty(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,FProperty * InProperty,const void * InValue,UStruct * InStruct)
```

AST · строки 829–881

```
831 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
833   Объявляет — FScriptArrayHelper Helper(ArrayProperty, InValue);
834   Вызывает InWriter->WriteArrayStart(FText::FromString(InProperty->GetName()))
835   Цикл — for (int32 i=0, n=Helper.Num(); i<n; ++i)
837     Вызывает GatherSearchablesFromProperty(InWriter, ArrayProperty->Inner, Helper.GetRawPtr(i), InStruct)
839   Вызывает InWriter->WriteArrayEnd()
841 Иначе
841   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
843     Если (!InProperty->HasMetaData(*FFiBMD::FiBSearchableMD) || InProperty->GetBoolMetaData(*FFiBMD::FiBSearchableMD))
845       Вызывает GatherSearchableProperties(InWriter, InValue, StructProperty->Struct, SEARCHABLE_FULL)
848   Иначе
848     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
850       Объявляет — UObject* SubObject = ObjectProperty->GetObjectPropertyValue(InValue);
851       Если (SubObject)
854         Объявляет — EGatherSearchableType searchType = SEARCHABLE_SHALLOW;
857         Если (InProperty->HasMetaData(*FFiBMD::FiBSearchableMD))
860           Объявляет — bool bSearchable = InProperty->GetBoolMetaData(*FFiBMD::FiBSearchableMD);
861           Если (bSearchable)
863             Вызывает GatherSearchableProperties(InWriter, SubObject, SubObject->GetClass(), SEARCHABLE_FULL)
866         Иначе
869           Объявляет — TSharedPtr<FJsonValue> JsonValue;
870           Записывает в JsonValue значение FJsonObjectConverter::UPropertyToJsonValue(InProperty, InValue, 0, 0)
871           Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, InProperty->GetName(), InWriter, false)
875     Иначе
877       Объявляет — TSharedPtr<FJsonValue> JsonValue;
878       Записывает в JsonValue значение FJsonObjectConverter::UPropertyToJsonValue(InProperty, InValue, 0, 0)
879       Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, InProperty->GetName(), InWriter, false)
```

<a id="sym-1044364"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchableProperties

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 884 · function

```
void BlueprintSearchMetaDataHelpers::GatherSearchableProperties(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType)
```

AST · строки 884–938

```
886 Если (InValue)
888   Объявляет — TArray<FSearchableProperty>* SearchablePropertyData = InWriter->CachedPropertyMapping.Find(InStruct);
889   Вызывает check(SearchablePropertyData)
891   Перебор — for (FSearchableProperty& SearchableProperty : *SearchablePropertyData)
893     Объявляет — FProperty* Property = SearchableProperty.TargetProperty;
894     Объявляет — bool bIsSearchableMD = SearchableProperty.bIsSearchableMD;
895     Объявляет — bool bIsShallowSearchableMD = SearchableProperty.bIsShallowSearchableMD;
897     Объявляет — bool bIsMarkedNotSearchableMD = SearchableProperty.bIsMarkedNotSearchableMD;
899     Объявляет — const bool bShouldGatherSearchableProperty = (InSearchableType != SEARCHABLE_AS_DESIRED && !bIsMarkedNotSearchableMD) || bIsShallowSearchableMD || bIsSearchableMD;
901     Если (bShouldGatherSearchableProperty && InWriter->GetFormatVersion() >= SearchableProperty.MinDataFormatVersion)
903       Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(InValue);
906       Вызывает InWriter->WriteObjectStart(FText::FromString(Property->GetName()))
908       Вызывает InWriter->WriteObjectStart(FFindInBlueprintSearchTags::FiBMetaDataTag)
910       Если (Property->GetBoolMetaData(*FFiBMD::FiBSearchableHiddenExplicitMD))
912         Вызывает InWriter->WriteValue(FText::FromString(FFiBMD::FiBSearchableHiddenExplicitMD), true)
914       Иначе
914         Если (Property->GetBoolMetaData(*FFiBMD::FiBSearchableExplicitMD))
916           Вызывает InWriter->WriteValue(FText::FromString(FFiBMD::FiBSearchableExplicitMD), true)
919       Вызывает InWriter->WriteObjectEnd()
921       Если (Property->ArrayDim == 1)
923         Вызывает GatherSearchablesFromProperty(InWriter, Property, Value, InStruct)
925       Иначе
927         Объявляет — TArray< TSharedPtr<FJsonValue> > Array;
928         Цикл — for (int Index = 0; Index != Property->ArrayDim; ++Index)
930           Вызывает GatherSearchablesFromProperty(InWriter, Property, (char*)Value + Index * Property->GetElementSize(), InStruct)
934       Вызывает InWriter->WriteObjectEnd()
```

<a id="sym-1044365"></a>

## BlueprintSearchMetaDataHelpers::CacheSearchableProperties

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 948 · prototype

```
void BlueprintSearchMetaDataHelpers::CacheSearchableProperties(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType=SEARCHABLE_AS_DESIRED)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044367)

Комментарий исходника

```
Caches all properties that have searchability metadata

@param InOutCachePropertyMapping		Mapping of all the searchable properties that we are building
@param InValue						Value of the Object to serialize
@param InStruct						Struct or class that represent the UObject's layout
@param InSearchableType				Informs the system how it should examine the properties to determine if they are searchable. All sub-properties of searchable properties are automatically gathered unless marked as not being searchable
```

<a id="sym-1044366"></a>

## BlueprintSearchMetaDataHelpers::CacheSubPropertySearchables

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 958 · function

```
void BlueprintSearchMetaDataHelpers::CacheSubPropertySearchables(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,FProperty * InProperty,const void * InValue,UStruct * InStruct)
```

AST · строки 958–1001

```
960 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
962   Объявляет — FScriptArrayHelper Helper(ArrayProperty, InValue);
963   Цикл — for (int32 i = 0, n = Helper.Num(); i < n; ++i)
965     Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, ArrayProperty->Inner, Helper.GetRawPtr(i), InStruct)
968 Иначе
968   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
970     Если (!InOutCachePropertyMapping.Find(StructProperty->Struct))
972       Если (!InProperty->HasMetaData(*FFiBMD::FiBSearchableMD) || InProperty->GetBoolMetaData(*FFiBMD::FiBSearchableMD))
974         Вызывает CacheSearchableProperties(InOutCachePropertyMapping, InValue, StructProperty->Struct, SEARCHABLE_FULL)
978   Иначе
978     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
980       Объявляет — UObject* SubObject = ObjectProperty->GetObjectPropertyValue(InValue);
981       Если (SubObject)
984         Объявляет — EGatherSearchableType SearchType = SEARCHABLE_SHALLOW;
987         Если (InProperty->HasMetaData(*FFiBMD::FiBSearchableMD))
989           Если (!InOutCachePropertyMapping.Find(SubObject->GetClass()))
992             Объявляет — bool bSearchable = InProperty->GetBoolMetaData(*FFiBMD::FiBSearchableMD);
993             Если (bSearchable)
995               Вызывает CacheSearchableProperties(InOutCachePropertyMapping, SubObject, SubObject->GetClass(), SEARCHABLE_FULL)
```

<a id="sym-1044367"></a>

## BlueprintSearchMetaDataHelpers::CacheSearchableProperties

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1003 · function

```
void BlueprintSearchMetaDataHelpers::CacheSearchableProperties(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType)
```

AST · строки 1003–1062

```
1005 Если (InValue)
1007   Объявляет — TArray<FSearchableProperty> SearchableProperties;
1009   Цикл — for (TFieldIterator<FProperty> PropIt(InStruct); PropIt; ++PropIt)
1011     Объявляет — FProperty* Property = *PropIt;
1012     Объявляет — bool bIsSearchableMD = Property->GetBoolMetaData(*FFiBMD::FiBSearchableMD);
1013     Объявляет — bool bIsShallowSearchableMD = Property->GetBoolMetaData(*FFiBMD::FiBSearchableShallowMD);
1015     Объявляет — bool bIsMarkedNotSearchableMD = Property->HasMetaData(*FFiBMD::FiBSearchableMD) && !bIsSearchableMD;
1018     Объявляет — EFiBVersion MinDataFormatVersion = FIB_VER_LATEST;
1019     Если (Property->HasMetaData(*FFiBMD::FiBSearchableFormatVersionMD))
1021       Объявляет — const FString VersionString = Property->GetMetaData(*FFiBMD::FiBSearchableFormatVersionMD);
1022       Если (!VersionString.IsEmpty())
1024         Объявляет — const UEnum* FiBVersionEnum = StaticEnum<EFiBVersion>();
1025         Объявляет — const int64 VersionValue = FiBVersionEnum->GetValueByNameString(VersionString);
1026         Если (VersionValue != INDEX_NONE)
1028           Записывает в MinDataFormatVersion значение static_cast<EFiBVersion>(VersionValue)
1033     Если ((InSearchableType != SEARCHABLE_AS_DESIRED && !bIsMarkedNotSearchableMD) || bIsShallowSearchableMD || bIsSearchableMD)
1036       Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(InValue);
1038       Объявляет — FSearchableProperty SearchableProperty;
1039       Записывает в SearchableProperty.TargetProperty значение Property
1040       Записывает в SearchableProperty.bIsSearchableMD значение bIsSearchableMD
1041       Записывает в SearchableProperty.bIsShallowSearchableMD значение bIsShallowSearchableMD
1042       Записывает в SearchableProperty.bIsMarkedNotSearchableMD значение bIsMarkedNotSearchableMD
1043       Записывает в SearchableProperty.MinDataFormatVersion значение MinDataFormatVersion
1045       Если (Property->ArrayDim == 1)
1047         Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, Property, Value, InStruct)
1049       Иначе
1051         Объявляет — TArray< TSharedPtr<FJsonValue> > Array;
1052         Цикл — for (int Index = 0; Index != Property->ArrayDim; ++Index)
1054           Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, Property, (char*)Value + Index * Property->GetElementSize(), InStruct)
1057       Вызывает SearchableProperties.Add(MoveTemp(SearchableProperty))
1059     Вызывает InOutCachePropertyMapping.Add(InStruct, SearchableProperties)
```

<a id="sym-1044368"></a>

## BlueprintSearchMetaDataHelpers::GatherNodesFromGraph

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1071 · function

```
void BlueprintSearchMetaDataHelpers::GatherNodesFromGraph(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UEdGraph * InGraph)
```

AST · строки 1071–1140

```
1074 Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Nodes)
1076 Перебор — for(auto& Node : InGraph->Nodes)
1078   Если (Node)
1082     Если (!IsValid(Node->GetOuter()))
1084       Переходит к следующей итерации — continue;
1087     Вызывает InWriter->WriteObjectStart()
1090     Объявляет — TArray<struct FSearchTagDataPair> Tags;
1091     Вызывает Node->AddSearchMetaDataInfo(Tags)
1094     Перебор — for (const FSearchTagDataPair& SearchData : Tags)
1096       Вызывает InWriter->WriteValue(SearchData.Key, SearchData.Value)
1102     Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Pins)
1103     Перебор — for (const UEdGraphPin* Pin : Node->Pins)
1108       Если (Pin->bHidden == false || Pin->PinName == UEdGraphSchema_K2::PN_Self)
1110         Вызывает InWriter->WriteObjectStart()
1112         Объявляет — TArray<struct FSearchTagDataPair> Tags;
1113         Вызывает Node->AddPinSearchMetaDataInfo(Pin, Tags)
1115         Перебор — for (const FSearchTagDataPair& SearchData : Tags)
1117           Вызывает InWriter->WriteValue(SearchData.Key, SearchData.Value)
1120         Вызывает SavePinTypeToJson(InWriter, Pin->PinType)
1121         Вызывает InWriter->WriteObjectEnd()
1124     Вызывает InWriter->WriteArrayEnd()
1126     Если (!InWriter->CachedPropertyMapping.Find(Node->GetClass()))
1128       Вызывает CacheSearchableProperties(InWriter->CachedPropertyMapping, Node, Node->GetClass())
1131     Вызывает GatherSearchableProperties(InWriter, Node, Node->GetClass())
1133     Вызывает InWriter->WriteObjectEnd()
1139 Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-1044369"></a>

## BlueprintSearchMetaDataHelpers::GatherGraphSearchData

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1151 · function

```
void BlueprintSearchMetaDataHelpers::GatherGraphSearchData(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint,const TArray<UEdGraph * > & InGraphArray,FText InTitle,TArray<UEdGraph * > * InOutSubGraphs)
```

AST · строки 1151–1211

```
1153 Если (InGraphArray.Num() > 0)
1156   Вызывает InWriter->WriteArrayStart(InTitle)
1158   Перебор — for(const UEdGraph* Graph : InGraphArray)
1161     Если (!ensure(Graph != nullptr))
1163       Переходит к следующей итерации — continue;
1165     Вызывает InWriter->WriteObjectStart()
1167     Объявляет — FGraphDisplayInfo DisplayInfo;
1168     Если (auto GraphSchema = Graph->GetSchema())
1170       Вызывает GraphSchema->GetGraphDisplayInformation(*Graph, DisplayInfo)
1172     Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Name, DisplayInfo.PlainName)
1174     Объявляет — FText GraphDescription = FBlueprintEditorUtils::GetGraphDescription(Graph);
1175     Если (!GraphDescription.IsEmpty())
1177       Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Description, GraphDescription)
1180     Вызывает GatherNodesFromGraph(InWriter, Graph)
1183     Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes;
1184     Вызывает Graph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntryNodes)
1186     Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Properties)
1189     Объявляет — FString ActionCategory;
1190     Перебор — for (UK2Node_FunctionEntry* const FunctionEntry : FunctionEntryNodes)
1192       Перебор — for( const FBPVariableDescription& Variable : FunctionEntry->LocalVariables )
1194         Вызывает SaveVariableDescriptionToJson(InWriter, InBlueprint, Variable)
1198     Вызывает InWriter->WriteArrayEnd()
1200     Вызывает InWriter->WriteObjectEnd()
1203     Если (InOutSubGraphs)
1205       Вызывает Graph->GetAllChildrenGraphs(*InOutSubGraphs)
1209   Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-1044370"></a>

## BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData_Recursive

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1214 · function

```
void BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData_Recursive(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprintExtension::FSearchData & SearchData)
```

AST · строки 1214–1232

```
1216 Перебор — for (const UBlueprintExtension::FSearchTagDataPair& Data : SearchData.Datas)
1218   Вызывает InWriter->WriteValue(Data.Key, Data.Value)
1221 Перебор — for (const TUniquePtr<UBlueprintExtension::FSearchArrayData>& ArrayData : SearchData.SearchArrayDatas)
1223   Вызывает InWriter->WriteArrayStart(ArrayData->Identifier.IsEmpty() ? FFindInBlueprintSearchTags::FiB_Extensions : ArrayData->Identifier)
1224   Перебор — for (const UBlueprintExtension::FSearchData& Data : ArrayData->SearchSubList)
1226     Вызывает InWriter->WriteObjectStart()
1227     Вызывает GatherExtensionsSearchData_Recursive(InWriter, Data)
1228     Вызывает InWriter->WriteObjectEnd()
1230   Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-1044371"></a>

## BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1235 · function

```
void BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint)
```

AST · строки 1235–1268

```
1237 Если (InBlueprint->GetExtensions().Num() > 0)
1240   Объявляет — bool bExtensionArrayStarted = false;
1241   Перебор — for (UBlueprintExtension* Extension : InBlueprint->GetExtensions())
1243     Если (Extension)
1245       Если (!bExtensionArrayStarted)
1247         Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Extensions)
1248         Записывает в bExtensionArrayStarted значение true
1251       Вызывает InWriter->WriteObjectStart()
1252       Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Name, FText::FromString(Extension->GetName()))
1253       Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_ClassName, FText::FromString(Extension->GetClass()->GetName()))
1256       Объявляет — UBlueprintExtension::FSearchData SearchData = Extension->GatherSearchData(InBlueprint);
1257       Вызывает GatherExtensionsSearchData_Recursive(InWriter, SearchData)
1259       Вызывает InWriter->WriteObjectEnd()
1263   Если (bExtensionArrayStarted)
1265     Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-1044372"></a>

## BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1271 · function

```
void BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata(const TSharedRef<TFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * Blueprint)
```

AST · строки 1271–1366

```
1273 Объявляет — FTemporarilyUseFriendlyNodeTitles TemporarilyUseFriendlyNodeTitles;
1275 Объявляет — TMap<FString, TMap<FString, int>> AllPaths;
1276 Вызывает InWriter->WriteObjectStart()
1279 Если (Blueprint->SkeletonGeneratedClass)
1281   Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Properties)
1283   Перебор — for (const FBPVariableDescription& Variable : Blueprint->NewVariables)
1285     Вызывает SaveVariableDescriptionToJson(InWriter, Blueprint, Variable)
1288   Вызывает InWriter->WriteArrayEnd()
1292 Объявляет — TArray< UEdGraph* > SubGraphs;
1295 Вызывает GatherGraphSearchData(InWriter, Blueprint, Blueprint->UbergraphPages, FFindInBlueprintSearchTags::FiB_UberGraphs, &SubGraphs)
1298 Перебор — for (UBlueprintExtension* Extension : Blueprint->GetExtensions())
1300   Если (Extension)
1302     Объявляет — TArray<UEdGraph*> ExtensionGraphs;
1303     Вызывает Extension->GetAllGraphs(ExtensionGraphs)
1304     Вызывает GatherGraphSearchData(InWriter, Blueprint, ExtensionGraphs, FFindInBlueprintSearchTags::FiB_ExtensionGraphs, &SubGraphs)
1310 Объявляет — TArray<UEdGraph*> CompleteGraphList;
1311 Вызывает CompleteGraphList.Append(Blueprint->FunctionGraphs)
1314 Если (InWriter->GetFormatVersion() >= EFiBVersion::FIB_VER_INTERFACE_GRAPHS)
1316   Перебор — for (const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1318     Вызывает CompleteGraphList.Append(InterfaceDesc.Graphs)
1322 Вызывает GatherGraphSearchData(InWriter, Blueprint, CompleteGraphList, FFindInBlueprintSearchTags::FiB_Functions, &SubGraphs)
1326 Вызывает GatherGraphSearchData(InWriter, Blueprint, Blueprint->MacroGraphs, FFindInBlueprintSearchTags::FiB_Macros, &SubGraphs)
1329 Вызывает GatherGraphSearchData(InWriter, Blueprint, SubGraphs, FFindInBlueprintSearchTags::FiB_SubGraphs, nullptr)
1333 Если (Blueprint->SimpleConstructionScript)
1336   Объявляет — const TArray<USCS_Node*>& AllSCSNodes = Blueprint->SimpleConstructionScript->GetAllNodes();
1337   Вызывает InWriter->WriteArrayStart(FFindInBlueprintSearchTags::FiB_Components)
1338   Цикл — for (TFieldIterator<FProperty> PropertyIt(Blueprint->SkeletonGeneratedClass, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
1340     Объявляет — FProperty* Property = *PropertyIt;
1341     Объявляет — FObjectPropertyBase* Obj = CastField<FObjectPropertyBase>(Property);
1342     Объявляет — const bool bComponentProperty = Obj && Obj->PropertyClass ? Obj->PropertyClass->IsChildOf<UActorComponent>() : false;
1343     Объявляет — FName PropName = Property->GetFName();
1344     Если (bComponentProperty && FBlueprintEditorUtils::FindSCS_Node(Blueprint, PropName))
1346       Объявляет — FEdGraphPinType PropertyPinType;
1347       Если (UEdGraphSchema_K2::StaticClass()->GetDefaultObject<UEdGraphSchema_K2>()->ConvertPropertyToPinType(Property, PropertyPinType))
1349         Вызывает InWriter->WriteObjectStart()
1351         Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_Name, FText::FromName(PropName))
1352         Вызывает InWriter->WriteValue(FFindInBlueprintSearchTags::FiB_IsSCSComponent, true)
1353         Вызывает SavePinTypeToJson(InWriter, PropertyPinType)
1355         Вызывает InWriter->WriteObjectEnd()
1359   Вызывает InWriter->WriteArrayEnd()
1362 Вызывает GatherExtensionsSearchData(InWriter, Blueprint)
1364 Вызывает InWriter->WriteObjectEnd()
1365 Вызывает InWriter->Close()
```

<a id="sym-1044373"></a>

## BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1369 · function

```
FString BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata(const UBlueprint * Blueprint,int32 FiBDataVersion)
```

AST · строки 1369–1382

```
1371 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, GatherBlueprintSearchMetadata)
1373 Объявляет — FString SearchMetaData;
1376 Объявляет — TSharedRef<JsonWriterType> Writer = MakeShared<JsonWriterType>(&SearchMetaData, FiBDataVersion);
1378 Операция — typedef typename JsonWriterType::InnerPrintPolicy PrintPolicyType;
1379 Вызывает GatherBlueprintSearchMetadata<PrintPolicyType>(Writer, Blueprint)
1381 Возвращает SearchMetaData
```

<a id="sym-1044374"></a>

## IAsyncSearchIndexTaskController::IsWorkPending

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1390 · prototype

```
bool IAsyncSearchIndexTaskController::IsWorkPending() const
```

Явное объявление · строки 1390–1390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044375"></a>

## IAsyncSearchIndexTaskController::GetAssetPathsToIndex

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1393 · prototype

```
void IAsyncSearchIndexTaskController::GetAssetPathsToIndex(TArray<FSoftObjectPath> & OutAssetPaths)
```

Явное объявление · строки 1393–1393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044376"></a>

## IAsyncSearchIndexTaskController::ShouldFullyIndexAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1396 · prototype

```
bool IAsyncSearchIndexTaskController::ShouldFullyIndexAssets() const
```

Явное объявление · строки 1396–1396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044377"></a>

## IAsyncSearchIndexTaskController::ShouldEnableMultiprocessing

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1399 · prototype

```
bool IAsyncSearchIndexTaskController::ShouldEnableMultiprocessing() const
```

Явное объявление · строки 1399–1399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044378"></a>

## IAsyncSearchIndexTaskController::AddAssetPathToGatherQueue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1402 · prototype

```
void IAsyncSearchIndexTaskController::AddAssetPathToGatherQueue(const FSoftObjectPath & InAssetPath)
```

Явное объявление · строки 1402–1402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044379"></a>

## IAsyncSearchIndexTaskController::IndexCompletedForAssetPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1405 · prototype

```
void IAsyncSearchIndexTaskController::IndexCompletedForAssetPath(const FSoftObjectPath & InAssetPath)
```

Явное объявление · строки 1405–1405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1044380"></a>

## FAsyncSearchIndexTaskRunnable::FAsyncSearchIndexTaskRunnable

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1412 · function

```
FAsyncSearchIndexTaskRunnable::FAsyncSearchIndexTaskRunnable(IAsyncSearchIndexTaskController * InController)
```

AST · строки 1412–1419

```
1413 Инициализирует — :Controller(InController)
1415 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FAsyncSearchIndexTaskRunnable"), 0, TPri_BelowNormal))
1418 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FAsyncSearchIndexTaskRunnable::OnEnginePreExit)
```

<a id="sym-1044381"></a>

## FAsyncSearchIndexTaskRunnable::~FAsyncSearchIndexTaskRunnable

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1421 · function

```
FAsyncSearchIndexTaskRunnable::~FAsyncSearchIndexTaskRunnable()
```

AST · строки 1421–1427

```
1423 Записывает в bDestructing значение true
1424 Вызывает EnsureCompletion()
1426 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-1044382"></a>

## FAsyncSearchIndexTaskRunnable::Run

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1429 · function

```
uint32 FAsyncSearchIndexTaskRunnable::Run()
```

AST · строки 1429–1520

```
1431 Цикл с условием — while ( !bDestructing && Controller->IsWorkPending())
1436   Объявляет — TArray<FSoftObjectPath> AssetPathsToIndex;
1437   Вызывает Controller->GetAssetPathsToIndex(AssetPathsToIndex)
1440   Объявляет — const bool bEnableFullIndexingPass = Controller->ShouldFullyIndexAssets();
1443   Объявляет — EParallelForFlags ParallelForFlags = EParallelForFlags::Unbalanced | EParallelForFlags::BackgroundPriority;
1444   Если (!Controller->ShouldEnableMultiprocessing())
1447     Обновляет ParallelForFlags операцией |= с EParallelForFlags::ForceSingleThread
1450   Вызывает ParallelFor(AssetPathsToIndex.Num(), [&AssetPathsToIndex, bEnableFullIndexingPass, ParallelForFlags, this](int32 ArrayIdx) { CSV_CUSTOM_STAT(FindInBlueprint, IndexedAssetCountThisFrame, 1, ECsvCustomStatOp::Accumulate); if (bDestructing) { return; } FSoftObjectPath AssetPath = AssetPathsToIndex[ArrayIdx]; FFindInBlueprintSearchManager& FindManager = FFindInBlueprintSearchManager::Get(); FSearchData SearchData = FindManager.GetSearchDataForAssetPath(AssetPath); if (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && !SearchData.IsIndexingCompleted()) { // Generate the metadata tag value if it was not previously cached or loaded. if (!SearchData.HasEncodedValue()) { // This must be done on the main thread, so enqueue it and continue. Controller->AddAssetPathToGatherQueue(AssetPath); } else { if (bEnableFullIndexingPass) { // Unpack the metadata tag and rebuild the index for this asset. if (FindManager.ProcessEncodedValueForUnloadedBlueprint(SearchData)) { // Build the full index using a BFS traversal. TArray<FImaginaryFiBDataSharedPtr> IndexNodes = { SearchData.ImaginaryBlueprint }; while (IndexNodes.Num() > 0) { if (bDestructing) { break; } ParallelFor(IndexNodes.Num(), [&IndexNodes](int32 NodeIdx) { IndexNodes[NodeIdx]->ParseAllChildData(); }, ParallelForFlags); TArray<FImaginaryFiBDataSharedPtr> ChildNodes; for (FImaginaryFiBDataSharedPtr& NodePtr : IndexNodes) { ChildNodes.Append(NodePtr->GetAllParsedChildData()); } IndexNodes = MoveTemp(ChildNodes); } } // Signal that this asset has now been fully indexed. SearchData.StateFlags |= ESearchDataStateFlags::IsIndexed; // Update this entry in the search database (thread-safe). FindManager.ApplySearchDataToDatabase(MoveTemp(SearchData)); } // Signal that indexing has been completed for this asset path. Controller->IndexCompletedForAssetPath(AssetPath); } } else { // Signal that indexing has been completed for this asset path, even though its cache entry is invalid. Controller->IndexCompletedForAssetPath(AssetPath); } }, ParallelForFlags)
1519 Возвращает 0
```

<a id="sym-1044383"></a>

## FAsyncSearchIndexTaskRunnable::Run::__anon335d7d7a0202

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1451 · function

```
FAsyncSearchIndexTaskRunnable::Run::__anon335d7d7a0202(int32 ArrayIdx)
```

Лямбда AST · строки 1451–1516

```
1450 Захват лямбды — [&AssetPathsToIndex, bEnableFullIndexingPass, ParallelForFlags, this]
1452 Вызывает CSV_CUSTOM_STAT(FindInBlueprint, IndexedAssetCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
1453 Если (bDestructing)
1455   Завершает вызов без значения
1458 Объявляет — FSoftObjectPath AssetPath = AssetPathsToIndex[ArrayIdx];
1459 Объявляет — FFindInBlueprintSearchManager& FindManager = FFindInBlueprintSearchManager::Get();
1460 Объявляет — FSearchData SearchData = FindManager.GetSearchDataForAssetPath(AssetPath);
1461 Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && !SearchData.IsIndexingCompleted())
1464   Если (!SearchData.HasEncodedValue())
1467     Вызывает Controller->AddAssetPathToGatherQueue(AssetPath)
1469   Иначе
1471     Если (bEnableFullIndexingPass)
1474       Если (FindManager.ProcessEncodedValueForUnloadedBlueprint(SearchData))
1477         Объявляет — TArray<FImaginaryFiBDataSharedPtr> IndexNodes = { SearchData.ImaginaryBlueprint };
1478         Цикл с условием — while (IndexNodes.Num() > 0)
1480           Если (bDestructing)
1482             Выходит из ближайшего цикла или switch — break;
1485           Вызывает ParallelFor(IndexNodes.Num(), [&IndexNodes](int32 NodeIdx) { IndexNodes[NodeIdx]->ParseAllChildData(); }, ParallelForFlags)
1490           Объявляет — TArray<FImaginaryFiBDataSharedPtr> ChildNodes;
1491           Перебор — for (FImaginaryFiBDataSharedPtr& NodePtr : IndexNodes)
1493             Вызывает ChildNodes.Append(NodePtr->GetAllParsedChildData())
1496           Записывает в IndexNodes значение MoveTemp(ChildNodes)
1501       Обновляет SearchData.StateFlags операцией |= с ESearchDataStateFlags::IsIndexed
1504       Вызывает FindManager.ApplySearchDataToDatabase(MoveTemp(SearchData))
1508     Вызывает Controller->IndexCompletedForAssetPath(AssetPath)
1511 Иначе
1514   Вызывает Controller->IndexCompletedForAssetPath(AssetPath)
```

<a id="sym-1044384"></a>

## FAsyncSearchIndexTaskRunnable::Run::__anon335d7d7a0202::__anon335d7d7a0302

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1486 · function

```
FAsyncSearchIndexTaskRunnable::Run::__anon335d7d7a0202::__anon335d7d7a0302(int32 NodeIdx)
```

Лямбда AST · строки 1486–1488

```
1485 Захват лямбды — [&IndexNodes]
1487 Вызывает IndexNodes[NodeIdx]->ParseAllChildData()
```

<a id="sym-1044385"></a>

## FAsyncSearchIndexTaskRunnable::EnsureCompletion

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1522 · function

```
void FAsyncSearchIndexTaskRunnable::EnsureCompletion()
```

AST · строки 1522–1528

```
1524 Если (Thread.IsValid())
1526   Вызывает Thread->WaitForCompletion()
```

<a id="sym-1044386"></a>

## FAsyncSearchIndexTaskRunnable::OnEnginePreExit

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1532 · function

```
void FAsyncSearchIndexTaskRunnable::OnEnginePreExit()
```

AST · строки 1532–1536

```
1534 Записывает в bDestructing значение true
1535 Вызывает EnsureCompletion()
```

<a id="sym-1044387"></a>

## FCacheAllBlueprintsTickableObject::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1548 · prototype

```
FCacheAllBlueprintsTickableObject::DECLARE_DELEGATE_OneParam(FOnAssetCached,FSoftObjectPath)
```

Явное объявление · строки 1548–1548

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetCached,FSoftObjectPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1044388"></a>

## FCacheAllBlueprintsTickableObject::FCacheParams::FCacheParams

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1567 · function

```
FCacheAllBlueprintsTickableObject::FCacheParams::FCacheParams()
```

AST · строки 1567–1571

```
1568 Инициализирует — :OpFlags(EFiBCacheOpFlags::None) ,AsyncTaskBatchSize(0)
1570 Пустое тело функции.
```

<a id="sym-1044389"></a>

## FCacheAllBlueprintsTickableObject::FCacheAllBlueprintsTickableObject

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1574 · function

```
FCacheAllBlueprintsTickableObject::FCacheAllBlueprintsTickableObject(const TSet<FSoftObjectPath> & InAssets,const FCacheParams & InParams)
```

AST · строки 1574–1608

```
1575 Инициализирует — : UncachedAssets(InAssets.Array()) , CacheParams(InParams) , TickCacheIndex(0) , AsyncTaskBatchIndex(0) , bIsGatheringSearchMetadata(false) , bHasAssetsPendingGatherWork(false) , bIsStarted(false) , bIsCancelled(false)
1584 Если (CacheParams.AsyncTaskBatchSize <= 0)
1586   Записывает в CacheParams.AsyncTaskBatchSize значение UncachedAssets.Num()
1589 Если (EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::ShowProgress) && !EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::HideNotifications))
1593   Объявляет — FNotificationInfo Info(LOCTEXT("BlueprintIndexMessage", "Indexing Blueprints..."));
1594   Записывает в Info.bFireAndForget значение false
1595   Если (EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::AllowUserCancel))
1597     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("BlueprintIndexCancel", "Cancel"), LOCTEXT("BlueprintIndexCancelToolTip", "Cancels indexing Blueprints."), FSimpleDelegate::CreateRaw(this, &FCacheAllBlueprintsTickableObject::OnCancelCaching, false)))
1602   Записывает в ProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
1603   Если (ProgressNotification.IsValid())
1605     Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1044390"></a>

## FCacheAllBlueprintsTickableObject::~FCacheAllBlueprintsTickableObject

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1610 · function

```
FCacheAllBlueprintsTickableObject::~FCacheAllBlueprintsTickableObject()
```

AST · строки 1610–1613

```
1611 Пустое тело функции.
```

<a id="sym-1044391"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheIndex

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1616 · function

```
int32 FCacheAllBlueprintsTickableObject::GetCurrentCacheIndex() const
```

AST · строки 1616–1619

```
1618 Возвращает TickCacheIndex + 1
```

<a id="sym-1044392"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheOpType

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1622 · function

```
EFiBCacheOpType FCacheAllBlueprintsTickableObject::GetCurrentCacheOpType() const
```

AST · строки 1622–1625

```
1624 Возвращает CacheParams.OpType
```

<a id="sym-1044393"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheOpFlags

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1628 · function

```
EFiBCacheOpFlags FCacheAllBlueprintsTickableObject::GetCurrentCacheOpFlags() const
```

AST · строки 1628–1631

```
1630 Возвращает CacheParams.OpFlags
```

<a id="sym-1044394"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheBlueprintPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1634 · function

```
FSoftObjectPath FCacheAllBlueprintsTickableObject::GetCurrentCacheBlueprintPath() const
```

AST · строки 1634–1641

```
1636 Если (UncachedAssets.Num() && TickCacheIndex >= 0)
1638   Возвращает UncachedAssets[TickCacheIndex]
1640 Возвращает {}
```

<a id="sym-1044395"></a>

## FCacheAllBlueprintsTickableObject::GetCacheProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1644 · function

```
float FCacheAllBlueprintsTickableObject::GetCacheProgress() const
```

AST · строки 1644–1647

```
1646 Возвращает UncachedAssets.Num() > 0 ? (float)TickCacheIndex / (float)UncachedAssets.Num() : 1.0f
```

<a id="sym-1044396"></a>

## FCacheAllBlueprintsTickableObject::GetUncachedAssetCount

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1650 · function

```
int32 FCacheAllBlueprintsTickableObject::GetUncachedAssetCount()
```

Возвращает результат UncachedAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1650–1653

```
1652 Возвращает UncachedAssets.Num()
```

<a id="sym-1044397"></a>

## FCacheAllBlueprintsTickableObject::GetUncachedAssetList

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1656 · function

```
const TArray<FSoftObjectPath> & FCacheAllBlueprintsTickableObject::GetUncachedAssetList() const
```

Границы Ctags · строки 1656–1659

```
1658 Возвращает UncachedAssets
```

<a id="sym-1044398"></a>

## FCacheAllBlueprintsTickableObject::HasPostCacheWork

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1662 · function

```
bool FCacheAllBlueprintsTickableObject::HasPostCacheWork() const
```

Возвращает результат CacheParams.OnFinished.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1665

```
1664 Возвращает CacheParams.OnFinished.IsBound()
```

<a id="sym-1044399"></a>

## FCacheAllBlueprintsTickableObject::OnCancelCaching

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1668 · function

```
void FCacheAllBlueprintsTickableObject::OnCancelCaching(bool bIsImmediate)
```

AST · строки 1668–1691

```
1670 Если (!bIsCancelled)
1672   Если (ProgressNotification.IsValid())
1674     Вызывает ProgressNotification.Pin()->SetText(LOCTEXT("BlueprintIndexCancelled", "Cancelled Indexing Blueprints!"))
1676     Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Fail)
1677     Вызывает ProgressNotification.Pin()->ExpireAndFadeout()
1681   Если (bIsImmediate)
1684     Вызывает FFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
1686   Иначе
1688     Записывает в bIsCancelled значение true
```

<a id="sym-1044400"></a>

## FCacheAllBlueprintsTickableObject::IsWorkPending

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1693 · function

```
bool FCacheAllBlueprintsTickableObject::IsWorkPending() const
```

AST · строки 1693–1703

```
1695 Если (!GIsRunning)
1697   Возвращает false
1700 Объявляет — const int32 AsyncTaskBatchSize = CacheParams.AsyncTaskBatchSize;
1701 Объявляет — const int32 StartIndex = AsyncTaskBatchIndex * AsyncTaskBatchSize;
1702 Возвращает StartIndex < UncachedAssets.Num() || !AssetsPendingAsyncIndexing.IsEmpty() || bHasAssetsPendingGatherWork || bIsGatheringSearchMetadata
```

<a id="sym-1044401"></a>

## FCacheAllBlueprintsTickableObject::ShouldFullyIndexAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1705 · function

```
bool FCacheAllBlueprintsTickableObject::ShouldFullyIndexAssets() const
```

AST · строки 1705–1708

```
1707 Возвращает !EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::ExecuteGatherPhaseOnly)
```

<a id="sym-1044402"></a>

## FCacheAllBlueprintsTickableObject::ShouldEnableMultiprocessing

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1710 · function

```
bool FCacheAllBlueprintsTickableObject::ShouldEnableMultiprocessing() const
```

AST · строки 1710–1726

```
1712 Если (CacheParams.OpType == EFiBCacheOpType::CachePendingAssets)
1719   Возвращает FSlateThrottleManager::Get().IsAllowingExpensiveTasks() && (FFindInBlueprintSearchManager::Get().IsGlobalFindResultsOpen() || FFindInBlueprintSearchManager::Get().IsAsyncSearchQueryInProgress()) && !FFindInBlueprintSearchManager::Get().IsAssetDiscoveryInProgress() && !EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::ExecuteOnSingleThread)
1725 Возвращает false
```

<a id="sym-1044403"></a>

## FCacheAllBlueprintsTickableObject::GetAssetPathsToIndex

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1728 · function

```
void FCacheAllBlueprintsTickableObject::GetAssetPathsToIndex(TArray<FSoftObjectPath> & OutAssetPaths)
```

AST · строки 1728–1753

```
1730 Вызывает OutAssetPaths.Empty()
1732 Объявляет — const int32 AsyncTaskBatchSize = CacheParams.AsyncTaskBatchSize;
1733 Объявляет — const int32 StartIndex = AsyncTaskBatchIndex * AsyncTaskBatchSize;
1734 Если (StartIndex < UncachedAssets.Num())
1736   Цикл — for (int32 i = StartIndex; i < FMath::Min(StartIndex + AsyncTaskBatchSize, UncachedAssets.Num()); ++i)
1738     Вызывает OutAssetPaths.Add(UncachedAssets[i])
1741   Операция — AsyncTaskBatchIndex++
1743 Иначе
1745   Объявляет — FSoftObjectPath AssetPath;
1746   Объявляет — int32 Count = 0;
1747   Цикл с условием — while (Count < AsyncTaskBatchSize && AssetsPendingAsyncIndexing.Dequeue(AssetPath))
1749     Вызывает OutAssetPaths.Add(AssetPath)
1750     Операция — ++Count
```

<a id="sym-1044404"></a>

## FCacheAllBlueprintsTickableObject::AddAssetPathToGatherQueue

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1755 · function

```
void FCacheAllBlueprintsTickableObject::AddAssetPathToGatherQueue(const FSoftObjectPath & InAssetPath)
```

AST · строки 1755–1759

```
1757 Записывает в bHasAssetsPendingGatherWork значение true
1758 Вызывает AssetsPendingGatherQueue.Enqueue(InAssetPath)
```

<a id="sym-1044405"></a>

## FCacheAllBlueprintsTickableObject::IndexCompletedForAssetPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1761 · function

```
void FCacheAllBlueprintsTickableObject::IndexCompletedForAssetPath(const FSoftObjectPath & InAssetPath)
```

AST · строки 1761–1766

```
1763 Объявляет — FScopeLock Lock(&AsyncTaskCompletionMutex);
1765 Вызывает CompletedAsyncTaskAssets.Add(InAssetPath)
```

<a id="sym-1044406"></a>

## FCacheAllBlueprintsTickableObject::Start

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1769 · function

```
void FCacheAllBlueprintsTickableObject::Start()
```

AST · строки 1769–1781

```
1771 Если (!bIsStarted)
1773   Записывает в bIsStarted значение true
1774   Вызывает FFindInBlueprintSearchManager::Get().StartedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags)
1776   Если (CacheParams.OpType == EFiBCacheOpType::CachePendingAssets && !EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::ExecuteOnMainThread))
1778     Записывает в AsyncIndexBuilderTask значение MakeUnique<FAsyncSearchIndexTaskRunnable>(this)
```

<a id="sym-1044407"></a>

## FCacheAllBlueprintsTickableObject::Tick

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 1783 · function

```
void FCacheAllBlueprintsTickableObject::Tick(float InDeltaTime)
```

AST · строки 1783–2014

```
1785 Если (!bIsStarted)
1787   Завершает вызов без значения
1790 Если (UncachedAssets.Num() == 0)
1793   Вызывает Finish()
1795   Завершает вызов без значения
1798 Если (bIsCancelled || GWarn->ReceivedUserCancel())
1801   Вызывает FFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
1803 Иначе
1805   Если (CacheParams.OpType == EFiBCacheOpType::CachePendingAssets)
1807     Если (AsyncIndexBuilderTask.IsValid())
1810       Если (!AssetsPendingGatherQueue.IsEmpty())
1813         Записывает в bIsGatheringSearchMetadata значение true
1815         Объявляет — FSoftObjectPath AssetPath;
1816         Если (AssetsPendingGatherQueue.Dequeue(AssetPath))
1818           Объявляет — bool bEnqueueForAsyncIndexing = false;
1820           Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().GetSearchDataForAssetPath(AssetPath);
1821           Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
1823             Если (UBlueprint* Blueprint = SearchData.Blueprint.Get())
1825               Объявляет — using namespace BlueprintSearchMetaDataHelpers;
1826               Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FFindInBlueprintJsonWriter>(Blueprint, SearchData.VersionInfo.FiBDataVersion)
1828               Если (SearchData.Value.Len() > 0)
1830                 Записывает в bEnqueueForAsyncIndexing значение ShouldFullyIndexAssets()
1832               Иначе
1834                 Обновляет SearchData.StateFlags операцией |= с ESearchDataStateFlags::IsIndexed
1839             Вызывает FFindInBlueprintSearchManager::Get().ApplySearchDataToDatabase(MoveTemp(SearchData))
1842           Если (bEnqueueForAsyncIndexing)
1845             Вызывает AssetsPendingAsyncIndexing.Enqueue(AssetPath)
1847           Иначе
1850             Вызывает IndexCompletedForAssetPath(AssetPath)
1855         Записывает в bHasAssetsPendingGatherWork значение !AssetsPendingGatherQueue.IsEmpty()
1858         Записывает в bIsGatheringSearchMetadata значение false
1862       Объявляет — FScopeLock Lock(&AsyncTaskCompletionMutex);
1865       Перебор — for (const FSoftObjectPath& AssetPath : CompletedAsyncTaskAssets)
1868         Вызывает CacheParams.OnCached.ExecuteIfBound(AssetPath)
1871         Операция — ++TickCacheIndex
1875       Вызывает CompletedAsyncTaskAssets.Empty()
1877     Иначе
1880       Объявляет — FSoftObjectPath AssetPath = UncachedAssets[TickCacheIndex];
1881       Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().GetSearchDataForAssetPath(AssetPath);
1882       Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && SearchData.Value.Len() == 0)
1884         Если (UBlueprint* Blueprint = SearchData.Blueprint.Get())
1886           Объявляет — using namespace BlueprintSearchMetaDataHelpers;
1887           Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FFindInBlueprintJsonWriter>(Blueprint, SearchData.VersionInfo.FiBDataVersion)
1892       Обновляет SearchData.StateFlags операцией |= с ESearchDataStateFlags::IsIndexed
1895       Вызывает FFindInBlueprintSearchManager::Get().ApplySearchDataToDatabase(MoveTemp(SearchData))
1898       Вызывает CacheParams.OnCached.ExecuteIfBound(AssetPath)
1901       Операция — ++TickCacheIndex
1904   Иначе
1906     Объявляет — const bool bIncludeOnlyOnDiskAssets = false;
1907     Объявляет — FAssetRegistryModule* AssetRegistryModule = &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1908     Объявляет — FAssetData AssetData = AssetRegistryModule->Get().GetAssetByObjectPath(UncachedAssets[TickCacheIndex], bIncludeOnlyOnDiskAssets);
1909     Если (AssetData.IsValid())
1911       Объявляет — const bool bIsWorldAsset = AssetData.AssetClassPath == UWorld::StaticClass()->GetClassPathName();
1914       Объявляет — FString FinalPackageFilename = FPackageName::LongPackageNameToFilename(AssetData.PackageName.ToString());
1915       Если (FinalPackageFilename.Len() > 0 && FPaths::GetExtension(FinalPackageFilename).Len() == 0)
1917         Обновляет FinalPackageFilename операцией += с bIsWorldAsset ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()
1919       Объявляет — FText ErrorMessage;
1920       Объявляет — bool bValidFilename = FFileHelper::IsFilenameValidForSaving(FinalPackageFilename, ErrorMessage);
1921       Если (bValidFilename)
1923         Записывает в bValidFilename значение bIsWorldAsset ? FEditorFileUtils::IsValidMapFilename(FinalPackageFilename, ErrorMessage) : FPackageName::IsValidLongPackageName(FinalPackageFilename, false, &ErrorMessage)
1926       Объявляет — const bool bCheckOutAndSave = EnumHasAnyFlags(CacheParams.OpFlags, EFiBCacheOpFlags::CheckOutAndSave);
1928       Объявляет — bool bIsAssetReadOnlyOnDisk = IFileManager::Get().IsReadOnly(*FinalPackageFilename);
1929       Объявляет — bool bFailedToCache = bCheckOutAndSave;
1931       Если (!bIsAssetReadOnlyOnDisk || !bCheckOutAndSave)
1933         Объявляет — UObject* Asset = AssetData.GetAsset();
1934         Если (Asset && bCheckOutAndSave)
1936           Если (UBlueprint* BlueprintAsset = Cast<UBlueprint>(Asset))
1938             Если (BlueprintAsset->SkeletonGeneratedClass == nullptr)
1941               Записывает в bFailedToCache значение false
1946           Если (bFailedToCache)
1949             Объявляет — bool bOutPackageLocallyWritable = true;
1951             Объявляет — UPackage* Package = AssetData.GetPackage();
1953             Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1955             Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Package, EStateCacheUsage::Use);
1957             Объявляет — const bool bSCCCanEdit = !SourceControlState.IsValid() || SourceControlState->CanCheckIn() || SourceControlState->IsIgnored() || SourceControlState->IsUnknown();
1958             Объявляет — const bool bSCCIsCheckedOut = SourceControlState.IsValid() && SourceControlState->IsCheckedOut();
1959             Объявляет — const bool bInDepot = SourceControlState.IsValid() && SourceControlState->IsSourceControlled();
1960             Если (!bSCCCanEdit && bInDepot && !bIsAssetReadOnlyOnDisk && SourceControlProvider.UsesLocalReadOnlyState() && !bSCCIsCheckedOut)
1962               Записывает в bOutPackageLocallyWritable значение false
1966             Если (bOutPackageLocallyWritable)
1968               Объявляет — UWorld* WorldAsset = Cast<UWorld>(Asset);
1971               Объявляет — FSavePackageArgs SaveArgs;
1972               Записывает в SaveArgs.TopLevelFlags значение (WorldAsset == nullptr) ? RF_Standalone : RF_NoFlags
1973               Записывает в SaveArgs.SaveFlags значение SAVE_NoError
1974               Если (GEditor->SavePackage(Package, WorldAsset, *FinalPackageFilename, SaveArgs))
1976                 Записывает в bFailedToCache значение false
1983       Если (bFailedToCache)
1985         Вызывает FailedToCacheList.Add(UncachedAssets[TickCacheIndex])
1987       Иначе
1989         Вызывает CacheParams.OnCached.ExecuteIfBound(UncachedAssets[TickCacheIndex])
1992       Операция — ++TickCacheIndex
1994     Иначе
1996       Вызывает FailedToCacheList.Add(UncachedAssets[TickCacheIndex])
1997       Операция — ++TickCacheIndex
2002   Если (TickCacheIndex == UncachedAssets.Num())
2005     Вызывает Finish()
2007   Иначе
2007     Если (ProgressNotification.IsValid())
2009       Объявляет — FFormatNamedArguments Args;
2010       Вызывает Args.Add(TEXT("Percent"), FText::AsPercent(GetCacheProgress()))
2011       Вызывает ProgressNotification.Pin()->SetText(FText::Format(LOCTEXT("BlueprintIndexProgress", "Indexing Blueprints... ({Percent})"), Args))
```

<a id="sym-1044408"></a>

## FCacheAllBlueprintsTickableObject::Finish

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2018 · function

```
void FCacheAllBlueprintsTickableObject::Finish()
```

AST · строки 2018–2038

```
2020 Если (AsyncIndexBuilderTask.IsValid())
2022   Вызывает AsyncIndexBuilderTask->EnsureCompletion()
2025 Если (ProgressNotification.IsValid())
2027   Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Success)
2028   Вызывает ProgressNotification.Pin()->ExpireAndFadeout()
2030   Вызывает ProgressNotification.Pin()->SetText(LOCTEXT("BlueprintIndexComplete", "Finished indexing Blueprints!"))
2034 Вызывает CacheParams.OnFinished.ExecuteIfBound()
2037 Вызывает FFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
```

<a id="sym-1044409"></a>

## FFindInBlueprintSearchManager::Get

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2087 · function

```
FFindInBlueprintSearchManager & FFindInBlueprintSearchManager::Get()
```

Границы Ctags · строки 2087–2096

```
2089 Если (Instance == NULL)
2091   Записывает в Instance значение new FFindInBlueprintSearchManager()
2092   Вызывает Instance->Initialize()
2095 Возвращает *Instance
```

<a id="sym-1044410"></a>

## FFindInBlueprintSearchManager::FFindInBlueprintSearchManager

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2098 · function

```
FFindInBlueprintSearchManager::FFindInBlueprintSearchManager()
```

AST · строки 2098–2116

```
2099 Инициализирует — : AssetRegistryModule(nullptr) , CachingObject(nullptr) , AsyncTaskBatchSize(0) , bIsPausing(false) , bHasFirstSearchOccurred(false) , bEnableGatheringData(true) , bDisableDeferredIndexing(false) , bEnableCSVStatsProfiling(false) , bEnableDeveloperMenuTools(false) , bDisableSearchResultTemplates(false) , bDisableImmediateAssetDiscovery(false)
2111 Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
2113   Объявляет — const FName TabID = FName(*FString::Printf(TEXT("GlobalFindResults_%02d"), TabIdx + 1));
2114   Записывает в GlobalFindResultsTabIDs[TabIdx] значение TabID
```

<a id="sym-1044411"></a>

## FFindInBlueprintSearchManager::~FFindInBlueprintSearchManager

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2118 · function

```
FFindInBlueprintSearchManager::~FFindInBlueprintSearchManager()
```

AST · строки 2118–2139

```
2120 Если (AssetRegistryModule)
2122   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
2123   Если (AssetRegistry)
2125     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
2126     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
2127     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
2128     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
2131 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
2132 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
2133 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
2134 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
2135 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
2138 Вызывает EnableGlobalFindResults(false)
```

<a id="sym-1044412"></a>

## FFindInBlueprintSearchManager::Initialize

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2141 · function

```
void FFindInBlueprintSearchManager::Initialize()
```

AST · строки 2141–2203

```
2144 Вызывает GConfig->GetInt(TEXT("BlueprintSearchSettings"), TEXT("AsyncTaskBatchSize"), AsyncTaskBatchSize, GEditorIni)
2145 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableDeferredIndexing"), bDisableDeferredIndexing, GEditorIni)
2146 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableThreadedIndexing"), bDisableThreadedIndexing, GEditorIni)
2147 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bEnableCsvStatsProfiling"), bEnableCSVStatsProfiling, GEditorIni)
2148 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bEnableDeveloperMenuTools"), bEnableDeveloperMenuTools, GEditorIni)
2149 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableSearchResultTemplates"), bDisableSearchResultTemplates, GEditorIni)
2150 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableImmediateAssetDiscovery"), bDisableImmediateAssetDiscovery, GEditorIni)
2152 Ветка препроцессора — #if CSV_PROFILER
2154   Если (bEnableCSVStatsProfiling)
2156     Вызывает FCsvProfiler::Get()->EnableCategoryByString(TEXT("FindInBlueprint"))
2157     Если (!FCsvProfiler::Get()->IsCapturing())
2159       Объявляет — const FString CaptureFolder = FPaths::ProfilingDir() + TEXT("CSV/FindInBlueprint");
2160       Вызывает FCsvProfiler::Get()->BeginCapture(-1, CaptureFolder)
2166 Если (!UE::IsSavingPackage() || (UE::IsSavingPackage() && FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry"))))
2168   Записывает в AssetRegistryModule значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"))
2169   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
2170   Если (AssetRegistry)
2172     Вызывает AssetRegistry->OnFilesLoaded().AddRaw(this, &FFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded)
2175 Иначе
2180   Если (!IsRunningCommandlet())
2182     Вызывает UE_LOGF(LogBlueprint, Warning, "Find-in-Blueprints could not pre-cache all unloaded Blueprints due to the Asset Registry module being unable to initialize because a package is currently being saved. Pre-cache will not be reattempted!")
2186 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddRaw(this, &FFindInBlueprintSearchManager::OnBlueprintUnloaded)
2188 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FFindInBlueprintSearchManager::PauseFindInBlueprintSearch)
2189 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch)
2190 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FFindInBlueprintSearchManager::OnAssetLoaded)
2193 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FFindInBlueprintSearchManager::OnReloadComplete)
2195 Если (!UE::IsSavingPackage() && AssetRegistryModule && (!bDisableImmediateAssetDiscovery || !AssetRegistryModule->GetRegistry().IsLoadingAssets()))
2198   Вызывает BuildCache()
2202 Вызывает EnableGlobalFindResults(true)
```

<a id="sym-1044413"></a>

## FFindInBlueprintSearchManager::OnAssetAdded

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2205 · function

```
void FFindInBlueprintSearchManager::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 2205–2247

```
2207 Объявляет — const UClass* AssetClass = nullptr;
2209 Объявляет — TWeakObjectPtr<const UClass> FoundClass = CachedAssetClasses.FindRef(InAssetData.AssetClassPath);
2210 Если (FoundClass.IsValid())
2212   Записывает в AssetClass значение FoundClass.Get()
2214 Иначе
2216   Записывает в AssetClass значение InAssetData.GetClass()
2217   Если (AssetClass)
2219     Вызывает CachedAssetClasses.Add(InAssetData.AssetClassPath, TWeakObjectPtr<const UClass>(AssetClass))
2224 Объявляет — const IBlueprintAssetHandler* Handler = AssetClass ? FBlueprintAssetHandler::Get().FindHandler(AssetClass) : nullptr;
2227 Если (!Handler)
2229   Завершает вызов без значения
2232 Если (UObject* AssetObject = InAssetData.FastGetAsset(false))
2234   Если (ensureMsgf(AssetObject->IsA(AssetClass), TEXT("AssetClass (%s) matched handler, but does not match actual object type (%s) for asset: %s."), *AssetClass->GetName(), *AssetObject->GetClass()->GetName(), *AssetObject->GetPathName()))
2236     Объявляет — UBlueprint* Blueprint = Handler->RetrieveBlueprint(AssetObject);
2237     Если (Blueprint)
2239       Вызывает AddOrUpdateBlueprintSearchMetadata(Blueprint)
2243 Иначе
2243   Если (Handler->AssetContainsBlueprint(InAssetData))
2245     Вызывает AddUnloadedBlueprintSearchMetadata(InAssetData)
```

<a id="sym-1044414"></a>

## FFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2249 · function

```
void FFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata(const FAssetData & InAssetData)
```

AST · строки 2249–2296

```
2252 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag(FBlueprintTags::FindInBlueprintsData);
2253 Если (Result.IsSet())
2255   Если (bDisableImmediateAssetDiscovery)
2258     Вызывает ExtractUnloadedFiBData(InAssetData, nullptr, FBlueprintTags::FindInBlueprintsData, EFiBVersion::FIB_VER_NONE)
2260   Иначе
2263     Объявляет — FString FiBVersionedSearchData = Result.GetValue();
2264     Если (FiBVersionedSearchData.Len() == 0)
2266       Вызывает UnindexedAssets.Add(InAssetData.GetSoftObjectPath())
2268     Иначе
2270       Вызывает ExtractUnloadedFiBData(InAssetData, &FiBVersionedSearchData, NAME_None, EFiBVersion::FIB_VER_NONE)
2274 Иначе
2277   Объявляет — FAssetDataTagMapSharedView::FFindTagResult ResultLegacy = InAssetData.TagsAndValues.FindTag(FBlueprintTags::UnversionedFindInBlueprintsData);
2278   Если (ResultLegacy.IsSet())
2280     Если (bDisableImmediateAssetDiscovery)
2282       Вызывает ExtractUnloadedFiBData(InAssetData, nullptr, FBlueprintTags::UnversionedFindInBlueprintsData, EFiBVersion::FIB_VER_BASE)
2284     Иначе
2286       Объявляет — FString FiBUnversionedSearchData = ResultLegacy.GetValue();
2287       Вызывает ExtractUnloadedFiBData(InAssetData, &FiBUnversionedSearchData, NAME_None, EFiBVersion::FIB_VER_BASE)
2291   Иначе
2293     Вызывает UnindexedAssets.Add(InAssetData.GetSoftObjectPath())
```

<a id="sym-1044415"></a>

## FFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2298 · function

```
bool FFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint(FSearchData & SearchData)
```

AST · строки 2298–2336

```
2300 Объявляет — const FString AssetPath = SearchData.AssetPath.ToString();
2301 Объявляет — FString TempEncodedString;
2302 Если (!SearchData.AssetKeyForValue.IsNone() && SearchData.Value.IsEmpty())
2305   Объявляет — FAssetData AssetData;
2306   Записывает в AssetData значение AssetRegistryModule->Get().GetAssetByObjectPath(SearchData.AssetPath, true)
2307   Если (ensure(AssetData.IsValid()))
2309     Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag(SearchData.AssetKeyForValue);
2310     Если (Result.IsSet())
2313       Записывает в TempEncodedString значение Result.GetValue()
2316   Если (TempEncodedString.Len() == 0)
2319     Вызывает UE_LOGF(LogFindInBlueprint, Warning, "%ls AssetData loaded with %ls has an invalid FiB tag!", *AssetData.GetSoftObjectPath().ToString(), *AssetPath)
2321     Возвращает false
2325 Объявляет — const FString& EncodedString = !TempEncodedString.IsEmpty() ? TempEncodedString : SearchData.Value;
2326 Если (FiBSerializationHelpers::ValidateSearchDataVersionInfo(AssetPath, EncodedString, SearchData.VersionInfo))
2329   Записывает в SearchData.ImaginaryBlueprint значение MakeShareable(new FImaginaryBlueprint(FPaths::GetBaseFilename(AssetPath), AssetPath, SearchData.ParentClass, SearchData.Interfaces, EncodedString, SearchData.VersionInfo))
2330   Вызывает SearchData.ClearEncodedValue()
2332   Возвращает true
2335 Возвращает false
```

<a id="sym-1044416"></a>

## FFindInBlueprintSearchManager::ExtractUnloadedFiBData

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2338 · function

```
void FFindInBlueprintSearchManager::ExtractUnloadedFiBData(const FAssetData & InAssetData,FString * InFiBData,FName InKeyForFiBData,EFiBVersion InFiBDataVersion)
```

AST · строки 2338–2430

```
2340 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, ExtractUnloadedFiBData)
2341 Вызывает CSV_CUSTOM_STAT(FindInBlueprint, ExtractUnloadedCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
2344 Объявляет — FSearchData SearchData = GetSearchDataForAssetPath(InAssetData.GetSoftObjectPath());
2345 Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
2347   Завершает вызов без значения
2350 Объявляет — FSearchData NewSearchData;
2351 Записывает в NewSearchData.AssetPath значение InAssetData.GetSoftObjectPath()
2352 Вызывает InAssetData.GetTagValue(FBlueprintTags::ParentClassPath, NewSearchData.ParentClass)
2354 Объявляет — const FString ImplementedInterfaces = InAssetData.GetTagValueRef<FString>(FBlueprintTags::ImplementedInterfaces);
2355 Если (!ImplementedInterfaces.IsEmpty())
2368   Объявляет — auto FindSubStringPosLambda = [&ImplementedInterfaces](const FString& InSubString, int32 StartPosition) -> int32 { return ImplementedInterfaces.Find(InSubString, ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition); };
2373   Объявляет — static const FString InterfaceFieldName = GET_MEMBER_NAME_STRING_CHECKED(FBPInterfaceDescription, Interface);
2375   Объявляет — int32 CurPos = FindSubStringPosLambda(InterfaceFieldName, 0);
2376   Цикл с условием — while (CurPos != INDEX_NONE)
2378     Записывает в CurPos значение FindSubStringPosLambda(TEXT("="), CurPos)
2379     Если (CurPos != INDEX_NONE)
2381       Записывает в CurPos значение FindSubStringPosLambda(TEXT("."), CurPos)
2382       Если (CurPos != INDEX_NONE)
2384         Объявляет — const int32 StartPos = CurPos + 1;
2385         Записывает в CurPos значение FindSubStringPosLambda(TEXT("\'"), StartPos)
2386         Если (CurPos != INDEX_NONE)
2388           Объявляет — const FString InterfaceName = ImplementedInterfaces.Mid(StartPos, CurPos - StartPos);
2389           Если (!InterfaceName.IsEmpty())
2391             Вызывает NewSearchData.Interfaces.Add(InterfaceName.TrimQuotes())
2394           Записывает в CurPos значение FindSubStringPosLambda(InterfaceFieldName, CurPos + 1)
2401 Если (InFiBData)
2403   Записывает в NewSearchData.Value значение MoveTemp(*InFiBData)
2405 Иначе
2407   Вызывает NewSearchData.Value.Empty()
2410 Записывает в NewSearchData.AssetKeyForValue значение InKeyForFiBData
2413 Записывает в NewSearchData.VersionInfo.FiBDataVersion значение InFiBDataVersion
2416 Если (!bDisableDeferredIndexing && !bDisableThreadedIndexing && NewSearchData.HasEncodedValue())
2419   Вызывает PendingAssets.Add(NewSearchData.AssetPath)
2421 Иначе
2424   Обновляет NewSearchData.StateFlags операцией |= с ESearchDataStateFlags::IsIndexed
2428 Объявляет — const bool bAllowNewEntry = true;
2429 Вызывает ApplySearchDataToDatabase(MoveTemp(NewSearchData), bAllowNewEntry)
```

<a id="sym-1044417"></a>

## FFindInBlueprintSearchManager::ExtractUnloadedFiBData::__anon335d7d7a0402

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2369 · function

```
int32 FFindInBlueprintSearchManager::ExtractUnloadedFiBData::__anon335d7d7a0402(const FString& InSubString, int32 StartPosition)
```

Лямбда AST · строки 2369–2371

```
2368 Захват лямбды — [&ImplementedInterfaces]
2370 Возвращает ImplementedInterfaces.Find(InSubString, ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition)
```

<a id="sym-1044418"></a>

## FFindInBlueprintSearchManager::GetSearchDataForIndex

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2432 · function

```
FSearchData FFindInBlueprintSearchManager::GetSearchDataForIndex(int32 CacheIndex)
```

AST · строки 2432–2442

```
2434 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2436 Если (CacheIndex >= 0 && CacheIndex < SearchArray.Num())
2438   Возвращает SearchArray[CacheIndex]
2441 Возвращает FSearchData()
```

<a id="sym-1044419"></a>

## FFindInBlueprintSearchManager::GetSearchDataForAssetPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2444 · function

```
FSearchData FFindInBlueprintSearchManager::GetSearchDataForAssetPath(const FSoftObjectPath & InAssetPath)
```

AST · строки 2444–2460

```
2446 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2448 Объявляет — const int32* ArrayIdx = SearchMap.Find(InAssetPath);
2449 Если (ArrayIdx)
2451   Вызывает checkf(*ArrayIdx < SearchArray.Num(), TEXT("ArrayIdx:%d, SearchArray.Num():%d"), *ArrayIdx, SearchArray.Num())
2456   Возвращает SearchArray[*ArrayIdx]
2459 Возвращает FSearchData()
```

<a id="sym-1044420"></a>

## FFindInBlueprintSearchManager::ApplySearchDataToDatabase

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2462 · function

```
void FFindInBlueprintSearchManager::ApplySearchDataToDatabase(FSearchData InSearchData,bool bAllowNewEntry)
```

AST · строки 2462–2485

```
2464 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2466 Объявляет — const int32* ArrayIdx = SearchMap.Find(InSearchData.AssetPath);
2467 Если (ArrayIdx)
2469   Вызывает checkf(*ArrayIdx < SearchArray.Num(), TEXT("ArrayIdx:%d, SearchArray.Num():%d"), *ArrayIdx, SearchArray.Num())
2474   Записывает в SearchArray[*ArrayIdx] значение MoveTemp(InSearchData)
2476 Иначе
2476   Если (bAllowNewEntry)
2478     Объявляет — FSoftObjectPath AssetPath = InSearchData.AssetPath;
2480     Объявляет — int32 ArrayIndex = SearchArray.Add(MoveTemp(InSearchData));
2483     Вызывает SearchMap.Add(AssetPath, ArrayIndex)
```

<a id="sym-1044421"></a>

## FFindInBlueprintSearchManager::RemoveBlueprintByPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2487 · function

```
void FFindInBlueprintSearchManager::RemoveBlueprintByPath(const FSoftObjectPath & InPath)
```

AST · строки 2487–2498

```
2489 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2491 Объявляет — int32* SearchIdx = SearchMap.Find(InPath);
2493 Если (SearchIdx)
2496   Обновляет SearchArray[*SearchIdx].StateFlags операцией |= с ESearchDataStateFlags::WasRemoved
```

<a id="sym-1044422"></a>

## FFindInBlueprintSearchManager::OnAssetRemoved

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2499 · function

```
void FFindInBlueprintSearchManager::OnAssetRemoved(const struct FAssetData & InAssetData)
```

AST · строки 2499–2505

```
2501 Если (InAssetData.IsAssetLoaded())
2503   Вызывает RemoveBlueprintByPath(InAssetData.GetSoftObjectPath())
```

<a id="sym-1044423"></a>

## FFindInBlueprintSearchManager::OnAssetRenamed

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2507 · function

```
void FFindInBlueprintSearchManager::OnAssetRenamed(const struct FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 2507–2514

```
2510 Если (InAssetData.IsAssetLoaded())
2512   Вызывает RemoveBlueprintByPath(FSoftObjectPath(InOldName))
```

<a id="sym-1044424"></a>

## FFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2516 · function

```
void FFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded()
```

AST · строки 2516–2538

```
2518 Вызывает CSV_EVENT(FindInBlueprint, TEXT("OnAssetRegistryFilesLoaded"))
2522 Если (bDisableImmediateAssetDiscovery)
2524   Вызывает BuildCache()
2527 Если (!IsCacheInProgress() && PendingAssets.Num() == 0)
2530   Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
2532     Если (FindResultsPtr.IsValid())
2534       Вызывает FindResultsPtr.Pin()->OnCacheComplete(EFiBCacheOpType::CachePendingAssets, EFiBCacheOpFlags::None)
```

<a id="sym-1044425"></a>

## FFindInBlueprintSearchManager::OnAssetLoaded

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2540 · function

```
void FFindInBlueprintSearchManager::OnAssetLoaded(UObject * InAsset)
```

AST · строки 2540–2570

```
2542 Объявляет — const IBlueprintAssetHandler* Handler = FBlueprintAssetHandler::Get().FindHandler(InAsset->GetClass());
2543 Объявляет — UBlueprint* BlueprintObject = Handler ? Handler->RetrieveBlueprint(InAsset) : nullptr;
2545 Если (BlueprintObject)
2547   Объявляет — FSoftObjectPath AssetPath(InAsset);
2552   Объявляет — FSearchData SearchData = GetSearchDataForAssetPath(AssetPath);
2555   Если (SearchData.IsValid())
2558     Вызывает ensureMsgf(SearchData.IsMarkedForDeletion() || !SearchData.Blueprint.IsValid() || SearchData.Blueprint == BlueprintObject, TEXT("Blueprint in database has path %s and is being stomped by %s"), *(SearchData.AssetPath.ToString()), *AssetPath.ToString())
2560     Вызывает ensureMsgf(SearchData.IsMarkedForDeletion() || !SearchData.Blueprint.IsValid() || SearchData.AssetPath == AssetPath, TEXT("Blueprint in database has path %s and is being stomped by %s"), *(SearchData.AssetPath.ToString()), *AssetPath.ToString())
2562     Записывает в SearchData.Blueprint значение BlueprintObject
2565     Вызывает ApplySearchDataToDatabase(MoveTemp(SearchData))
2568   Вызывает UnindexedAssets.Remove(AssetPath)
```

<a id="sym-1044426"></a>

## FFindInBlueprintSearchManager::OnBlueprintUnloaded

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2572 · function

```
void FFindInBlueprintSearchManager::OnBlueprintUnloaded(UBlueprint * InBlueprint)
```

AST · строки 2572–2648

```
2574 Если (InBlueprint)
2577   Если (InBlueprint->HasAnyFlags(RF_Transient))
2579     Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2582     Цикл — for (int32 SearchIdx = 0; SearchIdx < SearchArray.Num(); ++SearchIdx)
2584       Если (SearchArray[SearchIdx].Blueprint.Get() == InBlueprint)
2587         Вызывает SearchMap.Remove(SearchArray[SearchIdx].AssetPath)
2590         Обновляет SearchArray[SearchIdx].StateFlags операцией |= с ESearchDataStateFlags::WasRemoved
2591         Выходит из ближайшего цикла или switch — break;
2595     Завершает вызов без значения
2599   Если (InBlueprint->HasAnyFlags(RF_NewerVersionExists))
2601     Завершает вызов без значения
2605   Если (const UObject* AssetObject = GetAssetObject(InBlueprint))
2608     Объявляет — const FSoftObjectPath AssetPath{AssetObject};
2609     Вызывает RemoveBlueprintByPath(AssetPath)
2612     Если (ensure(AssetRegistryModule != nullptr))
2614       Объявляет — const bool bIncludeOnlyOnDiskAssets = true;
2615       Объявляет — FAssetData AssetData = AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath, bIncludeOnlyOnDiskAssets);
2616       Если (AssetData.IsValid() && AssetData.IsAssetLoaded())
2619         Объявляет — const FString PackageName = AssetData.PackageName.ToString();
2620         Если (FPackageName::IsValidLongPackageName(PackageName))
2622           Объявляет — FPackagePath PackagePath;
2623           Если (FPackagePath::TryFromPackageName(PackageName, PackagePath))
2625             Объявляет — FPackagePath OutPackagePath;
2626             Объявляет — const FPackageName::EPackageLocationFilter PackageLocation = FPackageName::DoesPackageExistEx(PackagePath, FPackageName::EPackageLocationFilter::Any, /*bMatchCaseOnDisk*/ false, &OutPackagePath);
2627             Если (PackageLocation != FPackageName::EPackageLocationFilter::None)
2629               Если (PackageLocation == FPackageName::EPackageLocationFilter::FileSystem && OutPackagePath.HasLocalPath())
2631                 Объявляет — TArray<FString> FilesToScan = { OutPackagePath.GetLocalFullPath() };
2632                 Вызывает AssetRegistryModule->Get().ScanModifiedAssetFiles(FilesToScan)
2634                 Записывает в AssetData значение AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath, bIncludeOnlyOnDiskAssets)
2637               Если (AssetData.IsValid())
2639                 Вызывает AddUnloadedBlueprintSearchMetadata(AssetData)
```

<a id="sym-1044427"></a>

## FFindInBlueprintSearchManager::OnReloadComplete

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2650 · function

```
void FFindInBlueprintSearchManager::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление CachedAssetClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2650–2653

```
2652 Вызывает CachedAssetClasses.Reset()
```

<a id="sym-1044428"></a>

## FFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2655 · function

```
void FFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata(UBlueprint * InBlueprint,EAddOrUpdateBlueprintSearchMetadataFlags InFlags,EFiBVersion InVersion)
```

AST · строки 2655–2758

```
2657 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, AddOrUpdateBlueprintSearchMetadata)
2658 Вызывает CSV_CUSTOM_STAT(FindInBlueprint, AddOrUpdateCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
2660 Вызывает check(InBlueprint)
2662 Объявляет — const bool bIsTransientBlueprint = InBlueprint->HasAnyFlags(RF_Transient) || InBlueprint->IsInPackage(GetTransientPackage());
2670 Если (!bEnableGatheringData || bIsTransientBlueprint || InBlueprint->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad) || InBlueprint->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing | PKG_PlayInEditor))
2675   Завершает вызов без значения
2679 Объявляет — const bool bForceRecache = EnumHasAllFlags(InFlags, EAddOrUpdateBlueprintSearchMetadataFlags::ForceRecache);
2680 Объявляет — const bool bClearCachedValue = EnumHasAllFlags(InFlags, EAddOrUpdateBlueprintSearchMetadataFlags::ClearCachedValue);
2682 Объявляет — UObject* AssetObject = GetAssetObject(InBlueprint);
2684 Вызывает check(AssetObject)
2686 Объявляет — FSoftObjectPath AssetPath(AssetObject);
2687 Объявляет — FSearchData SearchData = GetSearchDataForAssetPath(AssetPath);
2689 Если (SearchData.IsValid())
2691   Записывает в SearchData.Blueprint значение InBlueprint
2692   Обновляет SearchData.StateFlags операцией &= с ~(ESearchDataStateFlags::IsIndexed | ESearchDataStateFlags::WasRemoved)
2694 Иначе
2696   Записывает в SearchData значение FSearchData()
2697   Записывает в SearchData.AssetPath значение AssetPath
2698   Записывает в SearchData.Blueprint значение InBlueprint
2702 Если (FProperty* ParentClassProp = InBlueprint->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBlueprint, ParentClass)))
2704   Вызывает ParentClassProp->ExportTextItem_Direct(SearchData.ParentClass, ParentClassProp->ContainerPtrToValuePtr<uint8>(InBlueprint), nullptr, InBlueprint, 0)
2707 Если (SearchData.IsValid())
2710   Вызывает SearchData.ClearEncodedValue()
2713   Записывает в SearchData.VersionInfo значение FSearchDataVersionInfo::Current()
2714   Если (InVersion != EFiBVersion::FIB_VER_NONE)
2716     Записывает в SearchData.VersionInfo.FiBDataVersion значение InVersion
2720   Если (bForceRecache || bClearCachedValue || IsUnindexedCacheInProgress() || bDisableDeferredIndexing)
2723     Если (!bClearCachedValue && InBlueprint->SkeletonGeneratedClass != nullptr)
2725       Объявляет — using namespace BlueprintSearchMetaDataHelpers;
2728       Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FFindInBlueprintJsonWriter>(InBlueprint, SearchData.VersionInfo.FiBDataVersion)
2734     Если (bDisableDeferredIndexing || bDisableThreadedIndexing || SearchData.Value.Len() == 0)
2737       Обновляет SearchData.StateFlags операцией |= с ESearchDataStateFlags::IsIndexed
2740       Вызывает PendingAssets.Remove(AssetPath)
2742     Иначе
2742       Если (!bDisableThreadedIndexing)
2745         Вызывает PendingAssets.Add(AssetPath)
2748   Иначе
2748     Если (!bDisableDeferredIndexing)
2751       Вызывает PendingAssets.Add(AssetPath)
2755   Объявляет — const bool bAllowNewEntry = true;
2756   Вызывает ApplySearchDataToDatabase(MoveTemp(SearchData), bAllowNewEntry)
```

<a id="sym-1044429"></a>

## FFindInBlueprintSearchManager::FindSearchQuery

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2760 · function

```
FFindInBlueprintSearchManager::FActiveSearchQueryPtr FFindInBlueprintSearchManager::FindSearchQuery(const class FStreamSearch * InSearchOriginator) const
```

AST · строки 2760–2766

```
2763 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2765 Возвращает ActiveSearchQueries.FindRef(InSearchOriginator)
```

<a id="sym-1044430"></a>

## FFindInBlueprintSearchManager::GetNextSearchDataForQuery

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2768 · function

```
FSearchData FFindInBlueprintSearchManager::GetNextSearchDataForQuery(const FStreamSearch * SearchOriginator,FActiveSearchQueryPtr SearchQuery,bool bCheckDeferredList)
```

AST · строки 2768–2877

```
2770 Вызывает check(SearchOriginator)
2773 Если (SearchOriginator->WasStopped())
2775   Возвращает FSearchData()
2779 Объявляет — FSearchData SearchData = GetSearchDataForIndex(SearchQuery->NextIndex);
2780 Цикл с условием — while (SearchData.IsValid())
2783   Операция — ++SearchQuery->NextIndex
2786   Если (!SearchData.IsIndexingCompleted())
2788     Вызывает SearchQuery->DeferredAssetPaths.Enqueue(SearchData.AssetPath)
2790   Иначе
2790     Если (!SearchData.IsMarkedForDeletion())
2793       Выходит из ближайшего цикла или switch — break;
2797   Записывает в SearchData значение GetSearchDataForIndex(SearchQuery->NextIndex)
2801 Если (!SearchData.IsValid() && bCheckDeferredList)
2803   Объявляет — FSoftObjectPath AssetPath, FirstAssetPath;
2804   Цикл с условием — while (SearchQuery->DeferredAssetPaths.Dequeue(AssetPath))
2807     Если (AssetPath.IsNull())
2809       Переходит к следующей итерации — continue;
2811     Иначе
2811       Если (AssetPath == FirstAssetPath)
2813         Если (bIsPausing)
2816           Вызывает BlockSearchQueryIfPaused()
2818         Иначе
2821           Вызывает FPlatformProcess::Sleep(0.1f)
2825         Если (SearchOriginator->WasStopped())
2827           Возвращает FSearchData()
2831         Записывает в SearchData значение GetNextSearchDataForQuery(SearchOriginator, SearchQuery, /*bCheckDeferredList = */false)
2832         Если (SearchData.IsValid())
2835           Выходит из ближайшего цикла или switch — break;
2839     Записывает в SearchData значение GetSearchDataForAssetPath(AssetPath)
2840     Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
2843       Если (!SearchData.IsIndexingCompleted())
2846         Если (IsCacheInProgress() || PendingAssets.Contains(AssetPath) || AssetsToIndexOnFirstSearch.Contains(AssetPath))
2848           Вызывает SearchQuery->DeferredAssetPaths.Enqueue(AssetPath)
2850         Иначе
2852           Вызывает UE_LOGF(LogFindInBlueprint, Warning, "%ls has been unexpectedly excluded from indexing and will not be included in the search.", *AssetPath.ToString())
2856         Если (FirstAssetPath.IsNull())
2858           Записывает в FirstAssetPath значение AssetPath
2861       Иначе
2864         Выходит из ближайшего цикла или switch — break;
2871 Если (SearchData.IsValid())
2873   Операция — ++SearchQuery->SearchCount
2876 Возвращает SearchData
```

<a id="sym-1044431"></a>

## FFindInBlueprintSearchManager::BlockSearchQueryIfPaused

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2879 · function

```
void FFindInBlueprintSearchManager::BlockSearchQueryIfPaused()
```

AST · строки 2879–2889

```
2882 Если (bIsPausing == true)
2885   Вызывает ActiveSearchCounter.Decrement()
2886   Объявляет — FScopeLock ScopeLock(&PauseThreadsCriticalSection);
2887   Вызывает ActiveSearchCounter.Increment()
```

<a id="sym-1044432"></a>

## FFindInBlueprintSearchManager::BeginSearchQuery

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2891 · function

```
void FFindInBlueprintSearchManager::BeginSearchQuery(const FStreamSearch * InSearchOriginator)
```

AST · строки 2891–2910

```
2893 Если (AssetRegistryModule == nullptr)
2895   Вызывает UE_LOGF(LogBlueprint, Warning, "Find-in-Blueprints was not fully initialized, possibly due to problems being initialized while saving a package. Please explicitly initialize earlier!")
2899 Записывает в bHasFirstSearchOccurred значение true
2902 Объявляет — FScopeLock ScopeLock(&PauseThreadsCriticalSection);
2903 Объявляет — FScopeLock ScopeLock2(&SafeQueryModifyCriticalSection);
2905 Объявляет — FActiveSearchQueryPtr NewSearchQuery = MakeShared<FActiveSearchQuery, ESPMode::ThreadSafe>();
2906 Вызывает check(NewSearchQuery.IsValid())
2908 Вызывает ActiveSearchCounter.Increment()
2909 Вызывает ActiveSearchQueries.Add(InSearchOriginator, NewSearchQuery)
```

<a id="sym-1044433"></a>

## FFindInBlueprintSearchManager::ContinueSearchQuery

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2912 · function

```
bool FFindInBlueprintSearchManager::ContinueSearchQuery(const FStreamSearch * InSearchOriginator,FSearchData & OutSearchData)
```

AST · строки 2912–2968

```
2915 Вызывает BlockSearchQueryIfPaused()
2917 Вызывает check(InSearchOriginator)
2920 Если (InSearchOriginator->WasStopped())
2922   Возвращает false
2926 Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(InSearchOriginator);
2927 Если (!SearchQuery.IsValid())
2930   Возвращает false
2934 Объявляет — const bool bCheckDeferredList = true;
2935 Объявляет — FSearchData SearchData = GetNextSearchDataForQuery(InSearchOriginator, SearchQuery, bCheckDeferredList);
2936 Если (SearchData.IsValid())
2939   Если (bDisableDeferredIndexing || bDisableThreadedIndexing)
2942     Объявляет — FScopeLock Lock(&SafeModifyCacheCriticalSection);
2945     Записывает в SearchData значение GetSearchDataForAssetPath(SearchData.AssetPath)
2948     Если (SearchData.IsValid() && SearchData.HasEncodedValue())
2950       Если (ProcessEncodedValueForUnloadedBlueprint(SearchData))
2952         Вызывает check(SearchData.ImaginaryBlueprint.IsValid())
2955         Вызывает SearchData.ImaginaryBlueprint->EnableInterlockedParsing()
2959       Вызывает ApplySearchDataToDatabase(SearchData)
2963   Записывает в OutSearchData значение SearchData
2964   Возвращает true
2967 Возвращает false
```

<a id="sym-1044434"></a>

## FFindInBlueprintSearchManager::EnsureSearchQueryEnds

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2970 · function

```
void FFindInBlueprintSearchManager::EnsureSearchQueryEnds(const class FStreamSearch * InSearchOriginator)
```

AST · строки 2970–2981

```
2973 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2976 Если (ActiveSearchQueries.Contains(InSearchOriginator))
2978   Вызывает ActiveSearchQueries.Remove(InSearchOriginator)
2979   Вызывает ActiveSearchCounter.Decrement()
```

<a id="sym-1044435"></a>

## FFindInBlueprintSearchManager::GetPercentComplete

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2983 · function

```
float FFindInBlueprintSearchManager::GetPercentComplete(const FStreamSearch * InSearchOriginator) const
```

AST · строки 2983–2996

```
2985 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2986 Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(InSearchOriginator);
2988 Объявляет — float ReturnPercent = 0.0f;
2990 Если (SearchQuery.IsValid())
2992   Записывает в ReturnPercent значение (float)SearchQuery->SearchCount / (float)SearchArray.Num()
2995 Возвращает ReturnPercent
```

<a id="sym-1044436"></a>

## FFindInBlueprintSearchManager::QuerySingleBlueprint

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 2998 · function

```
FSearchData FFindInBlueprintSearchManager::QuerySingleBlueprint(UBlueprint * InBlueprint,bool bInRebuildSearchData)
```

AST · строки 2998–3034

```
3003 Объявляет — const bool bIsDiffingBlueprint = InBlueprint->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing);
3004 Если (!bIsDiffingBlueprint)
3006   Если (bInRebuildSearchData)
3009     Вызывает AddOrUpdateBlueprintSearchMetadata(InBlueprint, EAddOrUpdateBlueprintSearchMetadataFlags::ForceRecache)
3012   Объявляет — UObject* AssetObject = GetAssetObject(InBlueprint);
3013   Вызывает check(AssetObject)
3015   Объявляет — FSoftObjectPath Key(AssetObject);
3016   Объявляет — FSearchData SearchData = GetSearchDataForAssetPath(Key);
3017   Если (SearchData.IsValid())
3019     Возвращает SearchData
3021   Иначе
3021     Если (bInRebuildSearchData)
3025       Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to query a Blueprint (%ls) that was not re-indexed even after rebuilding. No results can be returned.", *InBlueprint->GetPathName())
3028 Иначе
3031   Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to query an old Blueprint package opened for diffing!")
3033 Возвращает FSearchData()
```

<a id="sym-1044437"></a>

## FFindInBlueprintSearchManager::PauseFindInBlueprintSearch

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3036 · function

```
void FFindInBlueprintSearchManager::PauseFindInBlueprintSearch()
```

AST · строки 3036–3061

```
3039 Вызывает PauseThreadsCriticalSection.Lock()
3040 Записывает в bIsPausing значение true
3045 Вызывает check(IsInGameThread())
3046 Объявляет — FTaskGraphInterface& TaskGraphInterface = FTaskGraphInterface::Get();
3049 Цикл с условием — while(ActiveSearchCounter.GetValue() > 0)
3053   Если (TaskGraphInterface.IsThreadProcessingTasks(ENamedThreads::GameThread))
3055     Вызывает TaskGraphInterface.ProcessThreadUntilIdle(ENamedThreads::GameThread)
3059   Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-1044438"></a>

## FFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3063 · function

```
void FFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch()
```

AST · строки 3063–3071

```
3066 Вызывает CleanCache()
3067 Записывает в bIsPausing значение false
3070 Вызывает PauseThreadsCriticalSection.Unlock()
```

<a id="sym-1044439"></a>

## FFindInBlueprintSearchManager::CleanCache

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3073 · function

```
void FFindInBlueprintSearchManager::CleanCache()
```

AST · строки 3073–3150

```
3076 Объявляет — TMap<const FStreamSearch*, FSoftObjectPath> CacheQueries;
3077 Цикл — for( auto It = ActiveSearchQueries.CreateIterator() ; It ; ++It )
3079   Объявляет — const FStreamSearch* ActiveSearch = It.Key();
3080   Вызывает check(ActiveSearch)
3082   Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(ActiveSearch);
3083   Если (SearchQuery.IsValid())
3087     Объявляет — const bool bCheckDeferredList = false;
3088     Объявляет — FSearchData SearchData = GetNextSearchDataForQuery(ActiveSearch, SearchQuery, bCheckDeferredList);
3089     Если (SearchData.IsValid())
3091       Объявляет — FSoftObjectPath CachePath = SearchData.AssetPath;
3092       Вызывает CacheQueries.Add(ActiveSearch, CachePath)
3098 Объявляет — TMap<FSoftObjectPath, int32> NewSearchMap;
3099 Объявляет — TArray<FSearchData> NewSearchArray;
3102 Объявляет — FScopeLock Lock(&SafeModifyCacheCriticalSection);
3104 Перебор — for(const TPair<FSoftObjectPath, int32>& SearchValuePair : SearchMap)
3109   Объявляет — const bool bEvenIfPendingKill = true;
3110   Объявляет — FSearchData& SearchData = SearchArray[SearchValuePair.Value];
3111   Если (!SearchData.IsValid() || SearchData.IsMarkedForDeletion() || SearchData.Blueprint.IsStale() || (SearchData.Blueprint.IsValid(bEvenIfPendingKill) && !IsValid(SearchData.Blueprint.Get(bEvenIfPendingKill))))
3117     Вызывает PendingAssets.Remove(SearchData.AssetPath)
3118     Вызывает UnindexedAssets.Remove(SearchData.AssetPath)
3120   Иначе
3123     Вызывает NewSearchMap.Add(SearchValuePair.Key, NewSearchArray.Add(MoveTemp(SearchData)))
3127 Записывает в SearchMap значение MoveTemp( NewSearchMap )
3128 Записывает в SearchArray значение MoveTemp( NewSearchArray )
3131 Перебор — for( auto& CacheQuery : CacheQueries )
3133   Объявляет — int32 NewMappedIndex = 0;
3135   Если (!CacheQuery.Value.IsNull())
3137     Объявляет — int32* NewMappedIndexPtr = SearchMap.Find(CacheQuery.Value);
3138     Вызывает check(NewMappedIndexPtr)
3140     Записывает в NewMappedIndex значение *NewMappedIndexPtr
3142   Иначе
3144     Записывает в NewMappedIndex значение SearchArray.Num()
3148   Записывает в (ActiveSearchQueries.FindRef(CacheQuery.Key))->NextIndex значение NewMappedIndex
```

<a id="sym-1044440"></a>

## FFindInBlueprintSearchManager::BuildCache

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3152 · function

```
void FFindInBlueprintSearchManager::BuildCache()
```

AST · строки 3152–3188

```
3154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFindInBlueprintSearchManager::BuildCache)
3156 Если (!ensure(AssetRegistryModule))
3158   Завершает вызов без значения
3161 Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
3162 Если (!AssetRegistry)
3164   Завершает вызов без значения
3167 Объявляет — TArray< FAssetData > BlueprintAssets;
3168 Объявляет — FARFilter ClassFilter;
3169 Записывает в ClassFilter.bRecursiveClasses значение true
3170 Записывает в ClassFilter.bIncludeOnlyOnDiskAssets значение true
3172 Перебор — for (FTopLevelAssetPath ClassPathName : FBlueprintAssetHandler::Get().GetRegisteredClassNames())
3174   Вызывает ClassFilter.ClassPaths.Add(ClassPathName)
3177 Вызывает AssetRegistry->GetAssets(ClassFilter, BlueprintAssets)
3179 Перебор — for( FAssetData& Asset : BlueprintAssets )
3181   Вызывает OnAssetAdded(Asset)
3185 Вызывает AssetRegistry->OnAssetAdded().AddRaw(this, &FFindInBlueprintSearchManager::OnAssetAdded)
3186 Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FFindInBlueprintSearchManager::OnAssetRemoved)
3187 Вызывает AssetRegistry->OnAssetRenamed().AddRaw(this, &FFindInBlueprintSearchManager::OnAssetRenamed)
```

<a id="sym-1044441"></a>

## FFindInBlueprintSearchManager::DumpCache

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3190 · function

```
void FFindInBlueprintSearchManager::DumpCache(FArchive & Ar)
```

AST · строки 3190–3201

```
3192 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
3194 Перебор — for (const FSearchData& SearchData : SearchArray)
3196   Если (SearchData.ImaginaryBlueprint.IsValid())
3198     Вызывает SearchData.ImaginaryBlueprint->DumpParsedObject(Ar)
```

<a id="sym-1044442"></a>

## FFindInBlueprintSearchManager::DoRandomIndexCacheRebuild

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3203 · function

```
void FFindInBlueprintSearchManager::DoRandomIndexCacheRebuild()
```

AST · строки 3203–3240

```
3205 Если (AssetRegistryModule && bHasFirstSearchOccurred && !IsCacheInProgress())
3207   Объявляет — FARFilter ARFilter;
3208   Записывает в ARFilter.bRecursiveClasses значение true
3209   Перебор — for (FTopLevelAssetPath ClassPathName : FBlueprintAssetHandler::Get().GetRegisteredClassNames())
3211     Вызывает ARFilter.ClassPaths.Add(ClassPathName)
3214   Объявляет — TArray<FAssetData> AssetList;
3215   Вызывает AssetRegistryModule->Get().GetAssets(ARFilter, AssetList)
3216   Если (AssetList.IsEmpty())
3218     Завершает вызов без значения
3221   Объявляет — const int32 MinSize = FMath::Min(1000, AssetList.Num());
3222   Объявляет — const int32 MaxSize = FMath::Min(10000, AssetList.Num());
3223   Объявляет — const int32 SubsetSize = MinSize + (FMath::Rand() % (MaxSize - MinSize + 1));
3224   Объявляет — const int32 StartingIndex = FMath::Rand() % (AssetList.Num() - SubsetSize + 1);
3225   Цикл — for (int32 i = StartingIndex; i < StartingIndex + SubsetSize; ++i)
3227     Вызывает RemoveBlueprintByPath(AssetList[i].ToSoftObjectPath())
3229     Если (AssetList[i].IsAssetLoaded())
3231       Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(AssetList[i].GetAsset());
3232       Вызывает AddOrUpdateBlueprintSearchMetadata(Blueprint)
3234     Иначе
3236       Вызывает AddUnloadedBlueprintSearchMetadata(AssetList[i])
```

<a id="sym-1044443"></a>

## FFindInBlueprintSearchManager::ConvertHexStringToFText

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3242 · function

```
FText FFindInBlueprintSearchManager::ConvertHexStringToFText(FString InHexString)
```

AST · строки 3242–3256

```
3244 Объявляет — TArray<uint8> SerializedData;
3245 Вызывает SerializedData.AddZeroed(InHexString.Len())
3247 Вызывает HexToBytes(InHexString, SerializedData.GetData())
3249 Объявляет — FText ResultText;
3251 Объявляет — FMemoryReader Ar(SerializedData);
3252 Операция — Ar << ResultText
3253 Вызывает Ar.Close()
3255 Возвращает ResultText
```

<a id="sym-1044444"></a>

## FFindInBlueprintSearchManager::ConvertFTextToHexString

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3258 · function

```
FString FFindInBlueprintSearchManager::ConvertFTextToHexString(FText InValue)
```

AST · строки 3258–3267

```
3260 Объявляет — TArray<uint8> SerializedData;
3261 Объявляет — FMemoryWriter Ar(SerializedData);
3263 Операция — Ar << InValue
3264 Вызывает Ar.Close()
3266 Возвращает BytesToHex(SerializedData.GetData(), SerializedData.Num())
```

<a id="sym-1044445"></a>

## FFindInBlueprintSearchManager::GenerateSearchIndexForDebugging

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3269 · function

```
FString FFindInBlueprintSearchManager::GenerateSearchIndexForDebugging(UBlueprint * InBlueprint)
```

AST · строки 3269–3273

```
3271 Объявляет — using namespace BlueprintSearchMetaDataHelpers;
3272 Возвращает GatherBlueprintSearchMetadata<TFindInBlueprintJsonStringWriter<TPrettyJsonPrintPolicy<TCHAR>>>(InBlueprint, EFiBVersion::FIB_VER_LATEST)
```

<a id="sym-1044446"></a>

## FFindInBlueprintSearchManager::OnCacheAllUnindexedAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3275 · function

```
void FFindInBlueprintSearchManager::OnCacheAllUnindexedAssets(bool bInSourceControlActive,bool bInCheckoutAndSave)
```

AST · строки 3275–3296

```
3278 Если (CachingObject.IsValid())
3280   Если (bInSourceControlActive && bInCheckoutAndSave)
3282     Объявляет — TArray<FString> UncachedAssetStrings;
3283     Объявляет — const TArray<FSoftObjectPath>& TotalUncachedAssets = CachingObject->GetUncachedAssetList();
3285     Вызывает UncachedAssetStrings.Reserve(TotalUncachedAssets.Num())
3286     Перебор — for (const FSoftObjectPath& UncachedAsset : TotalUncachedAssets)
3288       Вызывает UncachedAssetStrings.Add(UncachedAsset.ToString())
3290     Вызывает FEditorFileUtils::CheckoutPackages(UncachedAssetStrings)
3294   Вызывает CachingObject->Start()
```

<a id="sym-1044447"></a>

## FFindInBlueprintSearchManager::CacheAllAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3298 · function

```
void FFindInBlueprintSearchManager::CacheAllAssets(TWeakPtr<SFindInBlueprints> InSourceWidget,const FFindInBlueprintCachingOptions & InOptions)
```

AST · строки 3298–3469

```
3301 Если (!IsCacheInProgress())
3303   Объявляет — FCacheAllBlueprintsTickableObject::FCacheParams CacheParams;
3304   Записывает в CacheParams.OpType значение InOptions.OpType
3306   Если (CacheParams.OpType == EFiBCacheOpType::CachePendingAssets)
3308     Записывает в CacheParams.OnFinished значение InOptions.OnFinished
3309     Записывает в CacheParams.AsyncTaskBatchSize значение AsyncTaskBatchSize
3312     Объявляет — const bool bIsPIESimulating = (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
3315     Если ((PendingAssets.Num() > 1) && !bIsPIESimulating)
3317       Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::ShowProgress
3321     Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::HideNotifications
3323     Объявляет — const bool bIsAssetDiscoveryInProgress = IsAssetDiscoveryInProgress();
3326     Объявляет — bool bIsCachingDiscoveredAssets = EnumHasAnyFlags(InOptions.OpFlags, EFiBCacheOpFlags::IsCachingDiscoveredAssets);
3327     Если (!bIsCachingDiscoveredAssets)
3330       Записывает в bIsCachingDiscoveredAssets значение !bDisableDeferredIndexing && bIsAssetDiscoveryInProgress
3333     Если (bIsCachingDiscoveredAssets)
3335       Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::IsCachingDiscoveredAssets
3337       Если (bIsAssetDiscoveryInProgress)
3340         Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::HideProgressBars
3341         Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::KeepProgressVisibleOnCompletion
3345     Если (bDisableThreadedIndexing)
3347       Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::ExecuteOnMainThread
3355     Записывает в SourceCachingWidget значение InSourceWidget
3358     Если (bDisableThreadedIndexing || bHasFirstSearchOccurred)
3361       Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(PendingAssets, CacheParams)
3363     Иначе
3366       Объявляет — TSet<FSoftObjectPath> AssetsToPartiallyCache;
3367       Перебор — for (const FSoftObjectPath& AssetPath : PendingAssets)
3369         Если (const int32* IndexPtr = SearchMap.Find(AssetPath))
3371           Объявляет — const FSearchData& SearchData = SearchArray[*IndexPtr];
3372           Если (!SearchData.IsIndexingCompleted() && SearchData.Value.Len() == 0)
3374             Вызывает AssetsToPartiallyCache.Add(AssetPath)
3379         Вызывает AssetsToIndexOnFirstSearch.Add(AssetPath)
3383       Если (AssetsToPartiallyCache.Num() > 0)
3386         Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::ExecuteGatherPhaseOnly
3389         Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(MoveTemp(AssetsToPartiallyCache), CacheParams)
3394     Если (CachingObject.IsValid())
3396       Вызывает CachingObject->Start()
3400     Вызывает PendingAssets.Empty()
3402   Иначе
3404     Объявляет — TArray<FSoftObjectPath> BlueprintsToUpdate;
3406     Перебор — for (FSearchData SearchData : SearchArray)
3408       Если ((SearchData.Value.Len() != 0 || SearchData.ImaginaryBlueprint.IsValid()) && SearchData.VersionInfo.FiBDataVersion < InOptions.MinimiumVersionRequirement)
3410         Вызывает BlueprintsToUpdate.Add(SearchData.AssetPath)
3414     Объявляет — FText DialogTitle = LOCTEXT("ConfirmIndexAll_Title", "Indexing All");
3415     Объявляет — FFormatNamedArguments Args;
3416     Вызывает Args.Add(TEXT("PackageCount"), UnindexedAssets.Num() + BlueprintsToUpdate.Num())
3417     Вызывает Args.Add(TEXT("UnindexedCount"), UnindexedAssets.Num())
3418     Вызывает Args.Add(TEXT("OutOfDateCount"), BlueprintsToUpdate.Num())
3421     Объявляет — const bool bCanCheckoutResaveAll = GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints == EFiBIndexAllPermission::CheckoutAndResave;
3424     Объявляет — EAppReturnType::Type ReturnValue;
3425     Если (bCanCheckoutResaveAll)
3427       Объявляет — const FText DialogDisplayText = FText::Format(LOCTEXT("CacheAllConfirmationMessage_UnindexedAndOutOfDate_WithCheckout", "About to CHECKOUT and RESAVE {PackageCount} Blueprints ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date)! The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. \n\nLoaded assets must be resaved to make this indexing permanent, otherwise their updated searchability is for this editor session only. Select 'Yes' to checkout, load and resave all Blueprints with an outdated index. Select 'No' to load these Blueprints only without checking out and resaving them."), Args);
3428       Записывает в ReturnValue значение FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogDisplayText, DialogTitle)
3430     Иначе
3432       Объявляет — const FText DialogDisplayText = FText::Format(LOCTEXT("CacheAllConfirmationMessage_UnindexedAndOutOfDate_LoadOnly", "About to load {PackageCount} Blueprints ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date)! The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. \n\nLoaded assets must be resaved to make this indexing permanent, otherwise their updated searchability is for this editor session only. Your editor settings disallow resaving all these assets from this window, see Blueprint Editor Settings: AllowIndexAllBlueprints."), Args);
3433       Записывает в ReturnValue значение FMessageDialog::Open(EAppMsgType::OkCancel, DialogDisplayText, DialogTitle)
3437     Если (ReturnValue != EAppReturnType::Cancel)
3439       Вызывает FailedToCachePaths.Empty()
3441       Объявляет — TSet<FSoftObjectPath> TempUncachedAssets;
3442       Вызывает TempUncachedAssets.Append(UnindexedAssets)
3443       Вызывает TempUncachedAssets.Append(BlueprintsToUpdate)
3445       Объявляет — const bool bCheckOutAndSave = bCanCheckoutResaveAll && (ReturnValue == EAppReturnType::Yes);
3446       Записывает в CacheParams.OpFlags значение EFiBCacheOpFlags::ShowProgress | EFiBCacheOpFlags::AllowUserCancel | EFiBCacheOpFlags::AllowUserCloseProgress
3447       Если (bCheckOutAndSave)
3449         Обновляет CacheParams.OpFlags операцией |= с EFiBCacheOpFlags::CheckOutAndSave
3451       Записывает в CacheParams.OnFinished значение InOptions.OnFinished
3452       Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(TempUncachedAssets, CacheParams)
3454       Объявляет — const bool bIsSourceControlEnabled = ISourceControlModule::Get().IsEnabled();
3455       Если (!bIsSourceControlEnabled && bCheckOutAndSave)
3458         Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed::CreateRaw(this, &FFindInBlueprintSearchManager::OnCacheAllUnindexedAssets, bCheckOutAndSave), ELoginWindowMode::Modeless, EOnLoginWindowStartup::PreserveProvider)
3460       Иначе
3462         Вызывает OnCacheAllUnindexedAssets(bIsSourceControlEnabled, bCheckOutAndSave)
3465       Записывает в SourceCachingWidget значение InSourceWidget
```

<a id="sym-1044448"></a>

## FFindInBlueprintSearchManager::ExportOutdatedAssetList

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3471 · function

```
void FFindInBlueprintSearchManager::ExportOutdatedAssetList()
```

AST · строки 3471–3523

```
3474 Объявляет — const FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir());
3475 Объявляет — const FString FullPath = FString::Printf(TEXT("%s/FindInBlueprints_OutdatedAssetList.txt"), *FileLocation);
3477 Если (FArchive* Ar = IFileManager::Get().CreateFileWriter(*FullPath))
3480   Объявляет — const FString UnindexedHeader = TEXT("Unindexed assets:\n");
3481   Вызывает Ar->Serialize(TCHAR_TO_ANSI(*UnindexedHeader), UnindexedHeader.Len())
3483   Перебор — for (const FSoftObjectPath& SoftObjPath : UnindexedAssets)
3485     Объявляет — const FString UnindexedEntry = FString::Printf(TEXT("%s\n"), *SoftObjPath.ToString());
3486     Вызывает Ar->Serialize(TCHAR_TO_ANSI(*UnindexedEntry), UnindexedEntry.Len())
3490   Объявляет — const FString OutOfDateHeader = TEXT("\nOut-of-date assets:\n");
3491   Вызывает Ar->Serialize(TCHAR_TO_ANSI(*OutOfDateHeader), OutOfDateHeader.Len())
3492   Перебор — for (FSearchData SearchData : SearchArray)
3494     Если ((SearchData.Value.Len() != 0 || SearchData.ImaginaryBlueprint.IsValid()) && SearchData.VersionInfo.FiBDataVersion < EFiBVersion::FIB_VER_LATEST)
3496       Объявляет — const FString OutdatedEntry = FString::Printf(TEXT("%s\n"), *SearchData.AssetPath.ToString());
3497       Вызывает Ar->Serialize(TCHAR_TO_ANSI(*OutdatedEntry), OutdatedEntry.Len())
3501   Вызывает Ar->Close()
3502   Операция — delete Ar
3505   Объявляет — FFormatNamedArguments Args;
3506   Вызывает Args.Add(TEXT("OutputPath"), FText::FromString(FullPath))
3507   Объявляет — const FText ExportConfirmationText = FText::Format(LOCTEXT("ExportListConfirmationMessage", "Saved list of blueprints with out-of-date metadata to {OutputPath}"), Args);
3509   Вызывает UE_LOGF(LogFindInBlueprint, Log, "%ls", *ExportConfirmationText.ToString())
3510   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ExportConfirmationText)
3512 Иначе
3515   Объявляет — FFormatNamedArguments Args;
3516   Вызывает Args.Add(TEXT("OutputPath"), FText::FromString(FullPath))
3517   Объявляет — const FText ExportFailureText = LOCTEXT("ExportListFailureMessage", "Failed to write to {OutputPath}");
3519   Вызывает UE_LOGF(LogFindInBlueprint, Log, "%ls", *ExportFailureText.ToString())
3520   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ExportFailureText)
```

<a id="sym-1044449"></a>

## FFindInBlueprintSearchManager::CancelCacheAll

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3525 · function

```
void FFindInBlueprintSearchManager::CancelCacheAll(SFindInBlueprints * InFindInBlueprintWidget)
```

AST · строки 3525–3532

```
3527 Если (IsCacheInProgress() && ((SourceCachingWidget.IsValid() && SourceCachingWidget.Pin().Get() == InFindInBlueprintWidget) || !SourceCachingWidget.IsValid()))
3529   Вызывает CachingObject->OnCancelCaching(!SourceCachingWidget.IsValid())
3530   Вызывает SourceCachingWidget.Reset()
```

<a id="sym-1044450"></a>

## FFindInBlueprintSearchManager::GetCurrentCacheIndex

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3534 · function

```
int32 FFindInBlueprintSearchManager::GetCurrentCacheIndex() const
```

AST · строки 3534–3543

```
3536 Объявляет — int32 CachingIndex = 0;
3537 Если (CachingObject.IsValid())
3539   Записывает в CachingIndex значение CachingObject->GetCurrentCacheIndex()
3542 Возвращает CachingIndex
```

<a id="sym-1044451"></a>

## FFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3545 · function

```
FSoftObjectPath FFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath() const
```

AST · строки 3545–3554

```
3547 Объявляет — FSoftObjectPath CachingBPPath;
3548 Если (CachingObject.IsValid())
3550   Записывает в CachingBPPath значение CachingObject->GetCurrentCacheBlueprintPath()
3553 Возвращает CachingBPPath
```

<a id="sym-1044452"></a>

## FFindInBlueprintSearchManager::GetCacheProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3556 · function

```
float FFindInBlueprintSearchManager::GetCacheProgress() const
```

AST · строки 3556–3566

```
3558 Объявляет — float ReturnCacheValue = 1.0f;
3560 Если (CachingObject.IsValid())
3562   Записывает в ReturnCacheValue значение CachingObject->GetCacheProgress()
3565 Возвращает ReturnCacheValue
```

<a id="sym-1044453"></a>

## FFindInBlueprintSearchManager::GetNumberUnindexedAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3568 · function

```
int32 FFindInBlueprintSearchManager::GetNumberUnindexedAssets() const
```

Возвращает результат UnindexedAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3568–3571

```
3570 Возвращает UnindexedAssets.Num()
```

<a id="sym-1044454"></a>

## FFindInBlueprintSearchManager::GetNumberUncachedAssets

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3573 · function

```
int32 FFindInBlueprintSearchManager::GetNumberUncachedAssets() const
```

AST · строки 3573–3581

```
3575 Если (CachingObject.IsValid())
3577   Возвращает CachingObject->GetUncachedAssetCount()
3580 Возвращает 0
```

<a id="sym-1044455"></a>

## FFindInBlueprintSearchManager::StartedCachingBlueprints

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3583 · function

```
void FFindInBlueprintSearchManager::StartedCachingBlueprints(EFiBCacheOpType InCacheOpType,EFiBCacheOpFlags InCacheOpFlags)
```

AST · строки 3583–3593

```
3586 Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3588   Если (FindResultsPtr.IsValid())
3590     Вызывает FindResultsPtr.Pin()->OnCacheStarted(InCacheOpType, InCacheOpFlags)
```

<a id="sym-1044456"></a>

## FFindInBlueprintSearchManager::FinishedCachingBlueprints

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3595 · function

```
void FFindInBlueprintSearchManager::FinishedCachingBlueprints(EFiBCacheOpType InCacheOpType,EFiBCacheOpFlags InCacheOpFlags,int32 InNumberCached,TSet<FSoftObjectPath> & InFailedToCacheList)
```

AST · строки 3595–3648

```
3598 Записывает в FailedToCachePaths значение InFailedToCacheList
3600 Объявляет — bool bContinueCachingPendingAssets = false;
3601 Если (InCacheOpType == EFiBCacheOpType::CachePendingAssets)
3604   Объявляет — const bool bIsCachingDiscoveredAssets = EnumHasAnyFlags(InCacheOpFlags, EFiBCacheOpFlags::IsCachingDiscoveredAssets);
3605   Если (bIsCachingDiscoveredAssets && PendingAssets.Num() > 0)
3608     Записывает в bContinueCachingPendingAssets значение true
3610   Иначе
3610     Если (!IsAssetDiscoveryInProgress())
3613       Обновляет InCacheOpFlags операцией &= с ~(EFiBCacheOpFlags::HideProgressBars | EFiBCacheOpFlags::IsCachingDiscoveredAssets | EFiBCacheOpFlags::KeepProgressVisibleOnCompletion)
3618 Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3620   Если (FindResultsPtr.IsValid() && FindResultsPtr != SourceCachingWidget)
3622     Вызывает FindResultsPtr.Pin()->OnCacheComplete(InCacheOpType, InCacheOpFlags)
3627 Если (SourceCachingWidget.IsValid() && !CachingObject->HasPostCacheWork())
3629   Вызывает SourceCachingWidget.Pin()->OnCacheComplete(InCacheOpType, InCacheOpFlags)
3633 Вызывает CachingObject.Reset()
3636 Если (bContinueCachingPendingAssets)
3638   Объявляет — FFindInBlueprintCachingOptions CacheOptions;
3639   Записывает в CacheOptions.OpType значение InCacheOpType
3640   Записывает в CacheOptions.OpFlags значение InCacheOpFlags
3641   Вызывает CacheAllAssets(SourceCachingWidget, CacheOptions)
3643 Иначе
3646   Вызывает SourceCachingWidget.Reset()
```

<a id="sym-1044457"></a>

## FFindInBlueprintSearchManager::IsCacheInProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3650 · function

```
bool FFindInBlueprintSearchManager::IsCacheInProgress() const
```

Возвращает результат CachingObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3650–3653

```
3652 Возвращает CachingObject.IsValid()
```

<a id="sym-1044458"></a>

## FFindInBlueprintSearchManager::IsUnindexedCacheInProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3655 · function

```
bool FFindInBlueprintSearchManager::IsUnindexedCacheInProgress() const
```

AST · строки 3655–3658

```
3657 Возвращает IsCacheInProgress() && CachingObject->GetCurrentCacheOpType() == EFiBCacheOpType::CacheUnindexedAssets
```

<a id="sym-1044459"></a>

## FFindInBlueprintSearchManager::IsAssetDiscoveryInProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3660 · function

```
bool FFindInBlueprintSearchManager::IsAssetDiscoveryInProgress() const
```

AST · строки 3660–3663

```
3662 Возвращает GIsRunning && AssetRegistryModule && AssetRegistryModule->Get().IsLoadingAssets()
```

<a id="sym-1044460"></a>

## FFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3665 · function

```
bool FFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress() const
```

AST · строки 3665–3669

```
3668 Возвращает ActiveSearchQueries.Num() > 0
```

<a id="sym-1044461"></a>

## FFindInBlueprintSearchManager::ConvertJsonStringToObject

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3671 · function

```
TSharedPtr<FJsonObject> FFindInBlueprintSearchManager::ConvertJsonStringToObject(FSearchDataVersionInfo InVersionInfo,const FString & InJsonString,TMap<int32,FText> & OutFTextLookupTable)
```

AST · строки 3671–3717

```
3681 Объявляет — TArray<uint8> DerivedData;
3685 Объявляет — int32 SizeOfData;
3686 Объявляет — FBufferReader ReaderStream((void*)*InJsonString, InJsonString.Len() * sizeof(TCHAR), false);
3689 Вызывает checkf(FiBSerializationHelpers::ValidateSearchDataVersionInfo(InVersionInfo), TEXT("FiB: Invalid JSON stream data version."))
3692 Если (InVersionInfo.FiBDataVersion > EFiBVersion::FIB_VER_BASE)
3695   Объявляет — const int32 Version = FiBSerializationHelpers::Deserialize<int32>(ReaderStream);
3698   Вызывает ensureMsgf(Version == InVersionInfo.FiBDataVersion, TEXT("FiB: JSON stream data does not match search data version from database. This is unexpected."))
3702 Вызывает ReaderStream.SetCustomVersions(InVersionInfo.CustomVersions)
3705 Записывает в SizeOfData значение FiBSerializationHelpers::Deserialize<int32>(ReaderStream)
3708 Объявляет — TMap<int32, FText> LookupTable;
3709 Записывает в OutFTextLookupTable значение LookupTable = FiBSerializationHelpers::Deserialize< TMap<int32, FText> >(ReaderStream, SizeOfData)
3712 Объявляет — TSharedPtr<FJsonObject> JsonObject = nullptr;
3713 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReader<TCHAR>::Create(&ReaderStream);
3714 Вызывает FJsonSerializer::Deserialize( Reader, JsonObject )
3716 Возвращает JsonObject
```

<a id="sym-1044462"></a>

## FFindInBlueprintSearchManager::GlobalFindResultsClosed

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3719 · function

```
void FFindInBlueprintSearchManager::GlobalFindResultsClosed(const TSharedRef<SFindInBlueprints> & FindResults)
```

AST · строки 3719–3736

```
3721 Вызывает CSV_EVENT(FindInBlueprint, TEXT("GlobalFindResultsClosed: %s"), *FindResults->GetHostTabId().ToString())
3723 Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3725   Если (FindResultsPtr.Pin() == FindResults)
3727     Вызывает GlobalFindResults.Remove(FindResultsPtr)
3729     Если (IsCacheInProgress() && SourceCachingWidget == FindResultsPtr)
3731       Вызывает SourceCachingWidget.Reset()
3733     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1044463"></a>

## FFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3738 · function

```
FText FFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel(int32 TabIdx)
```

AST · строки 3738–3761

```
3740 Объявляет — int32 NumOpenGlobalFindResultsTabs = 0;
3741 Цикл — for (int32 i = GlobalFindResults.Num() - 1; i >= 0; --i)
3743   Если (GlobalFindResults[i].IsValid())
3745     Операция — ++NumOpenGlobalFindResultsTabs
3747   Иначе
3749     Вызывает GlobalFindResults.RemoveAt(i)
3753 Если (NumOpenGlobalFindResultsTabs > 1 || TabIdx > 0)
3755   Возвращает FText::Format(LOCTEXT("GlobalFindResultsTabNameWithIndex", "Find in Blueprints {0}"), FText::AsNumber(TabIdx + 1))
3757 Иначе
3759   Возвращает LOCTEXT("GlobalFindResultsTabName", "Find in Blueprints")
```

<a id="sym-1044464"></a>

## FFindInBlueprintSearchManager::SpawnGlobalFindResultsTab

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3763 · function

```
TSharedRef<SDockTab> FFindInBlueprintSearchManager::SpawnGlobalFindResultsTab(const FSpawnTabArgs & SpawnTabArgs,int32 TabIdx)
```

AST · строки 3763–3788

```
3765 Вызывает CSV_EVENT(FindInBlueprint, TEXT("SpawnGlobalFindResultsTab: %d"), TabIdx)
3767 Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel, TabIdx));
3769 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(Label) .ToolTipText(LOCTEXT("GlobalFindResultsTabTooltip", "Search for a string in all Blueprint assets."));
3774 Объявляет — TSharedRef<SFindInBlueprints> FindResults = SNew(SFindInBlueprints) .ContainingTab(NewTab);
3778 Если (IsCacheInProgress())
3780   Вызывает FindResults->OnCacheStarted(CachingObject->GetCurrentCacheOpType(), CachingObject->GetCurrentCacheOpFlags())
3783 Вызывает GlobalFindResults.Add(FindResults)
3785 Вызывает NewTab->SetContent(FindResults)
3787 Возвращает NewTab
```

<a id="sym-1044465"></a>

## FFindInBlueprintSearchManager::OpenGlobalFindResultsTab

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3790 · function

```
TSharedPtr<SFindInBlueprints> FFindInBlueprintSearchManager::OpenGlobalFindResultsTab()
```

AST · строки 3790–3822

```
3792 Объявляет — TSet<FName> OpenGlobalTabIDs;
3794 Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3796   Объявляет — TSharedPtr<SFindInBlueprints> FindResults = FindResultsPtr.Pin();
3797   Если (FindResults.IsValid())
3799     Вызывает OpenGlobalTabIDs.Add(FindResults->GetHostTabId())
3803 Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); ++Idx)
3805   Объявляет — const FName GlobalTabId = GlobalFindResultsTabIDs[Idx];
3806   Если (!OpenGlobalTabIDs.Contains(GlobalTabId))
3808     Объявляет — TSharedPtr<SDockTab> NewTab = FGlobalTabmanager::Get()->TryInvokeTab(GlobalTabId);
3809     Если (NewTab.IsValid())
3811       Объявляет — TSharedRef<SFindInBlueprints> NewFindTab = StaticCastSharedRef<SFindInBlueprints>(NewTab->GetContent());
3812       Возвращает NewFindTab
3814     Иначе
3816       Выходит из ближайшего цикла или switch — break;
3821 Возвращает TSharedPtr<SFindInBlueprints>()
```

<a id="sym-1044466"></a>

## FFindInBlueprintSearchManager::GetGlobalFindResults

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3824 · function

```
TSharedPtr<SFindInBlueprints> FFindInBlueprintSearchManager::GetGlobalFindResults()
```

AST · строки 3824–3848

```
3826 Объявляет — TSharedPtr<SFindInBlueprints> FindResultsToUse;
3828 Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3830   Объявляет — TSharedPtr<SFindInBlueprints> FindResults = FindResultsPtr.Pin();
3831   Если (FindResults.IsValid() && !FindResults->IsLocked())
3833     Записывает в FindResultsToUse значение FindResults
3834     Выходит из ближайшего цикла или switch — break;
3838 Если (FindResultsToUse.IsValid())
3840   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FindResultsToUse->GetHostTabId())
3842 Иначе
3844   Записывает в FindResultsToUse значение OpenGlobalFindResultsTab()
3847 Возвращает FindResultsToUse
```

<a id="sym-1044467"></a>

## FFindInBlueprintSearchManager::EnableGlobalFindResults

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3850 · function

```
void FFindInBlueprintSearchManager::EnableGlobalFindResults(bool bEnable)
```

AST · строки 3850–3915

```
3852 Объявляет — const TSharedRef<FGlobalTabmanager>& GlobalTabManager = FGlobalTabmanager::Get();
3854 Если (bEnable)
3857   Объявляет — const FSlateIcon GlobalFindResultsIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.FindInBlueprints.MenuIcon");
3858   Записывает в GlobalFindResultsMenuItem значение WorkspaceMenu::GetMenuStructure().GetToolsCategory()->AddGroup( "FindInBlueprints", LOCTEXT("WorkspaceMenu_GlobalFindResultsCategory", "Find in Blueprints"), LOCTEXT("GlobalFindResultsMenuTooltipText", "Find references to functions, events and variables in all Blueprints."), GlobalFindResultsIcon, true)
3865   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3867     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3868     Если (!GlobalTabManager->HasTabSpawner(TabID))
3870       Объявляет — const FText DisplayName = FText::Format(LOCTEXT("GlobalFindResultsDisplayName", "Find in Blueprints {0}"), FText::AsNumber(TabIdx + 1));
3872       Вызывает GlobalTabManager->RegisterNomadTabSpawner(TabID, FOnSpawnTab::CreateRaw(this, &FFindInBlueprintSearchManager::SpawnGlobalFindResultsTab, TabIdx)) .SetDisplayName(DisplayName) .SetIcon(GlobalFindResultsIcon) .SetGroup(GlobalFindResultsMenuItem.ToSharedRef())
3879 Иначе
3882   Объявляет — TSet<TSharedPtr<SFindInBlueprints>> FindResultsToClose;
3884   Перебор — for (TWeakPtr<SFindInBlueprints> FindResultsPtr : GlobalFindResults)
3886     Объявляет — TSharedPtr<SFindInBlueprints> FindResults = FindResultsPtr.Pin();
3887     Если (FindResults.IsValid())
3889       Вызывает FindResultsToClose.Add(FindResults)
3893   Перебор — for (TSharedPtr<SFindInBlueprints> FindResults : FindResultsToClose)
3895     Вызывает FindResults->CloseHostTab()
3898   Вызывает GlobalFindResults.Empty()
3900   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3902     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3903     Если (GlobalTabManager->HasTabSpawner(TabID))
3905       Вызывает GlobalTabManager->UnregisterNomadTabSpawner(TabID)
3909   Если (GlobalFindResultsMenuItem.IsValid())
3911     Вызывает WorkspaceMenu::GetMenuStructure().GetToolsCategory()->RemoveItem(GlobalFindResultsMenuItem.ToSharedRef())
3912     Вызывает GlobalFindResultsMenuItem.Reset()
```

<a id="sym-1044468"></a>

## FFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3917 · function

```
void FFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs(TSharedPtr<class FTabManager> TabManager)
```

AST · строки 3917–3934

```
3919 Если (TabManager.IsValid())
3921   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3923     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3924     Если (!FGlobalTabmanager::Get()->HasTabSpawner(TabID))
3926       Объявляет — TSharedPtr<SDockTab> OrphanedTab = TabManager->FindExistingLiveTab(FTabId(TabID));
3927       Если (OrphanedTab.IsValid())
3929         Вызывает OrphanedTab->RequestCloseTab()
```

<a id="sym-1044469"></a>

## FFindInBlueprintSearchManager::Tick

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3936 · function

```
void FFindInBlueprintSearchManager::Tick(float DeltaTime)
```

AST · строки 3936–3962

```
3938 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, Tick)
3940 Если (bHasFirstSearchOccurred && AssetsToIndexOnFirstSearch.Num() > 0)
3942   Записывает в PendingAssets значение PendingAssets.Union(AssetsToIndexOnFirstSearch)
3943   Вызывает AssetsToIndexOnFirstSearch.Empty()
3946 Если (IsCacheInProgress())
3948   Вызывает check(CachingObject)
3949   Вызывает CachingObject->Tick(DeltaTime)
3951 Иначе
3951   Если (PendingAssets.Num() > 0)
3954     Объявляет — FFindInBlueprintCachingOptions CachingOptions;
3955     Записывает в CachingOptions.OpType значение EFiBCacheOpType::CachePendingAssets
3956     Вызывает CacheAllAssets(nullptr, CachingOptions)
3958   Иначе
3958     Если (CVarRandomSearchIndexCacheRebuildEachTick.GetValueOnGameThread())
3960       Вызывает DoRandomIndexCacheRebuild()
```

<a id="sym-1044470"></a>

## FFindInBlueprintSearchManager::IsTickable

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3964 · function

```
bool FFindInBlueprintSearchManager::IsTickable() const
```

AST · строки 3964–3971

```
3966 Объявляет — const bool bHasPendingAssets = PendingAssets.Num() > 0;
3967 Объявляет — const bool bNeedsFirstIndex = bHasFirstSearchOccurred && AssetsToIndexOnFirstSearch.Num() > 0;
3970 Возвращает IsCacheInProgress() || bNeedsFirstIndex || (bHasPendingAssets && (IsGlobalFindResultsOpen() || IsAsyncSearchQueryInProgress())) || CVarRandomSearchIndexCacheRebuildEachTick.GetValueOnGameThread()
```

<a id="sym-1044471"></a>

## FFindInBlueprintSearchManager::GetStatId

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3973 · function

```
TStatId FFindInBlueprintSearchManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FFindInBlueprintSearchManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 3973–3976

```
3975 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FFindInBlueprintSearchManager, STATGROUP_Tickables)
```

<a id="sym-1044472"></a>

## FFiBDumpIndexCacheToFileExecHelper::Exec_Editor

Source/Editor/Kismet/Private/FindInBlueprintManager.cpp, строка 3980 · function

```
bool FFiBDumpIndexCacheToFileExecHelper::Exec_Editor(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3980–4000

```
3982 Если (FParse::Command(&Cmd, TEXT("DUMPFIBINDEXCACHE")))
3984   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("BlueprintSearchTools"));
3985   Объявляет — FString FullPath = FString::Printf(TEXT("%s/FullBlueprintIndexCacheDump.csv"), *FileLocation);
3987   Объявляет — FArchive* DumpFile = IFileManager::Get().CreateFileWriter(*FullPath);
3988   Если (DumpFile)
3990     Вызывает FFindInBlueprintSearchManager::Get().DumpCache(*DumpFile)
3992     Вызывает DumpFile->Close()
3993     Операция — delete DumpFile
3995     Вызывает UE_LOGF(LogFindInBlueprint, Log, "Wrote full index cache to %ls", *FullPath)
3997   Возвращает true
3999 Возвращает false
```

<a id="sym-1044473"></a>

## FindInBlueprintsHelpers::GetFunctionOriginClass

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 103 · function

```
UClass * FindInBlueprintsHelpers::GetFunctionOriginClass(const UFunction * Function)
```

AST · строки 103–143

```
106 Если (!Function)
108   Возвращает nullptr
112 Цикл с условием — while (const UFunction* SuperFunction = Function->GetSuperFunction())
114   Записывает в Function значение SuperFunction
118 Объявляет — UClass* OwnerClass = Function->GetOwnerClass() && Function->GetOwnerClass()->GetAuthoritativeClass() ? Function->GetOwnerClass()->GetAuthoritativeClass() : Function->GetOwnerClass();
121 Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(OwnerClass))
123   Объявляет — const FName FunctionName = Function->GetFName();
124   Перебор — for (const FImplementedInterface& Interface : BPGC->Interfaces)
126     Если (!Interface.Class)
128       Переходит к следующей итерации — continue;
131     Если (UFunction* InterfaceFunction = Interface.Class->FindFunctionByName(FunctionName))
133       Если (InterfaceFunction->IsSignatureCompatibleWith(Function))
135         Записывает в OwnerClass значение Interface.Class
136         Выходит из ближайшего цикла или switch — break;
142 Возвращает OwnerClass
```

<a id="sym-1044474"></a>

## FindInBlueprintsHelpers::ConstructSearchTermFromFunction

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 145 · function

```
bool FindInBlueprintsHelpers::ConstructSearchTermFromFunction(const UFunction * Function,FString & SearchTerm)
```

AST · строки 145–162

```
147 Если (!Function)
149   Возвращает false
152 Объявляет — const UClass* FuncOriginClass = GetFunctionOriginClass(Function);
153 Если (!FuncOriginClass)
155   Возвращает false
158 Объявляет — const FString FunctionNativeName = Function->GetName();
159 Объявляет — const FString TargetTypeName = FuncOriginClass->GetPathName();
160 Записывает в SearchTerm значение FString::Printf(TEXT("Nodes(\"Native Name\"=+\"%s\" && (Pins(Name=Target && ObjectClass=+\"%s\") || FuncOriginClass=+\"%s\"))"), *FunctionNativeName, *TargetTypeName, *TargetTypeName)
161 Возвращает true
```

<a id="sym-1044475"></a>

## FindInBlueprintsHelpers::AsFText

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 164 · function

```
FText FindInBlueprintsHelpers::AsFText(TSharedPtr<FJsonValue> InJsonValue,const TMap<int32,FText> & InLookupTable)
```

AST · строки 164–172

```
166 Если (const FText* LookupText = InLookupTable.Find(FCString::Atoi(*InJsonValue->AsString())))
168   Возвращает *LookupText
171 Возвращает LOCTEXT("FiBSerializationError", "There was an error in serialization!")
```

<a id="sym-1044476"></a>

## FindInBlueprintsHelpers::AsFText

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 174 · function

```
FText FindInBlueprintsHelpers::AsFText(int32 InValue,const TMap<int32,FText> & InLookupTable)
```

AST · строки 174–182

```
176 Если (const FText* LookupText = InLookupTable.Find(InValue))
178   Возвращает *LookupText
181 Возвращает LOCTEXT("FiBSerializationError", "There was an error in serialization!")
```

<a id="sym-1044477"></a>

## FindInBlueprintsHelpers::IsTextEqualToString

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 184 · function

```
bool FindInBlueprintsHelpers::IsTextEqualToString(const FText & InText,const FString & InString)
```

AST · строки 184–187

```
186 Возвращает InString == InText.ToString() || InString == *FTextInspector::GetSourceString(InText)
```

<a id="sym-1044478"></a>

## FindInBlueprintsHelpers::GetPinTypeAsString

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 189 · function

```
FString FindInBlueprintsHelpers::GetPinTypeAsString(const FEdGraphPinType & InPinType)
```

AST · строки 189–202

```
191 Объявляет — FString Result = InPinType.PinCategory.ToString();
192 Если (UObject* SubCategoryObject = InPinType.PinSubCategoryObject.Get())
194   Обновляет Result операцией += с FString(" '") + SubCategoryObject->GetName() + "'"
196 Иначе
198   Обновляет Result операцией += с FString(" '") + InPinType.PinSubCategory.ToString() + "'"
201 Возвращает Result
```

<a id="sym-1044479"></a>

## FindInBlueprintsHelpers::ParsePinType

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 204 · function

```
bool FindInBlueprintsHelpers::ParsePinType(FText InKey,FText InValue,FEdGraphPinType & InOutPinType)
```

AST · строки 204–234

```
206 Объявляет — bool bParsed = true;
208 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_PinCategory) == 0)
210   Записывает в InOutPinType.PinCategory значение *InValue.ToString()
212 Иначе
212   Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_PinSubCategory) == 0)
214     Записывает в InOutPinType.PinSubCategory значение *InValue.ToString()
216   Иначе
216     Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_ObjectClass) == 0)
218       Записывает в InOutPinType.PinSubCategory значение *InValue.ToString()
220     Иначе
220       Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_IsArray) == 0)
222         Записывает в InOutPinType.ContainerType значение (InValue.ToString().ToBool() ? EPinContainerType::Array : EPinContainerType::None)
224       Иначе
224         Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_IsReference) == 0)
226           Записывает в InOutPinType.bIsReference значение InValue.ToString().ToBool()
228         Иначе
230           Записывает в bParsed значение false
233 Возвращает bParsed
```

<a id="sym-1044480"></a>

## FindInBlueprintsHelpers::ExpandAllChildren

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 236 · function

```
void FindInBlueprintsHelpers::ExpandAllChildren(FSearchResult InTreeNode,TSharedPtr<STreeView<TSharedPtr<FFindInBlueprintsResult>>> InTreeView)
```

AST · строки 236–246

```
238 Если (InTreeNode->Children.Num())
240   Вызывает InTreeView->SetItemExpansion(InTreeNode, true)
241   Цикл — for (int32 i = 0; i < InTreeNode->Children.Num(); i++)
243     Вызывает ExpandAllChildren(InTreeNode->Children[i], InTreeView)
```

<a id="sym-1044481"></a>

## FFindInBlueprintsResult::FFindInBlueprintsResult

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 251 · function

```
FFindInBlueprintsResult::FFindInBlueprintsResult(const FText & InDisplayText)
```

AST · строки 251–254

```
252 Инициализирует — : DisplayText(InDisplayText)
253 Пустое тело функции.
```

<a id="sym-1044482"></a>

## FFindInBlueprintsResult::OnClick

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 256 · function

```
FReply FFindInBlueprintsResult::OnClick()
```

AST · строки 256–274

```
259 Если (Parent.IsValid())
261   Возвращает Parent.Pin()->OnClick()
263 Иначе
266   Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
267   Если (Blueprint)
269     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Blueprint, false)
273 Возвращает FReply::Handled()
```

<a id="sym-1044483"></a>

## FFindInBlueprintsResult::GetObject

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 276 · function

```
UObject * FFindInBlueprintsResult::GetObject(UBlueprint * InBlueprint) const
```

Возвращает результат GetParentBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает GetParentBlueprint()
```

<a id="sym-1044484"></a>

## FFindInBlueprintsResult::GetCategory

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 281 · function

```
FText FFindInBlueprintsResult::GetCategory() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FText::GetEmpty()
```

<a id="sym-1044485"></a>

## FFindInBlueprintsResult::CreateIcon

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 286 · function

```
TSharedRef<SWidget> FFindInBlueprintsResult::CreateIcon() const
```

AST · строки 286–294

```
288 Объявляет — const FSlateBrush* Brush = NULL;
290 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(FStyleColors::Foreground) .ToolTipText( GetCategory() )
```

<a id="sym-1044486"></a>

## FFindInBlueprintsResult::GetCommentText

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 296 · function

```
FString FFindInBlueprintsResult::GetCommentText() const
```

AST · строки 296–299

```
298 Возвращает CommentText
```

<a id="sym-1044487"></a>

## FFindInBlueprintsResult::GetParentBlueprint

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 301 · function

```
UBlueprint * FFindInBlueprintsResult::GetParentBlueprint() const
```

AST · строки 301–330

```
303 Объявляет — UBlueprint* ResultBlueprint = nullptr;
304 Если (Parent.IsValid())
306   Записывает в ResultBlueprint значение Parent.Pin()->GetParentBlueprint()
308 Иначе
310   Объявляет — UObject* Object;
312   Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, true);
313   Записывает в Object значение LoadObject<UObject>(NULL, *DisplayText.ToString(), NULL, 0, NULL)
316   Если (UBlueprint* BlueprintObj = Cast<UBlueprint>(Object))
318     Записывает в ResultBlueprint значение BlueprintObj
320   Иначе
320     Если (UWorld* WorldObj = Cast<UWorld>(Object))
322       Если (WorldObj->PersistentLevel)
324         Записывает в ResultBlueprint значение Cast<UBlueprint>((UObject*)WorldObj->PersistentLevel->GetLevelScriptBlueprint(true))
329 Возвращает ResultBlueprint
```

<a id="sym-1044488"></a>

## FFindInBlueprintsResult::GetDisplayString

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 332 · function

```
FText FFindInBlueprintsResult::GetDisplayString() const
```

AST · строки 332–335

```
334 Возвращает DisplayText
```

<a id="sym-1044489"></a>

## FFindInBlueprintsGraphNode::FFindInBlueprintsGraphNode

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 340 · function

```
FFindInBlueprintsGraphNode::FFindInBlueprintsGraphNode()
```

AST · строки 340–344

```
341 Инициализирует — : Glyph(FAppStyle::GetAppStyleSetName(), "") , Class(nullptr)
343 Пустое тело функции.
```

<a id="sym-1044490"></a>

## FFindInBlueprintsGraphNode::OnClick

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 346 · function

```
FReply FFindInBlueprintsGraphNode::OnClick()
```

AST · строки 346–360

```
348 Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
349 Если (Blueprint)
351   Объявляет — UEdGraphNode* OutNode = NULL;
352   Если ( UEdGraphNode* GraphNode = FBlueprintEditorUtils::GetNodeByGUID(Blueprint, NodeGuid) )
354     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(GraphNode, /*bRequestRename=*/false)
355     Возвращает FReply::Handled()
359 Возвращает FFindInBlueprintsResult::OnClick()
```

<a id="sym-1044491"></a>

## FFindInBlueprintsGraphNode::CreateIcon

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 362 · function

```
TSharedRef<SWidget> FFindInBlueprintsGraphNode::CreateIcon() const
```

AST · строки 362–368

```
364 Возвращает SNew(SImage) .Image(Glyph.GetOptionalIcon()) .ColorAndOpacity(GlyphColor) .ToolTipText( GetCategory() )
```

<a id="sym-1044492"></a>

## FFindInBlueprintsGraphNode::ParseSearchInfo

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 370 · function

```
void FFindInBlueprintsGraphNode::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 370–402

```
372 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_NodeGuid) == 0)
374   Объявляет — FString NodeGUIDAsString = InValue.ToString();
375   Вызывает FGuid::Parse(NodeGUIDAsString, NodeGuid)
378 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_ClassName) == 0)
380   Записывает в ClassName значение InValue.ToString()
382 Иначе
382   Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Name) == 0)
384     Записывает в DisplayText значение InValue
386   Иначе
386     Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Comment) == 0)
388       Записывает в CommentText значение InValue.ToString()
390     Иначе
390       Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Glyph) == 0)
392         Записывает в Glyph значение FSlateIcon(Glyph.GetStyleSetName(), *InValue.ToString())
394       Иначе
394         Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_GlyphStyleSet) == 0)
396           Записывает в Glyph значение FSlateIcon(*InValue.ToString(), Glyph.GetStyleName())
398         Иначе
398           Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_GlyphColor) == 0)
400             Вызывает GlyphColor.InitFromString(InValue.ToString())
```

<a id="sym-1044493"></a>

## FFindInBlueprintsGraphNode::GetCategory

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 404 · function

```
FText FFindInBlueprintsGraphNode::GetCategory() const
```

AST · строки 404–428

```
406 Если (Class == UK2Node_CallFunction::StaticClass())
408   Возвращает LOCTEXT("CallFuctionCat", "Function Call")
410 Иначе
410   Если (Class == UK2Node_MacroInstance::StaticClass())
412     Возвращает LOCTEXT("MacroCategory", "Macro")
414   Иначе
414     Если (Class == UK2Node_Event::StaticClass())
416       Возвращает LOCTEXT("EventCat", "Event")
418     Иначе
418       Если (Class == UK2Node_VariableGet::StaticClass())
420         Возвращает LOCTEXT("VariableGetCategory", "Variable Get")
422       Иначе
422         Если (Class == UK2Node_VariableSet::StaticClass())
424           Возвращает LOCTEXT("VariableSetCategory", "Variable Set")
427 Возвращает LOCTEXT("NodeCategory", "Node")
```

<a id="sym-1044494"></a>

## FFindInBlueprintsGraphNode::FinalizeSearchData

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 430 · function

```
void FFindInBlueprintsGraphNode::FinalizeSearchData()
```

AST · строки 430–449

```
432 Если (!ClassName.IsEmpty())
435   Объявляет — TArray<UClass*> NodeClasses;
436   Вызывает GetDerivedClasses(UEdGraphNode::StaticClass(), NodeClasses, /*bRecursive=*/true)
438   Перебор — for (UClass* FoundClass : NodeClasses)
440     Если (FoundClass->GetName() == ClassName)
442       Записывает в Class значение FoundClass
443       Выходит из ближайшего цикла или switch — break;
447   Вызывает ClassName.Empty()
```

<a id="sym-1044495"></a>

## FFindInBlueprintsGraphNode::GetObject

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 451 · function

```
UObject * FFindInBlueprintsGraphNode::GetObject(UBlueprint * InBlueprint) const
```

Возвращает результат FBlueprintEditorUtils::GetNodeByGUID с аргументами InBlueprint, NodeGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FBlueprintEditorUtils::GetNodeByGUID(InBlueprint, NodeGuid)
```

<a id="sym-1044496"></a>

## FFindInBlueprintsPin::FFindInBlueprintsPin

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 459 · function

```
FFindInBlueprintsPin::FFindInBlueprintsPin(FString InSchemaName)
```

AST · строки 459–463

```
460 Инициализирует — : SchemaName(InSchemaName) , IconColor(FSlateColor::UseForeground())
462 Пустое тело функции.
```

<a id="sym-1044497"></a>

## FFindInBlueprintsPin::CreateIcon

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 465 · function

```
TSharedRef<SWidget> FFindInBlueprintsPin::CreateIcon() const
```

AST · строки 465–486

```
467 Объявляет — const FSlateBrush* Brush = nullptr;
469 Если ( PinType.IsArray() )
471   Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.ArrayPinIcon") )
473 Иначе
473   Если ( PinType.bIsReference )
475     Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.RefPinIcon") )
477   Иначе
479     Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.PinIcon") )
482 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(FText::FromString(FindInBlueprintsHelpers::GetPinTypeAsString(PinType)))
```

<a id="sym-1044498"></a>

## FFindInBlueprintsPin::ParseSearchInfo

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 488 · function

```
void FFindInBlueprintsPin::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 488–498

```
490 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Name) == 0)
492   Записывает в DisplayText значение InValue
494 Иначе
496   Вызывает FindInBlueprintsHelpers::ParsePinType(InKey, InValue, PinType)
```

<a id="sym-1044499"></a>

## FFindInBlueprintsPin::GetCategory

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 500 · function

```
FText FFindInBlueprintsPin::GetCategory() const
```

Возвращает результат LOCTEXT с аргументами "PinCategory", "Pin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает LOCTEXT("PinCategory", "Pin")
```

<a id="sym-1044500"></a>

## FFindInBlueprintsPin::FinalizeSearchData

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 505 · function

```
void FFindInBlueprintsPin::FinalizeSearchData()
```

AST · строки 505–542

```
507 Если (!PinType.PinSubCategory.IsNone())
510   Если (FPackageName::IsShortPackageName(PinType.PinSubCategory))
514   Иначе
516     Записывает в PinType.PinSubCategoryObject значение FindObject<UObject>(UObject::StaticClass(), *PinType.PinSubCategory.ToString())
517     Если (PinType.PinSubCategoryObject.IsValid())
519       Записывает в PinType.PinSubCategory значение NAME_None
524 Если (!SchemaName.IsEmpty())
527   Объявляет — TArray<UClass*> SchemaClasses;
528   Вызывает GetDerivedClasses(UEdGraphSchema::StaticClass(), SchemaClasses, /*bRecursive=*/true)
530   Перебор — for (UClass* FoundClass : SchemaClasses)
532     Если (FoundClass->GetName() == SchemaName)
534       Объявляет — UEdGraphSchema* Schema = FoundClass->GetDefaultObject<UEdGraphSchema>();
535       Записывает в IconColor значение Schema->GetPinTypeColor(PinType)
536       Выходит из ближайшего цикла или switch — break;
540   Вызывает SchemaName.Empty()
```

<a id="sym-1044501"></a>

## FFindInBlueprintsProperty::FFindInBlueprintsProperty

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 547 · function

```
FFindInBlueprintsProperty::FFindInBlueprintsProperty()
```

AST · строки 547–550

```
548 Инициализирует — : bIsSCSComponent(false)
549 Пустое тело функции.
```

<a id="sym-1044502"></a>

## FFindInBlueprintsProperty::OnClick

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 552 · function

```
FReply FFindInBlueprintsProperty::OnClick()
```

AST · строки 552–594

```
554 Если (bIsSCSComponent)
556   Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
557   Если (Blueprint)
559     Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(Blueprint, true);
561     Если (BlueprintEditor.IsValid())
564       Вызывает BlueprintEditor->FocusWindow()
565       Вызывает BlueprintEditor->GetTabManager()->TryInvokeTab(FBlueprintEditorTabs::SCSViewportID)
568       Объявляет — const TArray<USCS_Node*>& Nodes = Blueprint->SimpleConstructionScript->GetAllNodes();
569       Перебор — for (USCS_Node* Node : Nodes)
571         Если (Node->GetVariableName().ToString() == DisplayText.ToString())
573           Объявляет — UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(Blueprint->GeneratedClass);
574           Если (GeneratedClass)
576             Объявляет — UActorComponent* Component = Node->GetActualComponentTemplate(GeneratedClass);
577             Если (Component)
579               Вызывает BlueprintEditor->FindAndSelectSubobjectEditorTreeNode(Component, false)
582           Выходит из ближайшего цикла или switch — break;
588 Иначе
590   Возвращает FFindInBlueprintsResult::OnClick()
593 Возвращает FReply::Handled()
```

<a id="sym-1044503"></a>

## FFindInBlueprintsProperty::CreateIcon

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 596 · function

```
TSharedRef<SWidget> FFindInBlueprintsProperty::CreateIcon() const
```

AST · строки 596–606

```
598 Объявляет — FLinearColor IconColor = FStyleColors::Foreground.GetSpecifiedColor();
599 Объявляет — const FSlateBrush* Brush = UK2Node_Variable::GetVarIconFromPinType(PinType, IconColor).GetOptionalIcon();
600 Записывает в IconColor значение UEdGraphSchema_K2::StaticClass()->GetDefaultObject<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
602 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(FStyleColors::Foreground) .ToolTipText( FText::FromString(FindInBlueprintsHelpers::GetPinTypeAsString(PinType)) )
```

<a id="sym-1044504"></a>

## FFindInBlueprintsProperty::ParseSearchInfo

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 608 · function

```
void FFindInBlueprintsProperty::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 608–622

```
610 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Name) == 0)
612   Записывает в DisplayText значение InValue
614 Иначе
614   Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_IsSCSComponent) == 0)
616     Записывает в bIsSCSComponent значение true
618   Иначе
620     Вызывает FindInBlueprintsHelpers::ParsePinType(InKey, InValue, PinType)
```

<a id="sym-1044505"></a>

## FFindInBlueprintsProperty::GetCategory

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 624 · function

```
FText FFindInBlueprintsProperty::GetCategory() const
```

AST · строки 624–631

```
626 Если (bIsSCSComponent)
628   Возвращает LOCTEXT("Component", "Component")
630 Возвращает LOCTEXT("Variable", "Variable")
```

<a id="sym-1044506"></a>

## FFindInBlueprintsProperty::FinalizeSearchData

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 633 · function

```
void FFindInBlueprintsProperty::FinalizeSearchData()
```

AST · строки 633–651

```
635 Если (!PinType.PinSubCategory.IsNone())
638   Если (FPackageName::IsShortPackageName(PinType.PinSubCategory))
642   Иначе
644     Записывает в PinType.PinSubCategoryObject значение FindObject<UObject>(UObject::StaticClass(), *PinType.PinSubCategory.ToString())
645     Если (PinType.PinSubCategoryObject.IsValid())
647       Записывает в PinType.PinSubCategory значение NAME_None
```

<a id="sym-1044507"></a>

## FFindInBlueprintsGraph::FFindInBlueprintsGraph

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 656 · function

```
FFindInBlueprintsGraph::FFindInBlueprintsGraph(EGraphType InGraphType)
```

AST · строки 656–659

```
657 Инициализирует — : GraphType(InGraphType)
658 Пустое тело функции.
```

<a id="sym-1044508"></a>

## FFindInBlueprintsGraph::OnClick

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 661 · function

```
FReply FFindInBlueprintsGraph::OnClick()
```

AST · строки 661–686

```
663 Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
664 Если (Blueprint)
666   Объявляет — TArray<UEdGraph*> BlueprintGraphs;
667   Вызывает Blueprint->GetAllGraphs(BlueprintGraphs)
669   Перебор — for( auto Graph : BlueprintGraphs)
671     Объявляет — FGraphDisplayInfo DisplayInfo;
672     Вызывает Graph->GetSchema()->GetGraphDisplayInformation(*Graph, DisplayInfo)
674     Если (DisplayInfo.PlainName.EqualTo(DisplayText))
676       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Graph)
677       Выходит из ближайшего цикла или switch — break;
681 Иначе
683   Возвращает FFindInBlueprintsResult::OnClick()
685 Возвращает FReply::Handled()
```

<a id="sym-1044509"></a>

## FFindInBlueprintsGraph::CreateIcon

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 688 · function

```
TSharedRef<SWidget> FFindInBlueprintsGraph::CreateIcon() const
```

AST · строки 688–703

```
690 Объявляет — const FSlateBrush* Brush = NULL;
691 Если (GraphType == GT_Function)
693   Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
695 Иначе
695   Если (GraphType == GT_Macro)
697     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.Macro_16x"))
700 Возвращает SNew(SImage) .Image(Brush) .ToolTipText( GetCategory() )
```

<a id="sym-1044510"></a>

## FFindInBlueprintsGraph::ParseSearchInfo

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 705 · function

```
void FFindInBlueprintsGraph::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 705–711

```
707 Если (InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Name) == 0)
709   Записывает в DisplayText значение InValue
```

<a id="sym-1044511"></a>

## FFindInBlueprintsGraph::GetCategory

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 713 · function

```
FText FFindInBlueprintsGraph::GetCategory() const
```

AST · строки 713–724

```
715 Если (GraphType == GT_Function)
717   Возвращает LOCTEXT("FunctionGraphCategory", "Function")
719 Иначе
719   Если (GraphType == GT_Macro)
721     Возвращает LOCTEXT("MacroGraphCategory", "Macro")
723 Возвращает LOCTEXT("GraphCategory", "Graph")
```

<a id="sym-1044512"></a>

## SFindInBlueprints::Construct

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 729 · function

```
void SFindInBlueprints::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 729–864

```
731 Записывает в OutOfDateWithLastSearchBPCount значение 0
732 Записывает в LastSearchedFiBVersion значение EFiBVersion::FIB_VER_LATEST
733 Записывает в BlueprintEditorPtr значение InBlueprintEditor
735 Записывает в HostTab значение InArgs._ContainingTab
736 Записывает в bIsLocked значение false
738 Записывает в bHideProgressBars значение false
739 Записывает в bShowCacheBarCloseButton значение false
740 Записывает в bShowCacheBarCancelButton значение false
741 Записывает в bShowCacheBarUnresponsiveEditorWarningText значение false
742 Записывает в bKeepCacheBarProgressVisible значение false
744 Если (HostTab.IsValid())
746   Вызывает HostTab.Pin()->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &SFindInBlueprints::OnHostTabClosed))
749 Если (InArgs._bIsSearchWindow)
751   Вызывает RegisterCommands()
754 Записывает в bIsInFindWithinBlueprintMode значение BlueprintEditorPtr.IsValid()
756 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SAssignNew(MainVerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 5.f, 8.f, 5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("BlueprintSearchHint", "Enter function or event name to find references...")) .OnTextChanged(this, &SFindInBlueprints::OnSearchTextChanged) .OnTextCommitted(this, &SFindInBlueprints::OnSearchTextCommitted) .Visibility(InArgs._bHideSearchBar? EVisibility::Collapsed : EVisibility::Visible) .DelayChangeNotificationsWhileTyping(false) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f, 2.f, 0.f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SFindInBlueprints::OnOpenGlobalFindResults) .Visibility(!InArgs._bHideFindGlobalButton && BlueprintEditorPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("OpenInGlobalFindResultsButtonTooltip", "Find in all Blueprints")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "FindResults.FindInBlueprints") .Text(FText::FromString(FString(TEXT("\xf1e5"))) /*fa-binoculars*/) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(4.f) .OnClicked(this, &SFindInBlueprints::OnLockButtonClicked) .Visibility(!InArgs._bHideSearchBar && !BlueprintEditorPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .Image(this, &SFindInBlueprints::OnGetLockButtonImage) ] ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(8.f, 8.f, 4.f, 0.f)) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource( &ItemsFound ) .OnGenerateRow( this, &SFindInBlueprints::OnGenerateRow ) .OnGetChildren( this, &SFindInBlueprints::OnGetChildren ) .OnMouseButtonDoubleClick(this,&SFindInBlueprints::OnTreeSelectionDoubleClicked) .SelectionMode( ESelectionMode::Multi ) .OnContextMenuOpening(this, &SFindInBlueprints::OnContextMenuOpening) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 16.f, 8.f ) ) [ SNew(SHorizontalBox) // Text +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font( FAppStyle::Get().GetFontStyle("Text.Large") ) .Text( LOCTEXT("SearchResults", "Searching...") ) .Visibility(this, &SFindInBlueprints::GetSearchBarWidgetVisiblity, EFiBSearchBarWidget::StatusText) ] // Throbber +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(12.f, 8.f, 16.f, 8.f)) .VAlign(VAlign_Center) [ SNew(SThrobber) .Visibility(this, &SFindInBlueprints::GetSearchBarWidgetVisiblity, EFiBSearchBarWidget::Throbber) ] // Progress bar +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(12.f, 8.f, 16.f, 8.f)) .VAlign(VAlign_Center) [ SNew(SProgressBar) .Visibility(this, &SFindInBlueprints::GetSearchBarWidgetVisiblity, EFiBSearchBarWidget::ProgressBar) .Percent(this, &SFindInBlueprints::GetPercentCompleteSearch) ] ] ] ]
```

<a id="sym-1044513"></a>

## SFindInBlueprints::ConditionallyAddCacheBar

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 866 · function

```
void SFindInBlueprints::ConditionallyAddCacheBar()
```

AST · строки 866–1069

```
869 Если (GetCacheBarVisibility() == EVisibility::Visible)
872   Если (MainVerticalBox.IsValid() && !CacheBarSlot.IsValid())
875     Объявляет — FString PathList;
876     Объявляет — TSet<FSoftObjectPath> FailedToCacheList = FFindInBlueprintSearchManager::Get().GetFailedToCachePathList();
877     Перебор — for (const FSoftObjectPath& Path : FailedToCacheList)
879       Обновляет PathList операцией += с Path.ToString() + TEXT("\n")
883     Объявляет — auto OnDisplayCacheFailLambda = [](TWeakPtr<SWidget> InParentWidget, FString InPathList)->FReply { if (InParentWidget.IsValid()) { TSharedRef<SWidget> DisplayWidget = SNew(SBox) .MaxDesiredHeight(512.0f) .MaxDesiredWidth(512.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SMultiLineEditableText) .AutoWrapText(true) .IsReadOnly(true) .Text(FText::FromString(InPathList)) ] ] ]; FSlateApplication::Get().PushMenu( InParentWidget.Pin().ToSharedRef(), FWidgetPath(), DisplayWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) ); } return FReply::Handled(); };
918     Объявляет — float VPadding = 8.f;
919     Объявляет — float HPadding = 12.f;
921     Операция — MainVerticalBox.Pin()->AddSlot() .AutoHeight() [ SAssignNew(CacheBarSlot, SBorder) .Visibility( this, &SFindInBlueprints::GetCacheBarVisibility ) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding( FMargin( 16.f, 8.f ) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SWarningOrErrorBox) .Message(this, &SFindInBlueprints::GetCacheBarStatusText) .Visibility(this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::CacheAllUnindexedButton) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("DismissIndexAllWarning", "Dismiss")) .Visibility( this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::CloseButton ) .OnClicked( this, &SFindInBlueprints::OnRemoveCacheBar ) ] // View of failed Blueprint paths +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ShowFailedPackages", "Show Failed Packages")) .OnClicked(FOnClicked::CreateLambda(OnDisplayCacheFailLambda, TWeakPtr<SWidget>(SharedThis(this)), PathList)) .Visibility(this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::ShowCacheFailuresButton) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("FailedCache_Tooltip", "Displays a list of packages that failed to save."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("FindInBlueprint_FailedCache") )) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("IndexAllBlueprints", "Index All")) .IsEnabled( this, &SFindInBlueprints::CanCacheAllUnindexedBlueprints ) .OnClicked( this, &SFindInBlueprints::OnCacheAllUnindexedBlueprints ) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("IndexAlLBlueprints_Tooltip", "Loads all Blueprints with an out-of-date index (search metadata) and resaves them with an up-to-date index. This can be a very slow process and the editor may become unresponsive. This action can be disabled via Blueprint Editor settings."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("FindInBlueprint_IndexAll")) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("IndexExportList", "Export Asset List")) .OnClicked(this, &SFindInBlueprints::OnExportUnindexedAssetList) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("IndexExportList_Tooltip", "Exports a list of all Blueprints that have an out-of-date index (search metadata)."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("FindInBlueprint_IndexExportList_Tooltip")) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility(this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::ShowCacheStatusText) .Text(this, &SFindInBlueprints::GetCacheBarStatusText) ] // Cache progress bar +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SProgressBar) .Percent( this, &SFindInBlueprints::GetPercentCompleteCache ) .Visibility( this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::ProgressBar ) ] // Cancel button +SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("CancelCacheAll", "Cancel")) .OnClicked( this, &SFindInBlueprints::OnCancelCacheAll ) .Visibility( this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::CancelButton ) .ToolTipText( LOCTEXT("CancelCacheAll_Tooltip", "Stops the caching process from where ever it is, can be started back up where it left off when needed.") ) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SFindInBlueprints::GetCacheBarCurrentAssetName) .Visibility( this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::CurrentAssetNameText ) .ColorAndOpacity( FCoreStyle::Get().GetColor("ErrorReporting.ForegroundColor") ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("FiBUnresponsiveEditorWarning", "NOTE: The editor may become unresponsive while these assets are loaded for indexing. This may take some time!")) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" )) .Visibility(this, &SFindInBlueprints::GetCacheBarWidgetVisibility, EFiBCacheBarWidget::UnresponsiveEditorWarningText) ] ] ]
1064 Иначе
1067   Вызывает OnRemoveCacheBar()
```

<a id="sym-1044514"></a>

## SFindInBlueprints::ConditionallyAddCacheBar::__anon2230b8920102

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 884 · function

```
FReply SFindInBlueprints::ConditionallyAddCacheBar::__anon2230b8920102(TWeakPtr<SWidget> InParentWidget, FString InPathList)
```

Лямбда AST · строки 884–916

```
883 Захват лямбды — []
885 Если (InParentWidget.IsValid())
887   Объявляет — TSharedRef<SWidget> DisplayWidget = SNew(SBox) .MaxDesiredHeight(512.0f) .MaxDesiredWidth(512.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SMultiLineEditableText) .AutoWrapText(true) .IsReadOnly(true) .Text(FText::FromString(InPathList)) ] ] ];
907   Вызывает FSlateApplication::Get().PushMenu( InParentWidget.Pin().ToSharedRef(), FWidgetPath(), DisplayWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
915 Возвращает FReply::Handled()
```

<a id="sym-1044515"></a>

## SFindInBlueprints::OnRemoveCacheBar

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1071 · function

```
FReply SFindInBlueprints::OnRemoveCacheBar()
```

AST · строки 1071–1079

```
1073 Если (MainVerticalBox.IsValid() && CacheBarSlot.IsValid())
1075   Вызывает MainVerticalBox.Pin()->RemoveSlot(CacheBarSlot.Pin().ToSharedRef())
1078 Возвращает FReply::Handled()
```

<a id="sym-1044516"></a>

## SFindInBlueprints::~SFindInBlueprints

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1081 · function

```
SFindInBlueprints::~SFindInBlueprints()
```

AST · строки 1081–1094

```
1083 Если (StreamSearch.IsValid())
1085   Вызывает StreamSearch->Stop()
1086   Вызывает StreamSearch->EnsureCompletion()
1090 Если (FFindInBlueprintSearchManager::Get().IsUnindexedCacheInProgress())
1092   Вызывает FFindInBlueprintSearchManager::Get().CancelCacheAll(this)
```

<a id="sym-1044517"></a>

## SFindInBlueprints::UpdateSearchResults

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1096 · function

```
EActiveTimerReturnType SFindInBlueprints::UpdateSearchResults(double InCurrentTime,float InDeltaTime)
```

AST · строки 1096–1146

```
1098 Если ( StreamSearch.IsValid() )
1100   Объявляет — bool bShouldShutdownThread = false;
1101   Записывает в bShouldShutdownThread значение StreamSearch->IsComplete()
1103   Объявляет — TArray<FSearchResult> BackgroundItemsFound;
1105   Вызывает StreamSearch->GetFilteredItems( BackgroundItemsFound )
1106   Если ( BackgroundItemsFound.Num() )
1108     Перебор — for ( auto& Item : BackgroundItemsFound )
1110       Вызывает FindInBlueprintsHelpers::ExpandAllChildren(Item, TreeView)
1111       Вызывает ItemsFound.Add( Item )
1113     Вызывает TreeView->RequestTreeRefresh()
1117   Если ( bShouldShutdownThread )
1119     Если ( ItemsFound.Num() == 0 )
1122       Вызывает ItemsFound.Add( FSearchResult( new FFindInBlueprintsNoResult( LOCTEXT( "BlueprintSearchNoResults", "No Results found" ) ) ) )
1123       Вызывает TreeView->RequestTreeRefresh()
1127     Вызывает ConditionallyAddCacheBar()
1129     Вызывает StreamSearch->EnsureCompletion()
1131     Объявляет — TArray<FImaginaryFiBDataSharedPtr> ImaginaryResults;
1132     Если (OnSearchComplete.IsBound())
1135       Вызывает StreamSearch->GetFilteredImaginaryResults(ImaginaryResults)
1137     Записывает в OutOfDateWithLastSearchBPCount значение StreamSearch->GetOutOfDateCount()
1139     Вызывает StreamSearch.Reset()
1141     Вызывает OnSearchComplete.ExecuteIfBound(ImaginaryResults)
1145 Возвращает StreamSearch.IsValid() ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1044518"></a>

## SFindInBlueprints::RegisterCommands

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1148 · function

```
void SFindInBlueprints::RegisterCommands()
```

AST · строки 1148–1157

```
1150 Записывает в CommandList значение BlueprintEditorPtr.IsValid() ? BlueprintEditorPtr.Pin()->GetToolkitCommands() : MakeShareable(new FUICommandList())
1152 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SFindInBlueprints::OnCopyAction) )
1155 Вызывает CommandList->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SFindInBlueprints::OnSelectAllAction) )
```

<a id="sym-1044519"></a>

## SFindInBlueprints::FocusForUse

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1159 · function

```
void SFindInBlueprints::FocusForUse(bool bSetFindWithinBlueprint,FString NewSearchTerms,bool bSelectFirstResult)
```

AST · строки 1159–1191

```
1162 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
1163 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath )
1166 Вызывает FSlateApplication::Get().SetKeyboardFocus( FilterTextBoxWidgetPath, EFocusCause::SetDirectly )
1169 Записывает в bIsInFindWithinBlueprintMode значение bSetFindWithinBlueprint
1171 Если (!NewSearchTerms.IsEmpty())
1173   Вызывает SearchTextField->SetText(FText::FromString(NewSearchTerms))
1174   Вызывает MakeSearchQuery(SearchValue, bIsInFindWithinBlueprintMode)
1177   Если (bSelectFirstResult && ItemsFound.Num())
1179     Объявляет — auto ItemToFocusOn = ItemsFound[0];
1183     Цикл с условием — while(ItemToFocusOn->Children.Num())
1185       Записывает в ItemToFocusOn значение ItemToFocusOn->Children[0]
1187     Вызывает TreeView->SetSelection(ItemToFocusOn)
1188     Вызывает ItemToFocusOn->OnClick()
```

<a id="sym-1044520"></a>

## SFindInBlueprints::MakeSearchQuery

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1193 · function

```
void SFindInBlueprints::MakeSearchQuery(FString InSearchString,bool bInIsFindWithinBlueprint,const FStreamSearchOptions & InSearchOptions,FOnSearchComplete InOnSearchComplete)
```

AST · строки 1193–1301

```
1195 Вызывает SearchTextField->SetText(FText::FromString(InSearchString))
1196 Записывает в LastSearchedFiBVersion значение InSearchOptions.MinimiumVersionRequirement
1198 Если (ItemsFound.Num())
1201   Вызывает TreeView->RequestScrollIntoView(ItemsFound[0])
1204 Вызывает ItemsFound.Empty()
1206 Если (InSearchString.Len() > 0)
1209   Если (!IsCacheInProgress())
1211     Вызывает OnRemoveCacheBar()
1214   Вызывает TreeView->RequestTreeRefresh()
1215   Записывает в HighlightText значение FText::FromString( InSearchString )
1217   Если (bInIsFindWithinBlueprint && ensureMsgf(BlueprintEditorPtr.IsValid(), TEXT("A local search was requested, but this widget does not support it.")))
1220     Объявляет — const double StartTime = FPlatformTime::Seconds();
1222     Если (StreamSearch.IsValid() && !StreamSearch->IsComplete())
1224       Вызывает StreamSearch->Stop()
1225       Вызывает StreamSearch->EnsureCompletion()
1226       Записывает в OutOfDateWithLastSearchBPCount значение StreamSearch->GetOutOfDateCount()
1227       Вызывает StreamSearch.Reset()
1230     Объявляет — UBlueprint* Blueprint = BlueprintEditorPtr.Pin()->GetBlueprintObj();
1231     Объявляет — FString ParentClass;
1232     Если (FProperty* ParentClassProp = Blueprint->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBlueprint, ParentClass)))
1234       Вызывает ParentClassProp->ExportTextItem_Direct(ParentClass, ParentClassProp->ContainerPtrToValuePtr<uint8>(Blueprint), nullptr, Blueprint, 0)
1237     Объявляет — TArray<FString> Interfaces;
1239     Перебор — for (FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1241       Вызывает Interfaces.Add(InterfaceDesc.Interface->GetPathName())
1244     Объявляет — const bool bRebuildSearchData = true;
1245     Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().QuerySingleBlueprint(Blueprint, bRebuildSearchData);
1246     Объявляет — const bool bHasValidSearchData = SearchData.IsValid() && !SearchData.Value.IsEmpty();
1248     Если (bHasValidSearchData)
1250       Объявляет — FImaginaryFiBDataSharedPtr ImaginaryBlueprint(new FImaginaryBlueprint(Blueprint->GetName(), Blueprint->GetPathName(), ParentClass, Interfaces, SearchData.Value, SearchData.VersionInfo));
1251       Объявляет — TSharedPtr< FFiBSearchInstance > SearchInstance(new FFiBSearchInstance);
1252       Объявляет — FSearchResult SearchResult = RootSearchResult = SearchInstance->StartSearchQuery(SearchValue, ImaginaryBlueprint);
1254       Если (SearchResult.IsValid())
1256         Записывает в ItemsFound значение SearchResult->Children
1260       Если (InOnSearchComplete.IsBound())
1262         Объявляет — TArray<FImaginaryFiBDataSharedPtr> FilteredImaginaryResults;
1263         Вызывает SearchInstance->CreateFilteredResultsListFromTree(InSearchOptions.ImaginaryDataFilter, FilteredImaginaryResults)
1264         Вызывает InOnSearchComplete.Execute(FilteredImaginaryResults)
1268     Если (ItemsFound.Num() == 0)
1270       Объявляет — FText NoResultsText;
1271       Если (bHasValidSearchData)
1273         Записывает в NoResultsText значение LOCTEXT("BlueprintSearchNoResults", "No Results found")
1275       Иначе
1277         Записывает в NoResultsText значение LOCTEXT("BlueprintSearchNotIndexed", "This Blueprint is not indexed for searching")
1281       Вызывает ItemsFound.Add(FSearchResult(new FFindInBlueprintsNoResult(NoResultsText)))
1282       Записывает в HighlightText значение FText::GetEmpty()
1284     Иначе
1286       Перебор — for(auto Item : ItemsFound)
1288         Вызывает FindInBlueprintsHelpers::ExpandAllChildren(Item, TreeView)
1292     Вызывает TreeView->RequestTreeRefresh()
1294     Вызывает UE_LOGF(LogFindInBlueprint, Log, "Search completed in %0.2f seconds.", FPlatformTime::Seconds() - StartTime)
1296   Иначе
1298     Вызывает LaunchStreamThread(InSearchString, InSearchOptions, InOnSearchComplete)
```

<a id="sym-1044521"></a>

## SFindInBlueprints::OnSearchTextChanged

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1303 · function

```
void SFindInBlueprints::OnSearchTextChanged(const FText & Text)
```

AST · строки 1303–1306

```
1305 Записывает в SearchValue значение Text.ToString()
```

<a id="sym-1044522"></a>

## SFindInBlueprints::OnSearchTextCommitted

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1308 · function

```
void SFindInBlueprints::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 1308–1314

```
1310 Если (CommitType == ETextCommit::OnEnter)
1312   Вызывает MakeSearchQuery(SearchValue, bIsInFindWithinBlueprintMode)
```

<a id="sym-1044523"></a>

## SFindInBlueprints::LaunchStreamThread

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1316 · function

```
void SFindInBlueprints::LaunchStreamThread(const FString & InSearchValue,const FStreamSearchOptions & InSearchOptions,FOnSearchComplete InOnSearchComplete)
```

AST · строки 1316–1331

```
1318 Если (StreamSearch.IsValid() && !StreamSearch->IsComplete())
1320   Вызывает StreamSearch->Stop()
1321   Вызывает StreamSearch->EnsureCompletion()
1323 Иначе
1326   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SFindInBlueprints::UpdateSearchResults ) )
1329 Записывает в StreamSearch значение MakeShared<FStreamSearch>(InSearchValue, InSearchOptions)
1330 Записывает в OnSearchComplete значение InOnSearchComplete
```

<a id="sym-1044524"></a>

## SFindInBlueprints::OnGenerateRow

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1333 · function

```
TSharedRef<ITableRow> SFindInBlueprints::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1333–1401

```
1336 Вызывает InItem->FinalizeSearchData()
1338 Объявляет — bool bIsACategoryWidget = !bIsInFindWithinBlueprintMode && !InItem->Parent.IsValid();
1340 Если (bIsACategoryWidget)
1342   Возвращает SNew( STableRow< TSharedPtr<FFindInBlueprintsResult> >, OwnerTable ) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row") ) .Padding(FMargin(2.f, 3.f, 2.f, 3.f)) [ SNew(STextBlock) .Text(InItem.Get(), &FFindInBlueprintsResult::GetDisplayString) .ToolTipText(LOCTEXT("BlueprintCatSearchToolTip", "Blueprint")) ]
1351 Иначе
1353   Объявляет — FText CommentText = FText::GetEmpty();
1355   Если (!InItem->GetCommentText().IsEmpty())
1357     Объявляет — FFormatNamedArguments Args;
1358     Вызывает Args.Add(TEXT("Comment"), FText::FromString(InItem->GetCommentText()))
1360     Записывает в CommentText значение FText::Format(LOCTEXT("NodeComment", "Node Comment:[{Comment}]"), Args)
1363   Объявляет — FFormatNamedArguments Args;
1364   Вызывает Args.Add(TEXT("Category"), InItem->GetCategory())
1365   Вызывает Args.Add(TEXT("DisplayTitle"), InItem->DisplayText)
1367   Объявляет — FText Tooltip = FText::Format(LOCTEXT("BlueprintResultSearchToolTip", "{Category} : {DisplayTitle}"), Args);
1369   Возвращает SNew( STableRow< TSharedPtr<FFindInBlueprintsResult> >, OwnerTable ) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row") ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(InItem.Get(), &FFindInBlueprintsResult::GetDisplayString) .HighlightText(HighlightText) .ToolTipText(Tooltip) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text( CommentText ) .HighlightText(HighlightText) ] ]
```

<a id="sym-1044525"></a>

## SFindInBlueprints::OnGetChildren

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1403 · function

```
void SFindInBlueprints::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 1403–1406

```
1405 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-1044526"></a>

## SFindInBlueprints::OnTreeSelectionDoubleClicked

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1408 · function

```
void SFindInBlueprints::OnTreeSelectionDoubleClicked(FSearchResult Item)
```

AST · строки 1408–1414

```
1410 Если (Item.IsValid())
1412   Вызывает Item->OnClick()
```

<a id="sym-1044527"></a>

## SFindInBlueprints::GetPercentCompleteSearch

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1416 · function

```
TOptional<float> SFindInBlueprints::GetPercentCompleteSearch() const
```

AST · строки 1416–1423

```
1418 Если (StreamSearch.IsValid())
1420   Возвращает StreamSearch->GetPercentComplete()
1422 Возвращает 0.0f
```

<a id="sym-1044528"></a>

## SFindInBlueprints::GetSearchBarWidgetVisiblity

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1425 · function

```
EVisibility SFindInBlueprints::GetSearchBarWidgetVisiblity(EFiBSearchBarWidget InSearchBarWidget) const
```

AST · строки 1425–1462

```
1427 Объявляет — const bool bShowSearchBarWidgets = StreamSearch.IsValid();
1428 Если (bShowSearchBarWidgets)
1430   Объявляет — EVisibility Result = EVisibility::Visible;
1431   Объявляет — const bool bShouldShowProgressBarWidget = !bHideProgressBars;
1433   Выбор ветви — switch (InSearchBarWidget)
1435     Ветка EFiBSearchBarWidget::Throbber
1437       Если (bShouldShowProgressBarWidget)
1439         Записывает в Result значение EVisibility::Collapsed
1441       Выходит из ближайшего цикла или switch — break;
1443     Ветка EFiBSearchBarWidget::ProgressBar
1445       Если (!bShouldShowProgressBarWidget)
1447         Записывает в Result значение EVisibility::Collapsed
1449       Выходит из ближайшего цикла или switch — break;
1451     Ветка default
1453       Выходит из ближайшего цикла или switch — break;
1456   Возвращает Result
1458 Иначе
1460   Возвращает EVisibility::Collapsed
```

<a id="sym-1044529"></a>

## SFindInBlueprints::CacheAllBlueprints

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1464 · function

```
void SFindInBlueprints::CacheAllBlueprints(const FFindInBlueprintCachingOptions & InOptions)
```

Передаёт управление OnCacheAllBlueprints с аргументами InOptions. Сам вызов записан как отдельная инструкция.

AST · строки 1464–1467

```
1466 Вызывает OnCacheAllBlueprints(InOptions)
```

<a id="sym-1044530"></a>

## SFindInBlueprints::OnCacheAllUnindexedBlueprints

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1469 · function

```
FReply SFindInBlueprints::OnCacheAllUnindexedBlueprints()
```

AST · строки 1469–1474

```
1471 Объявляет — FFindInBlueprintCachingOptions CachingOptions;
1472 Записывает в CachingOptions.OpType значение EFiBCacheOpType::CacheUnindexedAssets
1473 Возвращает OnCacheAllBlueprints(CachingOptions)
```

<a id="sym-1044531"></a>

## SFindInBlueprints::OnExportUnindexedAssetList

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1476 · function

```
FReply SFindInBlueprints::OnExportUnindexedAssetList()
```

AST · строки 1476–1481

```
1478 Объявляет — FFindInBlueprintSearchManager& FindInBlueprintManager = FFindInBlueprintSearchManager::Get();
1479 Вызывает FindInBlueprintManager.ExportOutdatedAssetList()
1480 Возвращает FReply::Handled()
```

<a id="sym-1044532"></a>

## SFindInBlueprints::OnCacheAllBlueprints

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1483 · function

```
FReply SFindInBlueprints::OnCacheAllBlueprints(const FFindInBlueprintCachingOptions & InOptions)
```

AST · строки 1483–1491

```
1485 Если (!FFindInBlueprintSearchManager::Get().IsCacheInProgress())
1487   Вызывает FFindInBlueprintSearchManager::Get().CacheAllAssets(SharedThis(this), InOptions)
1490 Возвращает FReply::Handled()
```

<a id="sym-1044533"></a>

## SFindInBlueprints::OnCancelCacheAll

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1493 · function

```
FReply SFindInBlueprints::OnCancelCacheAll()
```

AST · строки 1493–1501

```
1495 Вызывает FFindInBlueprintSearchManager::Get().CancelCacheAll(this)
1498 Вызывает OnSearchTextCommitted(SearchTextField->GetText(), ETextCommit::OnEnter)
1500 Возвращает FReply::Handled()
```

<a id="sym-1044534"></a>

## SFindInBlueprints::GetCurrentCacheIndex

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1503 · function

```
int32 SFindInBlueprints::GetCurrentCacheIndex() const
```

AST · строки 1503–1506

```
1505 Возвращает FFindInBlueprintSearchManager::Get().GetCurrentCacheIndex()
```

<a id="sym-1044535"></a>

## SFindInBlueprints::GetPercentCompleteCache

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1508 · function

```
TOptional<float> SFindInBlueprints::GetPercentCompleteCache() const
```

AST · строки 1508–1511

```
1510 Возвращает FFindInBlueprintSearchManager::Get().GetCacheProgress()
```

<a id="sym-1044536"></a>

## SFindInBlueprints::GetCacheBarVisibility

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1513 · function

```
EVisibility SFindInBlueprints::GetCacheBarVisibility() const
```

AST · строки 1513–1518

```
1515 Объявляет — const bool bIsPIESimulating = (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
1516 Объявляет — FFindInBlueprintSearchManager& FindInBlueprintManager = FFindInBlueprintSearchManager::Get();
1517 Возвращает (bKeepCacheBarProgressVisible || FindInBlueprintManager.GetNumberUncachedAssets() > 0 || (!bIsPIESimulating && (FindInBlueprintManager.GetNumberUnindexedAssets() > 0 || FindInBlueprintManager.GetFailedToCacheCount()))) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1044537"></a>

## SFindInBlueprints::GetCacheBarWidgetVisibility

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1520 · function

```
EVisibility SFindInBlueprints::GetCacheBarWidgetVisibility(EFiBCacheBarWidget InCacheBarWidget) const
```

AST · строки 1520–1603

```
1522 Объявляет — EVisibility Result = EVisibility::Visible;
1524 Объявляет — const bool bIsCaching = IsCacheInProgress() || bKeepCacheBarProgressVisible;
1525 Объявляет — const bool bNotCurrentlyCaching = !bIsCaching;
1527 Выбор ветви — switch (InCacheBarWidget)
1529   Ветка EFiBCacheBarWidget::ProgressBar
1531     Если (bNotCurrentlyCaching || bHideProgressBars)
1533       Записывает в Result значение EVisibility::Hidden
1535     Выходит из ближайшего цикла или switch — break;
1537   Ветка EFiBCacheBarWidget::CloseButton
1539     Если ((bIsCaching && !bShowCacheBarCloseButton))
1541       Записывает в Result значение EVisibility::Collapsed
1543     Выходит из ближайшего цикла или switch — break;
1545   Ветка EFiBCacheBarWidget::CancelButton
1547     Если (bNotCurrentlyCaching || !bShowCacheBarCancelButton)
1549       Записывает в Result значение EVisibility::Collapsed
1551     Выходит из ближайшего цикла или switch — break;
1554   Ветка EFiBCacheBarWidget::CacheAllUnindexedButton
1556     Если (bIsCaching)
1558       Записывает в Result значение EVisibility::Collapsed
1560     Выходит из ближайшего цикла или switch — break;
1562   Ветка EFiBCacheBarWidget::CurrentAssetNameText
1564     Если (bNotCurrentlyCaching)
1566       Записывает в Result значение EVisibility::Collapsed
1568     Выходит из ближайшего цикла или switch — break;
1570   Ветка EFiBCacheBarWidget::UnresponsiveEditorWarningText
1573     Если (bNotCurrentlyCaching && !bShowCacheBarUnresponsiveEditorWarningText)
1575       Записывает в Result значение EVisibility::Collapsed
1577     Выходит из ближайшего цикла или switch — break;
1579   Ветка EFiBCacheBarWidget::ShowCacheFailuresButton
1581     Если (bIsCaching || FFindInBlueprintSearchManager::Get().GetFailedToCacheCount() == 0 )
1583       Записывает в Result значение EVisibility::Collapsed
1585     Выходит из ближайшего цикла или switch — break;
1587   Ветка EFiBCacheBarWidget::ShowCacheStatusText
1590     Если (bNotCurrentlyCaching)
1592       Записывает в Result значение EVisibility::Collapsed
1594     Выходит из ближайшего цикла или switch — break;
1597   Ветка default
1599     Выходит из ближайшего цикла или switch — break;
1602 Возвращает Result
```

<a id="sym-1044538"></a>

## SFindInBlueprints::IsCacheInProgress

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1605 · function

```
bool SFindInBlueprints::IsCacheInProgress() const
```

AST · строки 1605–1608

```
1607 Возвращает FFindInBlueprintSearchManager::Get().IsCacheInProgress()
```

<a id="sym-1044539"></a>

## SFindInBlueprints::GetCacheBarImage

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1610 · function

```
const FSlateBrush * SFindInBlueprints::GetCacheBarImage() const
```

AST · строки 1610–1619

```
1612 Объявляет — const FSlateBrush* ReturnBrush = FCoreStyle::Get().GetBrush("ErrorReporting.Box");
1613 Если ((IsCacheInProgress() || bKeepCacheBarProgressVisible) && !FFindInBlueprintSearchManager::Get().IsUnindexedCacheInProgress())
1616   Записывает в ReturnBrush значение FAppStyle::GetBrush("NoBorder")
1618 Возвращает ReturnBrush
```

<a id="sym-1044540"></a>

## SFindInBlueprints::GetCacheBarStatusText

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1621 · function

```
FText SFindInBlueprints::GetCacheBarStatusText() const
```

AST · строки 1621–1681

```
1623 Объявляет — FFindInBlueprintSearchManager& FindInBlueprintManager = FFindInBlueprintSearchManager::Get();
1625 Объявляет — FFormatNamedArguments Args;
1626 Объявляет — FText ReturnDisplayText;
1627 Если (IsCacheInProgress() || bKeepCacheBarProgressVisible)
1629   Если (bHideProgressBars)
1631     Записывает в ReturnDisplayText значение LOCTEXT("CachingBlueprintsWithUnknownEndpoint", "Indexing Blueprints...")
1633   Иначе
1635     Вызывает Args.Add(TEXT("CurrentIndex"), FindInBlueprintManager.GetCurrentCacheIndex())
1636     Вызывает Args.Add(TEXT("Count"), FindInBlueprintManager.GetNumberUncachedAssets())
1638     Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("CachingBlueprints", "Indexing Blueprints... {CurrentIndex}/{Count}"), Args)
1641 Иначе
1643   Объявляет — const int32 UnindexedCount = FindInBlueprintManager.GetNumberUnindexedAssets();
1644   Вызывает Args.Add(TEXT("UnindexedCount"), UnindexedCount)
1645   Вызывает Args.Add(TEXT("OutOfDateCount"), OutOfDateWithLastSearchBPCount)
1646   Вызывает Args.Add(TEXT("Count"), UnindexedCount + OutOfDateWithLastSearchBPCount)
1649   Объявляет — const EFiBIndexAllPermission IndexAllPermission = GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints;
1650   Объявляет — const FText IndexAllDisabledText = LOCTEXT("IndexAllDisabled", "Your editor settings disallow loading all these assets from this window, see Blueprint Editor Settings: AllowIndexAllBlueprints. Export the asset list to inspect which assets do not have optimal searchability.");
1651   Объявляет — const FText IndexAllWarningText_LoadOnly = LOCTEXT("IndexAllWarning_LoadOnly", "Press \"Index All\" to load these assets right now. The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. Alternatively, export the asset list to inspect which assets do not have optimal searchability.");
1652   Объявляет — const FText IndexAllWarningText_Checkout = LOCTEXT("IndexAllWarning_Checkout", "Press \"Index All\" to load, and optionally checkout and resave, these assets right now. The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. Alternatively, export the asset list to inspect which assets do not have optimal searchability.");
1653   Выбор ветви — switch (IndexAllPermission)
1655     Ветка EFiBIndexAllPermission::CheckoutAndResave
1656       Вызывает Args.Add(TEXT("Instruction"), IndexAllWarningText_Checkout)
1657       Выходит из ближайшего цикла или switch — break;
1658     Ветка EFiBIndexAllPermission::LoadOnly
1659       Вызывает Args.Add(TEXT("Instruction"), IndexAllWarningText_LoadOnly)
1660       Выходит из ближайшего цикла или switch — break;
1661     Ветка EFiBIndexAllPermission::None
1662       Вызывает Args.Add(TEXT("Instruction"), IndexAllDisabledText)
1663       Выходит из ближайшего цикла или switch — break;
1664     Ветка default
1665       Вызывает ensureMsgf(false, TEXT("Unhandled case"))
1668   Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("UncachedAssets", "Search incomplete: {Count} blueprints don't have an up-to-date index ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date). These assets are searchable but some results may be missing. Load and resave these assets to improve their searchability. \n\n{Instruction}"), Args)
1670   Объявляет — const int32 FailedToCacheCount = FindInBlueprintManager.GetFailedToCacheCount();
1671   Если (FailedToCacheCount > 0)
1673     Объявляет — FFormatNamedArguments ArgsWithCacheFails;
1674     Вызывает ArgsWithCacheFails.Add(TEXT("BaseMessage"), ReturnDisplayText)
1675     Вызывает ArgsWithCacheFails.Add(TEXT("CacheFails"), FailedToCacheCount)
1676     Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("UncachedAssetsWithCacheFails", "{BaseMessage} {CacheFails} Blueprints failed to cache."), ArgsWithCacheFails)
1680 Возвращает ReturnDisplayText
```

<a id="sym-1044541"></a>

## SFindInBlueprints::GetCacheBarCurrentAssetName

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1683 · function

```
FText SFindInBlueprints::GetCacheBarCurrentAssetName() const
```

AST · строки 1683–1691

```
1685 Если (IsCacheInProgress())
1687   Записывает в LastCachedAssetPath значение FFindInBlueprintSearchManager::Get().GetCurrentCacheBlueprintPath()
1690 Возвращает FText::FromString(LastCachedAssetPath.ToString())
```

<a id="sym-1044542"></a>

## SFindInBlueprints::CanCacheAllUnindexedBlueprints

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1693 · function

```
bool SFindInBlueprints::CanCacheAllUnindexedBlueprints() const
```

AST · строки 1693–1696

```
1695 Возвращает GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints != EFiBIndexAllPermission::None
```

<a id="sym-1044543"></a>

## SFindInBlueprints::OnCacheStarted

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1698 · function

```
void SFindInBlueprints::OnCacheStarted(EFiBCacheOpType InOpType,EFiBCacheOpFlags InOpFlags)
```

AST · строки 1698–1722

```
1700 Объявляет — const bool bShowProgress = EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::ShowProgress);
1701 Если (bShowProgress)
1704   Записывает в bHideProgressBars значение EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::HideProgressBars)
1707   Записывает в bShowCacheBarCloseButton значение EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::AllowUserCloseProgress)
1710   Записывает в bShowCacheBarCancelButton значение EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::AllowUserCancel)
1713   Записывает в bShowCacheBarUnresponsiveEditorWarningText значение (InOpType == EFiBCacheOpType::CacheUnindexedAssets)
1716   Объявляет — const bool bIsCacheBarAdded = CacheBarSlot.IsValid();
1717   Если (!bIsCacheBarAdded)
1719     Вызывает ConditionallyAddCacheBar()
```

<a id="sym-1044544"></a>

## SFindInBlueprints::OnCacheComplete

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1724 · function

```
void SFindInBlueprints::OnCacheComplete(EFiBCacheOpType InOpType,EFiBCacheOpFlags InOpFlags)
```

AST · строки 1724–1744

```
1727 Записывает в bHideProgressBars значение EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::HideProgressBars)
1730 Записывает в bKeepCacheBarProgressVisible значение EnumHasAnyFlags(InOpFlags, EFiBCacheOpFlags::KeepProgressVisibleOnCompletion)
1732 Объявляет — TWeakPtr<SFindInBlueprints> SourceCachingWidgetPtr = FFindInBlueprintSearchManager::Get().GetSourceCachingWidget();
1733 Если (InOpType == EFiBCacheOpType::CacheUnindexedAssets && SourceCachingWidgetPtr.IsValid() && SourceCachingWidgetPtr.Pin() == SharedThis(this))
1737   Вызывает OnSearchTextCommitted(SearchTextField->GetText(), ETextCommit::OnEnter)
1739 Иначе
1739   Если (CacheBarSlot.IsValid() && !bKeepCacheBarProgressVisible)
1742     Вызывает OnRemoveCacheBar()
```

<a id="sym-1044545"></a>

## SFindInBlueprints::OnContextMenuOpening

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1746 · function

```
TSharedPtr<SWidget> SFindInBlueprints::OnContextMenuOpening()
```

AST · строки 1746–1758

```
1748 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1749 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, CommandList);
1751 Вызывает MenuBuilder.BeginSection("BasicOperations")
1753 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().SelectAll)
1754 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1757 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1044546"></a>

## SFindInBlueprints::SelectAllItemsHelper

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1760 · function

```
void SFindInBlueprints::SelectAllItemsHelper(FSearchResult InItemToSelect)
```

AST · строки 1760–1769

```
1763 Вызывает TreeView->SetItemSelection(InItemToSelect, true)
1765 Перебор — for( const auto& Child : InItemToSelect->Children )
1767   Вызывает SelectAllItemsHelper(Child)
```

<a id="sym-1044547"></a>

## SFindInBlueprints::OnSelectAllAction

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1771 · function

```
void SFindInBlueprints::OnSelectAllAction()
```

AST · строки 1771–1777

```
1773 Перебор — for( const auto& Item : ItemsFound )
1775   Вызывает SelectAllItemsHelper(Item)
```

<a id="sym-1044548"></a>

## SFindInBlueprints::OnCopyAction

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1779 · function

```
void SFindInBlueprints::OnCopyAction()
```

AST · строки 1779–1809

```
1781 Объявляет — TArray< FSearchResult > SelectedItems = TreeView->GetSelectedItems();
1783 Объявляет — FString SelectedText;
1785 Перебор — for( const auto& SelectedItem : SelectedItems)
1788   Цикл — for(auto ParentItem = SelectedItem->Parent; ParentItem.IsValid(); ParentItem = ParentItem.Pin()->Parent)
1790     Обновляет SelectedText операцией += с TEXT("\t")
1794   Обновляет SelectedText операцией += с SelectedItem->GetDisplayString().ToString()
1797   Объявляет — FString CommentText = SelectedItem->GetCommentText();
1798   Если (!CommentText.IsEmpty())
1800     Обновляет SelectedText операцией += с TEXT("\t\t") + CommentText
1804   Обновляет SelectedText операцией += с LINE_TERMINATOR
1808 Вызывает FPlatformApplicationMisc::ClipboardCopy( *SelectedText )
```

<a id="sym-1044549"></a>

## SFindInBlueprints::OnOpenGlobalFindResults

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1811 · function

```
FReply SFindInBlueprints::OnOpenGlobalFindResults()
```

AST · строки 1811–1820

```
1813 Объявляет — TSharedPtr<SFindInBlueprints> GlobalFindResults = FFindInBlueprintSearchManager::Get().GetGlobalFindResults();
1814 Если (GlobalFindResults.IsValid())
1816   Вызывает GlobalFindResults->FocusForUse(false, SearchValue, true)
1819 Возвращает FReply::Handled()
```

<a id="sym-1044550"></a>

## SFindInBlueprints::OnHostTabClosed

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1822 · function

```
void SFindInBlueprints::OnHostTabClosed(TSharedRef<SDockTab> DockTab)
```

AST · строки 1822–1825

```
1824 Вызывает FFindInBlueprintSearchManager::Get().GlobalFindResultsClosed(SharedThis(this))
```

<a id="sym-1044551"></a>

## SFindInBlueprints::OnLockButtonClicked

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1827 · function

```
FReply SFindInBlueprints::OnLockButtonClicked()
```

AST · строки 1827–1831

```
1829 Записывает в bIsLocked значение !bIsLocked
1830 Возвращает FReply::Handled()
```

<a id="sym-1044552"></a>

## SFindInBlueprints::OnGetLockButtonImage

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1833 · function

```
const FSlateBrush * SFindInBlueprints::OnGetLockButtonImage() const
```

AST · строки 1833–1843

```
1835 Если (bIsLocked)
1837   Возвращает FAppStyle::Get().GetBrush("Icons.Lock")
1839 Иначе
1841   Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
```

<a id="sym-1044553"></a>

## SFindInBlueprints::GetHostTabId

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1845 · function

```
FName SFindInBlueprints::GetHostTabId() const
```

AST · строки 1845–1854

```
1847 Объявляет — TSharedPtr<SDockTab> HostTabPtr = HostTab.Pin();
1848 Если (HostTabPtr.IsValid())
1850   Возвращает HostTabPtr->GetLayoutIdentifier().TabType
1853 Возвращает NAME_None
```

<a id="sym-1044554"></a>

## SFindInBlueprints::CloseHostTab

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1856 · function

```
void SFindInBlueprints::CloseHostTab()
```

AST · строки 1856–1863

```
1858 Объявляет — TSharedPtr<SDockTab> HostTabPtr = HostTab.Pin();
1859 Если (HostTabPtr.IsValid())
1861   Вызывает HostTabPtr->RequestCloseTab()
```

<a id="sym-1044555"></a>

## SFindInBlueprints::IsSearchInProgress

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1865 · function

```
bool SFindInBlueprints::IsSearchInProgress() const
```

AST · строки 1865–1868

```
1867 Возвращает StreamSearch.IsValid() && !StreamSearch->IsComplete()
```

<a id="sym-1044556"></a>

## SFindInBlueprints::OnKeyDown

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1870 · function

```
FReply SFindInBlueprints::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1870–1882

```
1874 Если (!BlueprintEditorPtr.IsValid() && CommandList.IsValid())
1876   Если ( CommandList->ProcessCommandBindings(InKeyEvent))
1878     Возвращает FReply::Handled()
1881 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1044557"></a>

## SFindInBlueprints::ClearResults

Source/Editor/Kismet/Private/FindInBlueprints.cpp, строка 1884 · function

```
void SFindInBlueprints::ClearResults()
```

AST · строки 1884–1892

```
1886 Вызывает ItemsFound.Empty()
1888 Если (TreeView.IsValid())
1890   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1044558"></a>

## FFormatTextDetails::CustomizeDetails

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 37 · function

```
void FFormatTextDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 37–66

```
39 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailLayout.GetSelectedObjects();
40 Вызывает check(Objects.Num() > 0)
42 Если (Objects.Num() == 1)
44   Записывает в TargetNode значение CastChecked<UK2Node_FormatText>(Objects[0].Get())
45   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(FName("PinNames"), UK2Node_FormatText::StaticClass());
47   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Arguments", LOCTEXT("FormatTextDetailsArguments", "Arguments"));
49   Операция — InputsCategory.AddCustomRow( LOCTEXT("FunctionNewInputArg", "New") ) [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("FunctionNewInputArg", "New")) .OnClicked(this, &FFormatTextDetails::OnAddNewArgument) .IsEnabled(this, &FFormatTextDetails::CanEditArguments) ] ]
61   Записывает в Layout значение MakeShareable( new FFormatTextLayout(TargetNode) )
62   Вызывает InputsCategory.AddCustomBuilder( Layout.ToSharedRef() )
65 Вызывает UPackage::PackageDirtyStateChangedEvent.AddSP(this, &FFormatTextDetails::OnEditorPackageModified)
```

<a id="sym-1044559"></a>

## FFormatTextDetails::~FFormatTextDetails

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 68 · function

```
FFormatTextDetails::~FFormatTextDetails()
```

Передаёт управление UPackage::PackageDirtyStateChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
```

<a id="sym-1044560"></a>

## FFormatTextDetails::OnForceRefresh

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 73 · function

```
void FFormatTextDetails::OnForceRefresh()
```

Передаёт управление Layout->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Layout->Refresh()
```

<a id="sym-1044561"></a>

## FFormatTextDetails::OnAddNewArgument

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 78 · function

```
FReply FFormatTextDetails::OnAddNewArgument()
```

AST · строки 78–83

```
80 Вызывает TargetNode->AddArgumentPin()
81 Вызывает OnForceRefresh()
82 Возвращает FReply::Handled()
```

<a id="sym-1044562"></a>

## FFormatTextDetails::OnEditorPackageModified

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 85 · function

```
void FFormatTextDetails::OnEditorPackageModified(UPackage * Package)
```

AST · строки 85–95

```
87 Если (TargetNode && Package && Package->IsDirty() && (Package == TargetNode->GetOutermost()) && (!Layout.IsValid() || !Layout->CausedChange()))
93   Вызывает OnForceRefresh()
```

<a id="sym-1044563"></a>

## FFormatTextDetails::CanEditArguments

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 97 · function

```
bool FFormatTextDetails::CanEditArguments() const
```

Возвращает результат TargetNode->CanEditArguments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает TargetNode->CanEditArguments()
```

<a id="sym-1044564"></a>

## FFormatTextLayout::GenerateChildContent

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 103 · function

```
void FFormatTextLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 103–112

```
105 Вызывает Children.Empty()
106 Цикл — for (int32 ArgIdx = 0; ArgIdx < TargetNode->GetArgumentCount(); ++ArgIdx)
108   Объявляет — TSharedRef<class FFormatTextArgumentLayout> ArgumentIndexLayout = MakeShareable(new FFormatTextArgumentLayout(TargetNode, ArgIdx) );
109   Вызывает ChildrenBuilder.AddCustomBuilder(ArgumentIndexLayout)
110   Вызывает Children.Add(ArgumentIndexLayout)
```

<a id="sym-1044565"></a>

## FFormatTextLayout::CausedChange

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 114 · function

```
bool FFormatTextLayout::CausedChange() const
```

AST · строки 114–125

```
116 Цикл — for(auto Iter = Children.CreateConstIterator(); Iter; ++Iter)
118   Объявляет — const auto Child = (*Iter);
119   Если (Child.IsValid() && Child.Pin()->CausedChange())
121     Возвращает true
124 Возвращает false
```

<a id="sym-1044566"></a>

## FFormatTextArgumentLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 127 · function

```
void FFormatTextArgumentLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 127–182

```
129 Объявляет — const bool bIsMoveUpEnabled = (TargetNode->GetArgumentCount() != 1) && (ArgumentIndex != 0);
130 Объявляет — const bool bIsMoveDownEnabled = (TargetNode->GetArgumentCount() != 1) && (ArgumentIndex < TargetNode->GetArgumentCount() - 1);
132 Объявляет — TSharedRef< SWidget > ClearButton = PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FFormatTextArgumentLayout::OnArgumentRemove));
134 Операция — NodeRow .WholeRowWidget [ SNew(SHorizontalBox) .IsEnabled(this, &FFormatTextArgumentLayout::CanEditArguments) +SHorizontalBox::Slot() [ SAssignNew(ArgumentNameWidget, SEditableTextBox) .OnTextCommitted(this, &FFormatTextArgumentLayout::OnArgumentNameCommitted) .OnTextChanged(this, &FFormatTextArgumentLayout::OnArgumentNameChanged) .Text(this, &FFormatTextArgumentLayout::GetArgumentName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) [ SNew(SButton) .ContentPadding(0.0f) .OnClicked(this, &FFormatTextArgumentLayout::OnMoveArgumentUp) .IsEnabled( bIsMoveUpEnabled ) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronUp")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) [ SNew(SButton) .ContentPadding(0.0f) .OnClicked(this, &FFormatTextArgumentLayout::OnMoveArgumentDown) .IsEnabled( bIsMoveDownEnabled ) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.ChevronDown")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) [ ClearButton ] ]
```

<a id="sym-1044567"></a>

## FFormatTextArgumentLayout::GetArgumentName

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 184 · function

```
FText FFormatTextArgumentLayout::GetArgumentName() const
```

Возвращает результат TargetNode->GetArgumentName с аргументами ArgumentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает TargetNode->GetArgumentName(ArgumentIndex)
```

<a id="sym-1044568"></a>

## FFormatTextArgumentLayout::OnArgumentRemove

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 189 · function

```
void FFormatTextArgumentLayout::OnArgumentRemove()
```

Передаёт управление TargetNode->RemoveArgument с аргументами ArgumentIndex. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает TargetNode->RemoveArgument(ArgumentIndex)
```

<a id="sym-1044569"></a>

## FFormatTextArgumentLayout::OnMoveArgumentUp

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 194 · function

```
FReply FFormatTextArgumentLayout::OnMoveArgumentUp()
```

AST · строки 194–199

```
196 Вызывает TargetNode->SwapArguments(ArgumentIndex, ArgumentIndex - 1)
198 Возвращает FReply::Handled()
```

<a id="sym-1044570"></a>

## FFormatTextArgumentLayout::OnMoveArgumentDown

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 201 · function

```
FReply FFormatTextArgumentLayout::OnMoveArgumentDown()
```

AST · строки 201–206

```
203 Вызывает TargetNode->SwapArguments(ArgumentIndex, ArgumentIndex + 1)
205 Возвращает FReply::Handled()
```

<a id="sym-1044571"></a>

## FFormatTextArgumentLayout::CanEditArguments

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 208 · function

```
bool FFormatTextArgumentLayout::CanEditArguments() const
```

Возвращает результат TargetNode->CanEditArguments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает TargetNode->CanEditArguments()
```

<a id="sym-1044572"></a>

## FScopeTrue::FScopeTrue

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 217 · function

```
FScopeTrue::FScopeTrue(bool & bInRef)
```

AST · строки 217–221

```
217 Инициализирует — : bRef(bInRef)
219 Вызывает ensure(!bRef)
220 Записывает в bRef значение true
```

<a id="sym-1044573"></a>

## FScopeTrue::~FScopeTrue

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 223 · function

```
FScopeTrue::~FScopeTrue()
```

AST · строки 223–227

```
225 Вызывает ensure(bRef)
226 Записывает в bRef значение false
```

<a id="sym-1044574"></a>

## FFormatTextArgumentLayout::OnArgumentNameCommitted

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 230 · function

```
void FFormatTextArgumentLayout::OnArgumentNameCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 230–238

```
232 Если (IsValidArgumentName(NewText))
234   Объявляет — FScopeTrue ScopeTrue(bCausedChange);
235   Вызывает TargetNode->SetArgumentName(ArgumentIndex, *NewText.ToString())
237 Вызывает ArgumentNameWidget.Pin()->SetError(FString())
```

<a id="sym-1044575"></a>

## FFormatTextArgumentLayout::OnArgumentNameChanged

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 240 · function

```
void FFormatTextArgumentLayout::OnArgumentNameChanged(const FText & NewText)
```

Передаёт управление IsValidArgumentName с аргументами NewText. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает IsValidArgumentName(NewText)
```

<a id="sym-1044576"></a>

## FFormatTextArgumentLayout::IsValidArgumentName

Source/Editor/Kismet/Private/FormatTextDetails.cpp, строка 245 · function

```
bool FFormatTextArgumentLayout::IsValidArgumentName(const FText & InNewText) const
```

AST · строки 245–254

```
247 Если (TargetNode->FindArgumentPin(*InNewText.ToString()))
249   Вызывает ArgumentNameWidget.Pin()->SetError(LOCTEXT("UniqueName_Error", "Name must be unique."))
250   Возвращает false
252 Вызывает ArgumentNameWidget.Pin()->SetError(FString())
253 Возвращает true
```

<a id="sym-1044577"></a>

## FFormatTextDetails::MakeInstance

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 29 · function

```
TSharedRef<class IDetailCustomization> FFormatTextDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFormatTextDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable(new FFormatTextDetails)
```

<a id="sym-1044578"></a>

## FFormatTextDetails::FFormatTextDetails

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 34 · function

```
FFormatTextDetails::FFormatTextDetails()
```

AST · строки 34–37

```
35 Инициализирует — : TargetNode(NULL)
36 Пустое тело функции.
```

<a id="sym-1044579"></a>

## FFormatTextDetails::~FFormatTextDetails

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 39 · prototype

```
FFormatTextDetails::~FFormatTextDetails()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044559)

<a id="sym-1044580"></a>

## FFormatTextDetails::CustomizeDetails

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 42 · prototype

```
void FFormatTextDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044558)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1044581"></a>

## FFormatTextDetails::OnForceRefresh

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 45 · prototype

```
void FFormatTextDetails::OnForceRefresh()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044560)

Комментарий исходника

```
Forces a refresh on the details customization
```

<a id="sym-1044582"></a>

## FFormatTextDetails::OnAddNewArgument

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 49 · prototype

```
FReply FFormatTextDetails::OnAddNewArgument()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044561)

Комментарий исходника

```
Handles new argument request
```

<a id="sym-1044583"></a>

## FFormatTextDetails::OnEditorPackageModified

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 52 · prototype

```
void FFormatTextDetails::OnEditorPackageModified(UPackage * Package)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044562)

Комментарий исходника

```
Callback whenever a package is marked dirty, will refresh the node being represented by this details customization
```

<a id="sym-1044584"></a>

## FFormatTextDetails::CanEditArguments

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 54 · prototype

```
bool FFormatTextDetails::CanEditArguments() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044563)

<a id="sym-1044585"></a>

## FFormatTextLayout::FFormatTextLayout

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 65 · function

```
FFormatTextLayout::FFormatTextLayout(UK2Node_FormatText * InTargetNode)
```

AST · строки 65–67

```
66 Инициализирует — : TargetNode(InTargetNode)
67 Пустое тело функции.
```

<a id="sym-1044586"></a>

## FFormatTextLayout::Refresh

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 69 · function

```
void FFormatTextLayout::Refresh()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1044587"></a>

## FFormatTextLayout::CausedChange

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 74 · prototype

```
bool FFormatTextLayout::CausedChange() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044565)

<a id="sym-1044588"></a>

## FFormatTextLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 78 · function

```
void FFormatTextLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-1044589"></a>

## FFormatTextLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 79 · function

```
void FFormatTextLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1044590"></a>

## FFormatTextLayout::GenerateChildContent

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 80 · prototype

```
void FFormatTextLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044564)

<a id="sym-1044591"></a>

## FFormatTextLayout::Tick

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 81 · function

```
void FFormatTextLayout::Tick(float DeltaTime)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1044592"></a>

## FFormatTextLayout::RequiresTick

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 82 · function

```
bool FFormatTextLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1044593"></a>

## FFormatTextLayout::GetName

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 83 · function

```
FName FFormatTextLayout::GetName() const
```

AST · строки 83–83

```
83 Возвращает NAME_None
```

<a id="sym-1044594"></a>

## FFormatTextLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 84 · function

```
bool FFormatTextLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1044595"></a>

## FFormatTextArgumentLayout::FFormatTextArgumentLayout

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 99 · function

```
FFormatTextArgumentLayout::FFormatTextArgumentLayout(UK2Node_FormatText * InTargetNode,int32 InArgumentIndex)
```

AST · строки 99–103

```
100 Инициализирует — : TargetNode(InTargetNode) , ArgumentIndex(InArgumentIndex) , bCausedChange(false)
103 Пустое тело функции.
```

<a id="sym-1044596"></a>

## FFormatTextArgumentLayout::CausedChange

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 105 · function

```
bool FFormatTextArgumentLayout::CausedChange() const
```

AST · строки 105–105

```
105 Возвращает bCausedChange
```

<a id="sym-1044597"></a>

## FFormatTextArgumentLayout::SetOnRebuildChildren

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 109 · function

```
void FFormatTextArgumentLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Границы Ctags · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1044598"></a>

## FFormatTextArgumentLayout::GenerateHeaderRowContent

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 110 · prototype

```
void FFormatTextArgumentLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044566)

<a id="sym-1044599"></a>

## FFormatTextArgumentLayout::GenerateChildContent

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 111 · function

```
void FFormatTextArgumentLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Границы Ctags · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1044600"></a>

## FFormatTextArgumentLayout::Tick

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 112 · function

```
void FFormatTextArgumentLayout::Tick(float DeltaTime)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1044601"></a>

## FFormatTextArgumentLayout::RequiresTick

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 113 · function

```
bool FFormatTextArgumentLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1044602"></a>

## FFormatTextArgumentLayout::GetName

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 114 · function

```
FName FFormatTextArgumentLayout::GetName() const
```

AST · строки 114–114

```
114 Возвращает NAME_None
```

<a id="sym-1044603"></a>

## FFormatTextArgumentLayout::InitiallyCollapsed

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 115 · function

```
bool FFormatTextArgumentLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-1044604"></a>

## FFormatTextArgumentLayout::GetArgumentName

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 119 · prototype

```
FText FFormatTextArgumentLayout::GetArgumentName() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044567)

Комментарий исходника

```
Retrieves the argument's name
```

<a id="sym-1044605"></a>

## FFormatTextArgumentLayout::OnMoveArgumentUp

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 122 · prototype

```
FReply FFormatTextArgumentLayout::OnMoveArgumentUp()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044569)

Комментарий исходника

```
Moves the argument up in the list
```

<a id="sym-1044606"></a>

## FFormatTextArgumentLayout::OnMoveArgumentDown

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 125 · prototype

```
FReply FFormatTextArgumentLayout::OnMoveArgumentDown()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044570)

Комментарий исходника

```
Moves the argument down in the list
```

<a id="sym-1044607"></a>

## FFormatTextArgumentLayout::OnArgumentRemove

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 128 · prototype

```
void FFormatTextArgumentLayout::OnArgumentRemove()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044568)

Комментарий исходника

```
Deletes the argument
```

<a id="sym-1044608"></a>

## FFormatTextArgumentLayout::OnArgumentNameCommitted

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 131 · prototype

```
void FFormatTextArgumentLayout::OnArgumentNameCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044574)

Комментарий исходника

```
Callback when the argument's name is committed
```

<a id="sym-1044609"></a>

## FFormatTextArgumentLayout::OnArgumentNameChanged

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 134 · prototype

```
void FFormatTextArgumentLayout::OnArgumentNameChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044575)

Комментарий исходника

```
Callback when changing the argument's name to verify the name
```

<a id="sym-1044610"></a>

## FFormatTextArgumentLayout::IsValidArgumentName

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 143 · prototype

```
bool FFormatTextArgumentLayout::IsValidArgumentName(const FText & InNewText) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044576)

Комментарий исходника

```
Helper function to validate the argument's name

@param InNewText		The name to validate

@return				Returns true if the name is valid
```

<a id="sym-1044611"></a>

## FFormatTextArgumentLayout::CanEditArguments

Source/Editor/Kismet/Private/FormatTextDetails.h, строка 145 · prototype

```
bool FFormatTextArgumentLayout::CanEditArguments() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044571)

<a id="sym-1044612"></a>

## FSearchableValueInfo::GetDisplayText

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 32 · function

```
FText FSearchableValueInfo::GetDisplayText(const TMap<int32,FText> & InLookupTable) const
```

AST · строки 32–71

```
34 Объявляет — FText Result;
35 Если (!DisplayText.IsEmpty() || LookupTableKey == -1)
37   Записывает в Result значение DisplayText
39 Иначе
41   Записывает в Result значение FindInBlueprintsHelpers::AsFText(LookupTableKey, InLookupTable)
44 Если (Result.IsFromStringTable() && FTextInspector::GetSourceString(Result) == &FStringTableEntry::GetPlaceholderSourceString() && !IsInGameThread())
48   Объявляет — FName TableId;
49   Объявляет — FString Key;
50   Если (FTextInspector::GetTableIdAndKey(Result, TableId, Key) && IStringTableEngineBridge::IsStringTableFromAsset(TableId))
52     Объявляет — TPromise<bool> Promise;
55     Вызывает AsyncTask(ENamedThreads::GameThread, [TableId, &Promise]() { FName ResolvedTableId = TableId; if (IStringTableEngineBridge::CanFindOrLoadStringTableAsset()) { IStringTableEngineBridge::FullyLoadStringTableAsset(ResolvedTableId); // Trigger the asset load } Promise.SetValue(true); // Signal completion })
66     Вызывает Promise.GetFuture().Get()
70 Возвращает Result
```

<a id="sym-1044613"></a>

## FSearchableValueInfo::GetDisplayText::__anon3ec8e1a20102

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 56 · function

```
FSearchableValueInfo::GetDisplayText::__anon3ec8e1a20102()
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — [TableId, &Promise]
57 Объявляет — FName ResolvedTableId = TableId;
58 Если (IStringTableEngineBridge::CanFindOrLoadStringTableAsset())
60   Вызывает IStringTableEngineBridge::FullyLoadStringTableAsset(ResolvedTableId)
62 Вызывает Promise.SetValue(true)
```

<a id="sym-1044614"></a>

## FComponentUniqueDisplay::operator ==

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 76 · function

```
bool FComponentUniqueDisplay::operator ==(const FComponentUniqueDisplay & Other)
```

AST · строки 76–80

```
79 Возвращает SearchResult.IsValid() && Other.SearchResult.IsValid() && SearchResult->GetDisplayString().CompareTo(Other.SearchResult->GetDisplayString()) == 0
```

<a id="sym-1044615"></a>

## FImaginaryFiBData::FImaginaryFiBData

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 87 · function

```
FImaginaryFiBData::FImaginaryFiBData(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 87–100

```
88 Инициализирует — : UnparsedJsonObject(InUnparsedJsonObject) , LookupTablePtr(InLookupTablePtr) , Outer(InOuter) , bHasParsedJsonObject(false) , bRequiresInterlockedParsing(false)
95 Объявляет — const FImaginaryFiBDataSharedPtr OuterPtr = Outer.Pin();
96 Если (OuterPtr.IsValid())
98   Записывает в bRequiresInterlockedParsing значение OuterPtr->bRequiresInterlockedParsing
```

<a id="sym-1044616"></a>

## FImaginaryFiBData::CreateSearchResult

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 102 · function

```
FSearchResult FImaginaryFiBData::CreateSearchResult(FSearchResult InParent) const
```

AST · строки 102–125

```
104 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, CreateSearchResult)
106 Объявляет — FSearchResult ReturnSearchResult = CreateSearchResult_Internal(SearchResultTemplate);
107 Если (ReturnSearchResult.IsValid())
109   Записывает в ReturnSearchResult->Parent значение InParent
111   Если (!FFindInBlueprintSearchManager::Get().ShouldEnableSearchResultTemplates())
113     Перебор — for (const TPair<FindInBlueprintsHelpers::FSimpleFTextKeyStorage, FSearchableValueInfo>& TagsAndValues : ParsedTagsAndValues)
115       Если (TagsAndValues.Value.IsCoreDisplay() || !TagsAndValues.Value.IsSearchable())
117         Объявляет — FText Value = TagsAndValues.Value.GetDisplayText(*LookupTablePtr);
118         Вызывает ReturnSearchResult->ParseSearchInfo(TagsAndValues.Key.Text, Value)
124 Возвращает ReturnSearchResult
```

<a id="sym-1044617"></a>

## FImaginaryFiBData::CreateSearchTree

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 127 · function

```
FSearchResult FImaginaryFiBData::CreateSearchTree(FSearchResult InParentSearchResult,FImaginaryFiBDataWeakPtr InCurrentPointer,TArray<const FImaginaryFiBData * > & InValidSearchResults,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 127–173

```
129 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, CreateSearchTree)
130 Вызывает CSV_CUSTOM_STAT(FindInBlueprint, CreateSearchTreeIterations, 1, ECsvCustomStatOp::Accumulate)
132 Объявляет — FImaginaryFiBDataSharedPtr CurrentDataPtr = InCurrentPointer.Pin();
133 Если (FImaginaryFiBData* CurrentData = CurrentDataPtr.Get())
135   Объявляет — FSearchResult CurrentSearchResult = CurrentData->CreateSearchResult(InParentSearchResult);
136   Объявляет — bool bValidSearchResults = false;
139   Перебор — for (FImaginaryFiBDataSharedPtr ChildData : CurrentData->ParsedChildData)
141     Объявляет — FSearchResult Result = CreateSearchTree(CurrentSearchResult, ChildData, InValidSearchResults, InMatchingSearchComponents);
142     Если (Result.IsValid())
144       Записывает в bValidSearchResults значение true
145       Вызывает CurrentSearchResult->Children.Add(Result)
151   Объявляет — const bool bInvalidSearchResultsCategory = CurrentData->IsCategory() && !CurrentData->IsTagAndValueCategory();
152   Если (!bValidSearchResults && !bInvalidSearchResultsCategory && (InValidSearchResults.Find(CurrentData) != INDEX_NONE || InMatchingSearchComponents.Find(CurrentData)))
154     Записывает в bValidSearchResults значение true
157   Если (bValidSearchResults)
159     Объявляет — TArray< FComponentUniqueDisplay > SearchResultList;
160     Вызывает InMatchingSearchComponents.MultiFind(CurrentData, SearchResultList, true)
161     Вызывает CurrentSearchResult->Children.Reserve(CurrentSearchResult->Children.Num() + SearchResultList.Num())
164     Перебор — for (FComponentUniqueDisplay& SearchResultWrapper : SearchResultList)
166       Записывает в SearchResultWrapper.SearchResult->Parent значение CurrentSearchResult
167       Вызывает CurrentSearchResult->Children.Add(SearchResultWrapper.SearchResult)
169     Возвращает CurrentSearchResult
172 Возвращает nullptr
```

<a id="sym-1044618"></a>

## FImaginaryFiBData::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 175 · function

```
bool FImaginaryFiBData::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–178

```
177 Возвращает true
```

<a id="sym-1044619"></a>

## FImaginaryFiBData::CanCallFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 180 · function

```
bool FImaginaryFiBData::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

Результат определяет оператор == для левого операнда InSearchQueryFilter и правого операнда ESearchQueryFilter::AllFilter.

AST · строки 180–184

```
183 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter
```

<a id="sym-1044620"></a>

## FImaginaryFiBData::ParseAllChildData_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 186 · function

```
void FImaginaryFiBData::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 186–269

```
188 Если (UnparsedJsonObject.IsValid())
190   Если (InSearchabilityOverride & ESearchableValueStatus::Searchable)
192     Объявляет — TSharedPtr< FJsonObject > MetaDataField;
193     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& MapValues : UnparsedJsonObject->Values)
195       Объявляет — FText KeyText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
196       Если (!KeyText.CompareTo(FFindInBlueprintSearchTags::FiBMetaDataTag))
198         Записывает в MetaDataField значение MapValues.Value->AsObject()
199         Выходит из ближайшего цикла или switch — break;
203     Если (MetaDataField.IsValid())
205       Объявляет — TSharedPtr<FFiBMetaData, ESPMode::ThreadSafe> MetaDataFiBInfo = MakeShareable(new FFiBMetaData(AsShared(), MetaDataField, LookupTablePtr));
206       Вызывает MetaDataFiBInfo->ParseAllChildData_Internal()
208       Если (MetaDataFiBInfo->IsHidden() && MetaDataFiBInfo->IsExplicit())
210         Записывает в InSearchabilityOverride значение ESearchableValueStatus::ExplicitySearchableHidden
212       Иначе
212         Если (MetaDataFiBInfo->IsExplicit())
214           Записывает в InSearchabilityOverride значение ESearchableValueStatus::ExplicitySearchable
219   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& MapValues : UnparsedJsonObject->Values)
221     Объявляет — FText KeyText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
222     Объявляет — TSharedPtr< FJsonValue > JsonValue = MapValues.Value;
224     Если (!KeyText.CompareTo(FFindInBlueprintSearchTags::FiBMetaDataTag))
227       Переходит к следующей итерации — continue;
229     Если (!TrySpecialHandleJsonValue(KeyText, JsonValue))
231       Объявляет — TArray<FSearchableValueInfo> ParsedValues;
234       Вызывает ParseJsonValue(KeyText, KeyText, JsonValue, ParsedValues, false, InSearchabilityOverride)
238       Если (AreKeysSearchable())
240         Объявляет — FSearchableValueInfo& ParsedValue = ParsedValues.AddDefaulted_GetRef();
241         Записывает в ParsedValue значение FSearchableValueInfo(FText::FromString("Key"), KeyText, InSearchabilityOverride)
242         Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(KeyText), ParsedValue)
245       Если (FFindInBlueprintSearchManager::Get().ShouldEnableSearchResultTemplates())
247         Перебор — for (const FSearchableValueInfo& ParsedValue : ParsedValues)
249           Если (ParsedValue.IsCoreDisplay() || !ParsedValue.IsSearchable())
252             Если (!SearchResultTemplate.IsValid())
254               Объявляет — FSearchResult NullTemplate;
255               Записывает в SearchResultTemplate значение CreateSearchResult_Internal(NullTemplate)
256               Вызывает check(SearchResultTemplate.IsValid())
260             Вызывает SearchResultTemplate->ParseSearchInfo(KeyText, ParsedValue.GetDisplayText(*LookupTablePtr))
268 Вызывает UnparsedJsonObject.Reset()
```

<a id="sym-1044621"></a>

## FImaginaryFiBData::ParseAllChildData

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 271 · function

```
void FImaginaryFiBData::ParseAllChildData(ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 271–291

```
273 Вызывает CSV_SCOPED_TIMING_STAT(FindInBlueprint, ParseAllChildData)
274 Вызывает CSV_CUSTOM_STAT(FindInBlueprint, ParseAllChildDataIterations, 1, ECsvCustomStatOp::Accumulate)
276 Если (bRequiresInterlockedParsing)
278   Вызывает ParseChildDataCriticalSection.Lock()
281 Если (!bHasParsedJsonObject)
283   Вызывает ParseAllChildData_Internal(InSearchabilityOverride)
284   Записывает в bHasParsedJsonObject значение true
287 Если (bRequiresInterlockedParsing)
289   Вызывает ParseChildDataCriticalSection.Unlock()
```

<a id="sym-1044622"></a>

## FImaginaryFiBData::ParseJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 293 · function

```
void FImaginaryFiBData::ParseJsonValue(FText InKey,FText InDisplayKey,TSharedPtr<FJsonValue> InJsonValue,TArray<FSearchableValueInfo> & OutParsedValues,bool bIsInArray,ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 293–353

```
295 Объявляет — ESearchableValueStatus SearchabilityStatus = (InSearchabilityOverride == ESearchableValueStatus::Searchable)? GetSearchabilityStatus(InKey.ToString()) : InSearchabilityOverride;
296 Если ( InJsonValue->Type == EJson::Array)
298   Объявляет — TSharedPtr< FCategorySectionHelper, ESPMode::ThreadSafe > ArrayCategory = MakeShareable(new FCategorySectionHelper(AsShared(), LookupTablePtr, InKey, /*bIsTagAndValueCategory=*/true));
299   Вызывает ParsedChildData.Add(ArrayCategory)
300   Объявляет — TArray<TSharedPtr< FJsonValue > > ArrayList = InJsonValue->AsArray();
301   Цикл — for( int32 ArrayIdx = 0; ArrayIdx < ArrayList.Num(); ++ArrayIdx)
303     Объявляет — TSharedPtr< FJsonValue > ArrayValue = ArrayList[ArrayIdx];
304     Вызывает ArrayCategory->ParseJsonValue(InKey, FText::FromString(FString::FromInt(ArrayIdx)), ArrayValue, OutParsedValues, /*bIsInArray=*/true, SearchabilityStatus)
307 Иначе
307   Если (InJsonValue->Type == EJson::Object)
316     Объявляет — const bool bIsDefaultValueKey = InDisplayKey.EqualTo(FFindInBlueprintSearchTags::FiB_DefaultValue);
317     Объявляет — const bool bIsTagAndValueCategory = bIsInArray || IsTagAndValueCategory() || bIsDefaultValueKey;
321     Объявляет — TSharedPtr<FJsonObject> JsonValueObject = InJsonValue->AsObject();
322     Объявляет — const bool bAreChildKeysSearchable = bIsDefaultValueKey && ShouldSearchChildKeys(JsonValueObject);
324     Объявляет — ECategorySectionHelperFlags CategoryFlags = ECategorySectionHelperFlags::None;
325     Если (bIsTagAndValueCategory)
327       Обновляет CategoryFlags операцией |= с ECategorySectionHelperFlags::IsTagAndValue
329     Если (bAreChildKeysSearchable)
331       Обновляет CategoryFlags операцией |= с ECategorySectionHelperFlags::AreKeysSearchable
334     Объявляет — TSharedPtr< FCategorySectionHelper, ESPMode::ThreadSafe > SubObjectCategory = MakeShareable(new FCategorySectionHelper(AsShared(), JsonValueObject, LookupTablePtr, InDisplayKey, CategoryFlags));
335     Вызывает SubObjectCategory->ParseAllChildData(SearchabilityStatus)
336     Вызывает ParsedChildData.Add(SubObjectCategory)
338   Иначе
340     Объявляет — FSearchableValueInfo& ParsedValue = OutParsedValues.AddDefaulted_GetRef();
341     Если (InJsonValue->Type == EJson::String)
343       Записывает в ParsedValue значение FSearchableValueInfo(InDisplayKey, FCString::Atoi(*InJsonValue->AsString()), SearchabilityStatus)
345     Иначе
348       Записывает в ParsedValue значение FSearchableValueInfo(InDisplayKey, FText::FromString(InJsonValue->AsString()), SearchabilityStatus)
351     Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(InKey), ParsedValue)
```

<a id="sym-1044623"></a>

## FImaginaryFiBData::CreateSearchComponentDisplayText

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 355 · function

```
FText FImaginaryFiBData::CreateSearchComponentDisplayText(FText InKey,FText InValue) const
```

AST · строки 355–361

```
357 Объявляет — FFormatNamedArguments Args;
358 Вызывает Args.Add(TEXT("Key"), InKey)
359 Вызывает Args.Add(TEXT("Value"), InValue)
360 Возвращает FText::Format(LOCTEXT("ExtraSearchInfo", "{Key}: {Value}"), Args)
```

<a id="sym-1044624"></a>

## FImaginaryFiBData::TestBasicStringExpression

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 363 · function

```
bool FImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

AST · строки 363–394

```
365 Объявляет — bool bMatchesSearchQuery = false;
366 Перебор — for(const TPair< FindInBlueprintsHelpers::FSimpleFTextKeyStorage, FSearchableValueInfo >& ParsedValues : ParsedTagsAndValues )
368   Если (ParsedValues.Value.IsSearchable() && !ParsedValues.Value.IsExplicitSearchable())
370     Объявляет — FText Value = ParsedValues.Value.GetDisplayText(*LookupTablePtr);
371     Объявляет — FString ValueAsString = Value.ToString();
372     Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
373     Объявляет — bool bMatchesSearch = TextFilterUtils::TestBasicStringExpression(MoveTemp(ValueAsString), InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(Value.BuildSourceString(), InValue, InTextComparisonMode);
375     Если (bMatchesSearch && !ParsedValues.Value.IsCoreDisplay())
377       Объявляет — FSearchResult SearchResult = MakeShared<FFindInBlueprintsResult>(CreateSearchComponentDisplayText(ParsedValues.Value.GetDisplayKey(), Value));
378       Вызывает InOutMatchingSearchComponents.Add(this, FComponentUniqueDisplay(SearchResult))
381     Обновляет bMatchesSearchQuery операцией |= с bMatchesSearch
385 Перебор — for (const FImaginaryFiBDataSharedPtr& Child : ParsedChildData)
387   Если (Child->IsTagAndValueCategory())
389     Обновляет bMatchesSearchQuery операцией |= с Child->TestBasicStringExpression(InValue, InTextComparisonMode, InOutMatchingSearchComponents)
393 Возвращает bMatchesSearchQuery
```

<a id="sym-1044625"></a>

## FImaginaryFiBData::TestComplexExpression

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 396 · function

```
bool FImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FImaginaryFiBData *,FComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

AST · строки 396–429

```
398 Объявляет — bool bMatchesSearchQuery = false;
399 Перебор — for (const TPair< FindInBlueprintsHelpers::FSimpleFTextKeyStorage, FSearchableValueInfo >& TagsValuePair : ParsedTagsAndValues)
401   Если (TagsValuePair.Value.IsSearchable())
403     Если (TagsValuePair.Key.Text.ToString() == InKey.ToString() || TagsValuePair.Key.Text.BuildSourceString() == InKey.ToString())
405       Объявляет — FText Value = TagsValuePair.Value.GetDisplayText(*LookupTablePtr);
406       Объявляет — FString ValueAsString = Value.ToString();
407       Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
408       Объявляет — bool bMatchesSearch = TextFilterUtils::TestComplexExpression(MoveTemp(ValueAsString), InValue, InComparisonOperation, InTextComparisonMode) || TextFilterUtils::TestComplexExpression(Value.BuildSourceString(), InValue, InComparisonOperation, InTextComparisonMode);
410       Если (bMatchesSearch && !TagsValuePair.Value.IsCoreDisplay())
412         Объявляет — FSearchResult SearchResult = MakeShared<FFindInBlueprintsResult>(CreateSearchComponentDisplayText(TagsValuePair.Value.GetDisplayKey(), Value));
413         Вызывает InOutMatchingSearchComponents.Add(this, FComponentUniqueDisplay(SearchResult))
415       Обновляет bMatchesSearchQuery операцией |= с bMatchesSearch
421 Перебор — for (const FImaginaryFiBDataSharedPtr& Child : ParsedChildData)
423   Если (Child->IsTagAndValueCategory())
425     Обновляет bMatchesSearchQuery операцией |= с Child->TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode, InOutMatchingSearchComponents)
428 Возвращает bMatchesSearchQuery
```

<a id="sym-1044626"></a>

## FImaginaryFiBData::GetObject

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 431 · function

```
UObject * FImaginaryFiBData::GetObject(UBlueprint * InBlueprint) const
```

AST · строки 431–434

```
433 Возвращает CreateSearchResult(nullptr)->GetObject(InBlueprint)
```

<a id="sym-1044627"></a>

## FImaginaryFiBData::DumpParsedObject

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 436 · function

```
void FImaginaryFiBData::DumpParsedObject(FArchive & Ar,int32 InTreeLevel) const
```

AST · строки 436–468

```
438 Объявляет — FString CommaStr = TEXT(",");
439 Цикл — for (int32 i = 0; i < InTreeLevel; ++i)
441   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*CommaStr), CommaStr.Len())
444 Вызывает DumpParsedObject_Internal(Ar)
446 Перебор — for (const TPair< FindInBlueprintsHelpers::FSimpleFTextKeyStorage, FSearchableValueInfo >& TagsValuePair : ParsedTagsAndValues)
448   Объявляет — FText Value = TagsValuePair.Value.GetDisplayText(*LookupTablePtr);
449   Объявляет — FString ValueAsString = Value.ToString();
450   Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
452   Объявляет — FString LineStr = FString::Printf(TEXT(",%s:%s"), *TagsValuePair.Key.Text.ToString(), *ValueAsString);
453   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*LineStr), LineStr.Len())
456 Объявляет — FString NewLine(TEXT("\n"));
457 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len())
459 Перебор — for (const FImaginaryFiBDataSharedPtr& Child : ParsedChildData)
461   Вызывает Child->DumpParsedObject(Ar, InTreeLevel + 1)
464 Если (InTreeLevel == 0)
466   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len())
```

<a id="sym-1044628"></a>

## FFiBMetaData::FFiBMetaData

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 473 · function

```
FFiBMetaData::FFiBMetaData(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 473–478

```
474 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , bIsHidden(false) , bIsExplicit(false)
477 Пустое тело функции.
```

<a id="sym-1044629"></a>

## FFiBMetaData::TrySpecialHandleJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 480 · function

```
bool FFiBMetaData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 480–496

```
482 Объявляет — bool bResult = false;
483 Если (InKey.ToString() == FFiBMD::FiBSearchableExplicitMD)
485   Записывает в bIsExplicit значение true
486   Записывает в bResult значение true
488 Иначе
488   Если (InKey.ToString() == FFiBMD::FiBSearchableHiddenExplicitMD)
490     Записывает в bIsExplicit значение true
491     Записывает в bIsHidden значение true
492     Записывает в bResult значение true
494 Вызывает ensure(bResult)
495 Возвращает bResult
```

<a id="sym-1044630"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 501 · function

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

AST · строки 501–507

```
502 Инициализирует — : FImaginaryFiBData(InOuter, nullptr, InLookupTablePtr) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory) , bAreKeysSearchable(false)
506 Пустое тело функции.
```

<a id="sym-1044631"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 509 · function

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

AST · строки 509–515

```
510 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory) , bAreKeysSearchable(false)
514 Пустое тело функции.
```

<a id="sym-1044632"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 517 · function

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory,FCategorySectionHelperCallback InSpecialHandlingCallback)
```

AST · строки 517–524

```
518 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , SpecialHandlingCallback(InSpecialHandlingCallback) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory) , bAreKeysSearchable(false)
523 Пустое тело функции.
```

<a id="sym-1044633"></a>

## FCategorySectionHelper::FCategorySectionHelper

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 526 · function

```
FCategorySectionHelper::FCategorySectionHelper(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,ECategorySectionHelperFlags Flags)
```

AST · строки 526–532

```
527 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , CategoryName(InCategoryName) , bIsTagAndValue((Flags & ECategorySectionHelperFlags::IsTagAndValue) != ECategorySectionHelperFlags::None) , bAreKeysSearchable((Flags & ECategorySectionHelperFlags::AreKeysSearchable) != ECategorySectionHelperFlags::None)
531 Пустое тело функции.
```

<a id="sym-1044634"></a>

## FCategorySectionHelper::CanCallFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 534 · function

```
bool FCategorySectionHelper::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 534–537

```
536 Возвращает true
```

<a id="sym-1044635"></a>

## FCategorySectionHelper::GetCategoryPath

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 539 · function

```
FString FCategorySectionHelper::GetCategoryPath() const
```

AST · строки 539–556

```
541 Объявляет — const FCategorySectionHelper* OuterCategory = this;
542 Объявляет — FString Path;
543 Тело цикла — do
546   Записывает в Path значение FString::Printf(TEXT("%s.%s"), *OuterCategory->GetCategoryFunctionName(), *Path)
549   Записывает в OuterCategory значение (OuterCategory->GetOuter().Pin().IsValid() && OuterCategory->GetOuter().Pin()->IsCategory()) ? (FCategorySectionHelper*)(OuterCategory->GetOuter().Pin().Get()) : nullptr
543 Условие продолжения — (OuterCategory)
555 Возвращает Path.LeftChop(1)
```

<a id="sym-1044636"></a>

## FCategorySectionHelper::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 558 · function

```
FSearchResult FCategorySectionHelper::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 558–568

```
560 Если (InTemplate.IsValid())
562   Возвращает MakeShared<FFindInBlueprintsResult>(*InTemplate)
564 Иначе
566   Возвращает MakeShared<FFindInBlueprintsResult>(CategoryName)
```

<a id="sym-1044637"></a>

## FCategorySectionHelper::ParseAllChildData_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 570 · function

```
void FCategorySectionHelper::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 570–602

```
572 Если (UnparsedJsonObject.IsValid() && SpecialHandlingCallback.IsBound())
574   Вызывает SpecialHandlingCallback.Execute(UnparsedJsonObject, ParsedChildData)
575   Вызывает UnparsedJsonObject.Reset()
577 Иначе
579   Объявляет — bool bHasMetaData = false;
580   Объявляет — bool bHasOneOtherItem = false;
581   Если (UnparsedJsonObject.IsValid() && UnparsedJsonObject->Values.Num() == 2)
583     Перебор — for(const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& MapValues : UnparsedJsonObject->Values)
585       Объявляет — FText KeyText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
586       Если (!KeyText.CompareTo(FFindInBlueprintSearchTags::FiBMetaDataTag))
588         Записывает в bHasMetaData значение true
590       Иначе
592         Записывает в bHasOneOtherItem значение true
597     Обновляет bIsTagAndValue операцией |= с (bHasOneOtherItem && bHasMetaData)
600   Вызывает FImaginaryFiBData::ParseAllChildData_Internal(InSearchabilityOverride)
```

<a id="sym-1044638"></a>

## FCategorySectionHelper::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 604 · function

```
void FCategorySectionHelper::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 604–608

```
606 Объявляет — FString OutputString = FString::Printf(TEXT("FCategorySectionHelper,CategoryName:%s,IsTagAndValueCategory:%s"), *CategoryName.ToString(), IsTagAndValueCategory() ? TEXT("true") : TEXT("false"));
607 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044639"></a>

## FImaginaryBlueprint::FImaginaryBlueprint

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 613 · function

```
FImaginaryBlueprint::FImaginaryBlueprint(const FString & InBlueprintName,const FString & InBlueprintPath,const FString & InBlueprintParentClass,const TArray<FString> & InInterfaces,const FString & InUnparsedStringData,FSearchDataVersionInfo InVersionInfo)
```

AST · строки 613–632

```
614 Инициализирует — : FImaginaryFiBData(nullptr) , BlueprintPath(InBlueprintPath)
617 Вызывает ParseToJson(InVersionInfo, InUnparsedStringData)
618 Записывает в LookupTablePtr значение &LookupTable
619 Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(FFindInBlueprintSearchTags::FiB_Name), FSearchableValueInfo(FFindInBlueprintSearchTags::FiB_Name, FText::FromString(InBlueprintName), ESearchableValueStatus::ExplicitySearchable))
620 Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(FFindInBlueprintSearchTags::FiB_Path), FSearchableValueInfo(FFindInBlueprintSearchTags::FiB_Path, FText::FromString(InBlueprintPath), ESearchableValueStatus::ExplicitySearchable))
621 Вызывает ParsedTagsAndValues.Add(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(FFindInBlueprintSearchTags::FiB_ParentClass), FSearchableValueInfo(FFindInBlueprintSearchTags::FiB_ParentClass, FText::FromString(InBlueprintParentClass), ESearchableValueStatus::ExplicitySearchable))
623 Объявляет — TSharedPtr< FCategorySectionHelper, ESPMode::ThreadSafe > InterfaceCategory = MakeShareable(new FCategorySectionHelper(nullptr, &LookupTable, FFindInBlueprintSearchTags::FiB_Interfaces, /*bIsTagAndValueCategory=*/true));
624 Цикл — for( int32 InterfaceIdx = 0; InterfaceIdx < InInterfaces.Num(); ++InterfaceIdx)
626   Объявляет — const FString& Interface = InInterfaces[InterfaceIdx];
627   Объявляет — FText Key = FText::FromString(FString::FromInt(InterfaceIdx));
628   Объявляет — FSearchableValueInfo Value(Key, FText::FromString(Interface), ESearchableValueStatus::ExplicitySearchable);
629   Вызывает InterfaceCategory->AddKeyValuePair(FFindInBlueprintSearchTags::FiB_Interfaces, Value)
631 Вызывает ParsedChildData.Add(InterfaceCategory)
```

<a id="sym-1044640"></a>

## FImaginaryBlueprint::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 634 · function

```
FSearchResult FImaginaryBlueprint::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 634–644

```
636 Если (InTemplate.IsValid())
638   Возвращает MakeShared<FFindInBlueprintsResult>(*InTemplate)
640 Иначе
642   Возвращает MakeShared<FFindInBlueprintsResult>(ParsedTagsAndValues.Find(FindInBlueprintsHelpers::FSimpleFTextKeyStorage(FFindInBlueprintSearchTags::FiB_Path))->GetDisplayText(LookupTable))
```

<a id="sym-1044641"></a>

## FImaginaryBlueprint::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 646 · function

```
void FImaginaryBlueprint::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 646–650

```
648 Объявляет — FString OutputString = FString::Printf(TEXT("FImaginaryBlueprint"));
649 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044642"></a>

## FImaginaryBlueprint::GetBlueprint

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 652 · function

```
UBlueprint * FImaginaryBlueprint::GetBlueprint() const
```

AST · строки 652–655

```
654 Возвращает Cast<UBlueprint>(GetObject(nullptr))
```

<a id="sym-1044643"></a>

## FImaginaryBlueprint::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 657 · function

```
bool FImaginaryBlueprint::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 657–660

```
659 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter || InSearchQueryFilter == ESearchQueryFilter::BlueprintFilter
```

<a id="sym-1044644"></a>

## FImaginaryBlueprint::CanCallFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 662 · function

```
bool FImaginaryBlueprint::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 662–674

```
664 Возвращает InSearchQueryFilter == ESearchQueryFilter::NodesFilter || InSearchQueryFilter == ESearchQueryFilter::PinsFilter || InSearchQueryFilter == ESearchQueryFilter::GraphsFilter || InSearchQueryFilter == ESearchQueryFilter::UberGraphsFilter || InSearchQueryFilter == ESearchQueryFilter::FunctionsFilter || InSearchQueryFilter == ESearchQueryFilter::MacrosFilter || InSearchQueryFilter == ESearchQueryFilter::PropertiesFilter || InSearchQueryFilter == ESearchQueryFilter::VariablesFilter || InSearchQueryFilter == ESearchQueryFilter::ComponentsFilter || FImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-1044645"></a>

## FImaginaryBlueprint::ParseToJson

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 676 · function

```
void FImaginaryBlueprint::ParseToJson(FSearchDataVersionInfo InVersionInfo,const FString & UnparsedStringData)
```

AST · строки 676–679

```
678 Записывает в UnparsedJsonObject значение FFindInBlueprintSearchManager::ConvertJsonStringToObject(InVersionInfo, UnparsedStringData, LookupTable)
```

<a id="sym-1044646"></a>

## FImaginaryBlueprint::TrySpecialHandleJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 681 · function

```
bool FImaginaryBlueprint::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 681–734

```
683 Объявляет — bool bResult = false;
685 Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Properties))
688   Объявляет — TArray<TSharedPtr< FJsonValue > > PropertyList = InJsonValue->AsArray();
689   Перебор — for( TSharedPtr< FJsonValue > PropertyValue : PropertyList )
691     Вызывает ParsedChildData.Add(MakeShareable(new FImaginaryProperty(AsShared(), PropertyValue->AsObject(), &LookupTable)))
693   Записывает в bResult значение true
695 Иначе
695   Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Functions))
697     Вызывает ParseGraph(InJsonValue, FFindInBlueprintSearchTags::FiB_Functions.ToString(), GT_Function)
698     Записывает в bResult значение true
700   Иначе
700     Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Macros))
702       Вызывает ParseGraph(InJsonValue, FFindInBlueprintSearchTags::FiB_Macros.ToString(), GT_Macro)
703       Записывает в bResult значение true
705     Иначе
705       Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_UberGraphs))
707         Вызывает ParseGraph(InJsonValue, FFindInBlueprintSearchTags::FiB_UberGraphs.ToString(), GT_Ubergraph)
708         Записывает в bResult значение true
710       Иначе
710         Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_SubGraphs))
712           Вызывает ParseGraph(InJsonValue, FFindInBlueprintSearchTags::FiB_SubGraphs.ToString(), GT_Ubergraph)
713           Записывает в bResult значение true
715         Иначе
715           Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_ExtensionGraphs))
717             Вызывает ParseGraph(InJsonValue, FFindInBlueprintSearchTags::FiB_ExtensionGraphs.ToString(), GT_Ubergraph)
718             Записывает в bResult значение true
720           Иначе
720             Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Components))
722               Объявляет — TArray<TSharedPtr< FJsonValue > > ComponentList = InJsonValue->AsArray();
723               Объявляет — TSharedPtr< FJsonObject > ComponentsWrapperObject(new FJsonObject);
724               Вызывает ComponentsWrapperObject->SetField(FFindInBlueprintSearchTags::FiB_Components.ToString(), InJsonValue)
725               Вызывает ParsedChildData.Add(MakeShareable(new FCategorySectionHelper(AsShared(), ComponentsWrapperObject, &LookupTable, FFindInBlueprintSearchTags::FiB_Components, /*bIsTagAndValueCategory=*/false, FCategorySectionHelper::FCategorySectionHelperCallback::CreateRaw(this, &FImaginaryBlueprint::ParseComponents))))
726               Записывает в bResult значение true
729 Если (!bResult)
731   Записывает в bResult значение FImaginaryFiBData::TrySpecialHandleJsonValue(InKey, InJsonValue)
733 Возвращает bResult
```

<a id="sym-1044647"></a>

## FImaginaryBlueprint::ParseGraph

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 736 · function

```
void FImaginaryBlueprint::ParseGraph(TSharedPtr<FJsonValue> InJsonValue,FString InCategoryTitle,EGraphType InGraphType)
```

AST · строки 736–743

```
738 Объявляет — TArray<TSharedPtr< FJsonValue > > GraphList = InJsonValue->AsArray();
739 Перебор — for( TSharedPtr< FJsonValue > GraphValue : GraphList )
741   Вызывает ParsedChildData.Add(MakeShareable(new FImaginaryGraph(AsShared(), GraphValue->AsObject(), &LookupTable, InGraphType)))
```

<a id="sym-1044648"></a>

## FImaginaryBlueprint::ParseComponents

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 745 · function

```
void FImaginaryBlueprint::ParseComponents(TSharedPtr<FJsonObject> InJsonObject,TArray<FImaginaryFiBDataSharedPtr> & OutParsedChildData)
```

AST · строки 745–753

```
748 Объявляет — TArray<TSharedPtr< FJsonValue > > ComponentList = InJsonObject->GetArrayField(FFindInBlueprintSearchTags::FiB_Components.ToString());
749 Перебор — for( TSharedPtr< FJsonValue > ComponentValue : ComponentList )
751   Вызывает OutParsedChildData.Add(MakeShareable(new FImaginaryComponent(AsShared(), ComponentValue->AsObject(), &LookupTable)))
```

<a id="sym-1044649"></a>

## FImaginaryGraph::FImaginaryGraph

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 758 · function

```
FImaginaryGraph::FImaginaryGraph(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,EGraphType InGraphType)
```

AST · строки 758–762

```
759 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , GraphType(InGraphType)
761 Пустое тело функции.
```

<a id="sym-1044650"></a>

## FImaginaryGraph::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 764 · function

```
FSearchResult FImaginaryGraph::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 764–774

```
766 Если (InTemplate.IsValid())
768   Возвращает MakeShared<FFindInBlueprintsGraph>(*StaticCastSharedPtr<FFindInBlueprintsGraph>(InTemplate))
770 Иначе
772   Возвращает MakeShared<FFindInBlueprintsGraph>(GraphType)
```

<a id="sym-1044651"></a>

## FImaginaryGraph::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 776 · function

```
void FImaginaryGraph::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 776–780

```
778 Объявляет — FString OutputString = FString::Printf(TEXT("FImaginaryGraph"));
779 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044652"></a>

## FImaginaryGraph::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 782 · function

```
bool FImaginaryGraph::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 782–789

```
784 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter || InSearchQueryFilter == ESearchQueryFilter::GraphsFilter || (GraphType == GT_Ubergraph && InSearchQueryFilter == ESearchQueryFilter::UberGraphsFilter) || (GraphType == GT_Function && InSearchQueryFilter == ESearchQueryFilter::FunctionsFilter) || (GraphType == GT_Macro && InSearchQueryFilter == ESearchQueryFilter::MacrosFilter)
```

<a id="sym-1044653"></a>

## FImaginaryGraph::CanCallFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 791 · function

```
bool FImaginaryGraph::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 791–798

```
793 Возвращает InSearchQueryFilter == ESearchQueryFilter::PinsFilter || InSearchQueryFilter == ESearchQueryFilter::NodesFilter || (GraphType == GT_Function && InSearchQueryFilter == ESearchQueryFilter::PropertiesFilter) || (GraphType == GT_Function && InSearchQueryFilter == ESearchQueryFilter::VariablesFilter) || FImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-1044654"></a>

## FImaginaryGraph::GetSearchabilityStatus

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 800 · function

```
ESearchableValueStatus FImaginaryGraph::GetSearchabilityStatus(FString InKey)
```

AST · строки 800–811

```
803 Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Name, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_NativeName, InKey) )
807   Возвращает ESearchableValueStatus::CoreDisplayItem
810 Возвращает ESearchableValueStatus::Searchable
```

<a id="sym-1044655"></a>

## FImaginaryGraph::TrySpecialHandleJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 813 · function

```
bool FImaginaryGraph::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 813–836

```
815 Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Nodes))
817   Объявляет — TArray< TSharedPtr< FJsonValue > > NodeList = InJsonValue->AsArray();
819   Перебор — for( TSharedPtr< FJsonValue > NodeValue : NodeList )
821     Вызывает ParsedChildData.Add(MakeShareable(new FImaginaryGraphNode(AsShared(), NodeValue->AsObject(), LookupTablePtr)))
823   Возвращает true
825 Иначе
825   Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Properties))
828     Объявляет — TArray<TSharedPtr< FJsonValue > > PropertyList = InJsonValue->AsArray();
829     Перебор — for( TSharedPtr< FJsonValue > PropertyValue : PropertyList )
831       Вызывает ParsedChildData.Add(MakeShareable(new FImaginaryProperty(AsShared(), PropertyValue->AsObject(), LookupTablePtr)))
833     Возвращает true
835 Возвращает false
```

<a id="sym-1044656"></a>

## FImaginaryGraphNode::FImaginaryGraphNode

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 841 · function

```
FImaginaryGraphNode::FImaginaryGraphNode(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 841–844

```
842 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr)
843 Пустое тело функции.
```

<a id="sym-1044657"></a>

## FImaginaryGraphNode::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 846 · function

```
FSearchResult FImaginaryGraphNode::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 846–856

```
848 Если (InTemplate.IsValid())
850   Возвращает MakeShared<FFindInBlueprintsGraphNode>(*StaticCastSharedPtr<FFindInBlueprintsGraphNode>(InTemplate))
852 Иначе
854   Возвращает MakeShared<FFindInBlueprintsGraphNode>()
```

<a id="sym-1044658"></a>

## FImaginaryGraphNode::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 858 · function

```
void FImaginaryGraphNode::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 858–862

```
860 Объявляет — FString OutputString = FString::Printf(TEXT("FImaginaryGraphNode"));
861 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044659"></a>

## FImaginaryGraphNode::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 864 · function

```
bool FImaginaryGraphNode::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 864–867

```
866 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter || InSearchQueryFilter == ESearchQueryFilter::NodesFilter
```

<a id="sym-1044660"></a>

## FImaginaryGraphNode::CanCallFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 869 · function

```
bool FImaginaryGraphNode::CanCallFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 869–873

```
871 Возвращает InSearchQueryFilter == ESearchQueryFilter::PinsFilter || FImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-1044661"></a>

## FImaginaryGraphNode::GetSearchabilityStatus

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 875 · function

```
ESearchableValueStatus FImaginaryGraphNode::GetSearchabilityStatus(FString InKey)
```

AST · строки 875–898

```
878 Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Name, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_NativeName, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Comment, InKey) )
883   Возвращает ESearchableValueStatus::CoreDisplayItem
885 Иначе
885   Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Glyph, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_GlyphStyleSet, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_GlyphColor, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_NodeGuid, InKey) )
891     Возвращает ESearchableValueStatus::NotSearchable
893   Иначе
893     Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_ClassName, InKey))
895       Возвращает ESearchableValueStatus::ExplicitySearchable
897 Возвращает ESearchableValueStatus::Searchable
```

<a id="sym-1044662"></a>

## FImaginaryGraphNode::TrySpecialHandleJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 900 · function

```
bool FImaginaryGraphNode::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 900–919

```
902 Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_Pins))
904   Объявляет — TArray< TSharedPtr< FJsonValue > > PinsList = InJsonValue->AsArray();
906   Перебор — for( TSharedPtr< FJsonValue > Pin : PinsList )
908     Вызывает ParsedChildData.Add(MakeShareable(new FImaginaryPin(AsShared(), Pin->AsObject(), LookupTablePtr, SchemaName)))
910   Возвращает true
912 Иначе
912   Если (!InKey.CompareTo(FFindInBlueprintSearchTags::FiB_SchemaName))
915     Возвращает true
918 Возвращает false
```

<a id="sym-1044663"></a>

## FImaginaryGraphNode::ParseAllChildData_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 921 · function

```
void FImaginaryGraphNode::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 921–940

```
923 Если (UnparsedJsonObject.IsValid())
925   Объявляет — TSharedPtr< FJsonObject > JsonObject = UnparsedJsonObject;
927   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& MapValues : UnparsedJsonObject->Values)
929     Объявляет — FText KeyText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
930     Если (!KeyText.CompareTo(FFindInBlueprintSearchTags::FiB_SchemaName))
932       Объявляет — TSharedPtr< FJsonValue > SchemaNameValue = MapValues.Value;
933       Записывает в SchemaName значение FindInBlueprintsHelpers::AsFText(SchemaNameValue, *LookupTablePtr).ToString()
934       Выходит из ближайшего цикла или switch — break;
938   Вызывает FImaginaryFiBData::ParseAllChildData_Internal(InSearchabilityOverride)
```

<a id="sym-1044664"></a>

## FImaginaryProperty::FImaginaryProperty

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 945 · function

```
FImaginaryProperty::FImaginaryProperty(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 945–949

```
946 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , bIsStructProperty(false)
948 Пустое тело функции.
```

<a id="sym-1044665"></a>

## FImaginaryProperty::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 951 · function

```
bool FImaginaryProperty::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 951–956

```
953 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter || InSearchQueryFilter == ESearchQueryFilter::PropertiesFilter || InSearchQueryFilter == ESearchQueryFilter::VariablesFilter
```

<a id="sym-1044666"></a>

## FImaginaryProperty::ParseAllChildData_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 958 · function

```
void FImaginaryProperty::ParseAllChildData_Internal(ESearchableValueStatus InSearchabilityOverride)
```

AST · строки 958–977

```
965 Перебор — for (auto MapValues : UnparsedJsonObject->Values)
967   Объявляет — FText KeyText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
968   Если (KeyText.EqualTo(FFindInBlueprintSearchTags::FiB_PinCategory))
970     Объявляет — const FText PinCategoryText = FindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Value->AsString()), *LookupTablePtr);
971     Объявляет — static FText PinCategoryStructValue = FText::FromName(UEdGraphSchema_K2::PC_Struct);
972     Записывает в bIsStructProperty значение PinCategoryText.EqualTo(PinCategoryStructValue)
976 Вызывает FImaginaryFiBData::ParseAllChildData_Internal(InSearchabilityOverride)
```

<a id="sym-1044667"></a>

## FImaginaryProperty::ShouldSearchChildKeys

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 979 · function

```
bool FImaginaryProperty::ShouldSearchChildKeys(TSharedPtr<FJsonObject> ChildNode) const
```

AST · строки 979–998

```
985 Если (bIsStructProperty)
992   Возвращает !ChildNode->Values.IsEmpty() && FindInBlueprintsHelpers::AsFText(FCString::Atoi(*ChildNode->Values.Array()[0].Key), *LookupTablePtr).ToString().StartsWith("(")
997 Возвращает true
```

<a id="sym-1044668"></a>

## FImaginaryProperty::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1000 · function

```
FSearchResult FImaginaryProperty::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 1000–1010

```
1002 Если (InTemplate.IsValid())
1004   Возвращает MakeShared<FFindInBlueprintsProperty>(*StaticCastSharedPtr<FFindInBlueprintsProperty>(InTemplate))
1006 Иначе
1008   Возвращает MakeShared<FFindInBlueprintsProperty>()
```

<a id="sym-1044669"></a>

## FImaginaryProperty::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1012 · function

```
void FImaginaryProperty::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 1012–1016

```
1014 Объявляет — FString OutputString = FString::Printf(TEXT("FImaginaryProperty"));
1015 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044670"></a>

## FImaginaryProperty::GetSearchabilityStatus

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1018 · function

```
ESearchableValueStatus FImaginaryProperty::GetSearchabilityStatus(FString InKey)
```

AST · строки 1018–1038

```
1021 Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Name, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_NativeName, InKey) )
1025   Возвращает ESearchableValueStatus::CoreDisplayItem
1027 Иначе
1027   Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_PinCategory, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_PinSubCategory, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_ObjectClass, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsArray, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsReference, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsSCSComponent, InKey) )
1035     Возвращает ESearchableValueStatus::ExplicitySearchableHidden
1037 Возвращает ESearchableValueStatus::Searchable
```

<a id="sym-1044671"></a>

## FImaginaryComponent::FImaginaryComponent

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1043 · function

```
FImaginaryComponent::FImaginaryComponent(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 1043–1046

```
1044 Инициализирует — : FImaginaryProperty(InOuter, InUnparsedJsonObject, InLookupTablePtr)
1045 Пустое тело функции.
```

<a id="sym-1044672"></a>

## FImaginaryComponent::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1048 · function

```
bool FImaginaryComponent::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 1048–1051

```
1050 Возвращает FImaginaryProperty::IsCompatibleWithFilter(InSearchQueryFilter) || InSearchQueryFilter == ESearchQueryFilter::ComponentsFilter
```

<a id="sym-1044673"></a>

## FImaginaryPin::FImaginaryPin

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1056 · function

```
FImaginaryPin::FImaginaryPin(FImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FString InSchemaName)
```

AST · строки 1056–1060

```
1057 Инициализирует — : FImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , SchemaName(InSchemaName)
1059 Пустое тело функции.
```

<a id="sym-1044674"></a>

## FImaginaryPin::IsCompatibleWithFilter

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1062 · function

```
bool FImaginaryPin::IsCompatibleWithFilter(ESearchQueryFilter InSearchQueryFilter) const
```

AST · строки 1062–1065

```
1064 Возвращает InSearchQueryFilter == ESearchQueryFilter::AllFilter || InSearchQueryFilter == ESearchQueryFilter::PinsFilter
```

<a id="sym-1044675"></a>

## FImaginaryPin::CreateSearchResult_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1067 · function

```
FSearchResult FImaginaryPin::CreateSearchResult_Internal(FSearchResult InTemplate) const
```

AST · строки 1067–1077

```
1069 Если (InTemplate.IsValid())
1071   Возвращает MakeShared<FFindInBlueprintsPin>(*StaticCastSharedPtr<FFindInBlueprintsPin>(InTemplate))
1073 Иначе
1075   Возвращает MakeShared<FFindInBlueprintsPin>(SchemaName)
```

<a id="sym-1044676"></a>

## FImaginaryPin::DumpParsedObject_Internal

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1079 · function

```
void FImaginaryPin::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 1079–1083

```
1081 Объявляет — FString OutputString = FString::Printf(TEXT("FImaginaryPin"));
1082 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-1044677"></a>

## FImaginaryPin::GetSearchabilityStatus

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1085 · function

```
ESearchableValueStatus FImaginaryPin::GetSearchabilityStatus(FString InKey)
```

AST · строки 1085–1104

```
1087 Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_Name, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_NativeName, InKey) )
1091   Возвращает ESearchableValueStatus::CoreDisplayItem
1093 Иначе
1093   Если (FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_PinCategory, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_PinSubCategory, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_ObjectClass, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsArray, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsReference, InKey) || FindInBlueprintsHelpers::IsTextEqualToString(FFindInBlueprintSearchTags::FiB_IsSCSComponent, InKey) )
1101     Возвращает ESearchableValueStatus::ExplicitySearchableHidden
1103 Возвращает ESearchableValueStatus::Searchable
```

<a id="sym-1044678"></a>

## FImaginaryPin::TrySpecialHandleJsonValue

Source/Editor/Kismet/Private/ImaginaryBlueprintData.cpp, строка 1106 · function

```
bool FImaginaryPin::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1106–1109

```
1108 Возвращает false
```

<a id="sym-1044679"></a>

## FInstancedStaticMeshSCSEditorCustomization::MakeInstance

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 23 · function

```
TSharedRef<ISCSEditorCustomization> FInstancedStaticMeshSCSEditorCustomization::MakeInstance(TSharedRef<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 23–28

```
25 Объявляет — TSharedRef<FInstancedStaticMeshSCSEditorCustomization> NewCustomization = MakeShareable(new FInstancedStaticMeshSCSEditorCustomization());
26 Записывает в NewCustomization->BlueprintEditorPtr значение InBlueprintEditor
27 Возвращает NewCustomization
```

<a id="sym-1044680"></a>

## FInstancedStaticMeshSCSEditorCustomization::ValidateSelectedInstances

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 30 · function

```
void FInstancedStaticMeshSCSEditorCustomization::ValidateSelectedInstances(UInstancedStaticMeshComponent * InComponent)
```

AST · строки 30–46

```
32 Вызывает check(InComponent)
37 Если (InComponent->SelectedInstances.Num() != InComponent->PerInstanceSMData.Num())
39   Вызывает InComponent->SelectedInstances.Init(false, InComponent->PerInstanceSMData.Num())
40   Если (InComponent->PerInstanceSMData.Num() > 0)
42     Вызывает InComponent->SelectInstance(true, InComponent->PerInstanceSMData.Num() - 1)
43     Вызывает InComponent->MarkRenderStateDirty()
```

<a id="sym-1044681"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleViewportClick

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 48 · function

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleViewportClick(const TSharedRef<FEditorViewportClient> & InViewportClient,class FSceneView & InView,class HHitProxy * InHitProxy,FKey InKey,EInputEvent InEvent,uint32 InHitX,uint32 InHitY)
```

AST · строки 48–74

```
50 Если (InHitProxy != NULL && InHitProxy->IsA(HInstancedStaticMeshInstance::StaticGetType()))
52   Объявляет — HInstancedStaticMeshInstance* InstancedStaticMeshInstanceProxy = static_cast<HInstancedStaticMeshInstance*>(InHitProxy);
54   Объявляет — const bool bIsCtrlKeyDown = InViewportClient->Viewport->KeyState(EKeys::LeftControl) || InViewportClient->Viewport->KeyState(EKeys::RightControl);
55   Объявляет — const bool bIsAltKeyDown = InViewportClient->Viewport->KeyState(EKeys::LeftAlt);
56   Объявляет — const bool bCurrentSelection = InstancedStaticMeshInstanceProxy->Component->IsInstanceSelected(InstancedStaticMeshInstanceProxy->InstanceIndex);
57   Если (!bIsAltKeyDown)
59     Вызывает InstancedStaticMeshInstanceProxy->Component->SelectInstance(false, 0, InstancedStaticMeshInstanceProxy->Component->PerInstanceSMData.Num())
61   Вызывает InstancedStaticMeshInstanceProxy->Component->SelectInstance(bIsAltKeyDown ? !bCurrentSelection : true, InstancedStaticMeshInstanceProxy->InstanceIndex)
62   Вызывает InstancedStaticMeshInstanceProxy->Component->MarkRenderStateDirty()
64   Если (BlueprintEditorPtr.IsValid())
67     Вызывает BlueprintEditorPtr.Pin()->FindAndSelectSubobjectEditorTreeNode(InstancedStaticMeshInstanceProxy->Component, bIsCtrlKeyDown)
70   Возвращает true
73 Возвращает false
```

<a id="sym-1044682"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleViewportDrag

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 76 · function

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleViewportDrag(const USceneComponent * InSceneComponent,USceneComponent * InComponentTemplate,const FVector & InDeltaTranslation,const FRotator & InDeltaRotation,const FVector & InDeltaScale,const FVector & InPivot)
```

AST · строки 76–158

```
78 Вызывает check(InSceneComponent->IsA(UInstancedStaticMeshComponent::StaticClass()))
80 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponentScene = const_cast<UInstancedStaticMeshComponent*>(CastChecked<const UInstancedStaticMeshComponent>(InSceneComponent));
81 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponentTemplate = const_cast<UInstancedStaticMeshComponent*>(CastChecked<const UInstancedStaticMeshComponent>(InComponentTemplate));
84 Объявляет — const FTransform ComponentToWorldTransform = InstancedStaticMeshComponentScene->GetComponentToWorld();
85 Объявляет — const FVector LocalPivot = ComponentToWorldTransform.InverseTransformPosition(InPivot);
88 Вызывает ValidateSelectedInstances(InstancedStaticMeshComponentScene)
90 Объявляет — bool bMovedInstance = false;
91 Вызывает check(InstancedStaticMeshComponentScene->SelectedInstances.Num() == InstancedStaticMeshComponentScene->PerInstanceSMData.Num())
92 Цикл — for(int32 InstanceIndex = 0; InstanceIndex < InstancedStaticMeshComponentScene->SelectedInstances.Num(); InstanceIndex++)
94   Если (InstancedStaticMeshComponentScene->SelectedInstances[InstanceIndex] && InstancedStaticMeshComponentTemplate->PerInstanceSMData.IsValidIndex(InstanceIndex))
96     Объявляет — const FMatrix& MatrixScene = InstancedStaticMeshComponentScene->PerInstanceSMData[InstanceIndex].Transform;
98     Объявляет — FVector Translation = MatrixScene.GetOrigin();
99     Объявляет — FRotator Rotation = MatrixScene.Rotator();
100     Объявляет — FVector Scale = MatrixScene.GetScaleVector();
102     Объявляет — FVector NewTranslation = Translation;
103     Объявляет — FRotator NewRotation = Rotation;
104     Объявляет — FVector NewScale = Scale;
106     Если ( !InDeltaRotation.IsZero() )
108       Записывает в NewRotation значение FRotator( InDeltaRotation.Quaternion() * Rotation.Quaternion() )
110       Обновляет NewTranslation операцией -= с LocalPivot
111       Записывает в NewTranslation значение FRotationMatrix( InDeltaRotation ).TransformPosition( NewTranslation )
112       Обновляет NewTranslation операцией += с LocalPivot
116     Обновляет NewTranslation операцией += с ComponentToWorldTransform.InverseTransformVector(InDeltaTranslation)
118     Если ( !InDeltaScale.IsNearlyZero() )
120       Объявляет — const FScaleMatrix ScaleMatrix( InDeltaScale );
122       Объявляет — FVector DeltaScale3D = ScaleMatrix.TransformPosition( Scale );
123       Записывает в NewScale значение Scale + DeltaScale3D
125       Обновляет NewTranslation операцией -= с LocalPivot
126       Обновляет NewTranslation операцией += с ScaleMatrix.TransformPosition( NewTranslation )
127       Обновляет NewTranslation операцией += с LocalPivot
130     Объявляет — FMatrix& DefaultValue = InstancedStaticMeshComponentTemplate->PerInstanceSMData[InstanceIndex].Transform;
131     Объявляет — const FTransform NewTransform(NewRotation, NewTranslation, NewScale);
132     Вызывает InstancedStaticMeshComponentScene->UpdateInstanceTransform(InstanceIndex, NewTransform)
135     Объявляет — TArray<UObject*> ArchetypeInstances;
136     Вызывает InstancedStaticMeshComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
137     Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
139       Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = CastChecked<UInstancedStaticMeshComponent>(ArchetypeInstance);
140       Если (InstancedStaticMeshComponent->PerInstanceSMData.IsValidIndex(InstanceIndex))
142         Если (InstancedStaticMeshComponent->PerInstanceSMData[InstanceIndex].Transform.Equals(DefaultValue))
144           Вызывает InstancedStaticMeshComponent->UpdateInstanceTransform(InstanceIndex, NewTransform, false, true, true)
150     Вызывает InstancedStaticMeshComponentTemplate->Modify()
151     Записывает в DefaultValue значение InstancedStaticMeshComponentScene->PerInstanceSMData[InstanceIndex].Transform
153     Записывает в bMovedInstance значение true
157 Возвращает bMovedInstance
```

<a id="sym-1044683"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetLocation

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 160 · function

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetLocation(const USceneComponent * InSceneComponent,FVector & OutWidgetLocation)
```

AST · строки 160–186

```
163 Объявляет — float SelectedInstanceCount = 0.0f;
164 Объявляет — FVector AverageLocation = FVector::ZeroVector;
165 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = const_cast<UInstancedStaticMeshComponent*>(CastChecked<UInstancedStaticMeshComponent>(InSceneComponent));
168 Вызывает ValidateSelectedInstances(InstancedStaticMeshComponent)
170 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstancedStaticMeshComponent->SelectedInstances.Num(); InstanceIndex++)
172   Если (InstancedStaticMeshComponent->SelectedInstances[InstanceIndex])
174     Обновляет AverageLocation операцией += с InstancedStaticMeshComponent->GetComponentToWorld().TransformPosition(InstancedStaticMeshComponent->PerInstanceSMData[InstanceIndex].Transform.GetOrigin())
175     Обновляет SelectedInstanceCount операцией += с 1.0f
179 Если (SelectedInstanceCount > 0.0f)
181   Записывает в OutWidgetLocation значение AverageLocation / SelectedInstanceCount
182   Возвращает true
185 Возвращает false
```

<a id="sym-1044684"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetTransform

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.cpp, строка 188 · function

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetTransform(const USceneComponent * InSceneComponent,FMatrix & OutWidgetTransform)
```

AST · строки 188–207

```
191 Объявляет — bool bInstanceSelected = false;
192 Объявляет — const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = CastChecked<UInstancedStaticMeshComponent>(InSceneComponent);
195 Вызывает ValidateSelectedInstances(const_cast<UInstancedStaticMeshComponent*>(InstancedStaticMeshComponent))
197 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstancedStaticMeshComponent->SelectedInstances.Num(); InstanceIndex++)
199   Если (InstancedStaticMeshComponent->SelectedInstances[InstanceIndex])
201     Записывает в OutWidgetTransform значение FRotationMatrix(InstancedStaticMeshComponent->PerInstanceSMData[InstanceIndex].Transform.Rotator())
202     Возвращает true
206 Возвращает false
```

<a id="sym-1044685"></a>

## FInstancedStaticMeshSCSEditorCustomization::MakeInstance

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 19 · prototype

```
TSharedRef<ISCSEditorCustomization> FInstancedStaticMeshSCSEditorCustomization::MakeInstance(TSharedRef<class IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044679)

<a id="sym-1044686"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleViewportClick

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 23 · prototype

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleViewportClick(const TSharedRef<FEditorViewportClient> & InViewportClient,class FSceneView & InView,class HHitProxy * InHitProxy,FKey InKey,EInputEvent InEvent,uint32 InHitX,uint32 InHitY)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044681)

Комментарий исходника

```
ISCSEditorCustomization interface
```

<a id="sym-1044687"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleViewportDrag

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 24 · prototype

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleViewportDrag(const USceneComponent * InComponentScene,class USceneComponent * InComponentTemplate,const FVector & InDeltaTranslation,const FRotator & InDeltaRotation,const FVector & InDeltaScale,const FVector & InPivot)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044682)

<a id="sym-1044688"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetLocation

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 25 · prototype

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetLocation(const USceneComponent * InSceneComponent,FVector & OutWidgetLocation)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044683)

<a id="sym-1044689"></a>

## FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetTransform

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 26 · prototype

```
bool FInstancedStaticMeshSCSEditorCustomization::HandleGetWidgetTransform(const USceneComponent * InSceneComponent,FMatrix & OutWidgetTransform)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044684)

<a id="sym-1044690"></a>

## FInstancedStaticMeshSCSEditorCustomization::ValidateSelectedInstances

Source/Editor/Kismet/Private/InstancedStaticMeshSCSEditorCustomization.h, строка 30 · prototype

```
void FInstancedStaticMeshSCSEditorCustomization::ValidateSelectedInstances(class UInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044680)

Комментарий исходника

```
Ensure that selection bits are in sync w/ the number of instances
```

<a id="sym-1044691"></a>

## FMyBlueprintItemDragDropAction::FMyBlueprintItemDragDropAction

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 18 · function

```
FMyBlueprintItemDragDropAction::FMyBlueprintItemDragDropAction()
```

AST · строки 18–22

```
19 Инициализирует — : bControlDrag(false) , bAltDrag(false)
21 Пустое тело функции.
```

<a id="sym-1044692"></a>

## FMyBlueprintItemDragDropAction::DroppedOnAction

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 24 · function

```
FReply FMyBlueprintItemDragDropAction::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

AST · строки 24–36

```
26 Если (SourceAction.IsValid() && (SourceAction->GetTypeId() == Action->GetTypeId()))
28   Если (SourceAction->GetPersistentItemDefiningObject() == Action->GetPersistentItemDefiningObject())
30     Вызывает SourceAction->ReorderToBeforeAction(Action)
31     Возвращает FReply::Handled()
35 Возвращает FReply::Unhandled()
```

<a id="sym-1044693"></a>

## FMyBlueprintItemDragDropAction::DroppedOnCategory

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 38 · function

```
FReply FMyBlueprintItemDragDropAction::DroppedOnCategory(FText Category)
```

AST · строки 38–45

```
40 Если (SourceAction.IsValid())
42   Вызывает SourceAction->MovePersistentItemToCategory(Category)
44 Возвращает FReply::Handled()
```

<a id="sym-1044694"></a>

## FMyBlueprintItemDragDropAction::HoverTargetChanged

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 47 · function

```
void FMyBlueprintItemDragDropAction::HoverTargetChanged()
```

AST · строки 47–119

```
49 Если (SourceAction.IsValid())
51   Если (!HoveredCategoryName.IsEmpty())
53     Объявляет — const bool bIsNative = !SourceAction->GetPersistentItemDefiningObject().IsPotentiallyEditable();
55     Объявляет — FFormatNamedArguments Args;
56     Вызывает Args.Add(TEXT("DisplayName"), SourceAction->GetMenuDescription())
57     Вызывает Args.Add(TEXT("HoveredCategoryName"), HoveredCategoryName)
59     Если (bIsNative)
61       Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ChangingCatagoryNotEditable", "Cannot change category for '{DisplayName}' because it is declared in C++"), Args))
63     Иначе
63       Если (HoveredCategoryName.EqualTo(SourceAction->GetCategory()))
65         Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ChangingCatagoryAlreadyIn", "'{DisplayName}' is already in category '{HoveredCategoryName}'"), Args))
67       Иначе
69         Вызывает SetFeedbackMessageOK(FText::Format(LOCTEXT("ChangingCatagoryOk", "Move '{DisplayName}' to category '{HoveredCategoryName}'"), Args))
71     Завершает вызов без значения
73   Иначе
73     Если (HoveredAction.IsValid())
75       Объявляет — TSharedPtr<FEdGraphSchemaAction> HoveredActionPtr = HoveredAction.Pin();
76       Объявляет — FFormatNamedArguments Args;
77       Вызывает Args.Add(TEXT("DraggedDisplayName"), SourceAction->GetMenuDescription())
78       Вызывает Args.Add(TEXT("DropTargetDisplayName"), HoveredActionPtr->GetMenuDescription())
80       Если (HoveredActionPtr->GetTypeId() == SourceAction->GetTypeId())
82         Если (SourceAction->GetPersistentItemDefiningObject() == HoveredActionPtr->GetPersistentItemDefiningObject())
84           Объявляет — const int32 MovingItemIndex = SourceAction->GetReorderIndexInContainer();
85           Объявляет — const int32 TargetVarIndex = HoveredActionPtr->GetReorderIndexInContainer();
87           Если (MovingItemIndex == INDEX_NONE)
89             Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderNonOrderedItem", "Cannot reorder '{DraggedDisplayName}'."), Args))
91           Иначе
91             Если (TargetVarIndex == INDEX_NONE)
93               Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderOntoNonOrderedItem", "Cannot reorder '{DraggedDisplayName}' before '{DropTargetDisplayName}'."), Args))
95             Иначе
95               Если (HoveredActionPtr == SourceAction)
97                 Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderOntoSameItem", "Cannot reorder '{DraggedDisplayName}' before itself."), Args))
99               Иначе
101                 Вызывает SetFeedbackMessageOK(FText::Format(LOCTEXT("ReorderActionOK", "Reorder '{DraggedDisplayName}' before '{DropTargetDisplayName}'"), Args))
104         Иначе
106           Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderActionDifferentScope", "Cannot reorder '{DraggedDisplayName}' into a different scope."), Args))
109       Иначе
111         Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("ReorderActionDifferentAction", "Cannot reorder '{DraggedDisplayName}' into a different section."), Args))
114       Завершает вызов без значения
118 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

<a id="sym-1044695"></a>

## FMyBlueprintItemDragDropAction::SetFeedbackMessageError

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 121 · function

```
void FMyBlueprintItemDragDropAction::SetFeedbackMessageError(const FText & Message)
```

AST · строки 121–125

```
123 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
124 Вызывает SetSimpleFeedbackMessage(StatusSymbol, FLinearColor::White, Message)
```

<a id="sym-1044696"></a>

## FMyBlueprintItemDragDropAction::SetFeedbackMessageOK

Source/Editor/Kismet/Private/MyBlueprintItemDragDropAction.cpp, строка 127 · function

```
void FMyBlueprintItemDragDropAction::SetFeedbackMessageOK(const FText & Message)
```

AST · строки 127–131

```
129 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
130 Вызывает SetSimpleFeedbackMessage(StatusSymbol, FLinearColor::White, Message)
```

<a id="sym-1044697"></a>

## UE::Private::GetNativeClass

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 18 · prototype

```
const UClass * UE::Private::GetNativeClass(const UFunction * ForFunction)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044701)

<a id="sym-1044698"></a>

## UE::Private::GetNativeClass

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 19 · prototype

```
const UClass * UE::Private::GetNativeClass(const UClass * ForClass)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044702)

<a id="sym-1044699"></a>

## UE::Private::InvalidateCache

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 20 · prototype

```
void UE::Private::InvalidateCache(bool bIsAsyncCompile)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044703)

<a id="sym-1044700"></a>

## UE::Private::InvalidateCache

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 21 · prototype

```
void UE::Private::InvalidateCache()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044704)

<a id="sym-1044701"></a>

## UE::Private::GetNativeClass

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 27 · function

```
const UClass * UE::Private::GetNativeClass(const UFunction * ForFunction)
```

Границы Ctags · строки 27–37

```
29 Объявляет — const UClass* NativeClass = GetNativeClass(ForFunction->GetOwnerClass());
30 Если (NativeClass)
32   Возвращает NativeClass
35 Вызывает ensureMsgf(false, TEXT("Found no native base class for function - cannot validate native constraints: %s"), *ForFunction->GetPathName())
36 Возвращает nullptr
```

<a id="sym-1044702"></a>

## UE::Private::GetNativeClass

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 39 · function

```
const UClass * UE::Private::GetNativeClass(const UClass * ForClass)
```

Границы Ctags · строки 39–42

```
41 Возвращает FBlueprintEditorUtils::FindFirstNativeClass(const_cast<UClass*>(ForClass))
```

<a id="sym-1044703"></a>

## UE::Private::InvalidateCache

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 44 · function

```
void UE::Private::InvalidateCache(bool bIsAsyncCompile)
```

Передаёт управление InvalidateCache без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 44–47

```
46 Вызывает InvalidateCache()
```

<a id="sym-1044704"></a>

## UE::Private::InvalidateCache

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 49 · function

```
void UE::Private::InvalidateCache()
```

Границы Ctags · строки 49–53

```
51 Объявляет — FScopeLock WriteLock(&DescriptorCacheLock);
52 Вызывает DescriptorCache.Reset()
```

<a id="sym-1044705"></a>

## UE::ProjectUtilities::FindModuleDescriptorHostType

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 58 · function

```
const EHostType::Type UE::ProjectUtilities::FindModuleDescriptorHostType(const UPackage * ForNativePackage)
```

AST · строки 58–156

```
60 Если (!ForNativePackage)
62   Возвращает EHostType::Max
67 Объявляет — FString FunctionPackageName = ForNativePackage->GetName();
68 Если (!FunctionPackageName.StartsWith(TEXT("/Script/")))
70   Возвращает EHostType::Max
73 Записывает в FunctionPackageName значение FunctionPackageName.RightChop(8)
74 Если (FunctionPackageName == TEXT("Engine"))
76   Возвращает EHostType::Max
79 Объявляет — const IProjectManager& ProjectManager = IProjectManager::Get();
80 Объявляет — const FProjectDescriptor* PD = ProjectManager.GetCurrentProject();
81 Если (!PD)
83   Возвращает EHostType::Max
86 Объявляет — const FName FunctionPackageFName(FunctionPackageName.Len(), *FunctionPackageName);
87 Объявляет — const auto AddToCache = [](FName Name, EHostType::Type HostType) { // must be a write lock: FScopeLock WriteLock(&UE::Private::DescriptorCacheLock); static bool bCheckedForHotReloadOrLiveCoding = false; if(!bCheckedForHotReloadOrLiveCoding) { bCheckedForHotReloadOrLiveCoding = true; // Register the hot-reload callback - invalidating our cache when a module is compiled: if(IHotReloadModule::IsAvailable()) { IHotReloadModule::Get().OnModuleCompilerStarted().AddStatic( &UE::Private::InvalidateCache ); } #if WITH_LIVE_CODING if (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME)) { LiveCoding->GetOnPatchCompleteDelegate().AddStatic(&UE::Private::InvalidateCache); } #endif } UE::Private::DescriptorCache.Add(Name, HostType); };
110 Объявляет — const auto FindFromCache = [](FName Name) -> TOptional<EHostType::Type> { // could be a read lock: FScopeLock FindLock(&UE::Private::DescriptorCacheLock); const EHostType::Type* Result = UE::Private::DescriptorCache.Find(Name); return Result ? *Result : TOptional<EHostType::Type>(); };
117 Объявляет — TOptional<EHostType::Type> CachedDescriptor = FindFromCache(FunctionPackageFName);
118 Если (CachedDescriptor)
120   Возвращает *CachedDescriptor
123 Объявляет — const FModuleDescriptor* OwningMD = nullptr;
125 Перебор — for (const FModuleDescriptor& MD : PD->Modules)
127   Если (MD.Name == FunctionPackageFName)
129     Вызывает AddToCache(FunctionPackageFName, MD.Type)
130     Возвращает MD.Type
136 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
137 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
139   Если (Plugin->IsHidden())
141     Переходит к следующей итерации — continue;
144   Перебор — for (const FModuleDescriptor& MD : Plugin->GetDescriptor().Modules)
146     Если (MD.Name == FunctionPackageFName)
148       Вызывает AddToCache(FunctionPackageFName, MD.Type)
149       Возвращает MD.Type
154 Вызывает AddToCache(FunctionPackageFName, EHostType::Max)
155 Возвращает EHostType::Max
```

<a id="sym-1044706"></a>

## UE::ProjectUtilities::FindModuleDescriptorHostType::__anon470758b70102

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 88 · function

```
UE::ProjectUtilities::FindModuleDescriptorHostType::__anon470758b70102(FName Name, EHostType::Type HostType)
```

Лямбда AST · строки 88–109

```
87 Захват лямбды — []
90 Объявляет — FScopeLock WriteLock(&UE::Private::DescriptorCacheLock);
91 Объявляет — static bool bCheckedForHotReloadOrLiveCoding = false;
92 Если (!bCheckedForHotReloadOrLiveCoding)
94   Записывает в bCheckedForHotReloadOrLiveCoding значение true
96   Если (IHotReloadModule::IsAvailable())
98     Вызывает IHotReloadModule::Get().OnModuleCompilerStarted().AddStatic( &UE::Private::InvalidateCache )
101   Ветка препроцессора — #if WITH_LIVE_CODING
102     Если (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
104       Вызывает LiveCoding->GetOnPatchCompleteDelegate().AddStatic(&UE::Private::InvalidateCache)
108 Вызывает UE::Private::DescriptorCache.Add(Name, HostType)
```

<a id="sym-1044707"></a>

## UE::ProjectUtilities::FindModuleDescriptorHostType::__anon470758b70202

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 111 · function

```
TOptional<EHostType::Type> UE::ProjectUtilities::FindModuleDescriptorHostType::__anon470758b70202(FName Name)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
113 Объявляет — FScopeLock FindLock(&UE::Private::DescriptorCacheLock);
114 Объявляет — const EHostType::Type* Result = UE::Private::DescriptorCache.Find(Name);
115 Возвращает Result ? *Result : TOptional<EHostType::Type>()
```

<a id="sym-1044708"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCallee

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 158 · function

```
FBuildTargetSet UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCallee(const UClass * Caller,const UFunction * Callee)
```

AST · строки 158–187

```
160 Объявляет — using namespace UE::Private;
161 Вызывает check(Caller && Callee)
162 Если (Caller == Callee->GetOwnerClass())
164   Возвращает FBuildTargetSet()
167 Объявляет — const UClass* NativeCaller = GetNativeClass(Caller);
168 Объявляет — const UClass* NativeCallee = GetNativeClass(Callee);
171 Объявляет — const UPackage* CallerNativePackage = NativeCaller->GetPackage();
172 Объявляет — const UPackage* CalleeNativePackage = NativeCallee->GetPackage();
173 Если (CallerNativePackage == CalleeNativePackage)
175   Возвращает FBuildTargetSet()
178 Объявляет — FBuildTargetSet CallerSet;
179 Записывает в CallerSet.BuildTargetFlags значение GetSupportedTargetsForNativeClass(NativeCaller)
180 Объявляет — FBuildTargetSet CalleeSet;
181 Записывает в CalleeSet.BuildTargetFlags значение GetSupportedTargetsForNativeClass(NativeCallee)
183 Объявляет — FBuildTargetSet Result;
184 Записывает в Result.BuildTargetFlags значение GetCallerTargetsUnsupportedByCalleeImpl(CallerSet.BuildTargetFlags, CalleeSet.BuildTargetFlags)
186 Возвращает Result
```

<a id="sym-1044709"></a>

## UE::ProjectUtilities::FBuildTargetSet::LexToString

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 189 · function

```
FString UE::ProjectUtilities::FBuildTargetSet::LexToString() const
```

Возвращает результат LexToStringImpl с аргументами BuildTargetFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает LexToStringImpl(BuildTargetFlags)
```

<a id="sym-1044710"></a>

## UE::ProjectUtilities::FBuildTargetSet::LexToStringImpl

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 194 · function

```
FString UE::ProjectUtilities::FBuildTargetSet::LexToStringImpl(EBuildTargetFlags Flags)
```

AST · строки 194–216

```
196 Объявляет — FString Result;
197 Объявляет — const TCHAR* Seperator = TEXT("");
198 Если ((Flags & EBuildTargetFlags::Server) != EBuildTargetFlags::None)
200   Обновляет Result операцией += с TEXT("Server")
201   Записывает в Seperator значение TEXT("|")
203 Если ((Flags & EBuildTargetFlags::Client) != EBuildTargetFlags::None)
205   Обновляет Result операцией += с Seperator
206   Обновляет Result операцией += с TEXT("Client")
207   Записывает в Seperator значение TEXT("|")
209 Если ((Flags & EBuildTargetFlags::Editor) != EBuildTargetFlags::None)
211   Обновляет Result операцией += с Seperator
212   Обновляет Result операцией += с TEXT("Editor")
213   Записывает в Seperator значение TEXT("|")
215 Возвращает Result
```

<a id="sym-1044711"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetSupportedTargetsForNativeClass

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 218 · function

```
FBuildTargetSet::EBuildTargetFlags UE::ProjectUtilities::FBuildTargetSet::GetSupportedTargetsForNativeClass(const UClass * NativeBase)
```

AST · строки 218–282

```
220 Вызывает check(NativeBase)
221 Объявляет — const EBuildTargetFlags ALL = EBuildTargetFlags::Server | EBuildTargetFlags::Client | EBuildTargetFlags::Editor;
224 Объявляет — using namespace UE::Private;
225 Объявляет — const UPackage* Package = NativeBase->GetPackage();
226 Объявляет — const EHostType::Type ModuleHostType = UE::ProjectUtilities::FindModuleDescriptorHostType(Package);
227 Объявляет — EBuildTargetFlags SupportedTargets = ALL;
228 Если (ModuleHostType != EHostType::Max)
230   Выбор ветви — switch (ModuleHostType)
232     Ветка EHostType::Runtime
233     Ветка EHostType::RuntimeNoCommandlet
234     Ветка EHostType::RuntimeAndProgram
235     Ветка EHostType::CookedOnly
236       Выходит из ближайшего цикла или switch — break;
237     Ветка EHostType::UncookedOnly
238     Ветка EHostType::Developer
239     Ветка EHostType::DeveloperTool
240     Ветка EHostType::Editor
241     Ветка EHostType::EditorNoCommandlet
242     Ветка EHostType::EditorAndProgram
243     Ветка EHostType::Program
244       Записывает в SupportedTargets значение EBuildTargetFlags::Editor
245       Выходит из ближайшего цикла или switch — break;
246     Ветка EHostType::ServerOnly
248       Записывает в SupportedTargets значение EBuildTargetFlags::Server | EBuildTargetFlags::Editor
250       Выходит из ближайшего цикла или switch — break;
251     Ветка EHostType::ClientOnly
252     Ветка EHostType::ClientOnlyNoCommandlet
254       Записывает в SupportedTargets значение EBuildTargetFlags::Client | EBuildTargetFlags::Editor
256       Выходит из ближайшего цикла или switch — break;
257     Ветка default
258       Вызывает ensureMsgf(false, TEXT("Encountered unexpected module type: %d in module %s"), ModuleHostType, Package ? *Package->GetName() : TEXT("nullpackage"))
259       Выходит из ближайшего цикла или switch — break;
264 Если (IsEditorOnlyObject(NativeBase))
266   Записывает в SupportedTargets значение EBuildTargetFlags::Editor
270 Если (!NativeBase->NeedsLoadForServer() || !NativeBase->GetDefaultObject()->NeedsLoadForServer())
273   Обновляет SupportedTargets операцией &= с ~EBuildTargetFlags::Server
276 Если (!NativeBase->NeedsLoadForClient()|| !NativeBase->GetDefaultObject()->NeedsLoadForClient())
279   Обновляет SupportedTargets операцией &= с ~EBuildTargetFlags::Client
281 Возвращает SupportedTargets
```

<a id="sym-1044712"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCalleeImpl

Source/Editor/Kismet/Private/ProjectUtilities/BuildTargetSet.cpp, строка 284 · function

```
FBuildTargetSet::EBuildTargetFlags UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCalleeImpl(FBuildTargetSet::EBuildTargetFlags CallerTargets,FBuildTargetSet::EBuildTargetFlags CalleeTargets)
```

AST · строки 284–292

```
286 Объявляет — using namespace UE::Private;
290 Объявляет — EBuildTargetFlags Differences = CallerTargets ^ CalleeTargets;
291 Возвращает (Differences & ~CalleeTargets)
```

<a id="sym-1044713"></a>

## FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 22 · function

```
FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper(const FMemberReference & Source,const FMemberReference & Replacement,UBlueprint * InBlueprint)
```

AST · строки 22–27

```
23 Инициализирует — : SourceReference(Source) , ReplacementReference(Replacement) , Blueprint(InBlueprint)
26 Пустое тело функции.
```

<a id="sym-1044714"></a>

## FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 29 · function

```
FReplaceNodeReferencesHelper::FReplaceNodeReferencesHelper(FMemberReference && Source,FMemberReference && Replacement,UBlueprint * InBlueprint)
```

AST · строки 29–34

```
30 Инициализирует — : SourceReference(MoveTemp(Source)) , ReplacementReference(MoveTemp(Replacement)) , Blueprint(InBlueprint)
33 Пустое тело функции.
```

<a id="sym-1044715"></a>

## FReplaceNodeReferencesHelper::~FReplaceNodeReferencesHelper

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 36 · function

```
FReplaceNodeReferencesHelper::~FReplaceNodeReferencesHelper()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1044716"></a>

## FReplaceNodeReferencesHelper::BeginFindAndReplace

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 40 · function

```
void FReplaceNodeReferencesHelper::BeginFindAndReplace(const FSimpleDelegate & InOnCompleted)
```

AST · строки 40–50

```
42 Записывает в bCompleted значение false
43 Записывает в OnCompleted значение InOnCompleted
44 Объявляет — FFindInBlueprintCachingOptions CachingOptions;
45 Записывает в CachingOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
46 Вызывает CachingOptions.OnFinished.BindRaw(this, &FReplaceNodeReferencesHelper::OnSubmitSearchQuery)
47 Вызывает FFindInBlueprintSearchManager::Get().CacheAllAssets(nullptr, CachingOptions)
48 Записывает в SlowTask значение MakeUnique<FScopedSlowTask>(3.f, LOCTEXT("Caching", "Caching Blueprints..."))
49 Вызывает SlowTask->MakeDialog()
```

<a id="sym-1044717"></a>

## FReplaceNodeReferencesHelper::ReplaceReferences

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 52 · function

```
void FReplaceNodeReferencesHelper::ReplaceReferences(TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

Передаёт управление ReplaceReferences с аргументами SourceReference, ReplacementReference, Blueprint, InRawDataList. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ReplaceReferences(SourceReference, ReplacementReference, Blueprint, InRawDataList)
```

<a id="sym-1044718"></a>

## FReplaceNodeReferencesHelper::ReplaceReferences

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 57 · function

```
void FReplaceNodeReferencesHelper::ReplaceReferences(const FMemberReference & InSource,const FMemberReference & InReplacement,UBlueprint * InBlueprint,TArray<FImaginaryFiBDataSharedPtr> & InRawDataList)
```

AST · строки 57–79

```
59 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("ReplaceRefs", "Replace References with {0}"), FText::FromName(InReplacement.GetMemberName())));
60 Объявляет — TArray< UBlueprint* > BlueprintsModified;
61 Перебор — for (FImaginaryFiBDataSharedPtr ImaginaryData : InRawDataList)
63   Объявляет — UBlueprint* Blueprint = ImaginaryData->GetBlueprint();
64   Вызывает BlueprintsModified.AddUnique(Blueprint)
65   Объявляет — UK2Node* Node = Cast<UK2Node>(ImaginaryData->GetObject(Blueprint));
66   Если (ensure(Node))
68     Вызывает Node->Modify()
69     Вызывает Node->ReplaceReferences(InBlueprint, Blueprint, InSource, InReplacement)
70     Вызывает Node->ReconstructNode()
74 Перебор — for (UBlueprint* ModifiedBlueprint : BlueprintsModified)
76   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(ModifiedBlueprint)
77   Вызывает FFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(ModifiedBlueprint)
```

<a id="sym-1044719"></a>

## FReplaceNodeReferencesHelper::SetTransaction

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 81 · function

```
const void FReplaceNodeReferencesHelper::SetTransaction(TSharedPtr<FScopedTransaction> InTransaction)
```

Выполняет присваивание Transaction из InTransaction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Transaction значение InTransaction
```

<a id="sym-1044720"></a>

## FReplaceNodeReferencesHelper::IsTickable

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 86 · function

```
bool FReplaceNodeReferencesHelper::IsTickable() const
```

Возвращает результат SlowTask.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает SlowTask.IsValid()
```

<a id="sym-1044721"></a>

## FReplaceNodeReferencesHelper::Tick

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 91 · function

```
void FReplaceNodeReferencesHelper::Tick(float DeltaSeconds)
```

AST · строки 91–101

```
93 Если (StreamSearch.IsValid())
95   Вызывает UpdateSearchQuery()
97 Иначе
99   Записывает в SlowTask->CompletedWork значение FFindInBlueprintSearchManager::Get().GetCacheProgress()
```

<a id="sym-1044722"></a>

## FReplaceNodeReferencesHelper::GetStatId

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 103 · function

```
TStatId FReplaceNodeReferencesHelper::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TStatId()
```

<a id="sym-1044723"></a>

## FReplaceNodeReferencesHelper::OnSubmitSearchQuery

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 108 · function

```
void FReplaceNodeReferencesHelper::OnSubmitSearchQuery()
```

AST · строки 108–118

```
110 Записывает в SlowTask->FrameMessage значение LOCTEXT("Searching", "Searching Blueprints...")
111 Объявляет — FString SearchTerm = SourceReference.GetReferenceSearchString(SourceReference.GetMemberParentClass());
113 Объявляет — FStreamSearchOptions SearchOptions;
114 Записывает в SearchOptions.ImaginaryDataFilter значение ESearchQueryFilter::NodesFilter
115 Записывает в SearchOptions.MinimiumVersionRequirement значение EFiBVersion::FIB_VER_VARIABLE_REFERENCE
117 Записывает в StreamSearch значение MakeShared<FStreamSearch>(SearchTerm, SearchOptions)
```

<a id="sym-1044724"></a>

## FReplaceNodeReferencesHelper::UpdateSearchQuery

Source/Editor/Kismet/Private/ReplaceNodeReferencesHelper.cpp, строка 120 · function

```
void FReplaceNodeReferencesHelper::UpdateSearchQuery()
```

AST · строки 120–140

```
122 Если (!StreamSearch->IsComplete())
124   Записывает в SlowTask->CompletedWork значение 1.f + FFindInBlueprintSearchManager::Get().GetPercentComplete(StreamSearch.Get())
126 Иначе
128   Объявляет — TArray<FImaginaryFiBDataSharedPtr> ImaginaryData;
129   Вызывает StreamSearch->GetFilteredImaginaryResults(ImaginaryData)
130   Вызывает ReplaceReferences(ImaginaryData)
132   Вызывает StreamSearch->EnsureCompletion()
135   Вызывает SlowTask.Reset()
137   Вызывает OnCompleted.ExecuteIfBound()
138   Записывает в bCompleted значение true
```

<a id="sym-1044725"></a>

## __anon72fc9c8a0111::LowerCamelCase

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 11 · function

```
FString __anon72fc9c8a0111::LowerCamelCase(const FString & In)
```

AST · строки 11–19

```
13 Объявляет — FString Result = In;
14 Если (!Result.IsEmpty())
16   Записывает в Result[0] значение tolower(Result[0])
18 Возвращает Result
```

<a id="sym-1044726"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 21 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(FReviewTopic * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 21–33

```
23 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
25   Если (Value->IsNull())
27     Возвращает false
29   Записывает в *OutVal значение FReviewTopic::FromString(Value->AsString())
30   Возвращает true
32 Возвращает false
```

<a id="sym-1044727"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 35 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const FReviewTopic & Val,const FString & Key)
```

AST · строки 35–38

```
37 Вызывает JsonObject->SetStringField(Key, Val.ToString())
```

<a id="sym-1044728"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 40 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(int32 * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 40–52

```
42 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
44   Если (Value->IsNull())
46     Возвращает false
48   Записывает в *OutVal значение (int32)Value->AsNumber()
49   Возвращает true
51 Возвращает false
```

<a id="sym-1044729"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 54 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const int32 & Val,const FString & Key)
```

Передаёт управление JsonObject->SetNumberField с аргументами Key, Val. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает JsonObject->SetNumberField(Key, Val)
```

<a id="sym-1044730"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 59 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(FString * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 59–71

```
61 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
63   Если (Value->IsNull())
65     Возвращает false
67   Записывает в *OutVal значение Value->AsString()
68   Возвращает true
70 Возвращает false
```

<a id="sym-1044731"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 73 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const FString & Val,const FString & Key)
```

Передаёт управление JsonObject->SetStringField с аргументами Key, Val. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает JsonObject->SetStringField(Key, Val)
```

<a id="sym-1044732"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 78 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(FReviewCommentContext * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 78–96

```
80 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
82   Если (Value->IsNull())
84     Возвращает false
87   Если (Value->Type == EJson::Array)
89     Вызывает checkSlow(Value->AsArray().IsEmpty())
90     Возвращает false
92   Записывает в *OutVal значение FReviewCommentContext::FromJson(Value->AsObject())
93   Возвращает true
95 Возвращает false
```

<a id="sym-1044733"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 98 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const FReviewCommentContext & Val,const FString & Key)
```

AST · строки 98–101

```
100 Вызывает JsonObject->SetObjectField(Key, Val.ToJsonObject())
```

<a id="sym-1044734"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 103 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(TSet<FString> * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 103–118

```
105 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
107   Если (Value->IsNull())
109     Возвращает false
111   Перебор — for (const TSharedPtr<FJsonValue>& Item : Value->AsArray())
113     Вызывает OutVal->Add(Item->AsString())
115   Возвращает true
117 Возвращает false
```

<a id="sym-1044735"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 120 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const TSet<FString> & Val,const FString & Key)
```

AST · строки 120–128

```
122 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
123 Перебор — for (const FString& Element : Val)
125   Вызывает Array.Add(MakeShared<FJsonValueString>(Element))
127 Вызывает JsonObject->SetArrayField(Key, Array)
```

<a id="sym-1044736"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 130 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(TArray<FString> * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 130–145

```
132 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
134   Если (Value->IsNull())
136     Возвращает false
138   Перебор — for (const TSharedPtr<FJsonValue>& Item : Value->AsArray())
140     Вызывает OutVal->Add(Item->AsString())
142   Возвращает true
144 Возвращает false
```

<a id="sym-1044737"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 147 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const TArray<FString> & Val,const FString & Key)
```

AST · строки 147–155

```
149 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
150 Перебор — for (const FString& Element : Val)
152   Вызывает Array.Add(MakeShared<FJsonValueString>(Element))
154 Вызывает JsonObject->SetArrayField(Key, Array)
```

<a id="sym-1044738"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 157 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(EReviewCommentTaskState * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 157–169

```
159 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
161   Если (Value->IsNull())
163     Возвращает false
165   Записывает в *OutVal значение (EReviewCommentTaskState)StaticEnum<EReviewCommentTaskState>()->GetValueByNameString(Value->AsString())
166   Возвращает true
168 Возвращает false
```

<a id="sym-1044739"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 171 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const EReviewCommentTaskState & Val,const FString & Key)
```

AST · строки 171–179

```
173 Объявляет — const FString EnumString = StaticEnum<EReviewCommentTaskState>()->GetValueAsString(Val);
174 Объявляет — int32 ChopIndex = INDEX_NONE;
175 Если (EnumString.FindLastChar(':', ChopIndex))
177   Вызывает JsonObject->SetStringField(Key, LowerCamelCase(EnumString.RightChop(ChopIndex + 1)))
```

<a id="sym-1044740"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 181 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(FDateTime * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 181–193

```
183 Если (const TSharedPtr<FJsonValue> &Value = JsonObject->TryGetField(Key))
185   Если (Value->IsNull())
187     Возвращает false
189   Записывает в *OutVal значение FDateTime::FromUnixTimestamp((int64)Value->AsNumber())
190   Возвращает true
192 Возвращает false
```

<a id="sym-1044741"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 195 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const FDateTime & Val,const FString & Key)
```

AST · строки 195–198

```
197 Вызывает JsonObject->SetNumberField(Key, Val.ToUnixTimestamp())
```

<a id="sym-1044742"></a>

## __anon72fc9c8a0111::TryGetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 201 · function

```
bool __anon72fc9c8a0111::TryGetJsonObjectField(TOptional<OptionalType> * OutVal,const TSharedPtr<FJsonObject> & JsonObject,const FString & Key)
```

AST · строки 201–210

```
203 Объявляет — OptionalType Val;
204 Если (TryGetJsonObjectField(&Val, JsonObject, Key))
206   Записывает в *OutVal значение Val
207   Возвращает true
209 Возвращает false
```

<a id="sym-1044743"></a>

## __anon72fc9c8a0111::TrySetJsonObjectField

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 213 · function

```
void __anon72fc9c8a0111::TrySetJsonObjectField(TSharedPtr<FJsonObject> JsonObject,const TOptional<OptionalType> & Val,const FString & Key)
```

AST · строки 213–219

```
215 Если (Val.IsSet())
217   Вызывает TrySetJsonObjectField(JsonObject, Val.GetValue(), Key)
```

<a id="sym-1044744"></a>

## FReviewCommentContext::ToJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 228 · function

```
FString FReviewCommentContext::ToJson() const
```

AST · строки 228–234

```
230 Объявляет — FString Result;
231 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Result);
232 Вызывает FJsonSerializer::Serialize(ToJsonObject().ToSharedRef(), Writer)
233 Возвращает Result
```

<a id="sym-1044745"></a>

## FReviewCommentContext::ToJsonObject

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 236 · function

```
TSharedPtr<FJsonObject> FReviewCommentContext::ToJsonObject() const
```

AST · строки 236–246

```
238 Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
239 Вызывает SET_JSON_FIELD(Result, *this, File)
240 Вызывает SET_JSON_FIELD(Result, *this, Version)
241 Вызывает SET_JSON_FIELD(Result, *this, Content)
242 Вызывает SET_JSON_FIELD(Result, *this, LeftLine)
243 Вызывает SET_JSON_FIELD(Result, *this, RightLine)
244 Вызывает SET_JSON_FIELD_NAMED(Result, *this, ReplyTo, TEXT("comment"))
245 Возвращает Result
```

<a id="sym-1044746"></a>

## FReviewCommentContext::FromJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 248 · function

```
FReviewCommentContext FReviewCommentContext::FromJson(const FString & Json)
```

AST · строки 248–258

```
250 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Json);
251 Объявляет — TSharedPtr<FJsonValue> JsonValue;
252 Если (FJsonSerializer::Deserialize(JsonReader, JsonValue))
254   Объявляет — const TSharedPtr< FJsonObject > JsonObject = JsonValue->AsObject();
255   Возвращает FromJson(JsonObject)
257 Возвращает {}
```

<a id="sym-1044747"></a>

## FReviewCommentContext::FromJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 260 · function

```
FReviewCommentContext FReviewCommentContext::FromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 260–275

```
262 Объявляет — FReviewCommentContext Result = {};
263 Если (!JsonObject.IsValid())
265   Возвращает Result
268 Вызывает TRY_SET_FROM_JSON(Result, File, JsonObject)
269 Вызывает TRY_SET_FROM_JSON(Result, Version, JsonObject)
270 Вызывает TRY_SET_FROM_JSON(Result, Content, JsonObject)
271 Вызывает TRY_SET_FROM_JSON(Result, LeftLine, JsonObject)
272 Вызывает TRY_SET_FROM_JSON(Result, RightLine, JsonObject)
273 Вызывает TRY_SET_FROM_JSON_NAMED(Result, ReplyTo, JsonObject, TEXT("comment"))
274 Возвращает Result
```

<a id="sym-1044748"></a>

## FReviewTopic::ToString

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 277 · function

```
FString FReviewTopic::ToString() const
```

AST · строки 277–287

```
279 Выбор ветви — switch(TopicType)
281   Ветка EReviewTopicType::Review
282     Возвращает FString::Format(TEXT("reviews/{0}"), {ChangelistNum})
283   Ветка EReviewTopicType::Change
284     Возвращает FString::Format(TEXT("changes/{0}"), {ChangelistNum})
286 Возвращает {}
```

<a id="sym-1044749"></a>

## FReviewTopic::FromString

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 289 · function

```
FReviewTopic FReviewTopic::FromString(const FString & ReviewTopic)
```

AST · строки 289–307

```
291 Объявляет — FReviewTopic Result;
292 Объявляет — FString TopicTypeString;
293 Вызывает ReviewTopic.Split("/", &TopicTypeString, &Result.ChangelistNum)
294 Если (TopicTypeString == TEXT("reviews"))
296   Записывает в Result.TopicType значение EReviewTopicType::Review
298 Иначе
298   Если (TopicTypeString == TEXT("changes"))
300     Записывает в Result.TopicType значение EReviewTopicType::Change
302   Иначе
304     Записывает в Result.TopicType значение EReviewTopicType::Unrecognised
306 Возвращает Result
```

<a id="sym-1044750"></a>

## FReviewComment::ToJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 309 · function

```
FString FReviewComment::ToJson() const
```

AST · строки 309–315

```
311 Объявляет — FString Result;
312 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Result);
313 Вызывает FJsonSerializer::Serialize(ToJsonObject().ToSharedRef(), Writer)
314 Возвращает Result
```

<a id="sym-1044751"></a>

## FReviewComment::ToJsonObject

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 317 · function

```
TSharedPtr<FJsonObject> FReviewComment::ToJsonObject() const
```

AST · строки 317–345

```
319 Объявляет — TSharedPtr<FJsonObject> Result = MakeShared<FJsonObject>();
320 Вызывает SET_JSON_FIELD(Result, *this, Topic)
321 Вызывает SET_JSON_FIELD(Result, *this, Body)
322 Вызывает SET_JSON_FIELD(Result, *this, Context)
324 Объявляет — const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& ContextValues = Result->GetObjectField(TEXT("Context"))->Values;
325 Если (ContextValues.IsEmpty())
327   Вызывает Result->RemoveField(TEXT("Context"))
329 Вызывает SET_JSON_FIELD(Result, *this, Likes)
330 Вызывает SET_JSON_FIELD(Result, *this, ReadBy)
331 Вызывает SET_JSON_FIELD(Result, *this, TaskState)
332 Вызывает SET_JSON_FIELD(Result, *this, User)
334 Вызывает SET_JSON_FIELD_NAMED(Result, *this, CommentID, TEXT("id"))
335 Вызывает SET_JSON_FIELD_NAMED(Result, *this, CreatedTime, TEXT("time"))
336 Вызывает SET_JSON_FIELD_NAMED(Result, *this, EditedTime, TEXT("edited"))
337 Вызывает SET_JSON_FIELD_NAMED(Result, *this, UpdatedTime, TEXT("updated"))
338 Если (bIsClosed)
340   Вызывает TrySetJsonObjectField(Result, TArray<FString>{TEXT("closed")}, TEXT("flags"))
343 Возвращает Result
```

<a id="sym-1044752"></a>

## FReviewComment::FromJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 347 · function

```
FReviewComment FReviewComment::FromJson(const FString & Json)
```

AST · строки 347–357

```
349 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Json);
350 Объявляет — TSharedPtr<FJsonValue> JsonValue;
351 Если (FJsonSerializer::Deserialize(JsonReader, JsonValue))
353   Объявляет — const TSharedPtr< FJsonObject > JsonObject = JsonValue->AsObject();
354   Возвращает FromJson(JsonObject)
356 Возвращает {}
```

<a id="sym-1044753"></a>

## FReviewComment::FromJson

Source/Editor/Kismet/Private/ReviewComments.cpp, строка 359 · function

```
FReviewComment FReviewComment::FromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 359–403

```
361 Объявляет — FReviewComment Result = {};
362 Если (!JsonObject.IsValid())
364   Возвращает Result
367 Вызывает TRY_SET_FROM_JSON(Result, Topic, JsonObject)
368 Вызывает TRY_SET_FROM_JSON(Result, Body, JsonObject)
369 Вызывает TRY_SET_FROM_JSON(Result, Context, JsonObject)
370 Вызывает TRY_SET_FROM_JSON(Result, Likes, JsonObject)
371 Вызывает TRY_SET_FROM_JSON(Result, ReadBy, JsonObject)
372 Вызывает TRY_SET_FROM_JSON(Result, TaskState, JsonObject)
373 Вызывает TRY_SET_FROM_JSON(Result, User, JsonObject)
375 Вызывает TRY_SET_FROM_JSON_NAMED(Result, CommentID, JsonObject, TEXT("id"))
376 Вызывает TRY_SET_FROM_JSON_NAMED(Result, CreatedTime, JsonObject, TEXT("time"))
377 Вызывает TRY_SET_FROM_JSON_NAMED(Result, EditedTime, JsonObject, TEXT("edited"))
378 Вызывает TRY_SET_FROM_JSON_NAMED(Result, UpdatedTime, JsonObject, TEXT("updated"))
381 Записывает в Result.bIsClosed значение false
382 Если (const TSharedPtr<FJsonValue> &FlagsField = JsonObject->TryGetField(TEXT("flags")))
384   Если (!FlagsField->IsNull())
386     Перебор — for (const TSharedPtr<FJsonValue>& Item : FlagsField->AsArray())
388       Объявляет — FString Flag = Item->AsString();
389       Если (Flag == TEXT("closed"))
391         Записывает в Result.bIsClosed значение true
393       Иначе
396         Вызывает ensure(false)
402 Возвращает Result
```

<a id="sym-1044754"></a>

## FBlueprintAction_PromoteVariable::FBlueprintAction_PromoteVariable

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 77 · function

```
FBlueprintAction_PromoteVariable::FBlueprintAction_PromoteVariable(bool bInToMemberVariable)
```

AST · строки 77–84

```
78 Инициализирует — : FEdGraphSchemaAction( FText(), bInToMemberVariable? LOCTEXT("PromoteToVariable", "Promote to variable") : LOCTEXT("PromoteToLocalVariable", "Promote to local variable"), bInToMemberVariable ? LOCTEXT("PromoteToVariable", "Promote to variable") : LOCTEXT("PromoteToLocalVariable", "Promote to local variable"), 1) , bToMemberVariable(bInToMemberVariable)
83 Пустое тело функции.
```

<a id="sym-1044755"></a>

## FBlueprintAction_PromoteVariable::PerformAction

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 87 · function

```
UEdGraphNode * FBlueprintAction_PromoteVariable::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

AST · строки 87–98

```
89 Если ( ( ParentGraph != NULL ) && ( FromPin != NULL ) )
91   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(ParentGraph);
92   Если ( ( MyBlueprintEditor.IsValid() == true ) && ( Blueprint != NULL ) )
94     Вызывает MyBlueprintEditor.Pin()->DoPromoteToVariable2f( Blueprint, FromPin, bToMemberVariable, Location)
97 Возвращает NULL
```

<a id="sym-1044756"></a>

## CreateCustomBlueprintActionExpander

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 115 · function

```
TSharedRef<SExpanderArrow> CreateCustomBlueprintActionExpander(const FCustomExpanderData & ActionMenuData)
```

Возвращает результат SNew с аргументами SBlueprintActionMenuExpander, ActionMenuData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает SNew(SBlueprintActionMenuExpander, ActionMenuData)
```

<a id="sym-1044757"></a>

## SBlueprintActionFavoriteToggle::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 126 · function

```
SBlueprintActionFavoriteToggle::SLATE_BEGIN_ARGS(SBlueprintActionFavoriteToggle)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1044758"></a>

## SBlueprintActionFavoriteToggle::Construct

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 138 · function

```
void SBlueprintActionFavoriteToggle::Construct(const FArguments & InArgs,const FCustomExpanderData & CustomExpanderData)
```

AST · строки 138–159

```
140 Записывает в Container значение CustomExpanderData.WidgetContainer
141 Записывает в ActionPtr значение CustomExpanderData.RowAction
143 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .FillWidth(1.0) [ SNew( SCheckBox ) .Visibility(this, &SBlueprintActionFavoriteToggle::IsVisible) .ToolTipText(this, &SBlueprintActionFavoriteToggle::GetToolTipText) .IsChecked(this, &SBlueprintActionFavoriteToggle::GetFavoritedState) .OnCheckStateChanged(this, &SBlueprintActionFavoriteToggle::OnFavoriteToggled) .Style(FAppStyle::Get(), "Kismet.Palette.FavoriteToggleStyle") ] ]
```

<a id="sym-1044759"></a>

## SBlueprintActionFavoriteToggle::IsVisible

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 168 · function

```
EVisibility SBlueprintActionFavoriteToggle::IsVisible() const
```

AST · строки 168–185

```
170 Объявляет — bool bNoFavorites = false;
171 Вызывает GConfig->GetBool(TEXT("BlueprintEditor.Palette"), TEXT("bUseLegacyLayout"), bNoFavorites, GEditorIni)
173 Объявляет — UBlueprintPaletteFavorites const* const BlueprintFavorites = GetDefault<UEditorPerProjectUserSettings>()->BlueprintFavorites;
175 Объявляет — EVisibility CurrentVisibility = EVisibility::Hidden;
176 Если (!bNoFavorites && BlueprintFavorites && BlueprintFavorites->CanBeFavorited(ActionPtr.Pin()))
178   Если (BlueprintFavorites->IsFavorited(ActionPtr.Pin()) || Container->IsHovered())
180     Записывает в CurrentVisibility значение EVisibility::Visible
184 Возвращает CurrentVisibility
```

<a id="sym-1044760"></a>

## SBlueprintActionFavoriteToggle::GetToolTipText

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 193 · function

```
FText SBlueprintActionFavoriteToggle::GetToolTipText() const
```

AST · строки 193–200

```
195 Если (GetFavoritedState() == ECheckBoxState::Checked)
197   Возвращает LOCTEXT("Unfavorite", "Click to remove this item from your favorites.")
199 Возвращает LOCTEXT("Favorite", "Click to add this item to your favorites.")
```

<a id="sym-1044761"></a>

## SBlueprintActionFavoriteToggle::GetFavoritedState

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 208 · function

```
ECheckBoxState SBlueprintActionFavoriteToggle::GetFavoritedState() const
```

AST · строки 208–220

```
210 Объявляет — ECheckBoxState FavoriteState = ECheckBoxState::Unchecked;
211 Если (ActionPtr.IsValid())
213   Объявляет — const UEditorPerProjectUserSettings& EditorSettings = *GetDefault<UEditorPerProjectUserSettings>();
214   Если (UBlueprintPaletteFavorites* BlueprintFavorites = EditorSettings.BlueprintFavorites)
216     Записывает в FavoriteState значение BlueprintFavorites->IsFavorited(ActionPtr.Pin()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
219 Возвращает FavoriteState
```

<a id="sym-1044762"></a>

## SBlueprintActionFavoriteToggle::OnFavoriteToggled

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 228 · function

```
void SBlueprintActionFavoriteToggle::OnFavoriteToggled(ECheckBoxState InNewState)
```

AST · строки 228–238

```
230 Если (InNewState == ECheckBoxState::Checked)
232   Вызывает GetMutableDefault<UEditorPerProjectUserSettings>()->BlueprintFavorites->AddFavorite(ActionPtr.Pin())
234 Иначе
236   Вызывает GetMutableDefault<UEditorPerProjectUserSettings>()->BlueprintFavorites->RemoveFavorite(ActionPtr.Pin())
```

<a id="sym-1044763"></a>

## SBlueprintActionMenu::~SBlueprintActionMenu

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 252 · function

```
SBlueprintActionMenu::~SBlueprintActionMenu()
```

AST · строки 252–256

```
254 Вызывает OnClosedCallback.ExecuteIfBound()
255 Вызывает OnCloseReasonCallback.ExecuteIfBound(bActionExecuted, ContextToggleIsChecked() == ECheckBoxState::Checked, DraggedFromPins.Num() > 0)
```

<a id="sym-1044764"></a>

## SBlueprintActionMenu::Construct

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 258 · function

```
void SBlueprintActionMenu::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InEditor)
```

AST · строки 258–449

```
260 Записывает в bActionExecuted значение false
262 Записывает в this->GraphObj значение InArgs._GraphObj
263 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
264 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
265 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
266 Записывает в this->bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
267 Записывает в this->EditorPtr значение InEditor
268 Записывает в this->OnCloseReasonCallback значение InArgs._OnCloseReason
272 Объявляет — FSlateColor TypeColor;
273 Объявляет — FString TypeOfDisplay;
274 Объявляет — const FSlateBrush* ContextIcon = nullptr;
276 Если (DraggedFromPins.Num() == 1)
278   Объявляет — UEdGraphPin* OnePin = DraggedFromPins[0];
280   Объявляет — const UEdGraphSchema* Schema = OnePin->GetSchema();
281   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
283   Если (!Schema->IsA(UEdGraphSchema_K2::StaticClass()) || !K2Schema->IsExecPin(*OnePin))
286     Записывает в TypeColor значение Schema->GetPinTypeColor(OnePin->PinType)
287     Записывает в ContextIcon значение FAppStyle::GetBrush( OnePin->PinType.IsArray() ? TEXT("Graph.ArrayPin.Connected") : TEXT("Graph.Pin.Connected") )
291 Объявляет — FBlueprintActionContext MenuContext;
292 Вызывает ConstructActionContext(MenuContext)
294 Объявляет — TSharedPtr<SWidget> AddImportTargetContent = SNullWidget::NullWidget;
295 Если (GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceImportingFeatures)
297   Операция — SAssignNew(AddImportTargetContent, SBox) .ToolTipText(LOCTEXT("ImportActionLabelTooltip", "Choose a namespace to import and load additional actions.")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ImportActionButtonLabel", "Import Actions From:")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SBlueprintNamespaceEntry) .AllowTextEntry(false) .OnNamespaceSelected(this, &SBlueprintActionMenu::OnNamespaceSelectedForImport) .OnGetNamespacesToExclude(this, &SBlueprintActionMenu::OnGetNamespacesToExcludeFromImportMenu) .ExcludedNamespaceTooltipText(LOCTEXT("CannotSelectNamespaceForImport", "This namespace has already been imported by this Blueprint.")) ] ]
321 Объявляет — TSharedPtr<SComboButton> TargetContextSubMenuButton;
323 Операция — SAssignNew(TargetContextSubMenuButton, SComboButton) .MenuPlacement(MenuPlacement_MenuRight) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "BlueprintEditor.ContextMenu.TargetsButton") .ContentPadding(FMargin(5)) .MenuContent() [ SAssignNew(ContextTargetSubMenu, SBlueprintContextTargetMenu, MenuContext) .OnTargetMaskChanged(this, &SBlueprintActionMenu::OnContextTargetsChanged) .CustomTargetContent() [ AddImportTargetContent.ToSharedRef() ] ]
339 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5.0f) [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) // TYPE OF SEARCH INDICATOR +SVerticalBox::Slot() .AutoHeight() .Padding(2, 2, 2, 5) [ SNew(SHorizontalBox) // Type pill +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, (ContextIcon != nullptr) ? 5.0f : 0.0f, 0.0f) [ SNew(SImage) .ColorAndOpacity(TypeColor) .Visibility(this, &SBlueprintActionMenu::GetTypeImageVisibility) .Image(ContextIcon) ] // Search context description +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SBlueprintActionMenu::GetSearchContextDesc) .Font(FAppStyle::GetFontStyle(FName("BlueprintEditor.ActionMenu.ContextDescriptionFont"))) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("BlueprintActionMenuContextTextTooltip", "Describes the current context of the action list"), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("BlueprintActionMenuContextText"))) .AutoWrapText(true) ] // Context Toggle +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SBlueprintActionMenu::OnContextToggleChanged) .IsChecked(this, &SBlueprintActionMenu::ContextToggleIsChecked) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("BlueprintActionMenuContextToggleTooltip", "Should the list be filtered to only actions that make sense in the current context?"), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("BlueprintActionMenuContextToggle"))) [ SNew(STextBlock) .Text(LOCTEXT("BlueprintActionMenuContextToggle", "Context Sensitive")) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(3.f, 0.f, 0.f, 0.f) [ TargetContextSubMenuButton.ToSharedRef() ] ] // ACTION LIST +SVerticalBox::Slot() [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SBlueprintActionMenu::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SBlueprintActionMenu::OnCreateWidgetForAction)) .OnGetActionList(this, &SBlueprintActionMenu::OnGetActionList) .OnCreateCustomRowExpander_Static(&CreateCustomBlueprintActionExpander) .DraggedFromPins(DraggedFromPins) .GraphObj(GraphObj) ] // PROGRESS BAR +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(2) .Visibility_Lambda([this]() { return ContextMenuBuilder.IsValid() && ContextMenuBuilder->GetNumPendingActions() > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) [ SNew(SProgressBar) .BorderPadding(FVector2D(0, 0)) .Percent_Lambda([this]() { return ContextMenuBuilder.IsValid() ? ContextMenuBuilder->GetPendingActionsProgress() : 0.0f; }) ] ] ] ] )
```

<a id="sym-1044765"></a>

## SBlueprintActionMenu::Construct::__anonf1033fed0102

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 434 · function

```
SBlueprintActionMenu::Construct::__anonf1033fed0102()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Возвращает ContextMenuBuilder.IsValid() && ContextMenuBuilder->GetNumPendingActions() > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1044766"></a>

## SBlueprintActionMenu::Construct::__anonf1033fed0202

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 441 · function

```
SBlueprintActionMenu::Construct::__anonf1033fed0202()
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — [this]
442 Возвращает ContextMenuBuilder.IsValid() ? ContextMenuBuilder->GetPendingActionsProgress() : 0.0f
```

<a id="sym-1044767"></a>

## SBlueprintActionMenu::GetTypeImageVisibility

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 451 · function

```
EVisibility SBlueprintActionMenu::GetTypeImageVisibility() const
```

AST · строки 451–466

```
453 Если (DraggedFromPins.Num() == 1 && EditorPtr.Pin()->GetIsContextSensitive())
455   Объявляет — UEdGraphPin* OnePin = DraggedFromPins[0];
457   Объявляет — const UEdGraphSchema* Schema = OnePin->GetSchema();
458   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
460   Если (!Schema->IsA(UEdGraphSchema_K2::StaticClass()) || !K2Schema->IsExecPin(*OnePin))
462     Возвращает EVisibility::Visible
465 Возвращает EVisibility::Collapsed
```

<a id="sym-1044768"></a>

## SBlueprintActionMenu::GetSearchContextDesc

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 468 · function

```
FText SBlueprintActionMenu::GetSearchContextDesc() const
```

AST · строки 468–513

```
470 Объявляет — bool bIsContextSensitive = EditorPtr.Pin()->GetIsContextSensitive();
471 Объявляет — bool bHasPins = DraggedFromPins.Num() > 0;
472 Если (!bIsContextSensitive)
474   Возвращает LOCTEXT("MenuPrompt_AllPins", "All Possible Actions")
476 Иначе
476   Если (!bHasPins)
478     Возвращает LOCTEXT("MenuPrompt_BlueprintActions", "All Actions for this Blueprint")
480   Иначе
480     Если (DraggedFromPins.Num() == 1)
482       Объявляет — UEdGraphPin* OnePin = DraggedFromPins[0];
484       Объявляет — const UEdGraphSchema* Schema = OnePin->GetSchema();
485       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
487       Если (Schema->IsA(UEdGraphSchema_K2::StaticClass()) && K2Schema->IsExecPin(*OnePin))
489         Возвращает LOCTEXT("MenuPrompt_ExecPin", "Executable actions")
491       Иначе
494         Объявляет — const FString TypeStringRaw = UEdGraphSchema_K2::TypeToText(OnePin->PinType).ToString();
497         Объявляет — const FString TypeString = (TypeStringRaw.Replace(TEXT("'"), TEXT(" "))).TrimEnd();
499         Если (OnePin->Direction == EGPD_Input)
501           Возвращает FText::Format(LOCTEXT("MenuPrompt_InputPin", "Actions providing a(n) {0}"), FText::FromString(TypeString))
503         Иначе
505           Возвращает FText::Format(LOCTEXT("MenuPrompt_OutputPin", "Actions taking a(n) {0}"), FText::FromString(TypeString))
509     Иначе
511       Возвращает FText::Format(LOCTEXT("MenuPrompt_ManyPins", "Actions for {0} pins"), FText::AsNumber(DraggedFromPins.Num()))
```

<a id="sym-1044769"></a>

## SBlueprintActionMenu::OnContextToggleChanged

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 515 · function

```
void SBlueprintActionMenu::OnContextToggleChanged(ECheckBoxState CheckState)
```

AST · строки 515–519

```
517 Записывает в EditorPtr.Pin()->GetIsContextSensitive() значение CheckState == ECheckBoxState::Checked
518 Вызывает GraphActionMenu->RefreshAllActions(true, false)
```

<a id="sym-1044770"></a>

## SBlueprintActionMenu::OnContextTargetsChanged

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 521 · function

```
void SBlueprintActionMenu::OnContextTargetsChanged(uint32)
```

Передаёт управление GraphActionMenu->RefreshAllActions с аргументами /*bPreserveExpansion =*/true, /*bHandleOnSelectionEvent =*/false. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает GraphActionMenu->RefreshAllActions(/*bPreserveExpansion =*/true, /*bHandleOnSelectionEvent =*/false)
```

<a id="sym-1044771"></a>

## SBlueprintActionMenu::ContextToggleIsChecked

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 526 · function

```
ECheckBoxState SBlueprintActionMenu::ContextToggleIsChecked() const
```

AST · строки 526–529

```
528 Возвращает EditorPtr.Pin()->GetIsContextSensitive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1044772"></a>

## SBlueprintActionMenu::OnGetActionList

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 531 · function

```
TSharedRef<FGraphActionListBuilderBase> SBlueprintActionMenu::OnGetActionList()
```

AST · строки 531–570

```
533 Вызывает check(EditorPtr.IsValid())
534 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorPtr.Pin();
535 Объявляет — bool const bIsContextSensitive = BlueprintEditor->GetIsContextSensitive();
537 Объявляет — uint32 ContextTargetMask = 0;
538 Если (bIsContextSensitive && ContextTargetSubMenu.IsValid())
540   Записывает в ContextTargetMask значение ContextTargetSubMenu->GetContextTargetMask()
543 Объявляет — FBlueprintActionContext FilterContext;
544 Вызывает ConstructActionContext(FilterContext)
546 Объявляет — FBlueprintActionMenuBuilder::EConfigFlags ConfigFlags = FBlueprintActionMenuBuilder::DefaultConfig;
547 Если (GetDefault<UBlueprintEditorSettings>()->bEnableContextMenuTimeSlicing)
549   Обновляет ConfigFlags операцией |= с FBlueprintActionMenuBuilder::UseTimeSlicing
552 Записывает в ContextMenuBuilder значение MakeShared<FBlueprintActionMenuBuilder>(ConfigFlags)
555 Если (!UE::IsSavingPackage() && !IsGarbageCollecting() && FilterContext.Blueprints.Num() > 0)
557   Вызывает FBlueprintActionMenuUtils::MakeContextMenu(FilterContext, bIsContextSensitive, ContextTargetMask, *ContextMenuBuilder)
561 Вызывает TryInsertPromoteToVariable(FilterContext, *ContextMenuBuilder)
564 Если (const UEdGraphSchema* Schema = Cast<const UEdGraphSchema>(GraphObj->GetSchema()))
566   Вызывает Schema->InsertAdditionalActions(FilterContext.Blueprints, FilterContext.Graphs, FilterContext.Pins, *ContextMenuBuilder)
569 Возвращает ContextMenuBuilder.ToSharedRef()
```

<a id="sym-1044773"></a>

## SBlueprintActionMenu::ConstructActionContext

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 572 · function

```
void SBlueprintActionMenu::ConstructActionContext(FBlueprintActionContext & ContextDescOut)
```

AST · строки 572–616

```
574 Вызывает check(EditorPtr.IsValid())
575 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorPtr.Pin();
576 Объявляет — bool const bIsContextSensitive = BlueprintEditor->GetIsContextSensitive();
582 Вызывает ContextDescOut.Graphs.Add(GraphObj)
584 Объявляет — UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj();
585 Объявляет — const bool bBlueprintIsValid = IsValid(Blueprint) && Blueprint->GeneratedClass && (Blueprint->GeneratedClass->ClassGeneratedBy == Blueprint);
586 Если (!ensure(bBlueprintIsValid))
588   Завершает вызов без значения
591 Записывает в ContextDescOut.EditorPtr значение EditorPtr
592 Вызывает ContextDescOut.Blueprints.Add(Blueprint)
594 Если (bIsContextSensitive)
596   Записывает в ContextDescOut.Pins значение DraggedFromPins
599   Объявляет — FEdGraphSchemaAction_K2Var* SelectedVar = BlueprintEditor->GetMyBlueprintWidget()->SelectionAsVar();
600   Если ((SelectedVar != nullptr) && (SelectedVar->GetProperty() != nullptr))
602     Вызывает ContextDescOut.SelectedObjects.Add(SelectedVar->GetProperty())
605   Иначе
605     Если (Blueprint->SkeletonGeneratedClass && BlueprintEditor->GetSubobjectEditor().IsValid())
607       Объявляет — TArray<FSubobjectEditorTreeNodePtrType> Nodes = BlueprintEditor->GetSubobjectEditor()->GetSelectedNodes();
608       Если (Nodes.Num() == 1 && Nodes[0]->IsComponentNode())
610         Объявляет — FName PropertyName = Nodes[0]->GetVariableName();
611         Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(Blueprint->SkeletonGeneratedClass, PropertyName);
612         Вызывает ContextDescOut.SelectedObjects.Add(VariableProperty)
```

<a id="sym-1044774"></a>

## SBlueprintActionMenu::GetFilterTextBox

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 618 · function

```
TSharedRef<SEditableTextBox> SBlueprintActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-1044775"></a>

## SBlueprintActionMenu::OnCreateWidgetForAction

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 624 · function

```
TSharedRef<SWidget> SBlueprintActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 624–628

```
626 Записывает в InCreateData->bHandleMouseButtonDown значение true
627 Возвращает SNew(SBlueprintPaletteItem, InCreateData, EditorPtr.Pin())
```

<a id="sym-1044776"></a>

## SBlueprintActionMenu::OnActionSelected

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 630 · function

```
void SBlueprintActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 630–677

```
632 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedAction.Num() == 0)
634   Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedAction.Num(); ActionIndex++ )
636     Если ( SelectedAction[ActionIndex].IsValid() && GraphObj != nullptr )
639       Если ( !bActionExecuted && (SelectedAction[ActionIndex]->GetTypeId() != FEdGraphSchemaAction_Dummy::StaticGetTypeId()))
641         Вызывает FSlateApplication::Get().DismissAllMenus()
642         Записывает в bActionExecuted значение true
645       Объявляет — UEdGraphNode* ResultNode = SelectedAction[ActionIndex]->PerformAction(GraphObj, DraggedFromPins, NewNodePosition);
647       Если ( ResultNode != nullptr )
649         Обновляет NewNodePosition.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight( ResultNode )
651         Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = EditorPtr.Pin();
652         Если (BlueprintEditorPtr.IsValid())
655           Объявляет — TSet<FString> NamespacesToImport;
656           Объявляет — TArray<UStruct*> ExternalDependencies;
657           Если (ResultNode->HasExternalDependencies(&ExternalDependencies))
659             Перебор — for (const UStruct* ExternalDependency : ExternalDependencies)
661               Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(ExternalDependency, NamespacesToImport)
665           Если (NamespacesToImport.Num() > 0)
668             Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
669             Записывает в Params.NamespacesToImport значение MoveTemp(NamespacesToImport)
670             Вызывает BlueprintEditorPtr->ImportNamespaceEx(Params)
```

<a id="sym-1044777"></a>

## SBlueprintActionMenu::TryInsertPromoteToVariable

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 679 · function

```
void SBlueprintActionMenu::TryInsertPromoteToVariable(FBlueprintActionContext const & MenuContext,FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 679–699

```
682 Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GraphObj->GetSchema());
683 Если ((K2Schema != nullptr) && (MenuContext.Pins.Num() > 0))
685   Если (K2Schema->CanPromotePinToVariable(*MenuContext.Pins[0], true))
687     Объявляет — TSharedPtr<FBlueprintAction_PromoteVariable> PromoteAction = TSharedPtr<FBlueprintAction_PromoteVariable>(new FBlueprintAction_PromoteVariable(true));
688     Записывает в PromoteAction->MyBlueprintEditor значение EditorPtr
689     Вызывает OutAllActions.AddAction(PromoteAction)
692   Если (MenuContext.Graphs.Num() == 1 && FBlueprintEditorUtils::DoesSupportLocalVariables(MenuContext.Graphs[0]) && K2Schema->CanPromotePinToVariable(*MenuContext.Pins[0], false))
694     Объявляет — TSharedPtr<FBlueprintAction_PromoteVariable> LocalPromoteAction = TSharedPtr<FBlueprintAction_PromoteVariable>(new FBlueprintAction_PromoteVariable(false));
695     Записывает в LocalPromoteAction->MyBlueprintEditor значение EditorPtr
696     Вызывает OutAllActions.AddAction( LocalPromoteAction )
```

<a id="sym-1044778"></a>

## SBlueprintActionMenu::OnGetNamespacesToExcludeFromImportMenu

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 701 · function

```
void SBlueprintActionMenu::OnGetNamespacesToExcludeFromImportMenu(TSet<FString> & OutNamespacesToExclude)
```

AST · строки 701–713

```
703 Объявляет — FBlueprintActionContext MenuContext;
704 Вызывает ConstructActionContext(MenuContext)
706 Вызывает FBlueprintNamespaceUtilities::GetSharedGlobalImports(OutNamespacesToExclude)
708 Перебор — for (const UBlueprint* Blueprint : MenuContext.Blueprints)
710   Вызывает FBlueprintNamespaceUtilities::GetDefaultImportsForObject(Blueprint, OutNamespacesToExclude)
711   Вызывает OutNamespacesToExclude.Append(Blueprint->ImportedNamespaces)
```

<a id="sym-1044779"></a>

## SBlueprintActionMenu::OnNamespaceSelectedForImport

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 715 · function

```
void SBlueprintActionMenu::OnNamespaceSelectedForImport(const FString & InNamespace)
```

AST · строки 715–733

```
717 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditorPtr = EditorPtr.Pin();
718 Если (BlueprintEditorPtr.IsValid())
720   Объявляет — FBlueprintEditor::FImportNamespaceExParameters Params;
721   Вызывает Params.NamespacesToImport.Add(InNamespace)
722   Записывает в Params.OnPostImportCallback значение FSimpleDelegate::CreateLambda([GraphActionMenu = this->GraphActionMenu]() { // Now that additional types have been loaded/imported, update the menu to include any additional action(s). const bool bPreserveExpansion = true; const bool bHandleOnSelectionEvent = false; GraphActionMenu->RefreshAllActions(bPreserveExpansion, bHandleOnSelectionEvent); })
731   Вызывает BlueprintEditorPtr->ImportNamespaceEx(Params)
```

<a id="sym-1044780"></a>

## SBlueprintActionMenu::OnNamespaceSelectedForImport::__anonf1033fed0302

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 723 · function

```
SBlueprintActionMenu::OnNamespaceSelectedForImport::__anonf1033fed0302()
```

Лямбда AST · строки 723–728

```
722 Захват лямбды — [GraphActionMenu = this->GraphActionMenu]
725 Объявляет — const bool bPreserveExpansion = true;
726 Объявляет — const bool bHandleOnSelectionEvent = false;
727 Вызывает GraphActionMenu->RefreshAllActions(bPreserveExpansion, bHandleOnSelectionEvent)
```

<a id="sym-1044781"></a>

## SBlueprintActionMenu::Tick

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 735 · function

```
void SBlueprintActionMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 735–744

```
737 Вызывает SBorder::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
739 Объявляет — int32 NewIdxStart = ContextMenuBuilder->GetNumActions();
740 Если (ContextMenuBuilder.IsValid() && ContextMenuBuilder->ProcessPendingActions())
742   Вызывает GraphActionMenu->UpdateForNewActions(NewIdxStart)
```

<a id="sym-1044782"></a>

## SBlueprintActionMenuExpander::Construct

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 750 · function

```
void SBlueprintActionMenuExpander::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

AST · строки 750–771

```
752 Записывает в OwnerRowPtr значение ActionMenuData.TableRow
753 Вызывает SetIndentAmount(InArgs._IndentAmount)
754 Записывает в ActionPtr значение ActionMenuData.RowAction
756 Если (!ActionPtr.IsValid())
758   Объявляет — SExpanderArrow::FArguments SuperArgs;
759   Записывает в SuperArgs._IndentAmount значение InArgs._IndentAmount
761   Вызывает SExpanderArrow::Construct(SuperArgs, ActionMenuData.TableRow)
763 Иначе
765   Операция — ChildSlot .Padding(TAttribute<FMargin>(this, &SBlueprintActionMenuExpander::GetCustomIndentPadding)) [ SNew(SBlueprintActionFavoriteToggle, ActionMenuData) ]
```

<a id="sym-1044783"></a>

## SBlueprintActionMenuExpander::GetCustomIndentPadding

Source/Editor/Kismet/Private/SBlueprintActionMenu.cpp, строка 773 · function

```
FMargin SBlueprintActionMenuExpander::GetCustomIndentPadding() const
```

AST · строки 773–783

```
775 Объявляет — FMargin CustomPadding = SExpanderArrow::GetExpanderPadding();
777 Если (ActionPtr.IsValid())
782 Возвращает CustomPadding
```

<a id="sym-1044784"></a>

## SBlueprintActionMenu::DECLARE_DELEGATE_ThreeParams

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 45 · prototype

```
SBlueprintActionMenu::DECLARE_DELEGATE_ThreeParams(FClosedReason,bool,bool,bool)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FClosedReason,bool,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1044785"></a>

## SBlueprintActionMenu::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 47 · function

```
SBlueprintActionMenu::SLATE_BEGIN_ARGS(SBlueprintActionMenu)
```

AST · строки 47–51

```
48 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) , _NewNodePosition( FVector2D::ZeroVector ) , _AutoExpandActionMenu( false )
51 Пустое тело функции.
```

<a id="sym-1044786"></a>

## SBlueprintActionMenu::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 53 · prototype

```
SBlueprintActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1044787"></a>

## SBlueprintActionMenu::~SBlueprintActionMenu

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 63 · prototype

```
SBlueprintActionMenu::~SBlueprintActionMenu()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044763)

<a id="sym-1044788"></a>

## SBlueprintActionMenu::GetFilterTextBox

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 65 · prototype

```
TSharedRef<SEditableTextBox> SBlueprintActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044774)

<a id="sym-1044789"></a>

## SBlueprintActionMenu::Tick

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 68 · prototype

```
void SBlueprintActionMenu::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044781)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1044790"></a>

## SBlueprintActionMenu::GetTypeImageVisibility

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 73 · prototype

```
EVisibility SBlueprintActionMenu::GetTypeImageVisibility() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044767)

Комментарий исходника

```
UI Callback functions
```

<a id="sym-1044791"></a>

## SBlueprintActionMenu::GetSearchContextDesc

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 74 · prototype

```
FText SBlueprintActionMenu::GetSearchContextDesc() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044768)

<a id="sym-1044792"></a>

## SBlueprintActionMenu::OnContextToggleChanged

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 75 · prototype

```
void SBlueprintActionMenu::OnContextToggleChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044769)

<a id="sym-1044793"></a>

## SBlueprintActionMenu::ContextToggleIsChecked

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 76 · prototype

```
ECheckBoxState SBlueprintActionMenu::ContextToggleIsChecked() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044771)

<a id="sym-1044794"></a>

## SBlueprintActionMenu::OnContextTargetsChanged

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 77 · prototype

```
void SBlueprintActionMenu::OnContextTargetsChanged(uint32 ContextTargetMask)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044770)

<a id="sym-1044795"></a>

## SBlueprintActionMenu::OnActionSelected

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 79 · prototype

```
void SBlueprintActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044776)

<a id="sym-1044796"></a>

## SBlueprintActionMenu::OnCreateWidgetForAction

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 81 · prototype

```
TSharedRef<SWidget> SBlueprintActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044775)

<a id="sym-1044797"></a>

## SBlueprintActionMenu::OnGetActionList

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 84 · prototype

```
TSharedRef<FGraphActionListBuilderBase> SBlueprintActionMenu::OnGetActionList()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044772)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1044798"></a>

## SBlueprintActionMenu::ConstructActionContext

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 87 · prototype

```
void SBlueprintActionMenu::ConstructActionContext(FBlueprintActionContext & ContextDescOut)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044773)

<a id="sym-1044799"></a>

## SBlueprintActionMenu::TryInsertPromoteToVariable

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 90 · prototype

```
void SBlueprintActionMenu::TryInsertPromoteToVariable(FBlueprintActionContext const & Context,FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044777)

Комментарий исходника

```
Function to try to insert a promote to variable entry if it is possible to do so.
```

<a id="sym-1044800"></a>

## SBlueprintActionMenu::OnNamespaceSelectedForImport

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 93 · prototype

```
void SBlueprintActionMenu::OnNamespaceSelectedForImport(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044779)

Комментарий исходника

```
Invoked when an available namespace is selected for import.
```

<a id="sym-1044801"></a>

## SBlueprintActionMenu::OnGetNamespacesToExcludeFromImportMenu

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 96 · prototype

```
void SBlueprintActionMenu::OnGetNamespacesToExcludeFromImportMenu(TSet<FString> & OutNamespacesToExclude)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044778)

Комментарий исходника

```
Gathers the list of namespaces to exclude from the import menu.
```

<a id="sym-1044802"></a>

## SBlueprintActionMenuExpander::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 121 · function

```
SBlueprintActionMenuExpander::SLATE_BEGIN_ARGS(SBlueprintActionMenuExpander)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1044803"></a>

## SBlueprintActionMenuExpander::Construct

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 134 · prototype

```
void SBlueprintActionMenuExpander::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044782)

Комментарий исходника

```
Constructs a standard SExpanderArrow widget if the associated menu item 
is a category or separator, otherwise, for action items, it constructs
a favoriting toggle (plus indent) in front of the action entry.

@param  InArgs			A set of slate arguments for this widget type (defined above).
@param  ActionMenuData	A set of useful data for detailing the specific action menu row this is for.
```

<a id="sym-1044804"></a>

## SBlueprintActionMenuExpander::GetCustomIndentPadding

Source/Editor/Kismet/Private/SBlueprintActionMenu.h, строка 144 · prototype

```
FMargin SBlueprintActionMenuExpander::GetCustomIndentPadding() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044783)

Комментарий исходника

```
Action menu expanders are also responsible for properly indenting the 
menu entries, so this returns the proper margin padding for the menu row
(based off its indent level).

@return Padding to construct around this widget (so the menu entry is properly indented).
```

<a id="sym-1044805"></a>

## SBlueprintBookmarks::Construct

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 51 · function

```
void SBlueprintBookmarks::Construct(const FArguments & InArgs)
```

AST · строки 51–185

```
53 Записывает в EditorContext значение InArgs._EditorContext
55 Записывает в BookmarksRootNode.DisplayName значение LOCTEXT("BookmarksRootNodeLabel", "Bookmarks")
56 Записывает в CommentsRootNode.DisplayName значение LOCTEXT("CommentsRootNodeLabel", "Comment Nodes")
58 Записывает в CommandList значение MakeShareable(new FUICommandList)
59 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &SBlueprintBookmarks::OnDeleteSelectedTreeViewItems), FCanExecuteAction::CreateSP(this, &SBlueprintBookmarks::CanDeleteSelectedTreeViewItems) ) )
65 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP(this, &SBlueprintBookmarks::OnRenameSelectedTreeViewItems), FCanExecuteAction::CreateSP(this, &SBlueprintBookmarks::CanRenameSelectedTreeViewItem) ) )
72 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
74 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowCommentNodes", "Show Comment Blocks"), LOCTEXT("ShowCommentNodesTooltip", "Should comment blocks be shown in the tree view?"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SBlueprintBookmarks::OnToggleShowCommentNodes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SBlueprintBookmarks::IsShowCommentNodesChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton)
86 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowBookmarksForCurrentDocumentOnly", "Show Bookmarks for Current Graph Only"), LOCTEXT("ShowBookmarksForCurrentDocumentOnlyTooltip", "Only show bookmarks for the current graph."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SBlueprintBookmarks::OnToggleShowBookmarksForCurrentDocumentOnly), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SBlueprintBookmarks::IsShowBookmarksForCurrentDocumentOnlyChecked) ), NAME_None, EUserInterfaceActionType::ToggleButton)
98 Вызывает SAssignNew(SearchBoxWidget, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SBlueprintBookmarks::OnFilterTextCommitted) .OnTextChanged(this, &SBlueprintBookmarks::OnFilterTextCommitted, ETextCommit::Default)
103 Вызывает SAssignNew(TreeViewWidget, STreeView<FTreeViewItemPtr>) .TreeItemsSource(&TreeViewRootItems) .OnGenerateRow(this, &SBlueprintBookmarks::OnGenerateTreeViewRow) .OnGetChildren(this, &SBlueprintBookmarks::OnGetTreeViewChildren) .OnContextMenuOpening(this, &SBlueprintBookmarks::OnOpenTreeViewContextMenu) .OnMouseButtonDoubleClick(this, &SBlueprintBookmarks::OnTreeViewItemDoubleClick) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("NameColumnHeader", "Name")) .FillWidth(0.6f) +SHeaderRow::Column("Graph") .DefaultLabel(LOCTEXT("GraphColumnHeader", "Graph")) .FillWidth(0.4f) )
120 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SearchBoxWidget.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .Visibility(EVisibility::Collapsed) // @TODO: remove once folders are supported .ButtonStyle(FAppStyle::Get(), "FlatButton") [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Bookmarks.AddFolderButtonIcon")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .MenuContent() [ ViewOptions.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericViewButton")) ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(0.f, 2.0f, 0.f, 0.f) [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ TreeViewWidget.ToSharedRef() ] ] ]
184 Вызывает RefreshBookmarksTree()
```

<a id="sym-1044806"></a>

## SBlueprintBookmarks::STreeItemRow::Construct

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 187 · function

```
void SBlueprintBookmarks::STreeItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<FBlueprintEditor> InEditorContext)
```

Границы Ctags · строки 187–194

```
189 Записывает в ItemPtr значение InArgs._ItemPtr
190 Вызывает check(ItemPtr.IsValid())
192 Записывает в EditorContext значение InEditorContext
193 Вызывает SMultiColumnTableRow<FTreeViewItemPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1044807"></a>

## SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 196 · function

```
TSharedRef<SWidget> SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Границы Ctags · строки 196–263

```
198 Если (InColumnName == "Name")
200   Объявляет — TSharedPtr<SWidget> TextWidget;
202   Если (ItemPtr->IsBookmarkNode())
204     Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineEditableTextWidget = SNew(SInlineEditableTextBlock) .Text(this, &SBlueprintBookmarks::STreeItemRow::GetItemNameText) .IsSelected(this, &STreeItemRow::IsSelectedExclusively) .OnTextCommitted(this, &STreeItemRow::OnNameTextCommitted);
209     Записывает в ItemPtr->OnRequestRenameDelegate значение FTreeViewItem::FOnRequestRename::CreateSP(InlineEditableTextWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
211     Записывает в TextWidget значение InlineEditableTextWidget
213   Иначе
215     Записывает в TextWidget значение SNew(STextBlock) .Text(this, &SBlueprintBookmarks::STreeItemRow::GetItemNameText) .Font(FAppStyle::GetFontStyle(ItemPtr->IsRootNode() ? "Bookmarks.TreeViewRootItemFont" : "Bookmarks.TreeViewItemFont"))
220   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ TextWidget.ToSharedRef() ]
232 Иначе
232   Если (InColumnName == "Graph")
234     Объявляет — const UEdGraph* GraphContext = nullptr;
236     Если (ItemPtr->IsBookmarkNode())
238       Если (ensure(ItemPtr->DocumentInfo))
240         Записывает в GraphContext значение Cast<UEdGraph>(ItemPtr->DocumentInfo->EditedObjectPath.ResolveObject())
243     Иначе
243       Если (ItemPtr->IsCommentNode())
245         Если (ensure(ItemPtr->DocumentInfo))
247           Если (const UEdGraphNode* NodeContext = Cast<UEdGraphNode>(ItemPtr->DocumentInfo->EditedObjectPath.ResolveObject()))
249             Записывает в GraphContext значение NodeContext->GetGraph()
254     Если (GraphContext)
256       Возвращает SNew(STextBlock) .Text_Lambda([GraphContext]() { return FText::FromName(GraphContext->GetFName()); }) .Font(FAppStyle::GetFontStyle("Bookmarks.TreeViewItemFont"))
262 Возвращает SNullWidget::NullWidget
```

<a id="sym-1044808"></a>

## SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn::__anonc9c53ee30102

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 257 · function

```
SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn::__anonc9c53ee30102()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [GraphContext]
257 Возвращает FText::FromName(GraphContext->GetFName())
```

<a id="sym-1044809"></a>

## SBlueprintBookmarks::STreeItemRow::GetItemNameText

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 265 · function

```
FText SBlueprintBookmarks::STreeItemRow::GetItemNameText() const
```

Границы Ctags · строки 265–268

```
267 Возвращает ItemPtr->BookmarkNode.DisplayName
```

<a id="sym-1044810"></a>

## SBlueprintBookmarks::STreeItemRow::OnNameTextCommitted

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 270 · function

```
void SBlueprintBookmarks::STreeItemRow::OnNameTextCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

Границы Ctags · строки 270–281

```
272 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorContext.Pin();
273 Если (BlueprintEditor.IsValid())
275   Объявляет — UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj();
276   Вызывает check(Blueprint)
278   Вызывает Blueprint->Modify()
279   Записывает в ItemPtr->BookmarkNode.DisplayName значение InNewName
```

<a id="sym-1044811"></a>

## SBlueprintBookmarks::OnFilterTextCommitted

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 283 · function

```
void SBlueprintBookmarks::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 283–288

```
285 Записывает в FilterText значение InText
287 Вызывает RefreshBookmarksTree()
```

<a id="sym-1044812"></a>

## SBlueprintBookmarks::OnDeleteSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 290 · function

```
void SBlueprintBookmarks::OnDeleteSelectedTreeViewItems()
```

AST · строки 290–304

```
292 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorContext.Pin();
293 Если (BlueprintEditor.IsValid())
295   Перебор — for(FTreeViewItemPtr SelectedItem : TreeViewWidget->GetSelectedItems())
298     Объявляет — const FGuid NodeGuid = SelectedItem->BookmarkNode.NodeGuid;
299     Вызывает BlueprintEditor->RemoveBookmark(NodeGuid, false)
302   Вызывает RefreshBookmarksTree()
```

<a id="sym-1044813"></a>

## SBlueprintBookmarks::CanDeleteSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 306 · function

```
bool SBlueprintBookmarks::CanDeleteSelectedTreeViewItems() const
```

AST · строки 306–323

```
308 Объявляет — TArray<FTreeViewItemPtr> SelectedItems = TreeViewWidget->GetSelectedItems();
309 Объявляет — bool bCanDelete = SelectedItems.Num() > 0;
310 Если (bCanDelete)
312   Перебор — for (FTreeViewItemPtr SelectedItem : SelectedItems)
314     Если (!SelectedItem->IsBookmarkNode())
316       Записывает в bCanDelete значение false
317       Выходит из ближайшего цикла или switch — break;
322 Возвращает bCanDelete
```

<a id="sym-1044814"></a>

## SBlueprintBookmarks::OnRenameSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 325 · function

```
void SBlueprintBookmarks::OnRenameSelectedTreeViewItems()
```

AST · строки 325–332

```
327 Объявляет — TArray<FTreeViewItemPtr> SelectedItems = TreeViewWidget->GetSelectedItems();
328 Если (SelectedItems.Num() == 1)
330   Вызывает SelectedItems[0]->OnRequestRenameDelegate.ExecuteIfBound()
```

<a id="sym-1044815"></a>

## SBlueprintBookmarks::CanRenameSelectedTreeViewItem

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 334 · function

```
bool SBlueprintBookmarks::CanRenameSelectedTreeViewItem() const
```

AST · строки 334–338

```
336 Объявляет — TArray<FTreeViewItemPtr> SelectedItems = TreeViewWidget->GetSelectedItems();
337 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->IsBookmarkNode()
```

<a id="sym-1044816"></a>

## SBlueprintBookmarks::OnGenerateTreeViewRow

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 340 · function

```
TSharedRef<ITableRow> SBlueprintBookmarks::OnGenerateTreeViewRow(FTreeViewItemPtr TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 340–346

```
342 Вызывает check(TreeItem.IsValid())
344 Возвращает SNew(STreeItemRow, OwnerTable, EditorContext) .ItemPtr(TreeItem)
```

<a id="sym-1044817"></a>

## SBlueprintBookmarks::OnGetTreeViewChildren

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 348 · function

```
void SBlueprintBookmarks::OnGetTreeViewChildren(FTreeViewItemPtr TreeItem,TArray<FTreeViewItemPtr> & OutChildren)
```

AST · строки 348–351

```
350 Обновляет OutChildren операцией += с TreeItem->Children
```

<a id="sym-1044818"></a>

## SBlueprintBookmarks::CanNavigateToSelection

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 353 · function

```
bool SBlueprintBookmarks::CanNavigateToSelection() const
```

AST · строки 353–370

```
355 Объявляет — TArray<FTreeViewItemPtr> SelectedItems = TreeViewWidget->GetSelectedItems();
356 Объявляет — bool bCanNavigate = SelectedItems.Num() > 0;
357 Если (bCanNavigate)
359   Перебор — for (FTreeViewItemPtr SelectedItem : SelectedItems)
361     Если (SelectedItem->DocumentInfo == nullptr)
363       Записывает в bCanNavigate значение false
364       Выходит из ближайшего цикла или switch — break;
369 Возвращает bCanNavigate
```

<a id="sym-1044819"></a>

## SBlueprintBookmarks::OnTreeViewItemDoubleClick

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 372 · function

```
void SBlueprintBookmarks::OnTreeViewItemDoubleClick(FTreeViewItemPtr TreeItem)
```

AST · строки 372–389

```
374 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorContext.Pin();
375 Если (BlueprintEditor.IsValid() && TreeItem->DocumentInfo)
377   Вызывает BlueprintEditor->JumpToHyperlink(TreeItem->DocumentInfo->EditedObjectPath.ResolveObject())
379   Если (TreeItem->IsBookmarkNode())
381     Объявляет — FGuid CurrentBookmarkId;
382     Вызывает BlueprintEditor->GetViewBookmark(CurrentBookmarkId)
383     Если (CurrentBookmarkId != TreeItem->BookmarkNode.NodeGuid)
385       Вызывает BlueprintEditor->SetViewLocation(TreeItem->DocumentInfo->SavedViewOffset, TreeItem->DocumentInfo->SavedZoomAmount, TreeItem->BookmarkNode.NodeGuid)
```

<a id="sym-1044820"></a>

## SBlueprintBookmarks::OnOpenTreeViewContextMenu

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 391 · function

```
TSharedPtr<SWidget> SBlueprintBookmarks::OnOpenTreeViewContextMenu()
```

AST · строки 391–413

```
393 Объявляет — TArray<FTreeViewItemPtr> SelectedItems = TreeViewWidget->GetSelectedItems();
394 Если (SelectedItems.Num() > 0)
396   Объявляет — FMenuBuilder ContextMenuBuilder(true, CommandList);
398   Вызывает ContextMenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
399   Вызывает ContextMenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
400   Вызывает ContextMenuBuilder.AddMenuEntry(LOCTEXT("ContextMenuItem_JumpToBookmark", "Jump to Bookmark"), LOCTEXT("ContextMenuItemTooltip_JumpToBookmark", "Navigate to this bookmark's location."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SBlueprintBookmarks::OnTreeViewItemDoubleClick, SelectedItems[0]), FCanExecuteAction::CreateSP(this, &SBlueprintBookmarks::CanNavigateToSelection) ) )
409   Возвращает ContextMenuBuilder.MakeWidget()
412 Возвращает SNullWidget::NullWidget
```

<a id="sym-1044821"></a>

## SBlueprintBookmarks::RefreshBookmarksTree

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 415 · function

```
void SBlueprintBookmarks::RefreshBookmarksTree()
```

AST · строки 415–522

```
417 Вызывает CommentNodes.Empty()
418 Вызывает CommentNodeInfo.Empty()
419 Вызывает TreeViewRootItems.Empty()
421 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
423 Объявляет — FTreeViewItemPtr BookmarksTreeViewRoot = MakeShareable(new FTreeViewItem(ETreeViewNodeType::Root, BookmarksRootNode));
424 Вызывает TreeViewRootItems.Add(BookmarksTreeViewRoot)
426 Вызывает TreeViewWidget->SetItemExpansion(BookmarksTreeViewRoot, true)
428 Объявляет — FTreeViewItemPtr CommentsTreeViewRoot;
429 Если (BlueprintEditorSettings->bIncludeCommentNodesInBookmarksTab)
431   Записывает в CommentsTreeViewRoot значение MakeShareable(new FTreeViewItem(ETreeViewNodeType::Root, CommentsRootNode))
432   Вызывает TreeViewRootItems.Add(CommentsTreeViewRoot)
435 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = EditorContext.Pin();
436 Если (BlueprintEditor.IsValid())
438   Объявляет — UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj();
439   Вызывает check(Blueprint)
441   Объявляет — const UEdGraph* FocusedGraph = BlueprintEditor->GetFocusedGraph();
442   Объявляет — const bool bCurrentGraphOnly = BlueprintEditorSettings->bShowBookmarksForCurrentDocumentOnlyInTab;
444   Объявляет — const FText& LocalFilterText = FilterText;
445   Объявляет — auto IsNodeFilteredOutLambda = [LocalFilterText](const FBPEditorBookmarkNode& InNode) { return !LocalFilterText.IsEmpty() && !InNode.DisplayName.ToString().Contains(LocalFilterText.ToString()); };
450   Перебор — for (FBPEditorBookmarkNode& BookmarkNode : BlueprintEditorSettings->BookmarkNodes)
452     Если (!IsNodeFilteredOutLambda(BookmarkNode))
454       Если (const FEditedDocumentInfo* BookmarkInfo = BlueprintEditorSettings->Bookmarks.Find(BookmarkNode.NodeGuid))
456         Если (const UEdGraph* GraphContext = Cast<UEdGraph>(BookmarkInfo->EditedObjectPath.ResolveObject()))
458           Если (Blueprint == FBlueprintEditorUtils::FindBlueprintForGraph(GraphContext))
460             Если (!bCurrentGraphOnly || (GraphContext == FocusedGraph))
462               Вызывает BookmarksTreeViewRoot->Children.Add(MakeShareable(new FTreeViewItem(ETreeViewNodeType::LocalBookmark, BookmarkNode, BookmarkInfo)))
470   Перебор — for (FBPEditorBookmarkNode& BookmarkNode : Blueprint->BookmarkNodes)
472     Если (!IsNodeFilteredOutLambda(BookmarkNode))
474       Объявляет — const FEditedDocumentInfo* BookmarkInfo = Blueprint->Bookmarks.Find(BookmarkNode.NodeGuid);
475       Если (!bCurrentGraphOnly || (BookmarkInfo && BookmarkInfo->EditedObjectPath.ResolveObject() == FocusedGraph))
477         Вызывает BookmarksTreeViewRoot->Children.Add(MakeShareable(new FTreeViewItem(ETreeViewNodeType::SharedBookmark, BookmarkNode, BookmarkInfo)))
482   Если (CommentsTreeViewRoot.IsValid())
484     Объявляет — TArray<UEdGraph*> AllGraphs;
485     Вызывает Blueprint->GetAllGraphs(AllGraphs)
487     Объявляет — TArray<UEdGraphNode_Comment*> GraphCommentNodes;
488     Перебор — for (UEdGraph* Graph : AllGraphs)
490       Если (!bCurrentGraphOnly || Graph == FocusedGraph)
492         Вызывает Graph->GetNodesOfClass(GraphCommentNodes)
496     Если (GraphCommentNodes.Num() > 0)
498       Вызывает CommentNodes.Reserve(GraphCommentNodes.Num())
499       Вызывает CommentNodeInfo.Reserve(GraphCommentNodes.Num())
501       Перебор — for (UEdGraphNode_Comment* GraphCommentNode : GraphCommentNodes)
503         Объявляет — FBPEditorBookmarkNode& CommentNode = *new(CommentNodes) FBPEditorBookmarkNode;
504         Записывает в CommentNode.NodeGuid значение FGuid::NewGuid()
505         Записывает в CommentNode.DisplayName значение GraphCommentNode->GetNodeTitle(ENodeTitleType::EditableTitle)
507         Объявляет — FEditedDocumentInfo& CommentInfo = CommentNodeInfo.Add(CommentNode.NodeGuid);
508         Записывает в CommentInfo.EditedObjectPath значение GraphCommentNode
510         Если (!IsNodeFilteredOutLambda(CommentNode))
512           Вызывает CommentsTreeViewRoot->Children.Add(MakeShareable(new FTreeViewItem(ETreeViewNodeType::Comment, CommentNode, &CommentInfo)))
517     Вызывает TreeViewWidget->SetItemExpansion(CommentsTreeViewRoot, true)
521 Вызывает TreeViewWidget->RequestTreeRefresh()
```

<a id="sym-1044822"></a>

## SBlueprintBookmarks::RefreshBookmarksTree::__anonc9c53ee30202

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 446 · function

```
SBlueprintBookmarks::RefreshBookmarksTree::__anonc9c53ee30202(const FBPEditorBookmarkNode& InNode)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [LocalFilterText]
447 Возвращает !LocalFilterText.IsEmpty() && !InNode.DisplayName.ToString().Contains(LocalFilterText.ToString())
```

<a id="sym-1044823"></a>

## SBlueprintBookmarks::IsShowCommentNodesChecked

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 524 · function

```
bool SBlueprintBookmarks::IsShowCommentNodesChecked() const
```

AST · строки 524–527

```
526 Возвращает GetDefault<UBlueprintEditorSettings>()->bIncludeCommentNodesInBookmarksTab
```

<a id="sym-1044824"></a>

## SBlueprintBookmarks::OnToggleShowCommentNodes

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 529 · function

```
void SBlueprintBookmarks::OnToggleShowCommentNodes()
```

AST · строки 529–537

```
531 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
532 Записывает в Settings->bIncludeCommentNodesInBookmarksTab значение !Settings->bIncludeCommentNodesInBookmarksTab
533 Вызывает Settings->PostEditChange()
534 Вызывает Settings->SaveConfig()
536 Вызывает RefreshBookmarksTree()
```

<a id="sym-1044825"></a>

## SBlueprintBookmarks::IsShowBookmarksForCurrentDocumentOnlyChecked

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 539 · function

```
bool SBlueprintBookmarks::IsShowBookmarksForCurrentDocumentOnlyChecked() const
```

AST · строки 539–542

```
541 Возвращает GetDefault<UBlueprintEditorSettings>()->bShowBookmarksForCurrentDocumentOnlyInTab
```

<a id="sym-1044826"></a>

## SBlueprintBookmarks::OnToggleShowBookmarksForCurrentDocumentOnly

Source/Editor/Kismet/Private/SBlueprintBookmarks.cpp, строка 544 · function

```
void SBlueprintBookmarks::OnToggleShowBookmarksForCurrentDocumentOnly()
```

AST · строки 544–552

```
546 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
547 Записывает в Settings->bShowBookmarksForCurrentDocumentOnlyInTab значение !Settings->bShowBookmarksForCurrentDocumentOnlyInTab
548 Вызывает Settings->PostEditChange()
549 Вызывает Settings->SaveConfig()
551 Вызывает RefreshBookmarksTree()
```

<a id="sym-1044827"></a>

## SBlueprintBookmarks::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 38 · function

```
SBlueprintBookmarks::SLATE_BEGIN_ARGS(SBlueprintBookmarks)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1044828"></a>

## SBlueprintBookmarks::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 40 · prototype

```
SBlueprintBookmarks::SLATE_ARGUMENT(TSharedPtr<FBlueprintEditor>,EditorContext)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1044829"></a>

## SBlueprintBookmarks::RefreshBookmarksTree

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 44 · prototype

```
void SBlueprintBookmarks::RefreshBookmarksTree()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044821)

<a id="sym-1044830"></a>

## SBlueprintBookmarks::FTreeViewItem::DECLARE_DELEGATE

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 58 · prototype

```
SBlueprintBookmarks::FTreeViewItem::DECLARE_DELEGATE(FOnRequestRename)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRename). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1044831"></a>

## SBlueprintBookmarks::FTreeViewItem::FTreeViewItem

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 66 · function

```
SBlueprintBookmarks::FTreeViewItem::FTreeViewItem(ETreeViewNodeType InNodeType,FBPEditorBookmarkNode & InBookmarkNode,const FEditedDocumentInfo * InDocumentInfo=nullptr)
```

AST · строки 66–70

```
67 Инициализирует — :NodeType(InNodeType) ,BookmarkNode(InBookmarkNode) ,DocumentInfo(InDocumentInfo)
70 Пустое тело функции.
```

<a id="sym-1044832"></a>

## SBlueprintBookmarks::FTreeViewItem::IsRootNode

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 72 · function

```
bool SBlueprintBookmarks::FTreeViewItem::IsRootNode() const
```

Результат определяет оператор == для левого операнда NodeType и правого операнда ETreeViewNodeType::Root.

AST · строки 72–75

```
74 Возвращает NodeType == ETreeViewNodeType::Root
```

<a id="sym-1044833"></a>

## SBlueprintBookmarks::FTreeViewItem::IsBookmarkNode

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 77 · function

```
bool SBlueprintBookmarks::FTreeViewItem::IsBookmarkNode() const
```

AST · строки 77–80

```
79 Возвращает NodeType == ETreeViewNodeType::LocalBookmark || NodeType == ETreeViewNodeType::SharedBookmark
```

<a id="sym-1044834"></a>

## SBlueprintBookmarks::FTreeViewItem::IsCommentNode

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 82 · function

```
bool SBlueprintBookmarks::FTreeViewItem::IsCommentNode() const
```

Результат определяет оператор == для левого операнда NodeType и правого операнда ETreeViewNodeType::Comment.

AST · строки 82–85

```
84 Возвращает NodeType == ETreeViewNodeType::Comment
```

<a id="sym-1044835"></a>

## SBlueprintBookmarks::FTreeViewItem::IsFolderNode

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 87 · function

```
bool SBlueprintBookmarks::FTreeViewItem::IsFolderNode() const
```

Результат определяет оператор == для левого операнда NodeType и правого операнда ETreeViewNodeType::Folder.

AST · строки 87–90

```
89 Возвращает NodeType == ETreeViewNodeType::Folder
```

<a id="sym-1044836"></a>

## SBlueprintBookmarks::STreeItemRow::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 98 · function

```
SBlueprintBookmarks::STreeItemRow::SLATE_BEGIN_ARGS(STreeItemRow)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1044837"></a>

## SBlueprintBookmarks::STreeItemRow::SLATE_ARGUMENT

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 99 · prototype

```
SBlueprintBookmarks::STreeItemRow::SLATE_ARGUMENT(FTreeViewItemPtr,ItemPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1044838"></a>

## SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 103 · prototype

```
TSharedRef<SWidget> SBlueprintBookmarks::STreeItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044807)

<a id="sym-1044839"></a>

## SBlueprintBookmarks::STreeItemRow::GetItemNameText

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 106 · prototype

```
FText SBlueprintBookmarks::STreeItemRow::GetItemNameText() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044809)

<a id="sym-1044840"></a>

## SBlueprintBookmarks::STreeItemRow::OnNameTextCommitted

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 107 · prototype

```
void SBlueprintBookmarks::STreeItemRow::OnNameTextCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044810)

<a id="sym-1044841"></a>

## SBlueprintBookmarks::OnFilterTextCommitted

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 114 · prototype

```
void SBlueprintBookmarks::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044811)

<a id="sym-1044842"></a>

## SBlueprintBookmarks::OnDeleteSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 116 · prototype

```
void SBlueprintBookmarks::OnDeleteSelectedTreeViewItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044812)

<a id="sym-1044843"></a>

## SBlueprintBookmarks::CanDeleteSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 117 · prototype

```
bool SBlueprintBookmarks::CanDeleteSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044813)

<a id="sym-1044844"></a>

## SBlueprintBookmarks::OnRenameSelectedTreeViewItems

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 118 · prototype

```
void SBlueprintBookmarks::OnRenameSelectedTreeViewItems()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044814)

<a id="sym-1044845"></a>

## SBlueprintBookmarks::CanRenameSelectedTreeViewItem

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 119 · prototype

```
bool SBlueprintBookmarks::CanRenameSelectedTreeViewItem() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044815)

<a id="sym-1044846"></a>

## SBlueprintBookmarks::CanNavigateToSelection

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 121 · prototype

```
bool SBlueprintBookmarks::CanNavigateToSelection() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044818)

<a id="sym-1044847"></a>

## SBlueprintBookmarks::OnGenerateTreeViewRow

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 122 · prototype

```
TSharedRef<ITableRow> SBlueprintBookmarks::OnGenerateTreeViewRow(FTreeViewItemPtr TreeItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044816)

<a id="sym-1044848"></a>

## SBlueprintBookmarks::OnGetTreeViewChildren

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 123 · prototype

```
void SBlueprintBookmarks::OnGetTreeViewChildren(FTreeViewItemPtr TreeItem,TArray<FTreeViewItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044817)

<a id="sym-1044849"></a>

## SBlueprintBookmarks::OnTreeViewItemDoubleClick

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 124 · prototype

```
void SBlueprintBookmarks::OnTreeViewItemDoubleClick(FTreeViewItemPtr TreeItem)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044819)

<a id="sym-1044850"></a>

## SBlueprintBookmarks::OnOpenTreeViewContextMenu

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 125 · prototype

```
TSharedPtr<SWidget> SBlueprintBookmarks::OnOpenTreeViewContextMenu()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044820)

<a id="sym-1044851"></a>

## SBlueprintBookmarks::IsShowCommentNodesChecked

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 127 · prototype

```
bool SBlueprintBookmarks::IsShowCommentNodesChecked() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044823)

<a id="sym-1044852"></a>

## SBlueprintBookmarks::OnToggleShowCommentNodes

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 128 · prototype

```
void SBlueprintBookmarks::OnToggleShowCommentNodes()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044824)

<a id="sym-1044853"></a>

## SBlueprintBookmarks::IsShowBookmarksForCurrentDocumentOnlyChecked

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 130 · prototype

```
bool SBlueprintBookmarks::IsShowBookmarksForCurrentDocumentOnlyChecked() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044825)

<a id="sym-1044854"></a>

## SBlueprintBookmarks::OnToggleShowBookmarksForCurrentDocumentOnly

Source/Editor/Kismet/Private/SBlueprintBookmarks.h, строка 131 · prototype

```
void SBlueprintBookmarks::OnToggleShowBookmarksForCurrentDocumentOnly()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044826)

<a id="sym-1044855"></a>

## ContextMenuTargetProfileImpl::HasExecPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 67 · prototype

```
bool ContextMenuTargetProfileImpl::HasExecPinContext(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044866)

Комментарий исходника

```
Query methods to check and see if the user is dragging off a specific pin
type (for the context menu).

@param  MenuContext    Defines the context from which the menu was requested.
@return True if the context contains a pin matching the type in question, otherwise false.
```

<a id="sym-1044856"></a>

## ContextMenuTargetProfileImpl::HasComponentPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 68 · prototype

```
bool ContextMenuTargetProfileImpl::HasComponentPinContext(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044867)

<a id="sym-1044857"></a>

## ContextMenuTargetProfileImpl::HasObjectPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 69 · prototype

```
bool ContextMenuTargetProfileImpl::HasObjectPinContext(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044868)

<a id="sym-1044858"></a>

## ContextMenuTargetProfileImpl::HasClassPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 70 · prototype

```
bool ContextMenuTargetProfileImpl::HasClassPinContext(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044869)

<a id="sym-1044859"></a>

## ContextMenuTargetProfileImpl::HasInterfacePinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 71 · prototype

```
bool ContextMenuTargetProfileImpl::HasInterfacePinContext(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044870)

<a id="sym-1044860"></a>

## ContextMenuTargetProfileImpl::IsObjectPin

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 73 · prototype

```
bool ContextMenuTargetProfileImpl::IsObjectPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044871)

<a id="sym-1044861"></a>

## ContextMenuTargetProfileImpl::GetPinClass

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 74 · prototype

```
UClass * ContextMenuTargetProfileImpl::GetPinClass(UEdGraphPin const * Pin)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044872)

<a id="sym-1044862"></a>

## ContextMenuTargetProfileImpl::HasAnyExposedComponents

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 75 · prototype

```
bool ContextMenuTargetProfileImpl::HasAnyExposedComponents(UClass * TargetClass)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044873)

<a id="sym-1044863"></a>

## ContextMenuTargetProfileImpl::GetProfileDescription

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 81 · prototype

```
FText ContextMenuTargetProfileImpl::GetProfileDescription(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044874)

Комментарий исходника

```
Returns a user facing description that provides a short succinct title,
discerning this profile from others.
```

<a id="sym-1044864"></a>

## ContextMenuTargetProfileImpl::GetIncompatibleTargetFlags

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 86 · prototype

```
uint32 ContextMenuTargetProfileImpl::GetIncompatibleTargetFlags(const FBlueprintActionContext & MenuContext,uint32 & HasComponentsMaskOut)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044875)

Комментарий исходника

```
Determines which target options are unused, given the current context.
```

<a id="sym-1044865"></a>

## ContextMenuTargetProfileImpl::GetProfileSaveName

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 92 · prototype

```
FString ContextMenuTargetProfileImpl::GetProfileSaveName(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044876)

Комментарий исходника

```
Controls how user set targets are saved. Determines how to split context 
scenarios by providing a separate save name for each.
```

<a id="sym-1044866"></a>

## ContextMenuTargetProfileImpl::HasExecPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 96 · function

```
bool ContextMenuTargetProfileImpl::HasExecPinContext(const FBlueprintActionContext & MenuContext)
```

AST · строки 96–107

```
98 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
99 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
101   Если (K2Schema->IsExecPin(*ContextPin))
103     Возвращает true
106 Возвращает false
```

<a id="sym-1044867"></a>

## ContextMenuTargetProfileImpl::HasComponentPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 110 · function

```
bool ContextMenuTargetProfileImpl::HasComponentPinContext(const FBlueprintActionContext & MenuContext)
```

AST · строки 110–122

```
112 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
113 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
115   Объявляет — UClass* PinClass = GetPinClass(ContextPin);
116   Если ((PinClass != nullptr) && PinClass->IsChildOf<UActorComponent>())
118     Возвращает true
121 Возвращает false
```

<a id="sym-1044868"></a>

## ContextMenuTargetProfileImpl::HasObjectPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 125 · function

```
bool ContextMenuTargetProfileImpl::HasObjectPinContext(const FBlueprintActionContext & MenuContext)
```

AST · строки 125–135

```
127 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
129   Если (IsObjectPin(ContextPin))
131     Возвращает true
134 Возвращает false
```

<a id="sym-1044869"></a>

## ContextMenuTargetProfileImpl::HasClassPinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 138 · function

```
bool ContextMenuTargetProfileImpl::HasClassPinContext(const FBlueprintActionContext & MenuContext)
```

AST · строки 138–148

```
140 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
142   Если (ContextPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Class)
144     Возвращает true
147 Возвращает false
```

<a id="sym-1044870"></a>

## ContextMenuTargetProfileImpl::HasInterfacePinContext

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 151 · function

```
bool ContextMenuTargetProfileImpl::HasInterfacePinContext(const FBlueprintActionContext & MenuContext)
```

AST · строки 151–161

```
153 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
155   Если (ContextPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
157     Возвращает true
160 Возвращает false
```

<a id="sym-1044871"></a>

## ContextMenuTargetProfileImpl::IsObjectPin

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 164 · function

```
bool ContextMenuTargetProfileImpl::IsObjectPin(UEdGraphPin * Pin)
```

AST · строки 164–167

```
166 Возвращает GetPinClass(Pin) != nullptr
```

<a id="sym-1044872"></a>

## ContextMenuTargetProfileImpl::GetPinClass

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 170 · function

```
UClass * ContextMenuTargetProfileImpl::GetPinClass(UEdGraphPin const * Pin)
```

AST · строки 170–200

```
172 Объявляет — UClass* PinObjClass = nullptr;
174 Объявляет — FEdGraphPinType const& PinType = Pin->PinType;
175 Если ((PinType.PinCategory == UEdGraphSchema_K2::PC_Object) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Interface))
178   Объявляет — bool const bIsSelfPin = !PinType.PinSubCategoryObject.IsValid();
179   Если (bIsSelfPin)
181     Записывает в PinObjClass значение CastChecked<UK2Node>(Pin->GetOwningNode())->GetBlueprint()->SkeletonGeneratedClass
183   Иначе
185     Записывает в PinObjClass значение Cast<UClass>(PinType.PinSubCategoryObject.Get())
186     Если (PinObjClass != nullptr)
188       Если (UBlueprint* ClassBlueprint = Cast<UBlueprint>(PinObjClass->ClassGeneratedBy))
190         Если (ClassBlueprint->SkeletonGeneratedClass != nullptr)
192           Записывает в PinObjClass значение ClassBlueprint->SkeletonGeneratedClass
199 Возвращает PinObjClass
```

<a id="sym-1044873"></a>

## ContextMenuTargetProfileImpl::HasAnyExposedComponents

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 203 · function

```
bool ContextMenuTargetProfileImpl::HasAnyExposedComponents(UClass * TargetClass)
```

AST · строки 203–216

```
205 Цикл — for (TFieldIterator<FObjectProperty> PropertyIt(TargetClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
207   Объявляет — FObjectProperty* ObjectProperty = *PropertyIt;
208   Если (!ObjectProperty->HasAnyPropertyFlags(CPF_BlueprintVisible) || !ObjectProperty->PropertyClass->IsChildOf<UActorComponent>())
210     Переходит к следующей итерации — continue;
213   Возвращает true
215 Возвращает false
```

<a id="sym-1044874"></a>

## ContextMenuTargetProfileImpl::GetProfileDescription

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 219 · function

```
FText ContextMenuTargetProfileImpl::GetProfileDescription(const FBlueprintActionContext & MenuContext)
```

AST · строки 219–253

```
221 Если (MenuContext.Pins.Num() == 0)
223   Возвращает LOCTEXT("BlueprintContextTarget", "Blueprint Context Target(s)")
225 Иначе
225   Если (HasComponentPinContext(MenuContext))
227     Возвращает LOCTEXT("ComponentContextTarget", "Component Context Target(s)")
237   Иначе
237     Если (HasObjectPinContext(MenuContext))
239       Возвращает LOCTEXT("ObjectContextTarget", "Object Context Target(s)")
241     Иначе
241       Если (HasExecPinContext(MenuContext))
243         Возвращает LOCTEXT("ExecContextTarget", "Exec Context Target(s)")
245       Иначе
251         Возвращает LOCTEXT("PODPinContextTarget", "Pin Context Target(s)")
```

<a id="sym-1044875"></a>

## ContextMenuTargetProfileImpl::GetIncompatibleTargetFlags

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 256 · function

```
uint32 ContextMenuTargetProfileImpl::GetIncompatibleTargetFlags(const FBlueprintActionContext & MenuContext,uint32 & HasComponentsMaskOut)
```

AST · строки 256–331

```
258 Объявляет — uint32 IncompatibleFlags = (EContextTargetFlags::TARGET_NodeTarget | EContextTargetFlags::TARGET_PinObject | EContextTargetFlags::TARGET_SiblingPinObjects | EContextTargetFlags::TARGET_SubComponents);
261 Объявляет — TArray<UClass*> BlueprintClasses;
263 Записывает в HasComponentsMaskOut значение 0
264 Перебор — for (UBlueprint* Blueprint : MenuContext.Blueprints)
266   Объявляет — UClass* BpClass = Blueprint->SkeletonGeneratedClass;
267   Вызывает BlueprintClasses.Add(BpClass)
269   Если (HasAnyExposedComponents(BpClass))
271     Обновляет HasComponentsMaskOut операцией |= с EContextTargetFlags::TARGET_Blueprint
275 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
276 Перебор — for (UEdGraphPin* ContextPin : MenuContext.Pins)
278   Объявляет — UEdGraphNode* OwnerNode = ContextPin->GetOwningNodeUnchecked();
279   Если (OwnerNode != nullptr)
281     Объявляет — UEdGraphPin* SelfPin = K2Schema->FindSelfPin(*OwnerNode, EGPD_Input);
282     Объявляет — UClass* SelfClass = (SelfPin != nullptr) ? GetPinClass(SelfPin) : nullptr;
285     Объявляет — bool const bHasUniqueTarget = (SelfPin != nullptr) && !SelfPin->bHidden;
287     Если (bHasUniqueTarget)
289       Обновляет IncompatibleFlags операцией &= с ~EContextTargetFlags::TARGET_NodeTarget
290       Если (HasAnyExposedComponents(SelfClass))
292         Обновляет HasComponentsMaskOut операцией |= с EContextTargetFlags::TARGET_NodeTarget
296     Перебор — for (UEdGraphPin* SiblingPin : OwnerNode->Pins)
298       Объявляет — UClass* PinClass = GetPinClass(SiblingPin);
299       Если ((SiblingPin != ContextPin) && (SiblingPin->Direction == EGPD_Output) && (PinClass != nullptr))
301         Обновляет IncompatibleFlags операцией &= с ~EContextTargetFlags::TARGET_SiblingPinObjects
302         Если (HasAnyExposedComponents(PinClass))
304           Обновляет HasComponentsMaskOut операцией |= с EContextTargetFlags::TARGET_SiblingPinObjects
310   Если (ContextPin->Direction == EGPD_Input)
312     Переходит к следующей итерации — continue;
315   Если (UClass* PinClass = GetPinClass(ContextPin))
317     Обновляет IncompatibleFlags операцией &= с ~EContextTargetFlags::TARGET_PinObject
318     Если (HasAnyExposedComponents(PinClass))
320       Обновляет HasComponentsMaskOut операцией |= с EContextTargetFlags::TARGET_PinObject
325 Если ((HasComponentsMaskOut != 0) && !HasComponentPinContext(MenuContext))
327   Обновляет IncompatibleFlags операцией &= с ~EContextTargetFlags::TARGET_SubComponents
330 Возвращает IncompatibleFlags
```

<a id="sym-1044876"></a>

## ContextMenuTargetProfileImpl::GetProfileSaveName

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 335 · function

```
FString ContextMenuTargetProfileImpl::GetProfileSaveName(const FBlueprintActionContext & MenuContext)
```

AST · строки 335–380

```
337 Объявляет — const UBlueprintEditorSettings* BpSettings = GetDefault<UBlueprintEditorSettings>();
338 Если (!BpSettings->bSplitContextTargetSettings)
340   Возвращает ContextMenuTargetProfileImpl::SharedProfileName
343 Если (MenuContext.Pins.Num() == 0)
345   Возвращает TEXT("NoPinProfile")
347 Иначе
347   Если (HasExecPinContext(MenuContext))
349     Возвращает TEXT("ExecPinProfile")
351   Иначе
351     Если (HasComponentPinContext(MenuContext))
353       Возвращает TEXT("ComponentPinProfile")
364 Объявляет — uint32 HasComponentMask = 0;
365 Объявляет — uint32 IncompatibleTargetFlags = GetIncompatibleTargetFlags(MenuContext, HasComponentMask);
366 Возвращает FString::Printf(TEXT("MenuProfile_%d"), IncompatibleTargetFlags)
```

<a id="sym-1044877"></a>

## FContextMenuTargetProfile::FContextMenuTargetProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 383 · function

```
FContextMenuTargetProfile::FContextMenuTargetProfile()
```

AST · строки 383–389

```
384 Инициализирует — : ProfileSaveName(TEXT("Default")) , HasComponentsMask(0) , IncompatibleTargetFlags(0) , SavedTargetFlags(~IncompatibleTargetFlags)
388 Пустое тело функции.
```

<a id="sym-1044878"></a>

## FContextMenuTargetProfile::FContextMenuTargetProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 392 · function

```
FContextMenuTargetProfile::FContextMenuTargetProfile(const FBlueprintActionContext & MenuContext)
```

AST · строки 392–421

```
393 Инициализирует — : ProfileSaveName(ContextMenuTargetProfileImpl::GetProfileSaveName(MenuContext)) , HasComponentsMask(0) , IncompatibleTargetFlags(ContextMenuTargetProfileImpl::GetIncompatibleTargetFlags(MenuContext, HasComponentsMask)) , SavedTargetFlags(~IncompatibleTargetFlags)
398 Объявляет — const UBlueprintEditorSettings* BpSettings = GetDefault<UBlueprintEditorSettings>();
399 Объявляет — FString const BpConfigKey = BpSettings->GetClass()->GetPathName();
401 Объявляет — bool bOldUseTargetContextForNodeMenu = true;
402 Если (GConfig->GetBool(*BpConfigKey, TEXT("bUseTargetContextForNodeMenu"), bOldUseTargetContextForNodeMenu, GEditorPerProjectIni) && !bOldUseTargetContextForNodeMenu)
404   Записывает в SavedTargetFlags значение 0
407 Если (BpSettings->bEnableNamespaceFilteringFeatures)
410   Обновляет SavedTargetFlags операцией &= с ~EContextTargetFlags::TARGET_NonImportedTypes
413 Если (!LoadProfile())
416   Объявляет — FString CachedProfileSaveName = ProfileSaveName;
417   Записывает в ProfileSaveName значение ContextMenuTargetProfileImpl::SharedProfileName
418   Вызывает LoadProfile()
419   Записывает в ProfileSaveName значение CachedProfileSaveName
```

<a id="sym-1044879"></a>

## FContextMenuTargetProfile::GetContextTargetMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 424 · function

```
uint32 FContextMenuTargetProfile::GetContextTargetMask() const
```

AST · строки 424–427

```
426 Возвращает SavedTargetFlags & ~IncompatibleTargetFlags
```

<a id="sym-1044880"></a>

## FContextMenuTargetProfile::SetContextTarget

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 430 · function

```
void FContextMenuTargetProfile::SetContextTarget(EContextTargetFlags::Type Flag,bool bClear)
```

AST · строки 430–441

```
432 Если (bClear)
434   Обновляет SavedTargetFlags операцией &= с ~Flag
436 Иначе
438   Обновляет SavedTargetFlags операцией |= с Flag
440 Вызывает SaveProfile()
```

<a id="sym-1044881"></a>

## FContextMenuTargetProfile::GetIncompatibleTargetsMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 444 · function

```
uint32 FContextMenuTargetProfile::GetIncompatibleTargetsMask() const
```

AST · строки 444–447

```
446 Возвращает IncompatibleTargetFlags
```

<a id="sym-1044882"></a>

## FContextMenuTargetProfile::IsTargetEnabled

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 450 · function

```
bool FContextMenuTargetProfile::IsTargetEnabled(EContextTargetFlags::Type Flag) const
```

AST · строки 450–461

```
452 Если (IncompatibleTargetFlags & Flag)
454   Возвращает false
456 Иначе
456   Если (Flag == EContextTargetFlags::TARGET_SubComponents)
458     Возвращает ((SavedTargetFlags|EContextTargetFlags::TARGET_Blueprint) & HasComponentsMask) != 0
460 Возвращает true
```

<a id="sym-1044883"></a>

## FContextMenuTargetProfile::SaveProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 464 · function

```
void FContextMenuTargetProfile::SaveProfile() const
```

AST · строки 464–474

```
469 Объявляет — uint32 const GreatestUsedFlag = (EContextTargetFlags::ContextTargetFlagsEnd & ~1);
470 Объявляет — uint32 const UnusedFlasgMask = ((0xFFFFFFFF & GreatestUsedFlag) & ~GreatestUsedFlag);
471 Объявляет — uint32 const SaveValue = UnusedFlasgMask | SavedTargetFlags;
473 Вызывает GConfig->SetInt(*ContextMenuTargetProfileImpl::ConfigSection, *ProfileSaveName, SaveValue, GEditorIni)
```

<a id="sym-1044884"></a>

## FContextMenuTargetProfile::LoadProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 477 · function

```
bool FContextMenuTargetProfile::LoadProfile()
```

AST · строки 477–499

```
479 Объявляет — int32 SavedFlags = SavedTargetFlags;
480 Если (GConfig->GetInt(*ContextMenuTargetProfileImpl::ConfigSection, *ProfileSaveName, SavedFlags, GEditorIni))
482   Записывает в SavedTargetFlags значение SavedFlags
484   Объявляет — uint32 const GreatestUsedFlag = (EContextTargetFlags::ContextTargetFlagsEnd & ~1);
485   Объявляет — uint32 const LowestUnusedFlag = GreatestUsedFlag << 1;
488   Если ((SavedFlags & LowestUnusedFlag) == 0)
490     Объявляет — uint32 const OriginalFlagsMask = EContextTargetFlags::TARGET_Blueprint | EContextTargetFlags::TARGET_SubComponents | EContextTargetFlags::TARGET_NodeTarget | EContextTargetFlags::TARGET_PinObject | EContextTargetFlags::TARGET_SiblingPinObjects;
493     Записывает в SavedTargetFlags значение (0xFFFFFFFF & ~OriginalFlagsMask) | SavedFlags
496   Возвращает true
498 Возвращает false
```

<a id="sym-1044885"></a>

## BlueprintContextTargetMenuImpl::GetContextTargetDisplayName

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 508 · function

```
FText BlueprintContextTargetMenuImpl::GetContextTargetDisplayName(const UEnum * Enum,int32 EnumIndex)
```

AST · строки 508–515

```
510 Если (Enum != nullptr)
512   Возвращает Enum->GetDisplayNameTextByIndex(EnumIndex)
514 Возвращает LOCTEXT("UnrecognizedTarget", "Error: <UNRECOGNIZED>")
```

<a id="sym-1044886"></a>

## SBlueprintContextTargetMenu::Construct

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 519 · function

```
void SBlueprintContextTargetMenu::Construct(const FArguments & InArgs,const FBlueprintActionContext & MenuContext)
```

AST · строки 519–656

```
521 Записывает в TargetProfile значение FContextMenuTargetProfile(MenuContext)
522 Записывает в OnTargetMaskChanged значение InArgs._OnTargetMaskChanged
524 Объявляет — FSlateFontInfo HeaderFontStyle = FAppStyle::GetFontStyle("BlueprintEditor.ActionMenu.ContextDescriptionFont");
525 Обновляет HeaderFontStyle.Size операцией -= с 2
526 Объявляет — const FText HeaderText = ContextMenuTargetProfileImpl::GetProfileDescription(MenuContext);
528 Объявляет — const FText MenuToolTip = LOCTEXT("MenuToolTip", "Select whose functions/variables you want to see.\nNOTE: Unchecking everything is akin to 'SHOW EVERYTHING' (you're choosing to have NO target context and to not limit the scope)");
530 Объявляет — TSharedRef<SWidget> CustomContentWidget = InArgs._CustomTargetContent.Widget;
531 Если (CustomContentWidget != SNullWidget::NullWidget)
533   Операция — SAssignNew(CustomContentWidget, SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ CustomContentWidget ] ]
551 Объявляет — TSharedPtr<SHorizontalBox> MenuBody;
552 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5.f) .ToolTipText(MenuToolTip) [ SNew(SBox) .MinDesiredWidth(200.0f) .ToolTipText(MenuToolTip) .Padding(FMargin(0.f, 0.f, 0.f, 18.f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) [ SNew(STextBlock) .Text(HeaderText) .Font(HeaderFontStyle) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(MenuBody, SHorizontalBox) .ToolTipText(MenuToolTip) ] +SVerticalBox::Slot() .AutoHeight() [ CustomContentWidget ] ] ] )
592 Объявляет — const uint32 ColumnCount = 2;
593 Объявляет — TSharedPtr<SVerticalBox> Columns[ColumnCount];
595 Цикл — for (int32 Col = 0; Col < ColumnCount; ++Col)
597   Операция — MenuBody->AddSlot() .AutoWidth() [ SAssignNew(Columns[Col], SVerticalBox) .ToolTipText(MenuToolTip) ]
605 Объявляет — const UEnum* TargetEnum = StaticEnum<EContextTargetFlags::Type>();
606 Объявляет — const uint32 GreatestFlag = (EContextTargetFlags::ContextTargetFlagsEnd & ~1);
608 Объявляет — int32 ColIndex = 0;
609 Цикл — for (int32 BitMaskOffset = 0; (1 << BitMaskOffset) <= GreatestFlag; ++BitMaskOffset)
611   Объявляет — EContextTargetFlags::Type ContextTarget = (EContextTargetFlags::Type)(1 << BitMaskOffset);
613   Если (TargetEnum && TargetEnum->HasMetaData(TEXT("Hidden"), ContextTarget))
615     Переходит к следующей итерации — continue;
619   Если (ContextTarget == EContextTargetFlags::TARGET_NonImportedTypes && !GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceFilteringFeatures)
621     Переходит к следующей итерации — continue;
624   Объявляет — const FText MenuName = BlueprintContextTargetMenuImpl::GetContextTargetDisplayName(TargetEnum, BitMaskOffset);
625   Объявляет — const FContextMenuTargetProfile& ProfileRef = TargetProfile;
627   Операция — Columns[ColIndex]->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .Padding(3.f, 2.5f) [ SNew(SCheckBox) .IsEnabled_Raw(&TargetProfile, &FContextMenuTargetProfile::IsTargetEnabled, ContextTarget) .IsChecked(this, &SBlueprintContextTargetMenu::GetTargetCheckedState, ContextTarget) .OnCheckStateChanged(this, &SBlueprintContextTargetMenu::OnTargetCheckStateChanged, ContextTarget) .ToolTipText_Lambda([TargetEnum, BitMaskOffset, ContextTarget, &ProfileRef]()->FText { if (!ProfileRef.IsTargetEnabled(ContextTarget)) { return LOCTEXT("DisabledTargetTooltip", "This target is invalid or redundant for this context."); } else if (TargetEnum != nullptr) { return TargetEnum->GetToolTipTextByIndex(BitMaskOffset); } return LOCTEXT("GenericTargetTooltip", "Include variables/functions that belong to this target."); }) [ SNew(STextBlock).Text(MenuName) ] ]
654   Записывает в ColIndex значение (ColIndex + 1) % ColumnCount
```

<a id="sym-1044887"></a>

## SBlueprintContextTargetMenu::Construct::__anon3f9b533b0102

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 637 · function

```
FText SBlueprintContextTargetMenu::Construct::__anon3f9b533b0102()
```

Лямбда AST · строки 637–647

```
636 Захват лямбды — [TargetEnum, BitMaskOffset, ContextTarget, &ProfileRef]
638 Если (!ProfileRef.IsTargetEnabled(ContextTarget))
640   Возвращает LOCTEXT("DisabledTargetTooltip", "This target is invalid or redundant for this context.")
642 Иначе
642   Если (TargetEnum != nullptr)
644     Возвращает TargetEnum->GetToolTipTextByIndex(BitMaskOffset)
646 Возвращает LOCTEXT("GenericTargetTooltip", "Include variables/functions that belong to this target.")
```

<a id="sym-1044888"></a>

## SBlueprintContextTargetMenu::GetContextTargetMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 659 · function

```
uint32 SBlueprintContextTargetMenu::GetContextTargetMask() const
```

Возвращает результат TargetProfile.GetContextTargetMask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает TargetProfile.GetContextTargetMask()
```

<a id="sym-1044889"></a>

## SBlueprintContextTargetMenu::OnTargetCheckStateChanged

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 665 · function

```
void SBlueprintContextTargetMenu::OnTargetCheckStateChanged(const ECheckBoxState NewCheckedState,EContextTargetFlags::Type ContextTarget)
```

AST · строки 665–669

```
667 Вызывает TargetProfile.SetContextTarget(ContextTarget, (NewCheckedState != ECheckBoxState::Checked))
668 Вызывает OnTargetMaskChanged.ExecuteIfBound(TargetProfile.GetContextTargetMask())
```

<a id="sym-1044890"></a>

## SBlueprintContextTargetMenu::GetTargetCheckedState

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.cpp, строка 672 · function

```
ECheckBoxState SBlueprintContextTargetMenu::GetTargetCheckedState(EContextTargetFlags::Type ContextTarget) const
```

AST · строки 672–675

```
674 Возвращает ((TargetProfile.GetContextTargetMask() & ContextTarget) != 0) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1044891"></a>

## FContextMenuTargetProfile::FContextMenuTargetProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 24 · prototype

```
FContextMenuTargetProfile::FContextMenuTargetProfile()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044877)

<a id="sym-1044892"></a>

## FContextMenuTargetProfile::FContextMenuTargetProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 25 · prototype

```
FContextMenuTargetProfile::FContextMenuTargetProfile(const FBlueprintActionContext & MenuContext)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044878)

<a id="sym-1044893"></a>

## FContextMenuTargetProfile::GetContextTargetMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 27 · prototype

```
uint32 FContextMenuTargetProfile::GetContextTargetMask() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044879)

<a id="sym-1044894"></a>

## FContextMenuTargetProfile::SetContextTarget

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 28 · prototype

```
void FContextMenuTargetProfile::SetContextTarget(EContextTargetFlags::Type Flag,bool bClear=false)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044880)

<a id="sym-1044895"></a>

## FContextMenuTargetProfile::GetIncompatibleTargetsMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 29 · prototype

```
uint32 FContextMenuTargetProfile::GetIncompatibleTargetsMask() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044881)

<a id="sym-1044896"></a>

## FContextMenuTargetProfile::IsTargetEnabled

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 31 · prototype

```
bool FContextMenuTargetProfile::IsTargetEnabled(EContextTargetFlags::Type Flag) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044882)

<a id="sym-1044897"></a>

## FContextMenuTargetProfile::SaveProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 34 · prototype

```
void FContextMenuTargetProfile::SaveProfile() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044883)

<a id="sym-1044898"></a>

## FContextMenuTargetProfile::LoadProfile

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 35 · prototype

```
bool FContextMenuTargetProfile::LoadProfile()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044884)

<a id="sym-1044899"></a>

## SBlueprintContextTargetMenu::DECLARE_DELEGATE_OneParam

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 50 · prototype

```
SBlueprintContextTargetMenu::DECLARE_DELEGATE_OneParam(FOnTargetMaskChanged,uint32)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTargetMaskChanged,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1044900"></a>

## SBlueprintContextTargetMenu::SLATE_BEGIN_ARGS

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 53 · function

```
SBlueprintContextTargetMenu::SLATE_BEGIN_ARGS(SBlueprintContextTargetMenu)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1044901"></a>

## SBlueprintContextTargetMenu::SLATE_EVENT

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 54 · prototype

```
SBlueprintContextTargetMenu::SLATE_EVENT(FOnTargetMaskChanged,OnTargetMaskChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1044902"></a>

## SBlueprintContextTargetMenu::GetContextTargetMask

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 66 · prototype

```
uint32 SBlueprintContextTargetMenu::GetContextTargetMask() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044888)

Комментарий исходника

```
Returns a EContextTargetFlags::Type bitmask, defining which targets the 
user currently has enabled.
```

<a id="sym-1044903"></a>

## SBlueprintContextTargetMenu::OnTargetCheckStateChanged

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 76 · prototype

```
void SBlueprintContextTargetMenu::OnTargetCheckStateChanged(const ECheckBoxState NewCheckedState,EContextTargetFlags::Type ContextTarget)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044889)

Комментарий исходника

```
Internal UI callback that handles when one of the context targets is 
checked/unchecked.

@param  NewCheckedState	The checkbox's new state.
@param  ContextTarget    A flag identifying which checkbox was altered.
```

<a id="sym-1044904"></a>

## SBlueprintContextTargetMenu::GetTargetCheckedState

Source/Editor/Kismet/Private/SBlueprintContextTargetMenu.h, строка 85 · prototype

```
ECheckBoxState SBlueprintContextTargetMenu::GetTargetCheckedState(EContextTargetFlags::Type ContextTarget) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044890)

Комментарий исходника

```
Internal UI callback that determines the checkbox state for one of the 
context target options.

@param  ContextTarget    A flag identifying which checkbox we want the state of.
@return ECheckBoxState::Checked if the user has the flag set, otherwise ECheckBoxState::UnChecked
```

<a id="sym-1044905"></a>

## FDiffResultItem::GenerateWidget

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 77 · function

```
TSharedRef<SWidget> FDiffResultItem::GenerateWidget() const
```

AST · строки 77–91

```
79 Объявляет — FText ToolTip = Result.ToolTip;
80 Объявляет — FLinearColor Color = Result.GetDisplayColor();
81 Объявляет — FText Text = Result.DisplayString;
82 Если (Text.IsEmpty())
84   Записывает в Text значение LOCTEXT("DIF_UnknownDiff", "Unknown Diff")
85   Записывает в ToolTip значение LOCTEXT("DIF_Confused", "There is an unspecified difference")
87 Возвращает SNew(STextBlock) .ToolTipText(ToolTip) .ColorAndOpacity(Color) .Text(Text)
```

<a id="sym-1044906"></a>

## FDiffPanel::FDiffPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 93 · function

```
FDiffPanel::FDiffPanel()
```

Выполняет присваивание Blueprint из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в Blueprint значение nullptr
```

<a id="sym-1044907"></a>

## FDiffPanel::InitializeDiffPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 98 · function

```
void FDiffPanel::InitializeDiffPanel()
```

AST · строки 98–108

```
100 Объявляет — TSharedRef< SKismetInspector > Inspector = SNew(SKismetInspector) .HideNameArea(true) .ViewIdentifier(FName("BlueprintInspector")) .MyBlueprintWidget(MyBlueprint) .IsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return false; })) .ShowLocalVariables(true);
106 Записывает в DetailsView значение Inspector
107 Вызывает MyBlueprint->SetInspector(DetailsView)
```

<a id="sym-1044908"></a>

## FDiffPanel::InitializeDiffPanel::__anon47f5b5930102

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 104 · function

```
FDiffPanel::InitializeDiffPanel::__anon47f5b5930102
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает false
```

<a id="sym-1044909"></a>

## GetCurrentIndex

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 110 · function

```
int32 GetCurrentIndex(SListView<TSharedPtr<FDiffSingleResult>> const & ListView,const TArray<TSharedPtr<FDiffSingleResult>> & ListViewSource)
```

AST · строки 110–125

```
112 Объявляет — const TArray< TSharedPtr<FDiffSingleResult> >& Selected = ListView.GetSelectedItems();
113 Если (Selected.Num() == 1)
115   Объявляет — int32 Index = 0;
116   Перебор — for (const TSharedPtr<FDiffSingleResult>& Diff : ListViewSource)
118     Если (Diff == Selected[0])
120       Возвращает Index
124 Возвращает -1
```

<a id="sym-1044910"></a>

## DiffWidgetUtils::SelectNextRow

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 127 · function

```
void DiffWidgetUtils::SelectNextRow(SListView<TSharedPtr<FDiffSingleResult>> & ListView,const TArray<TSharedPtr<FDiffSingleResult>> & ListViewSource)
```

AST · строки 127–136

```
129 Объявляет — int32 CurrentIndex = GetCurrentIndex(ListView, ListViewSource);
130 Если (CurrentIndex == ListViewSource.Num() - 1)
132   Завершает вызов без значения
135 Вызывает ListView.SetSelection(ListViewSource[CurrentIndex + 1])
```

<a id="sym-1044911"></a>

## DiffWidgetUtils::SelectPrevRow

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 138 · function

```
void DiffWidgetUtils::SelectPrevRow(SListView<TSharedPtr<FDiffSingleResult>> & ListView,const TArray<TSharedPtr<FDiffSingleResult>> & ListViewSource)
```

AST · строки 138–147

```
140 Объявляет — int32 CurrentIndex = GetCurrentIndex(ListView, ListViewSource);
141 Если (CurrentIndex == 0)
143   Завершает вызов без значения
146 Вызывает ListView.SetSelection(ListViewSource[CurrentIndex - 1])
```

<a id="sym-1044912"></a>

## DiffWidgetUtils::HasNextDifference

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 149 · function

```
bool DiffWidgetUtils::HasNextDifference(SListView<TSharedPtr<FDiffSingleResult>> & ListView,const TArray<TSharedPtr<FDiffSingleResult>> & ListViewSource)
```

AST · строки 149–153

```
151 Объявляет — int32 CurrentIndex = GetCurrentIndex(ListView, ListViewSource);
152 Возвращает ListViewSource.IsValidIndex(CurrentIndex+1)
```

<a id="sym-1044913"></a>

## DiffWidgetUtils::HasPrevDifference

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 155 · function

```
bool DiffWidgetUtils::HasPrevDifference(SListView<TSharedPtr<FDiffSingleResult>> & ListView,const TArray<TSharedPtr<FDiffSingleResult>> & ListViewSource)
```

AST · строки 155–159

```
157 Объявляет — int32 CurrentIndex = GetCurrentIndex(ListView, ListViewSource);
158 Возвращает ListViewSource.IsValidIndex(CurrentIndex - 1)
```

<a id="sym-1044914"></a>

## SBlueprintDiff::Construct

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 162 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBlueprintDiff::Construct(const FArguments & InArgs)
```

AST · строки 162–385

```
164 Вызывает check(InArgs._BlueprintOld || InArgs._BlueprintNew)
167 Если (InArgs._BlueprintOld && InArgs._BlueprintNew)
169   Если (FPackageName::IsTempPackage(InArgs._BlueprintOld->GetPackage()->GetName()))
171     Записывает в const_cast<UBlueprint*>(InArgs._BlueprintOld)->CategorySorting значение InArgs._BlueprintNew->CategorySorting
173   Иначе
173     Если (FPackageName::IsTempPackage(InArgs._BlueprintNew->GetPackage()->GetName()))
175       Записывает в const_cast<UBlueprint*>(InArgs._BlueprintNew)->CategorySorting значение InArgs._BlueprintOld->CategorySorting
177     Иначе
181       Вызывает ScopedCategorySortChange.SetBlueprint(const_cast<UBlueprint*>(InArgs._BlueprintOld))
182       Записывает в const_cast<UBlueprint*>(InArgs._BlueprintOld)->CategorySorting значение InArgs._BlueprintNew->CategorySorting
186 Записывает в PanelOld.Blueprint значение InArgs._BlueprintOld
187 Записывает в PanelNew.Blueprint значение InArgs._BlueprintNew
188 Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
189 Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
192 Если (PanelOld.Blueprint && !PanelOld.Blueprint->SkeletonGeneratedClass)
194   Вызывает FKismetEditorUtilities::GenerateBlueprintSkeleton(const_cast<UBlueprint*>(PanelOld.Blueprint))
197 Если (PanelNew.Blueprint && !PanelNew.Blueprint->SkeletonGeneratedClass)
199   Вызывает FKismetEditorUtilities::GenerateBlueprintSkeleton(const_cast<UBlueprint*>(PanelNew.Blueprint))
204 Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
205 Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
207 Записывает в bLockViews значение true
209 Если (InArgs._ParentWindow.IsValid())
211   Записывает в WeakParentWindow значение InArgs._ParentWindow
213   Записывает в AssetEditorCloseDelegate значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddSP(this, &SBlueprintDiff::OnCloseAssetEditor)
216 Объявляет — FToolBarBuilder NavToolBarBuilder(TSharedPtr< const FUICommandList >(), FMultiBoxCustomization::None);
217 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SBlueprintDiff::PrevDiff), FCanExecuteAction::CreateSP( this, &SBlueprintDiff::HasPrevDiff) ) , NAME_None , LOCTEXT("PrevDiffLabel", "Prev") , LOCTEXT("PrevDiffTooltip", "Go to previous difference") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff") )
227 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SBlueprintDiff::NextDiff), FCanExecuteAction::CreateSP(this, &SBlueprintDiff::HasNextDiff) ) , NAME_None , LOCTEXT("NextDiffLabel", "Next") , LOCTEXT("NextDiffTooltip", "Go to next difference") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff") )
238 Объявляет — FToolBarBuilder GraphToolbarBuilder(TSharedPtr< const FUICommandList >(), FMultiBoxCustomization::None);
239 Вызывает GraphToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SBlueprintDiff::OnToggleLockView)) , NAME_None , LOCTEXT("LockGraphsLabel", "Lock/Unlock") , LOCTEXT("LockGraphsTooltip", "Force all graph views to change together, or allow independent scrolling/zooming") , TAttribute<FSlateIcon>(this, &SBlueprintDiff::GetLockViewImage) )
246 Вызывает GraphToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SBlueprintDiff::OnToggleSplitViewMode)) , NAME_None , LOCTEXT("SplitGraphsModeLabel", "Vertical/Horizontal") , LOCTEXT("SplitGraphsModeLabelTooltip", "Toggles the split view of graphs between vertical and horizontal") , TAttribute<FSlateIcon>(this, &SBlueprintDiff::GetSplitViewModeImage) )
254 Записывает в DifferencesTreeView значение DiffTreeView::CreateTreeView(&PrimaryDifferencesList)
256 Вызывает GenerateDifferencesList()
258 Объявляет — const auto TextBlock = [](FText Text) -> TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(4.0f,10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]; };
272 Записывает в TopRevisionInfoWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelOld.Blueprint, PanelOld.RevisionInfo, FText())) ] + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelNew.Blueprint, PanelNew.RevisionInfo, FText())) ] ]
297 Записывает в GraphToolBarWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ GraphToolbarBuilder.MakeWidget() ] ]
316 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush( "Docking.Tab", ".ContentAreaBrush" )) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Top) [ TopRevisionInfoWidget.ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(0.0f, 6.0f, 0.0f, 4.0f) [ GraphToolBarWidget.ToSharedRef() ] + SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ NavToolBarBuilder.MakeWidget() ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] ] + SVerticalBox::Slot() [ SNew(SSplitter) + SSplitter::Slot() .Value(.2f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DifferencesTreeView.ToSharedRef() ] ] + SSplitter::Slot() .Value(.8f) [ SAssignNew(ModeContents, SBox) ] ] ] ] ]
374 Вызывает SetCurrentMode(MyBlueprintMode)
377 Если (PanelNew.Blueprint)
379   Вызывает const_cast<UBlueprint*>(PanelNew.Blueprint)->OnChanged().AddSP(this, &SBlueprintDiff::OnBlueprintChanged)
381 Если (PanelOld.Blueprint)
383   Вызывает const_cast<UBlueprint*>(PanelOld.Blueprint)->OnChanged().AddSP(this, &SBlueprintDiff::OnBlueprintChanged)
```

<a id="sym-1044915"></a>

## SBlueprintDiff::Construct::__anon47f5b5930202

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 259 · function

```
TSharedRef<SWidget> SBlueprintDiff::Construct::__anon47f5b5930202(FText Text)
```

Лямбда AST · строки 259–270

```
258 Захват лямбды — []
260 Возвращает SNew(SBox) .Padding(FMargin(4.0f,10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]
```

<a id="sym-1044916"></a>

## SBlueprintDiff::~SBlueprintDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 388 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SBlueprintDiff::~SBlueprintDiff()
```

AST · строки 388–394

```
390 Если (AssetEditorCloseDelegate.IsValid())
392   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
```

<a id="sym-1044917"></a>

## SBlueprintDiff::Tick

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 396 · function

```
void SBlueprintDiff::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 396–414

```
398 Если (const TSharedPtr<IDiffControl> DiffControl = ModePanels[CurrentMode].DiffControl)
400   Вызывает DiffControl->Tick()
402 Если (PanelOld.DetailsView)
404   Вызывает PanelOld.DetailsView->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
406 Если (PanelNew.DetailsView)
408   Вызывает PanelNew.DetailsView->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
410 Если (GraphDetailDiff)
412   Вызывает GraphDetailDiff->Tick()
```

<a id="sym-1044918"></a>

## SBlueprintDiff::OnCloseAssetEditor

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 416 · function

```
void SBlueprintDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

AST · строки 416–433

```
418 Если (PanelOld.Blueprint == Asset || PanelNew.Blueprint == Asset || CloseReason == EAssetEditorCloseReason::CloseAllAssetEditors)
421   Вызывает SetVisibility(EVisibility::Collapsed)
423   Если (AssetEditorCloseDelegate.IsValid())
425     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
428   Если (WeakParentWindow.IsValid())
430     Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1044919"></a>

## SBlueprintDiff::CreateGraphEntry

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 435 · function

```
void SBlueprintDiff::CreateGraphEntry(UEdGraph * GraphOld,UEdGraph * GraphNew)
```

AST · строки 435–440

```
437 Вызывает Graphs.Add(MakeShared<FGraphToDiff>(this, GraphOld, GraphNew, PanelOld.RevisionInfo, PanelNew.RevisionInfo))
438 Вызывает Graphs.Last()->EnableComments(DifferencesTreeView.ToWeakPtr())
```

<a id="sym-1044920"></a>

## SBlueprintDiff::OnGraphSelectionChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 442 · function

```
void SBlueprintDiff::OnGraphSelectionChanged(TSharedPtr<FGraphToDiff> Item,ESelectInfo::Type SelectionType)
```

AST · строки 442–451

```
444 Если (!Item.IsValid())
446   Завершает вызов без значения
449 Вызывает FocusOnGraphRevisions(Item.Get())
```

<a id="sym-1044921"></a>

## SBlueprintDiff::OnGraphChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 453 · function

```
void SBlueprintDiff::OnGraphChanged(FGraphToDiff * Diff)
```

AST · строки 453–459

```
455 Если (PanelNew.GraphEditor.IsValid() && PanelNew.GraphEditor.Pin()->GetCurrentGraph() == Diff->GetGraphNew())
457   Вызывает FocusOnGraphRevisions(Diff)
```

<a id="sym-1044922"></a>

## SBlueprintDiff::OnBlueprintChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 461 · function

```
void SBlueprintDiff::OnBlueprintChanged(UBlueprint * InBlueprint)
```

AST · строки 461–469

```
463 Если (InBlueprint == PanelOld.Blueprint || InBlueprint == PanelNew.Blueprint)
466   Вызывает GenerateDifferencesList()
467   Вызывает SetCurrentMode(MyBlueprintMode)
```

<a id="sym-1044923"></a>

## SBlueprintDiff::DefaultEmptyPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 471 · function

```
TSharedRef<SWidget> SBlueprintDiff::DefaultEmptyPanel()
```

AST · строки 471–481

```
473 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BlueprintDifGraphsToolTip", "Select Graph to Diff")) ]
```

<a id="sym-1044924"></a>

## SBlueprintDiff::CreateDiffWindow

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 483 · function

```
TSharedPtr<SWindow> SBlueprintDiff::CreateDiffWindow(FText WindowTitle,const UBlueprint * OldBlueprint,const UBlueprint * NewBlueprint,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 483–513

```
487 Объявляет — bool bIsSingleAsset = !OldBlueprint || !NewBlueprint || (NewBlueprint->GetName() == OldBlueprint->GetName());
489 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000, 800));
493 Вызывает Window->SetContent(SNew(SBlueprintDiff) .BlueprintOld(OldBlueprint) .BlueprintNew(NewBlueprint) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset) .ParentWindow(Window))
502 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
503 Если (ActiveModal.IsValid())
505   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
507 Иначе
509   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
512 Возвращает Window
```

<a id="sym-1044925"></a>

## SBlueprintDiff::CreateDiffWindow

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 515 · function

```
TSharedPtr<SWindow> SBlueprintDiff::CreateDiffWindow(const UBlueprint * OldBlueprint,const UBlueprint * NewBlueprint,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * BlueprintClass)
```

AST · строки 515–542

```
518 Вызывает check(OldBlueprint || NewBlueprint)
522 Объявляет — const bool bIsSingleAsset = !OldBlueprint || !NewBlueprint || (NewBlueprint->GetName() == OldBlueprint->GetName());
524 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("NamelessBlueprintDiff", "{0} Diff"), BlueprintClass->GetDisplayNameText());
526 Если (bIsSingleAsset)
529   Объявляет — FString BPName;
530   Если (NewBlueprint)
532     Записывает в BPName значение NewBlueprint->GetName()
534   Иначе
534     Если (OldBlueprint)
536       Записывает в BPName значение OldBlueprint->GetName()
538   Записывает в WindowTitle значение FText::Format(LOCTEXT("NamedBlueprintDiff", "{0} - {1} Diff"), FText::FromString(BPName), BlueprintClass->GetDisplayNameText())
541 Возвращает CreateDiffWindow(WindowTitle, OldBlueprint, NewBlueprint, OldRevision, NewRevision)
```

<a id="sym-1044926"></a>

## SBlueprintDiff::NextDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 544 · function

```
void SBlueprintDiff::NextDiff()
```

AST · строки 544–547

```
546 Вызывает DiffTreeView::HighlightNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1044927"></a>

## SBlueprintDiff::PrevDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 549 · function

```
void SBlueprintDiff::PrevDiff()
```

AST · строки 549–552

```
551 Вызывает DiffTreeView::HighlightPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1044928"></a>

## SBlueprintDiff::HasNextDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 554 · function

```
bool SBlueprintDiff::HasNextDiff() const
```

AST · строки 554–557

```
556 Возвращает DiffTreeView::HasNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1044929"></a>

## SBlueprintDiff::HasPrevDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 559 · function

```
bool SBlueprintDiff::HasPrevDiff() const
```

AST · строки 559–562

```
561 Возвращает DiffTreeView::HasPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1044930"></a>

## SBlueprintDiff::FindGraphToDiffEntry

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 564 · function

```
FGraphToDiff * SBlueprintDiff::FindGraphToDiffEntry(const FString & GraphPath)
```

AST · строки 564–575

```
566 Перебор — for (const TSharedPtr<FGraphToDiff>& Graph : Graphs)
568   Объявляет — FString SearchGraphPath = Graph->GetGraphOld() ? FGraphDiffControl::GetGraphPath(Graph->GetGraphOld()) : FGraphDiffControl::GetGraphPath(Graph->GetGraphNew());
569   Если (SearchGraphPath.Equals(GraphPath, ESearchCase::CaseSensitive))
571     Возвращает Graph.Get()
574 Возвращает nullptr
```

<a id="sym-1044931"></a>

## SBlueprintDiff::FocusOnGraphRevisions

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 577 · function

```
void SBlueprintDiff::FocusOnGraphRevisions(FGraphToDiff * Diff)
```

AST · строки 577–582

```
579 Вызывает HandleGraphChanged(Diff)
581 Вызывает ResetGraphEditors()
```

<a id="sym-1044932"></a>

## SBlueprintDiff::OnDiffListSelectionChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 584 · function

```
void SBlueprintDiff::OnDiffListSelectionChanged(TSharedPtr<FDiffResultItem> TheDiff)
```

AST · строки 584–618

```
586 Вызывает check( !TheDiff->Result.OwningObjectPath.IsEmpty() )
587 Вызывает FocusOnGraphRevisions( FindGraphToDiffEntry( TheDiff->Result.OwningObjectPath) )
588 Объявляет — FDiffSingleResult Result = TheDiff->Result;
590 Объявляет — const auto SafeClearSelection = []( TWeakPtr<SGraphEditor> GraphEditor ) { TSharedPtr<SGraphEditor> GraphEditorPtr = GraphEditor.Pin(); if (GraphEditorPtr.IsValid()) { GraphEditorPtr->ClearSelectionSet(); } };
599 Вызывает SafeClearSelection( PanelNew.GraphEditor )
600 Вызывает SafeClearSelection( PanelOld.GraphEditor )
602 Если (Result.Pin1)
604   Вызывает GetDiffPanelForNode(*Result.Pin1->GetOwningNode()).FocusDiff(*Result.Pin1)
605   Если (Result.Pin2)
607     Вызывает GetDiffPanelForNode(*Result.Pin2->GetOwningNode()).FocusDiff(*Result.Pin2)
610 Иначе
610   Если (Result.Node1)
612     Вызывает GetDiffPanelForNode(*Result.Node1).FocusDiff(*Result.Node1)
613     Если (Result.Node2)
615       Вызывает GetDiffPanelForNode(*Result.Node2).FocusDiff(*Result.Node2)
```

<a id="sym-1044933"></a>

## SBlueprintDiff::OnDiffListSelectionChanged::__anon47f5b5930302

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 591 · function

```
SBlueprintDiff::OnDiffListSelectionChanged::__anon47f5b5930302( TWeakPtr<SGraphEditor> GraphEditor )
```

Лямбда AST · строки 591–597

```
590 Захват лямбды — []
592 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = GraphEditor.Pin();
593 Если (GraphEditorPtr.IsValid())
595   Вызывает GraphEditorPtr->ClearSelectionSet()
```

<a id="sym-1044934"></a>

## SBlueprintDiff::OnToggleLockView

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 620 · function

```
void SBlueprintDiff::OnToggleLockView()
```

AST · строки 620–624

```
622 Записывает в bLockViews значение !bLockViews
623 Вызывает ResetGraphEditors()
```

<a id="sym-1044935"></a>

## SBlueprintDiff::OnToggleSplitViewMode

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 626 · function

```
void SBlueprintDiff::OnToggleSplitViewMode()
```

AST · строки 626–634

```
628 Записывает в bVerticalSplitGraphMode значение !bVerticalSplitGraphMode
630 Если (SSplitter* DiffGraphSplitterPtr = DiffGraphSplitter.Get())
632   Вызывает DiffGraphSplitterPtr->SetOrientation(bVerticalSplitGraphMode ? Orient_Horizontal : Orient_Vertical)
```

<a id="sym-1044936"></a>

## SBlueprintDiff::GetLockViewImage

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 636 · function

```
FSlateIcon SBlueprintDiff::GetLockViewImage() const
```

AST · строки 636–639

```
638 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), bLockViews ? "Icons.Lock" : "Icons.Unlock")
```

<a id="sym-1044937"></a>

## SBlueprintDiff::GetSplitViewModeImage

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 641 · function

```
FSlateIcon SBlueprintDiff::GetSplitViewModeImage() const
```

AST · строки 641–644

```
643 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), bVerticalSplitGraphMode ? "BlueprintDif.VerticalDiff.Small" : "BlueprintDif.HorizontalDiff.Small")
```

<a id="sym-1044938"></a>

## SBlueprintDiff::ResetGraphEditors

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 646 · function

```
void SBlueprintDiff::ResetGraphEditors()
```

AST · строки 646–661

```
648 Если (PanelOld.GraphEditor.IsValid() && PanelNew.GraphEditor.IsValid())
650   Если (bLockViews)
652     Вызывает PanelOld.GraphEditor.Pin()->LockToGraphEditor(PanelNew.GraphEditor)
653     Вызывает PanelNew.GraphEditor.Pin()->LockToGraphEditor(PanelOld.GraphEditor)
655   Иначе
657     Вызывает PanelOld.GraphEditor.Pin()->UnlockFromGraphEditor(PanelNew.GraphEditor)
658     Вызывает PanelNew.GraphEditor.Pin()->UnlockFromGraphEditor(PanelOld.GraphEditor)
```

<a id="sym-1044939"></a>

## FDiffPanel::GeneratePanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 663 · function

```
void FDiffPanel::GeneratePanel(UEdGraph * NewGraph,UEdGraph * OldGraph)
```

AST · строки 663–668

```
665 Объявляет — const TSharedPtr<TArray<FDiffSingleResult>> Diff = MakeShared<TArray<FDiffSingleResult>>();
666 Вызывает FGraphDiffControl::DiffGraphs(OldGraph, NewGraph, *Diff)
667 Вызывает GeneratePanel(NewGraph, Diff, {})
```

<a id="sym-1044940"></a>

## FDiffPanel::GeneratePanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 670 · function

```
void FDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult)
```

AST · строки 670–729

```
672 Если (GraphEditor.IsValid() && GraphEditor.Pin()->GetCurrentGraph() == Graph)
674   Завершает вызов без значения
677 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( LOCTEXT("BPDifPanelNoGraphTip", "Graph does not exist in this revision")) ];
684 Если (Graph)
686   Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
688   Объявляет — const auto SelectionChangedHandler = [](const FGraphPanelSelectionSet& SelectionSet, TSharedPtr<SKismetInspector> Container) { Container->ShowDetailsForObjects(SelectionSet.Array()); };
693   Объявляет — const auto ContextMenuHandler = [](UEdGraph* CurrentGraph, const UEdGraphNode* InGraphNode, const UEdGraphPin* InGraphPin, FMenuBuilder* MenuBuilder, bool bIsDebugging) { MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy); return FActionMenuContent(MenuBuilder->MakeWidget()); };
699   Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateStatic(SelectionChangedHandler, DetailsView)
700   Записывает в InEvents.OnCreateNodeOrPinMenu значение SGraphEditor::FOnCreateNodeOrPinMenu::CreateStatic(ContextMenuHandler)
703   Если (!GraphEditorCommands.IsValid())
705     Записывает в GraphEditorCommands значение MakeShared<FUICommandList>()
707     Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateRaw( this, &FDiffPanel::CopySelectedNodes ), FCanExecuteAction::CreateRaw( this, &FDiffPanel::CanCopyNodes ) )
713   Вызывает MyBlueprint->SetFocusedGraph(Graph)
715   Объявляет — TSharedRef<SGraphEditor> Editor = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .GraphToEdit(Graph) .GraphToDiff(nullptr) .DiffResults(DiffResults) .FocusedDiffResult(FocusedDiffResult) .IsEditable(false) .GraphEvents(InEvents);
724   Записывает в GraphEditor значение Editor
725   Записывает в Widget значение Editor
728 Вызывает GraphEditorBox->SetContent(Widget.ToSharedRef())
```

<a id="sym-1044941"></a>

## FDiffPanel::GeneratePanel::__anon47f5b5930402

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 689 · function

```
FDiffPanel::GeneratePanel::__anon47f5b5930402(const FGraphPanelSelectionSet& SelectionSet, TSharedPtr<SKismetInspector> Container)
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — []
690 Вызывает Container->ShowDetailsForObjects(SelectionSet.Array())
```

<a id="sym-1044942"></a>

## FDiffPanel::GeneratePanel::__anon47f5b5930502

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 694 · function

```
FDiffPanel::GeneratePanel::__anon47f5b5930502(UEdGraph* CurrentGraph, const UEdGraphNode* InGraphNode, const UEdGraphPin* InGraphPin, FMenuBuilder* MenuBuilder, bool bIsDebugging)
```

Лямбда AST · строки 694–697

```
693 Захват лямбды — []
695 Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy)
696 Возвращает FActionMenuContent(MenuBuilder->MakeWidget())
```

<a id="sym-1044943"></a>

## FDiffPanel::GenerateMyBlueprintWidget

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 731 · function

```
TSharedRef<class SWidget> FDiffPanel::GenerateMyBlueprintWidget()
```

AST · строки 731–738

```
733 Если (Blueprint)
735   Возвращает SAssignNew(MyBlueprint, SMyBlueprint, TWeakPtr<FBlueprintEditor>(), Blueprint)
737 Возвращает SNew(STextBlock).Text(LOCTEXT("NullBlueprint","Missing Blueprint"))
```

<a id="sym-1044944"></a>

## FDiffPanel::GetSelectedNodes

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 740 · function

```
FGraphPanelSelectionSet FDiffPanel::GetSelectedNodes() const
```

AST · строки 740–749

```
742 Объявляет — FGraphPanelSelectionSet CurrentSelection;
743 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin();
744 Если (FocusedGraphEd.IsValid())
746   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
748 Возвращает CurrentSelection
```

<a id="sym-1044945"></a>

## FDiffPanel::CopySelectedNodes

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 751 · function

```
void FDiffPanel::CopySelectedNodes()
```

AST · строки 751–759

```
754 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
756 Объявляет — FString ExportedText;
757 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, /*out*/ ExportedText)
758 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1044946"></a>

## FDiffPanel::CanCopyNodes

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 761 · function

```
bool FDiffPanel::CanCopyNodes() const
```

AST · строки 761–774

```
764 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
765 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
767   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
768   Если ((Node != nullptr) && Node->CanDuplicateNode())
770     Возвращает true
773 Возвращает false
```

<a id="sym-1044947"></a>

## FDiffPanel::FocusDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 776 · function

```
void FDiffPanel::FocusDiff(UEdGraphPin & Pin)
```

AST · строки 776–782

```
778 Если (GraphEditor.IsValid())
780   Вызывает GraphEditor.Pin()->JumpToPin(&Pin)
```

<a id="sym-1044948"></a>

## FDiffPanel::FocusDiff

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 784 · function

```
void FDiffPanel::FocusDiff(UEdGraphNode & Node)
```

AST · строки 784–790

```
786 Если (GraphEditor.IsValid())
788   Вызывает GraphEditor.Pin()->JumpToNode(&Node, false)
```

<a id="sym-1044949"></a>

## FDiffPanel::GetMyBlueprintWidget

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 792 · function

```
TSharedRef<SWidget> FDiffPanel::GetMyBlueprintWidget() const
```

AST · строки 792–796

```
795 Возвращает MyBlueprint ? (TSharedRef<SWidget>)MyBlueprint.ToSharedRef() : TSharedRef<SWidget>(SNew(SBorder))
```

<a id="sym-1044950"></a>

## FDiffPanel::GetDetailsWidget

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 798 · function

```
TSharedRef<SWidget> FDiffPanel::GetDetailsWidget() const
```

AST · строки 798–802

```
801 Возвращает DetailsView ? (TSharedRef<SWidget>)DetailsView.ToSharedRef() : TSharedRef<SWidget>(SNew(SBorder))
```

<a id="sym-1044951"></a>

## SBlueprintDiff::GetDiffPanelForNode

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 804 · function

```
FDiffPanel & SBlueprintDiff::GetDiffPanelForNode(UEdGraphNode & Node)
```

Границы Ctags · строки 804–819

```
806 Объявляет — TSharedPtr<SGraphEditor> OldGraphEditorPtr = PanelOld.GraphEditor.Pin();
807 Если (OldGraphEditorPtr.IsValid() && Node.GetGraph() == OldGraphEditorPtr->GetCurrentGraph())
809   Возвращает PanelOld
811 Объявляет — TSharedPtr<SGraphEditor> NewGraphEditorPtr = PanelNew.GraphEditor.Pin();
812 Если (NewGraphEditorPtr.IsValid() && Node.GetGraph() == NewGraphEditorPtr->GetCurrentGraph())
814   Возвращает PanelNew
816 Вызывает ensureMsgf(false, TEXT("Looking for node %s but it cannot be found in provided panels"), *Node.GetName())
817 Объявляет — static FDiffPanel Default;
818 Возвращает Default
```

<a id="sym-1044952"></a>

## SBlueprintDiff::HandleGraphChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 821 · function

```
void SBlueprintDiff::HandleGraphChanged(FGraphToDiff * Diff)
```

AST · строки 821–855

```
823 Вызывает check(Diff)
824 Вызывает SetCurrentMode(GraphMode)
826 Объявляет — UEdGraph* GraphOld = Diff->GetGraphOld();
827 Объявляет — UEdGraph* GraphNew = Diff->GetGraphNew();
828 Объявляет — TSharedPtr<TArray<FDiffSingleResult>> DiffResults = Diff->FoundDiffs;
829 Объявляет — int32 RealDifferencesStartIndex = Diff->RealDifferencesStartIndex;
831 Объявляет — const TAttribute<int32> FocusedDiffResult = TAttribute<int32>::CreateLambda( [this, RealDifferencesStartIndex]() { int32 FocusedDiffResult = INDEX_NONE; if (RealDifferencesStartIndex != INDEX_NONE) { FocusedDiffResult = DiffTreeView::CurrentDifference(DifferencesTreeView.ToSharedRef(), RealDifferences) - RealDifferencesStartIndex; } // find selected index in all the graphs, and subtract the index of the first entry in this graph return FocusedDiffResult; });
845 Если (!PanelOld.GraphEditor.IsValid() || GraphOld != PanelOld.GraphEditor.Pin()->GetCurrentGraph())
847   Вызывает PanelOld.GeneratePanel(GraphOld, DiffResults, FocusedDiffResult)
851 Если (!PanelNew.GraphEditor.IsValid() || GraphNew != PanelNew.GraphEditor.Pin()->GetCurrentGraph())
853   Вызывает PanelNew.GeneratePanel(GraphNew, DiffResults, FocusedDiffResult)
```

<a id="sym-1044953"></a>

## SBlueprintDiff::HandleGraphChanged::__anon47f5b5930602

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 833 · function

```
SBlueprintDiff::HandleGraphChanged::__anon47f5b5930602()
```

Лямбда AST · строки 833–842

```
832 Захват лямбды — [this, RealDifferencesStartIndex]
834 Объявляет — int32 FocusedDiffResult = INDEX_NONE;
835 Если (RealDifferencesStartIndex != INDEX_NONE)
837   Записывает в FocusedDiffResult значение DiffTreeView::CurrentDifference(DifferencesTreeView.ToSharedRef(), RealDifferences) - RealDifferencesStartIndex
841 Возвращает FocusedDiffResult
```

<a id="sym-1044954"></a>

## SBlueprintDiff::GenerateDifferencesList

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 857 · function

```
void SBlueprintDiff::GenerateDifferencesList()
```

AST · строки 857–997

```
859 Вызывает PrimaryDifferencesList.Empty()
860 Вызывает RealDifferences.Empty()
861 Вызывает Graphs.Empty()
862 Вызывает ModePanels.Empty()
866 Объявляет — const auto CreateInspector = [](TSharedPtr<SMyBlueprint> InMyBlueprint, const TSharedPtr<SScrollBar>& Scrollbar, EHorizontalAlignment ScrollbarAlignment) { return SNew(SKismetInspector) .HideNameArea(true) .ViewIdentifier(FName("BlueprintInspector")) .MyBlueprintWidget(InMyBlueprint) .IsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return false; })) .ShowLocalVariables(true) .ExternalScrollbar(Scrollbar) .ScrollbarAlignment(ScrollbarAlignment); };
877 Объявляет — TArray<UEdGraph*> GraphsOld, GraphsNew;
878 Если (PanelOld.Blueprint)
880   Вызывает PanelOld.GenerateMyBlueprintWidget()
881   Записывает в PanelOld.DetailScrollbar значение SNew(SLinkableScrollBar)
882   Записывает в PanelOld.DetailsView значение CreateInspector(PanelOld.MyBlueprint, PanelOld.DetailScrollbar, HAlign_Left)
883   Вызывает PanelOld.MyBlueprint->SetInspector(PanelOld.DetailsView)
884   Вызывает PanelOld.Blueprint->GetAllGraphs(GraphsOld)
886 Если (PanelNew.Blueprint)
888   Вызывает PanelNew.GenerateMyBlueprintWidget()
889   Записывает в PanelNew.DetailScrollbar значение SNew(SLinkableScrollBar)
890   Записывает в PanelNew.DetailsView значение CreateInspector(PanelNew.MyBlueprint, PanelNew.DetailScrollbar, HAlign_Right)
891   Вызывает PanelNew.MyBlueprint->SetInspector(PanelNew.DetailsView)
892   Вызывает PanelNew.Blueprint->GetAllGraphs(GraphsNew)
895 Если (PanelOld.DetailsView && PanelNew.DetailsView)
897   Записывает в GraphDetailDiff значение MakeShared<FAsyncDetailViewDiff>( PanelOld.DetailsView->GetPropertyView().ToSharedRef(), PanelNew.DetailsView->GetPropertyView().ToSharedRef())
901   Вызывает SLinkableScrollBar::LinkScrollBars(PanelOld.DetailScrollbar.ToSharedRef(), PanelNew.DetailScrollbar.ToSharedRef(), TAttribute<TArray<FVector2f>>::CreateRaw(GraphDetailDiff.Get(), &FAsyncDetailViewDiff::GenerateScrollSyncRate))
903   Объявляет — TAttribute<TArray<FVector2f>> ScrollRate = TAttribute<TArray<FVector2f>>::CreateRaw(GraphDetailDiff.Get(), &FAsyncDetailViewDiff::GenerateScrollSyncRate);
907 Операция — struct FGraphPair { TObjectPtr<UEdGraph> GraphOld; TObjectPtr<UEdGraph> GraphNew; }
912 Объявляет — TMap<FString, FGraphPair> PathToGraphs;
913 Перебор — for (UEdGraph* Graph : GraphsOld)
915   Объявляет — FString Path;
916   Вызывает Graph->GetPathName(PanelOld.Blueprint, Path)
917   Записывает в PathToGraphs.FindOrAdd(Path).GraphOld значение Graph
919 Перебор — for (UEdGraph* Graph : GraphsNew)
921   Объявляет — FString Path;
922   Вызывает Graph->GetPathName(PanelNew.Blueprint, Path)
923   Записывает в PathToGraphs.FindOrAdd(Path).GraphNew значение Graph
926 Перебор — for (const auto& [Path, GraphPair] : PathToGraphs)
928   Если (GraphPair.GraphOld ? IsGraphDiffNeeded(GraphPair.GraphOld) : IsGraphDiffNeeded(GraphPair.GraphNew))
930     Вызывает CreateGraphEntry(GraphPair.GraphOld,GraphPair.GraphNew)
934 Объявляет — bool bHasComponents = false;
936 Объявляет — const auto BPClassFallback = [this]()->TSubclassOf<UObject> { if (PanelOld.Blueprint) { return PanelOld.Blueprint->GeneratedClass; } if (PanelNew.Blueprint) { return PanelNew.Blueprint->GeneratedClass; } check(false); return TSubclassOf<UObject>(nullptr); // this should never happen };
950 Объявляет — const UClass* BlueprintClassOld = PanelOld.Blueprint ? PanelOld.Blueprint->GeneratedClass : BPClassFallback();
951 Объявляет — const UClass* BlueprintClassNew = PanelNew.Blueprint ? PanelNew.Blueprint->GeneratedClass : BPClassFallback();
952 Объявляет — const bool bIsOldClassActor = BlueprintClassOld && BlueprintClassOld->IsChildOf<AActor>();
953 Объявляет — const bool bIsNewClassActor = BlueprintClassNew && BlueprintClassNew->IsChildOf<AActor>();
954 Если (bIsOldClassActor || bIsNewClassActor)
956   Записывает в bHasComponents значение true
961 Объявляет — bool bIsSpecialized = false;
962 Если (PanelOld.Blueprint)
964   Записывает в bIsSpecialized значение (PanelOld.Blueprint->GetClass() != UBlueprint::StaticClass())
966 Если (PanelNew.Blueprint)
968   Обновляет bIsSpecialized операцией |= с (PanelNew.Blueprint->GetClass() != UBlueprint::StaticClass())
971 Если (bIsSpecialized)
973   Вызывает ModePanels.Add(BlueprintTypeMode, GenerateBlueprintTypePanel())
977 Вызывает ModePanels.Add(MyBlueprintMode, GenerateMyBlueprintPanel())
978 Вызывает ModePanels.Add(GraphMode, GenerateGraphPanel())
979 Если ((PanelOld.Blueprint && PanelOld.Blueprint->ParentClass) || (PanelNew.Blueprint && PanelNew.Blueprint->ParentClass))
981   Вызывает ModePanels.Add(DefaultsMode, GenerateDefaultsPanel())
983 Вызывает ModePanels.Add(ClassSettingsMode, GenerateClassSettingsPanel())
984 Если (bHasComponents)
986   Вызывает ModePanels.Add(ComponentsMode, GenerateComponentsPanel())
989 Перебор — for (const TSharedPtr<FGraphToDiff>& Graph : Graphs)
991   Вызывает Graph->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
994 Вызывает ModePanels.Add(CommentsMode, GenerateGeneralFileCommentEntries())
996 Вызывает DifferencesTreeView->RebuildList()
```

<a id="sym-1044955"></a>

## SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930702

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 866 · function

```
SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930702(TSharedPtr<SMyBlueprint> InMyBlueprint, const TSharedPtr<SScrollBar>& Scrollbar, EHorizontalAlignment ScrollbarAlignment)
```

Лямбда AST · строки 866–875

```
866 Захват лямбды — []
867 Возвращает SNew(SKismetInspector) .HideNameArea(true) .ViewIdentifier(FName("BlueprintInspector")) .MyBlueprintWidget(InMyBlueprint) .IsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return false; })) .ShowLocalVariables(true) .ExternalScrollbar(Scrollbar) .ScrollbarAlignment(ScrollbarAlignment)
```

<a id="sym-1044956"></a>

## SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930702::__anon47f5b5930802

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 871 · function

```
SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930702::__anon47f5b5930802
```

Лямбда AST · строки 871–871

```
871 Захват лямбды — []
871 Возвращает false
```

<a id="sym-1044957"></a>

## SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930902

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 937 · function

```
TSubclassOf<UObject> SBlueprintDiff::GenerateDifferencesList::__anon47f5b5930902()
```

Лямбда AST · строки 937–948

```
936 Захват лямбды — [this]
938 Если (PanelOld.Blueprint)
940   Возвращает PanelOld.Blueprint->GeneratedClass
942 Если (PanelNew.Blueprint)
944   Возвращает PanelNew.Blueprint->GeneratedClass
946 Вызывает check(false)
947 Возвращает TSubclassOf<UObject>(nullptr)
```

<a id="sym-1044958"></a>

## SBlueprintDiff::GenerateBlueprintTypePanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 999 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateBlueprintTypePanel()
```

AST · строки 999–1030

```
1001 Объявляет — TSharedPtr<FBlueprintTypeDiffControl> NewDiffControl = MakeShared<FBlueprintTypeDiffControl>(PanelOld.Blueprint, PanelNew.Blueprint, FOnDiffEntryFocused::CreateRaw(this, &SBlueprintDiff::SetCurrentMode, BlueprintTypeMode));
1002 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
1003 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1005 Объявляет — SBlueprintDiff::FDiffControl Ret;
1007 Записывает в Ret.DiffControl значение NewDiffControl
1008 Записывает в Ret.Widget значение SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(0.5f) [ SAssignNew(NewDiffControl->OldDetailsBox, SBox) .VAlign(VAlign_Fill) [ DefaultEmptyPanel() ] ] + SSplitter::Slot() .Value(0.5f) [ SAssignNew(NewDiffControl->NewDetailsBox, SBox) .VAlign(VAlign_Fill) [ DefaultEmptyPanel() ] ]
1029 Возвращает Ret
```

<a id="sym-1044959"></a>

## SBlueprintDiff::GenerateMyBlueprintPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1032 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateMyBlueprintPanel()
```

AST · строки 1032–1084

```
1034 Объявляет — TSharedPtr<FMyBlueprintDiffControl> NewDiffControl = MakeShared<FMyBlueprintDiffControl>(PanelOld.Blueprint, PanelNew.Blueprint, FOnDiffEntryFocused::CreateRaw(this, &SBlueprintDiff::SetCurrentMode, MyBlueprintMode));
1035 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
1036 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1038 Объявляет — SBlueprintDiff::FDiffControl Ret;
1040 Записывает в Ret.DiffControl значение NewDiffControl
1041 Записывает в Ret.Widget значение SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ //diff window SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() [ PanelOld.GetMyBlueprintWidget() ] + SSplitter::Slot() [ PanelNew.GetMyBlueprintWidget() ] ] + SSplitter::Slot() .Value(.2f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) +SSplitter::Slot() [ PanelOld.GetDetailsWidget() ] + SSplitter::Slot() [ PanelNew.GetDetailsWidget() ] ] ] ]
1083 Возвращает Ret
```

<a id="sym-1044960"></a>

## SBlueprintDiff::GenerateGraphPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1086 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateGraphPanel()
```

AST · строки 1086–1132

```
1088 Объявляет — SBlueprintDiff::FDiffControl Ret;
1090 Записывает в Ret.Widget значение SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ //diff window SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(.8f) [ SAssignNew(DiffGraphSplitter,SSplitter) .PhysicalSplitterHandleSize(10.0f) .Orientation(bVerticalSplitGraphMode ? Orient_Horizontal : Orient_Vertical) + SSplitter::Slot() // Old revision graph slot [ GenerateGraphWidgetForPanel(PanelOld) ] + SSplitter::Slot() // New revision graph slot [ GenerateGraphWidgetForPanel(PanelNew) ] ] + SSplitter::Slot() .Value(.2f) [ SNew(SDetailsSplitter) +SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(PanelOld.DetailsView ? PanelOld.DetailsView->GetPropertyView() : nullptr) .DifferencesWithRightPanel(GraphDetailDiff) + SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(PanelNew.DetailsView ? PanelNew.DetailsView->GetPropertyView() : nullptr) ] ] ]
1131 Возвращает Ret
```

<a id="sym-1044961"></a>

## SBlueprintDiff::GenerateDefaultsPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1134 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateDefaultsPanel()
```

AST · строки 1134–1167

```
1136 Объявляет — const UObject* A = DiffUtils::GetCDO(PanelOld.Blueprint);
1137 Объявляет — const UObject* B = DiffUtils::GetCDO(PanelNew.Blueprint);
1139 Объявляет — TSharedPtr<FCDODiffControl> NewDiffControl = MakeShared<FCDODiffControl>(A, B, FOnDiffEntryFocused::CreateRaw(this, &SBlueprintDiff::SetCurrentMode, DefaultsMode));
1140 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
1141 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1143 Объявляет — const TSharedRef<SDetailsSplitter> Splitter = SNew(SDetailsSplitter);
1144 Если (A)
1146   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(A)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, A) )
1153 Если (B)
1155   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(B)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, B) )
1163 Объявляет — SBlueprintDiff::FDiffControl Ret;
1164 Записывает в Ret.DiffControl значение NewDiffControl
1165 Записывает в Ret.Widget значение Splitter
1166 Возвращает Ret
```

<a id="sym-1044962"></a>

## SBlueprintDiff::GenerateClassSettingsPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1169 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateClassSettingsPanel()
```

AST · строки 1169–1199

```
1171 Объявляет — TSharedPtr<FClassSettingsDiffControl> NewDiffControl = MakeShared<FClassSettingsDiffControl>(PanelOld.Blueprint, PanelNew.Blueprint, FOnDiffEntryFocused::CreateRaw(this, &SBlueprintDiff::SetCurrentMode, ClassSettingsMode));
1172 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
1173 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1175 Объявляет — const TSharedRef<SDetailsSplitter> Splitter = SNew(SDetailsSplitter);
1176 Если (PanelOld.Blueprint)
1178   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(PanelOld.Blueprint)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, Cast<UObject>(PanelOld.Blueprint)) )
1185 Если (PanelNew.Blueprint)
1187   Вызывает Splitter->AddSlot( SDetailsSplitter::Slot() .Value(0.5f) .DetailsView(NewDiffControl->GetDetailsWidget(PanelNew.Blueprint)) .DifferencesWithRightPanel(NewDiffControl.ToSharedRef(), &FDetailsDiffControl::GetDifferencesWithRight, Cast<UObject>(PanelNew.Blueprint)) )
1195 Объявляет — SBlueprintDiff::FDiffControl Ret;
1196 Записывает в Ret.DiffControl значение NewDiffControl
1197 Записывает в Ret.Widget значение Splitter
1198 Возвращает Ret
```

<a id="sym-1044963"></a>

## SBlueprintDiff::GenerateComponentsPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1201 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateComponentsPanel()
```

AST · строки 1201–1223

```
1203 Объявляет — TSharedPtr<FSCSDiffControl> NewDiffControl = MakeShared<FSCSDiffControl>(PanelOld.Blueprint, PanelNew.Blueprint, FOnDiffEntryFocused::CreateRaw(this, &SBlueprintDiff::SetCurrentMode, ComponentsMode));
1204 Вызывает NewDiffControl->EnableComments(DifferencesTreeView.ToWeakPtr())
1205 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1207 Объявляет — SBlueprintDiff::FDiffControl Ret;
1208 Записывает в Ret.DiffControl значение NewDiffControl
1209 Записывает в Ret.Widget значение SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(0.5f) [ NewDiffControl->OldTreeWidget() ] + SSplitter::Slot() .Value(0.5f) [ NewDiffControl->NewTreeWidget() ]
1222 Возвращает Ret
```

<a id="sym-1044964"></a>

## SBlueprintDiff::GenerateGeneralFileCommentEntries

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1225 · function

```
SBlueprintDiff::FDiffControl SBlueprintDiff::GenerateGeneralFileCommentEntries()
```

AST · строки 1225–1236

```
1227 Объявляет — const UPackage* Package = PanelOld.Blueprint ? PanelOld.Blueprint->GetPackage() : PanelNew.Blueprint->GetPackage();
1228 Объявляет — const FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(Package->GetName());
1229 Объявляет — const TSharedPtr<FReviewCommentsDiffControl> NewDiffControl = MakeShared<FReviewCommentsDiffControl>(PackagePath.GetLocalFullPath(), DifferencesTreeView.ToWeakPtr());
1230 Вызывает NewDiffControl->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
1232 Объявляет — SBlueprintDiff::FDiffControl Ret;
1233 Записывает в Ret.DiffControl значение NewDiffControl
1235 Возвращает Ret
```

<a id="sym-1044965"></a>

## SBlueprintDiff::GenerateGraphWidgetForPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1238 · function

```
TSharedRef<SOverlay> SBlueprintDiff::GenerateGraphWidgetForPanel(FDiffPanel & OutDiffPanel) const
```

AST · строки 1238–1257

```
1240 Возвращает SNew(SOverlay) + SOverlay::Slot() // Graph slot [ SAssignNew(OutDiffPanel.GraphEditorBox, SBox) .HAlign(HAlign_Fill) [ DefaultEmptyPanel() ] ] + SOverlay::Slot() // Revision info slot .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(20.0f, 10.0f)) [ GenerateRevisionInfoWidgetForPanel(OutDiffPanel.OverlayGraphRevisionInfo, DiffViewUtils::GetPanelLabel(OutDiffPanel.Blueprint, OutDiffPanel.RevisionInfo, FText())) ]
```

<a id="sym-1044966"></a>

## SBlueprintDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1259 · function

```
TSharedRef<SBox> SBlueprintDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

AST · строки 1259–1273

```
1262 Возвращает SAssignNew(OutGeneratedWidget,SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(InRevisionText) .ShadowColorAndOpacity(FColor::Black) .ShadowOffset(FVector2D(1.4,1.4)) ]
```

<a id="sym-1044967"></a>

## SBlueprintDiff::SetCurrentMode

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1275 · function

```
void SBlueprintDiff::SetCurrentMode(FName NewMode)
```

AST · строки 1275–1306

```
1277 Если (CurrentMode == NewMode)
1279   Завершает вызов без значения
1282 Записывает в CurrentMode значение NewMode
1284 Объявляет — FDiffControl* FoundControl = ModePanels.Find(NewMode);
1286 Если (FoundControl)
1289   Если (PanelOld.DetailsView)
1291     Вызывает PanelOld.DetailsView->ShowDetailsForObjects(TArray<UObject*>())
1293   Если (PanelNew.DetailsView)
1295     Вызывает PanelNew.DetailsView->ShowDetailsForObjects(TArray<UObject*>())
1298   Вызывает ModeContents->SetContent(FoundControl->Widget.ToSharedRef())
1300 Иначе
1302   Вызывает ensureMsgf(false, TEXT("Diff panel does not support mode %s"), *NewMode.ToString() )
1305 Вызывает OnModeChanged(NewMode)
```

<a id="sym-1044968"></a>

## SBlueprintDiff::UpdateTopSectionVisibility

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1308 · function

```
void SBlueprintDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

AST · строки 1308–1328

```
1310 Объявляет — SSplitter* GraphToolBarPtr = GraphToolBarWidget.Get();
1311 Объявляет — SSplitter* TopRevisionInfoWidgetPtr = TopRevisionInfoWidget.Get();
1313 Если (!GraphToolBarPtr || !TopRevisionInfoWidgetPtr)
1315   Завершает вызов без значения
1318 Если (InNewViewMode == GraphMode)
1320   Вызывает GraphToolBarPtr->SetVisibility(EVisibility::Visible)
1321   Вызывает TopRevisionInfoWidgetPtr->SetVisibility(EVisibility::Collapsed)
1323 Иначе
1325   Вызывает GraphToolBarPtr->SetVisibility(EVisibility::Collapsed)
1326   Вызывает TopRevisionInfoWidgetPtr->SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1044969"></a>

## SBlueprintDiff::FScopedCategorySortChange::~FScopedCategorySortChange

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1330 · function

```
SBlueprintDiff::FScopedCategorySortChange::~FScopedCategorySortChange()
```

Границы Ctags · строки 1330–1336

```
1332 Если (Blueprint)
1334   Записывает в Blueprint->CategorySorting значение Backup
```

<a id="sym-1044970"></a>

## SBlueprintDiff::FScopedCategorySortChange::SetBlueprint

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1338 · function

```
void SBlueprintDiff::FScopedCategorySortChange::SetBlueprint(UBlueprint * InBlueprint)
```

Границы Ctags · строки 1338–1342

```
1340 Записывает в Blueprint значение InBlueprint
1341 Записывает в Backup значение Blueprint->CategorySorting
```

<a id="sym-1044971"></a>

## SBlueprintDiff::OnModeChanged

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1344 · function

```
void SBlueprintDiff::OnModeChanged(const FName & InNewViewMode) const
```

Передаёт управление UpdateTopSectionVisibility с аргументами InNewViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 1344–1347

```
1346 Вызывает UpdateTopSectionVisibility(InNewViewMode)
```

<a id="sym-1044972"></a>

## SBlueprintDiff::IsGraphDiffNeeded

Source/Editor/Kismet/Private/SBlueprintDiff.cpp, строка 1349 · function

```
bool SBlueprintDiff::IsGraphDiffNeeded(UEdGraph * InGraph) const
```

AST · строки 1349–1353

```
1352 Возвращает !InGraph->GetOuter()->IsA<UK2Node_MathExpression>()
```

<a id="sym-1044973"></a>

## SBlueprintEditorSelectedDebugObjectWidget::~SBlueprintEditorSelectedDebugObjectWidget

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 61 · function

```
SBlueprintEditorSelectedDebugObjectWidget::~SBlueprintEditorSelectedDebugObjectWidget()
```

AST · строки 61–70

```
63 Если (UObjectInitialized() && GEditor)
65   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
67     Вызывает AssetEditorSubsystem->GetDebugObjectDelegateForClass(UObject::StaticClass())->RemoveAll(this)
```

<a id="sym-1044974"></a>

## SBlueprintEditorSelectedDebugObjectWidget::Construct

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 72 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::Construct(const FArguments & InArgs,TSharedPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 72–133

```
74 Записывает в BlueprintEditor значение InBlueprintEditor
76 Вызывает GenerateDebugWorldNames(false)
77 Вызывает GenerateDebugObjectInstances(false)
79 Записывает в LastObjectObserved значение nullptr
80 Записывает в NoDebugInstance->bPinned значение true
82 Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> CurrentDebugInstance = GetDebugObjectInstance();
84 Записывает в DebugWorldsComboBox значение SNew(STextComboBox) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("BlueprintDebugWorldTooltip", "Select a world to debug, will filter what to debug if no specific object selected"), nullptr, TEXT("Shared/Editors/BlueprintEditor/BlueprintDebugger"), TEXT("DebugWorld"))) .OptionsSource(&DebugWorldNames) .InitiallySelectedItem(GetDebugWorldName()) .Visibility(this, &SBlueprintEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible) .OnComboBoxOpening(this, &SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugWorldNames, true) .OnSelectionChanged(this, &SBlueprintEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged) .ContentPadding(FMargin(0.f, 4.f))
97 Записывает в DebugObjectsComboBox значение SNew(SComboBox<TSharedPtr<FBlueprintDebugObjectInstance>>) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("BlueprintDebugObjectTooltip", "Select an object to debug, if set to none will debug any object"), nullptr, TEXT("Shared/Editors/BlueprintEditor/BlueprintDebugger"), TEXT("DebugObject"))) .OptionsSource(&DebugObjects) .InitiallySelectedItem(CurrentDebugInstance) .OnComboBoxOpening(this, &SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances, true) .OnSelectionChanged(this, &SBlueprintEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged) .OnGenerateWidget(this, &SBlueprintEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget) .ContentPadding(FMargin(0.f, 4.f)) .AddMetaData<FTagMetaData>(TEXT("SelectDebugObjectCobmo")) [ SNew(STextBlock) .Text(this, &SBlueprintEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel) ]
115 Операция — ChildSlot [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(FMultiBoxSettings::UseSmallToolBarIcons) .OnGetActiveDetailSlotContent(this, &SBlueprintEditorSelectedDebugObjectWidget::OnGetActiveDetailSlotContent) ]
122 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
124   Вызывает AssetEditorSubsystem->GetDebugObjectDelegateForClass(UObject::StaticClass()) ->AddSP(this, &SBlueprintEditorSelectedDebugObjectWidget::HandleOnDebugObjectAccess)
129 Если (CurrentDebugInstance.IsValid())
131   Записывает в CurrentDebugInstance->bPinned значение true
```

<a id="sym-1044975"></a>

## SBlueprintEditorSelectedDebugObjectWidget::Tick

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 135 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 135–164

```
137 Если (GetBlueprintObj())
139   Если (UObject* Object = GetBlueprintObj()->GetObjectBeingDebugged())
141     Если (Object != LastObjectObserved.Get())
147       Вызывает GenerateDebugObjectInstances(/*bRestoreSelection =*/true)
149       Записывает в LastObjectObserved значение Object
152   Иначе
154     Записывает в LastObjectObserved значение nullptr
157     Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> CurrentSelection = DebugObjectsComboBox->GetSelectedItem();
158     Если (CurrentSelection.IsValid() && CurrentSelection->IsEditorObject())
160       Вызывает GenerateDebugObjectInstances(false)
```

<a id="sym-1044976"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetNoDebugString

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 166 · function

```
const FString & SBlueprintEditorSelectedDebugObjectWidget::GetNoDebugString()
```

Границы Ctags · строки 166–169

```
168 Возвращает NSLOCTEXT("BlueprintEditor", "DebugObjectNothingSelected", "No debug object selected").ToString()
```

<a id="sym-1044977"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugAllWorldsString

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 171 · function

```
const FString & SBlueprintEditorSelectedDebugObjectWidget::GetDebugAllWorldsString() const
```

Границы Ctags · строки 171–174

```
173 Возвращает NSLOCTEXT("BlueprintEditor", "DebugWorldNothingSelected", "All Worlds").ToString()
```

<a id="sym-1044978"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnGetActiveDetailSlotContent

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 176 · function

```
TSharedRef<SWidget> SBlueprintEditorSelectedDebugObjectWidget::OnGetActiveDetailSlotContent(bool bChangedToHighDetail)
```

AST · строки 176–219

```
178 Объявляет — const TSharedRef<SWidget> BrowseButton = PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &SBlueprintEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked), LOCTEXT("DebugSelectActor", "Select and frame the debug actor in the Level Editor."), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SBlueprintEditorSelectedDebugObjectWidget::IsDebugObjectSelected)) );
185 Объявляет — TSharedRef<SWidget> DebugObjectSelectionWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ DebugObjectsComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f) [ BrowseButton ];
203 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ DebugWorldsComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ DebugObjectSelectionWidget ]
```

<a id="sym-1044979"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnRefresh

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 221 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::OnRefresh()
```

AST · строки 221–234

```
223 Если (GetBlueprintObj())
225   Вызывает GenerateDebugWorldNames(false)
226   Вызывает GenerateDebugObjectInstances(false)
228   Если (DebugObjectsComboBox.IsValid())
230     Вызывает DebugWorldsComboBox->SetSelectedItem(GetDebugWorldName())
231     Вызывает DebugObjectsComboBox->SetSelectedItem(GetDebugObjectInstance())
```

<a id="sym-1044980"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugWorldNames

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 236 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugWorldNames(bool bRestoreSelection)
```

AST · строки 236–334

```
238 Вызывает DebugWorldNames.Empty()
239 Вызывает DebugWorlds.Empty()
241 Вызывает DebugWorlds.Add(nullptr)
242 Вызывает DebugWorldNames.Add(MakeShareable(new FString(GetDebugAllWorldsString())))
244 Объявляет — UWorld* PreviewWorld = BlueprintEditor.Pin()->GetPreviewScene()->GetWorld();
246 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
248   Объявляет — UWorld *TestWorld = *It;
251   Объявляет — const bool bIsValidDebugWorld = (TestWorld != nullptr) && TestWorld->WorldType == EWorldType::PIE && TestWorld->PersistentLevel != nullptr && TestWorld->PersistentLevel->OwningWorld == TestWorld;
256   Если (!bIsValidDebugWorld)
258     Переходит к следующей итерации — continue;
261   Объявляет — ENetMode NetMode = TestWorld->GetNetMode();
263   Объявляет — FString WorldName;
265   Выбор ветви — switch (NetMode)
267     Ветка NM_Standalone
268       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldStandalone", "Standalone").ToString()
269       Выходит из ближайшего цикла или switch — break;
271     Ветка NM_ListenServer
272       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldListenServer", "Listen Server").ToString()
273       Выходит из ближайшего цикла или switch — break;
275     Ветка NM_DedicatedServer
276       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldDedicatedServer", "Dedicated Server").ToString()
277       Выходит из ближайшего цикла или switch — break;
279     Ветка NM_Client
280       Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(TestWorld))
282         Записывает в WorldName значение FString::Printf(TEXT("%s %d"), *NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString(), PieContext->PIEInstance - 1)
284       Выходит из ближайшего цикла или switch — break;
285   Операция — ;
287   Если (!WorldName.IsEmpty())
289     Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(TestWorld))
291       Если (!PieContext->CustomDescription.IsEmpty())
293         Обновляет WorldName операцией += с TEXT(" ") + PieContext->CustomDescription
301     Вызывает DebugWorlds.Add(TestWorld)
302     Вызывает DebugWorldNames.Add( MakeShareable(new FString(WorldName)) )
306 Если (DebugWorldsComboBox.IsValid())
309   Если (bRestoreSelection)
311     Объявляет — TSharedPtr<FString> CurrentDebugWorld = GetDebugWorldName();
312     Если (CurrentDebugWorld.IsValid())
314       Вызывает DebugWorldsComboBox->SetSelectedItem(CurrentDebugWorld)
319   Объявляет — TSharedPtr<FString> CurrentSelection = DebugWorldsComboBox->GetSelectedItem();
320   Если (DebugWorldNames.Find(CurrentSelection) == INDEX_NONE)
322     Если (DebugWorldNames.Num() > 0)
324       Вызывает DebugWorldsComboBox->SetSelectedItem(DebugWorldNames[0])
326     Иначе
328       Вызывает DebugWorldsComboBox->ClearSelection()
332   Вызывает DebugWorldsComboBox->RefreshOptions()
```

<a id="sym-1044981"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 336 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances(bool bRestoreSelection)
```

AST · строки 336–561

```
339 Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> LastSelection = GetDebugObjectInstance();
341 Объявляет — TArray<TWeakObjectPtr<UObject>> LastPinnedObjects;
342 Вызывает LastPinnedObjects.Reserve(DebugObjects.Num())
344 Перебор — for (const TSharedPtr<FBlueprintDebugObjectInstance>& DebugObject : DebugObjects)
346   Если (DebugObject.IsValid() && DebugObject->bPinned && DebugObject->ObjectPtr.IsValid())
348     Вызывает LastPinnedObjects.Add(DebugObject->ObjectPtr)
353 Вызывает DebugObjects.Empty()
354 Вызывает DebugObjects.Add(NoDebugInstance)
357 Объявляет — TArray<FCustomDebugObject> CustomDebugObjects;
358 Вызывает BlueprintEditor.Pin()->GetCustomDebugObjects(/*inout*/ CustomDebugObjects)
360 Перебор — for (const FCustomDebugObject& Entry : CustomDebugObjects)
362   Вызывает AddDebugObject(Entry.Object, Entry.NameOverride)
366 Объявляет — UWorld* DebugWorld = nullptr;
367 Если (DebugWorldsComboBox.IsValid())
369   Объявляет — TSharedPtr<FString> CurrentWorldSelection = DebugWorldsComboBox->GetSelectedItem();
370   Объявляет — int32 SelectedIndex = INDEX_NONE;
371   Цикл — for (int32 WorldIdx = 0; WorldIdx < DebugWorldNames.Num(); ++WorldIdx)
373     Если (DebugWorldNames[WorldIdx].IsValid() && CurrentWorldSelection.IsValid() && (*DebugWorldNames[WorldIdx] == *CurrentWorldSelection))
376       Записывает в SelectedIndex значение WorldIdx
377       Выходит из ближайшего цикла или switch — break;
380   Если (SelectedIndex > 0 && DebugWorldNames.IsValidIndex(SelectedIndex))
382     Записывает в DebugWorld значение DebugWorlds[SelectedIndex].Get()
386 Объявляет — UWorld* PreviewWorld = BlueprintEditor.Pin()->GetPreviewScene()->GetWorld();
388 Если (!BlueprintEditor.Pin()->OnlyShowCustomDebugObjects())
390   Объявляет — const bool bModifiedIterator = CVarUseFastDebugObjectDiscovery.GetValueOnGameThread() == 1;
391   Объявляет — UClass* BlueprintClass = GetBlueprintObj()->GeneratedClass;
393   Если (bModifiedIterator && BlueprintClass)
396     Объявляет — TArray<UObject*> BlueprintInstances;
397     Вызывает GetObjectsOfClass(BlueprintClass, BlueprintInstances, true)
399     Цикл — for (auto It = BlueprintInstances.CreateIterator(); It; ++It)
401       Объявляет — UObject* TestObject = *It;
403       Если (PreviewWorld != nullptr && TestObject->IsIn(PreviewWorld))
405         Переходит к следующей итерации — continue;
409       Объявляет — bool bPendingKill = false;
410       Объявляет — UObject* ObjOuter = TestObject;
411       Тело цикла — do
413         Записывает в bPendingKill значение !IsValid(ObjOuter)
414         Записывает в ObjOuter значение ObjOuter->GetOuter()
411       Условие продолжения — (!bPendingKill && ObjOuter != nullptr)
417       Если (!TestObject->HasAnyFlags(RF_ClassDefaultObject) && !bPendingKill)
419         Записывает в ObjOuter значение TestObject
420         Объявляет — UWorld *ObjWorld = nullptr;
421         Объявляет — static bool bUseNewWorldCode = false;
422         Тело цикла — do // Run through at least once in case the TestObject is a UGameInstance
424           Объявляет — UGameInstance *ObjGameInstance = Cast<UGameInstance>(ObjOuter);
426           Записывает в ObjOuter значение ObjOuter->GetOuter()
427           Записывает в ObjWorld значение ObjGameInstance ? ObjGameInstance->GetWorld() : Cast<UWorld>(ObjOuter)
422         Условие продолжения — (ObjWorld == nullptr && ObjOuter != nullptr)
430         Если (ObjWorld)
433           Если (ObjWorld->PersistentLevel && ObjWorld->PersistentLevel->OwningWorld)
435             Записывает в ObjWorld значение ObjWorld->PersistentLevel->OwningWorld
439           Если (DebugWorld && ObjWorld != DebugWorld)
441             Переходит к следующей итерации — continue;
444           Если ((ObjWorld->WorldType == EWorldType::Editor) && (GUnrealEd->GetPIEViewport() == nullptr))
446             Вызывает AddDebugObject(TestObject)
448           Иначе
448             Если (ObjWorld->WorldType == EWorldType::PIE)
450               Вызывает AddDebugObject(TestObject)
456   Иначе
458     Цикл — for (TObjectIterator<UObject> It; It; ++It)
460       Объявляет — UObject* TestObject = *It;
463       Если (PreviewWorld != nullptr && TestObject->IsIn(PreviewWorld))
465         Переходит к следующей итерации — continue;
468       Объявляет — const bool bPassesFlags = !TestObject->HasAnyFlags(RF_ClassDefaultObject) && IsValid(TestObject);
469       Объявляет — const bool bGeneratedByAnyBlueprint = TestObject->GetClass()->ClassGeneratedBy != nullptr;
470       Объявляет — const bool bGeneratedByThisBlueprint = bGeneratedByAnyBlueprint && GetBlueprintObj()->GeneratedClass && TestObject->IsA(GetBlueprintObj()->GeneratedClass);
472       Если (bPassesFlags && bGeneratedByThisBlueprint)
474         Объявляет — UObject *ObjOuter = TestObject;
475         Объявляет — UWorld *ObjWorld = nullptr;
476         Тело цикла — do // Run through at least once in case the TestObject is a UGameInstance
478           Объявляет — UGameInstance *ObjGameInstance = Cast<UGameInstance>(ObjOuter);
480           Записывает в ObjOuter значение ObjOuter->GetOuter()
481           Записывает в ObjWorld значение ObjGameInstance ? ObjGameInstance->GetWorld() : Cast<UWorld>(ObjOuter)
476         Условие продолжения — (ObjWorld == nullptr && ObjOuter != nullptr)
484         Если (ObjWorld)
487           Если (ObjWorld->PersistentLevel && ObjWorld->PersistentLevel->OwningWorld)
489             Записывает в ObjWorld значение ObjWorld->PersistentLevel->OwningWorld
493           Если (DebugWorld && ObjWorld != DebugWorld)
495             Переходит к следующей итерации — continue;
498           Если ((ObjWorld->WorldType == EWorldType::Editor) && (GUnrealEd->GetPIEViewport() == nullptr))
500             Вызывает AddDebugObject(TestObject)
502           Иначе
502             Если (ObjWorld->WorldType == EWorldType::PIE)
504               Вызывает AddDebugObject(TestObject)
512 Перебор — for (const TSharedPtr<FBlueprintDebugObjectInstance>& DebugObject : DebugObjects)
514   Если (DebugObject == NoDebugInstance)
516     Переходит к следующей итерации — continue;
519   Если (DebugObject.IsValid() && DebugObject->ObjectPtr.IsValid() && LastPinnedObjects.Contains(DebugObject->ObjectPtr))
521     Записывает в DebugObject->bPinned значение true
525 Вызывает SortDebugObjects()
527 Если (DebugObjectsComboBox.IsValid())
529   Если (bRestoreSelection)
531     Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> NewSelection = GetDebugObjectInstance();
532     Если (NewSelection.IsValid() && !NewSelection->IsEmptyObject())
535       Вызывает DebugObjectsComboBox->SetSelectedItem(NewSelection)
537     Иначе
537       Если (LastSelection.IsValid() && !LastSelection->IsEditorObject() && !LastSelection->IsEmptyObject())
540         Вызывает DebugObjects.Add(LastSelection)
541         Вызывает DebugObjectsComboBox->SetSelectedItem(LastSelection)
546   Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> CurrentSelection = DebugObjectsComboBox->GetSelectedItem();
547   Если (DebugObjects.Find(CurrentSelection) == INDEX_NONE)
549     Если (DebugObjects.Num() > 0)
551       Вызывает DebugObjectsComboBox->SetSelectedItem(DebugObjects[0])
553     Иначе
555       Вызывает DebugObjectsComboBox->ClearSelection()
559   Вызывает DebugObjectsComboBox->RefreshOptions()
```

<a id="sym-1044982"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectInstance

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 563 · function

```
TSharedPtr<FBlueprintDebugObjectInstance> SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectInstance() const
```

AST · строки 563–584

```
565 Вызывает check(GetBlueprintObj())
566 Объявляет — const FString& PathToDebug = GetBlueprintObj()->GetObjectPathToDebug();
567 Если (!PathToDebug.IsEmpty())
569   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < DebugObjects.Num(); ++ObjectIndex)
571     Если (DebugObjects[ObjectIndex].IsValid() && PathToDebug.Equals(DebugObjects[ObjectIndex]->ObjectPath))
573       Возвращает DebugObjects[ObjectIndex]
578 Если (DebugObjects.Num() > 0)
580   Возвращает DebugObjects[0]
583 Возвращает nullptr
```

<a id="sym-1044983"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugWorldName

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 586 · function

```
TSharedPtr<FString> SBlueprintEditorSelectedDebugObjectWidget::GetDebugWorldName() const
```

AST · строки 586–611

```
588 Вызывает check(GetBlueprintObj())
589 Если (ensure(DebugWorlds.Num() == DebugWorldNames.Num()))
591   Объявляет — UWorld* DebugWorld = GetBlueprintObj()->GetWorldBeingDebugged();
592   Если (DebugWorld != nullptr)
594     Цикл — for (int32 WorldIndex = 0; WorldIndex < DebugWorlds.Num(); ++WorldIndex)
596       Если (DebugWorlds[WorldIndex].IsValid() && (DebugWorlds[WorldIndex].Get() == DebugWorld))
598         Возвращает DebugWorldNames[WorldIndex]
605 Если (DebugWorldNames.Num() > 0)
607   Возвращает DebugWorldNames[0]
610 Возвращает nullptr
```

<a id="sym-1044984"></a>

## SBlueprintEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 613 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 613–632

```
615 Если (NewSelection != GetDebugWorldName())
617   Вызывает check(DebugWorlds.Num() == DebugWorldNames.Num())
618   Цикл — for (int32 WorldIdx = 0; WorldIdx < DebugWorldNames.Num(); ++WorldIdx)
620     Если (DebugWorldNames[WorldIdx] == NewSelection)
622       Вызывает GetBlueprintObj()->SetWorldBeingDebugged(DebugWorlds[WorldIdx].Get())
624       Вызывает GetBlueprintObj()->SetObjectBeingDebugged(nullptr)
625       Вызывает LastObjectObserved.Reset()
627       Вызывает GenerateDebugObjectInstances(false)
628       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1044985"></a>

## SBlueprintEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 634 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged(TSharedPtr<FBlueprintDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 634–648

```
636 Если (NewSelection != GetDebugObjectInstance() && NewSelection.IsValid())
638   Объявляет — UObject* DebugObj = NewSelection->ObjectPtr.Get();
639   Вызывает GetBlueprintObj()->SetObjectBeingDebugged(DebugObj)
641   Если (TSharedPtr<FBlueprintEditor> SharedBlueprintEditor = BlueprintEditor.Pin())
643     Вызывает SharedBlueprintEditor->RefreshMyBlueprint()
646   Записывает в LastObjectObserved значение DebugObj
```

<a id="sym-1044986"></a>

## SBlueprintEditorSelectedDebugObjectWidget::IsDebugObjectSelected

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 650 · function

```
bool SBlueprintEditorSelectedDebugObjectWidget::IsDebugObjectSelected() const
```

AST · строки 650–661

```
652 Вызывает check(GetBlueprintObj())
653 Если (UObject* DebugObj = GetBlueprintObj()->GetObjectBeingDebugged())
655   Если (AActor* Actor = Cast<AActor>(DebugObj))
657     Возвращает true
660 Возвращает false
```

<a id="sym-1044987"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 663 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked()
```

AST · строки 663–674

```
665 Если (UObject* DebugObj = GetBlueprintObj()->GetObjectBeingDebugged())
667   Если (AActor* Actor = Cast<AActor>(DebugObj))
669     Вызывает GEditor->SelectNone(false, true, false)
670     Вызывает GEditor->SelectActor(Actor, true, true, true)
671     Вызывает GUnrealEd->Exec(Actor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
```

<a id="sym-1044988"></a>

## SBlueprintEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 676 · function

```
EVisibility SBlueprintEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible() const
```

AST · строки 676–696

```
678 Если (GEditor->PlayWorld != nullptr)
680   Объявляет — int32 LocalWorldCount = 0;
681   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
683     Если (Context.WorldType == EWorldType::PIE && Context.World() != nullptr)
685       Операция — ++LocalWorldCount
689   Если (LocalWorldCount > 1)
691     Возвращает EVisibility::Visible
695 Возвращает EVisibility::Collapsed
```

<a id="sym-1044989"></a>

## SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 698 · function

```
FString SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel(UObject * TestObject,bool bAddContextIfSelectedInEditor,bool bAddSpawnedContext) const
```

AST · строки 698–787

```
700 Объявляет — FString CustomLabelFromEditor = BlueprintEditor.Pin()->GetCustomDebugObjectLabel(TestObject);
701 Если (!CustomLabelFromEditor.IsEmpty())
703   Возвращает CustomLabelFromEditor
706 Объявляет — auto GetActorLabelStringLambda = [](AActor* InActor, bool bIncludeNetModeSuffix, bool bIncludeSelectedSuffix, bool bIncludeSpawnedContext) { FString Label = InActor->GetActorLabel(); FString Context; if (bIncludeNetModeSuffix) { switch (InActor->GetNetMode()) { case ENetMode::NM_Client: { Context = NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString(); FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InActor->GetWorld()); if (WorldContext != nullptr && WorldContext->PIEInstance > 1) { Context += TEXT(" "); Context += FText::AsNumber(WorldContext->PIEInstance - 1).ToString(); } } break; case ENetMode::NM_ListenServer: case ENetMode::NM_DedicatedServer: Context = NSLOCTEXT("BlueprintEditor", "DebugWorldServer", "Server").ToString(); break; } } if (bIncludeSpawnedContext) { if (!Context.IsEmpty()) { Context += TEXT(", "); } Context += NSLOCTEXT("BlueprintEditor", "DebugObjectSpawned", "spawned").ToString(); } if (bIncludeSelectedSuffix && InActor->IsSelected()) { if (!Context.IsEmpty()) { Context += TEXT(", "); } Context += NSLOCTEXT("BlueprintEditor", "DebugObjectSelected", "selected").ToString(); } if (!Context.IsEmpty()) { Label = FString::Printf(TEXT("%s (%s)"), *Label, *Context); } return Label; };
765 Объявляет — const bool bIncludeNetModeSuffix = *GetDebugWorldName() == GetDebugAllWorldsString();
767 Объявляет — FString Label;
768 Если (AActor* Actor = Cast<AActor>(TestObject))
770   Записывает в Label значение GetActorLabelStringLambda(Actor, bIncludeNetModeSuffix, bAddContextIfSelectedInEditor, bAddSpawnedContext)
772 Иначе
774   Если (AActor* ParentActor = TestObject->GetTypedOuter<AActor>())
777     Объявляет — const FString RelativePath = TestObject->GetName();
778     Записывает в Label значение FString::Printf(TEXT("%s in %s"), *RelativePath, *GetActorLabelStringLambda(ParentActor, bIncludeNetModeSuffix, bAddContextIfSelectedInEditor, bAddSpawnedContext))
780   Иначе
782     Записывает в Label значение TestObject->GetName()
786 Возвращает Label
```

<a id="sym-1044990"></a>

## SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel::__anon09c8016c0102

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 707 · function

```
SBlueprintEditorSelectedDebugObjectWidget::MakeDebugObjectLabel::__anon09c8016c0102(AActor* InActor, bool bIncludeNetModeSuffix, bool bIncludeSelectedSuffix, bool bIncludeSpawnedContext)
```

Лямбда AST · строки 707–762

```
706 Захват лямбды — []
708 Объявляет — FString Label = InActor->GetActorLabel();
710 Объявляет — FString Context;
712 Если (bIncludeNetModeSuffix)
714   Выбор ветви — switch (InActor->GetNetMode())
716     Ветка ENetMode::NM_Client
718       Записывает в Context значение NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString()
720       Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InActor->GetWorld());
721       Если (WorldContext != nullptr && WorldContext->PIEInstance > 1)
723         Обновляет Context операцией += с TEXT(" ")
724         Обновляет Context операцией += с FText::AsNumber(WorldContext->PIEInstance - 1).ToString()
727       Выходит из ближайшего цикла или switch — break;
729     Ветка ENetMode::NM_ListenServer
730     Ветка ENetMode::NM_DedicatedServer
731       Записывает в Context значение NSLOCTEXT("BlueprintEditor", "DebugWorldServer", "Server").ToString()
732       Выходит из ближайшего цикла или switch — break;
736 Если (bIncludeSpawnedContext)
738   Если (!Context.IsEmpty())
740     Обновляет Context операцией += с TEXT(", ")
743   Обновляет Context операцией += с NSLOCTEXT("BlueprintEditor", "DebugObjectSpawned", "spawned").ToString()
746 Если (bIncludeSelectedSuffix && InActor->IsSelected())
748   Если (!Context.IsEmpty())
750     Обновляет Context операцией += с TEXT(", ")
753   Обновляет Context операцией += с NSLOCTEXT("BlueprintEditor", "DebugObjectSelected", "selected").ToString()
756 Если (!Context.IsEmpty())
758   Записывает в Label значение FString::Printf(TEXT("%s (%s)"), *Label, *Context)
761 Возвращает Label
```

<a id="sym-1044991"></a>

## SBlueprintEditorSelectedDebugObjectWidget::FillDebugObjectInstance

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 789 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::FillDebugObjectInstance(TSharedPtr<FBlueprintDebugObjectInstance> Instance)
```

AST · строки 789–818

```
791 Вызывает check(Instance.IsValid())
792 Объявляет — FBlueprintDebugObjectInstance& Ref = *Instance.Get();
794 Если (Ref.ObjectPtr.IsValid())
796   Записывает в Ref.ObjectPath значение Ref.ObjectPtr->GetPathName()
799   Объявляет — FString OriginalPath = UWorld::RemovePIEPrefix(Ref.ObjectPath);
802   Объявляет — UObject* OriginalObject = FindObjectSafe<UObject>(nullptr, *OriginalPath);
804   Если (OriginalObject)
806     Записывает в Ref.EditorObjectPath значение OriginalPath
808   Иначе
811     Записывает в Ref.EditorObjectPath значение FString()
814 Иначе
816   Записывает в Ref.ObjectPath значение Ref.EditorObjectPath = FString()
```

<a id="sym-1044992"></a>

## SBlueprintEditorSelectedDebugObjectWidget::AddDebugObject

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 820 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::AddDebugObject(UObject * TestObject,const FString & TestObjectName)
```

AST · строки 820–839

```
822 Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> NewInstance = MakeShareable(new FBlueprintDebugObjectInstance(TestObject, TestObjectName));
823 Вызывает FillDebugObjectInstance(NewInstance)
825 Если (TestObjectName.IsEmpty())
827   Записывает в NewInstance->ObjectLabel значение MakeDebugObjectLabel(TestObject, true, NewInstance->IsSpawnedObject())
830 Если (UWidget* DebugWidget = Cast<UWidget>(TestObject))
832   Если (!DebugWidget->IsConstructed())
834     Обновляет NewInstance->ObjectLabel операцией += с " (No Slate Widget)"
838 Вызывает DebugObjects.Add(NewInstance)
```

<a id="sym-1044993"></a>

## SBlueprintEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 841 · function

```
TSharedRef<SWidget> SBlueprintEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget(TSharedPtr<FBlueprintDebugObjectInstance> InItem)
```

AST · строки 841–880

```
843 Объявляет — FString ItemString;
844 Объявляет — FString ItemTooltip;
846 Если (InItem.IsValid())
848   Записывает в ItemString значение InItem->ObjectLabel
849   Записывает в ItemTooltip значение InItem->ObjectPath
852 Объявляет — TSharedRef<SHorizontalBox> Container = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*ItemString)) .ToolTipText(FText::FromString(*ItemTooltip)) .Clipping(EWidgetClipping::ClipToBounds) ];
865 Если (!InItem->ObjectPtr.IsExplicitlyNull())
867   Операция — Container->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinBrush, InItem.ToWeakPtr()) .Visibility(this, &SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinVisibility, InItem.ToWeakPtr(), StaticCastWeakPtr<SWidget>(Container.ToWeakPtr())) .DesiredSizeOverride(FVector2D(16.f)) .OnMouseButtonDown(this, &SBlueprintEditorSelectedDebugObjectWidget::OnDebugObjectItemWidgetPinMouseDown, InItem.ToWeakPtr()) ]
879 Возвращает Container
```

<a id="sym-1044994"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 882 · function

```
FText SBlueprintEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel() const
```

AST · строки 882–904

```
884 Объявляет — FString Label;
886 Объявляет — TSharedPtr<FBlueprintDebugObjectInstance> DebugInstance = GetDebugObjectInstance();
887 Если (DebugInstance.IsValid())
889   Записывает в Label значение DebugInstance->ObjectLabel
891   Объявляет — UBlueprint* Blueprint = GetBlueprintObj();
892   Если (Blueprint != nullptr)
894     Объявляет — UObject* DebugObj = Blueprint->GetObjectBeingDebugged();
895     Если (DebugObj != nullptr)
898       Записывает в Label значение MakeDebugObjectLabel(DebugObj, false, DebugInstance->IsSpawnedObject())
903 Возвращает FText::FromString(Label)
```

<a id="sym-1044995"></a>

## SBlueprintEditorSelectedDebugObjectWidget::HandleOnDebugObjectAccess

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 906 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::HandleOnDebugObjectAccess(UObject * InDebugObject)
```

AST · строки 906–917

```
908 Перебор — for (const TSharedPtr<FBlueprintDebugObjectInstance>& DebugObject : DebugObjects)
910   Если (DebugObject.IsValid() && DebugObject->ObjectPtr.Get() == InDebugObject)
912     Записывает в DebugObject->bPinned значение true
913     Записывает в LastObjectObserved значение InDebugObject
914     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1044996"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 919 · function

```
void SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects()
```

AST · строки 919–952

```
921 Вызывает DebugObjects.StableSort( [](const TSharedPtr<FBlueprintDebugObjectInstance>& A, const TSharedPtr<FBlueprintDebugObjectInstance>& B) { if (A == NoDebugInstance) { return true; } if (B == NoDebugInstance) { return false; } if (!B.IsValid()) { return false; } if (!A.IsValid()) { return true; } if (A->bPinned == B->bPinned) { return false; } return A->bPinned; } )
```

<a id="sym-1044997"></a>

## SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects::__anon09c8016c0202

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 923 · function

```
SBlueprintEditorSelectedDebugObjectWidget::SortDebugObjects::__anon09c8016c0202(const TSharedPtr<FBlueprintDebugObjectInstance>& A, const TSharedPtr<FBlueprintDebugObjectInstance>& B)
```

Лямбда AST · строки 923–950

```
922 Захват лямбды — []
924 Если (A == NoDebugInstance)
926   Возвращает true
929 Если (B == NoDebugInstance)
931   Возвращает false
934 Если (!B.IsValid())
936   Возвращает false
939 Если (!A.IsValid())
941   Возвращает true
944 Если (A->bPinned == B->bPinned)
946   Возвращает false
949 Возвращает A->bPinned
```

<a id="sym-1044998"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinBrush

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 954 · function

```
const FSlateBrush * SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinBrush(TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak) const
```

AST · строки 954–965

```
956 Если (TSharedPtr<FBlueprintDebugObjectInstance> Instance = InInstanceWeak.Pin())
958   Если (Instance->bPinned)
960     Возвращает FAppStyle::GetBrush("Icons.Pinned")
964 Возвращает FAppStyle::GetBrush("Icons.Unpinned")
```

<a id="sym-1044999"></a>

## SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinVisibility

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 967 · function

```
EVisibility SBlueprintEditorSelectedDebugObjectWidget::GetDebugObjectItemWidgetPinVisibility(TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak,TWeakPtr<SWidget> InRowWidgetWeak) const
```

AST · строки 967–989

```
969 Если (TSharedPtr<FBlueprintDebugObjectInstance> Instance = InInstanceWeak.Pin())
971   Если (Instance->bPinned)
973     Возвращает EVisibility::Visible
976   Если (TSharedPtr<SWidget> RowWidget = InRowWidgetWeak.Pin())
978     Если (RowWidget->GetParentWidget().IsValid())
980       Если (RowWidget->GetParentWidget()->IsHovered())
982         Возвращает EVisibility::Visible
988 Возвращает EVisibility::Hidden
```

<a id="sym-1045000"></a>

## SBlueprintEditorSelectedDebugObjectWidget::OnDebugObjectItemWidgetPinMouseDown

Source/Editor/Kismet/Private/SBlueprintEditorSelectedDebugObjectWidget.cpp, строка 991 · function

```
FReply SBlueprintEditorSelectedDebugObjectWidget::OnDebugObjectItemWidgetPinMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TWeakPtr<FBlueprintDebugObjectInstance> InInstanceWeak)
```

AST · строки 991–999

```
993 Если (TSharedPtr<FBlueprintDebugObjectInstance> Instance = InInstanceWeak.Pin())
995   Записывает в Instance->bPinned значение !Instance->bPinned
998 Возвращает FReply::Handled()
```


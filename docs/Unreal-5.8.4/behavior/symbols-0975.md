# Записи 974001–975000

[По модулям](README.md) · [Предыдущий том](symbols-0974.md) · [Следующий том](symbols-0976.md)

<a id="sym-974001"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 86 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::FMemAllocGroupingByCallstack(const FText & InShortName,const FText & InTitleName,const FText & InDescription,const FSlateBrush * InIcon,bool bInIsAllocCallstack,bool bInIsInverted,bool bInIsGroupingByFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-974002"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodesInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 87 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GroupNodesInternal(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress,TUniqueFunction<FTableTreeNodePtr (FTableTreeNodePtr &)> ProcessNode) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973976)

<a id="sym-974003"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetGroupNameId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 90 · prototype

```
uint64 UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::GetGroupNameId(const TraceServices::FStackFrame * Frame) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973977)

<a id="sym-974004"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 92 · prototype

```
FCallstackGroup * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateGroup(TArray<FCallstackGroup * > & InOutAllCallstackGroup,FCallstackGroup * InParentGroup,uint64 InGroupNameId,TWeakPtr<FTable> InParentTable,const TraceServices::FStackFrame * InFrame) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973979)

<a id="sym-974005"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateUnsetGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 94 · prototype

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateUnsetGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973980)

<a id="sym-974006"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateNoCallstackGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 95 · prototype

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateNoCallstackGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973981)

<a id="sym-974007"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateEmptyCallstackGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByCallstack.h, строка 96 · prototype

```
FTableTreeNode * UE::Insights::MemoryProfiler::FMemAllocGroupingByCallstack::CreateEmptyCallstackGroup(TWeakPtr<FTable> ParentTable,FTableTreeNode & Parent) const
```

[Разбор связанной реализации](symbols-0974.md#sym-973982)

<a id="sym-974008"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 22 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemAllocGroupingByHeap)
```

Границы Ctags · строки 22–35

```
34 Вызывает SetColor(FLinearColor(1.0f, 0.45f, 0.6f, 1.0f))
```

<a id="sym-974009"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::~FMemAllocGroupingByHeap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 39 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::~FMemAllocGroupingByHeap()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-974010"></a>

## UE::Insights::MemoryProfiler::FMemHeapTreeNode::FMemHeapTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 51 · function

```
UE::Insights::MemoryProfiler::FMemHeapTreeNode::FMemHeapTreeNode(const FName InName,TWeakPtr<FTable> InParentTable)
```

AST · строки 51–54

```
52 Инициализирует — : FTableTreeNode(InName, InParentTable)
53 Пустое тело функции.
```

<a id="sym-974011"></a>

## UE::Insights::MemoryProfiler::FMemHeapTreeNode::~FMemHeapTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 56 · function

```
UE::Insights::MemoryProfiler::FMemHeapTreeNode::~FMemHeapTreeNode()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-974012"></a>

## UE::Insights::MemoryProfiler::FMemHeapTreeNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 60 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemHeapTreeNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.45f, 0.6f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FLinearColor(1.0f, 0.45f, 0.6f, 1.0f)
```

<a id="sym-974013"></a>

## UE::Insights::MemoryProfiler::FMemHeapTreeNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 65 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemHeapTreeNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.45f, 0.6f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FLinearColor(1.0f, 0.45f, 0.6f, 1.0f)
```

<a id="sym-974014"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 71 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemHeapTreeNode)
```

Границы Ctags · строки 71–107

```
77 Объявляет — auto HeapGroup = MakeShared<FMemHeapTreeNode>(FName(Spec.Name), InParentTable);
78 Если (int32(Spec.Id) >= NodeTable.Num())
80   Вызывает NodeTable.AddDefaulted(int32(Spec.Id) - NodeTable.Num() + 1)
83 Объявляет — FTableTreeNodePtr HeapsSubGroup;
84 Если (uint32(Spec.Flags) & uint32(EMemoryTraceHeapFlags::Root))
86   Записывает в HeapsSubGroup значение MakeShared<FTableTreeNode>(FName(TEXT("Heaps")), InParentTable)
87   Вызывает HeapGroup->AddChildAndSetParent(HeapsSubGroup)
89   Объявляет — auto AllocsSubGroup = MakeShared<FTableTreeNode>(FName(TEXT("Allocs")), InParentTable);
90   Вызывает HeapGroup->AddChildAndSetParent(AllocsSubGroup)
92   Записывает в NodeTable[int32(Spec.Id)] значение AllocsSubGroup
94 Иначе
96   Записывает в HeapsSubGroup значение HeapGroup
97   Записывает в NodeTable[int32(Spec.Id)] значение HeapGroup
100 Перебор — for (TraceServices::IAllocationsProvider::FHeapSpec* ChildSpec : Spec.Children)
102   Объявляет — auto ChildNode = MakeGroupNodeHierarchy(*ChildSpec, InParentTable, NodeTable);
103   Вызывает HeapsSubGroup->AddChildAndSetParent(ChildNode)
106 Возвращает HeapGroup
```

<a id="sym-974015"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 111 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 111–168

```
117 Вызывает ParentGroup.ClearChildren()
120 Объявляет — TArray<FTableTreeNodePtr> HeapNodes;
123 Объявляет — TraceServices::FProviderReadScopeLock _(AllocProvider);
124 Вызывает AllocProvider.EnumerateRootHeaps([&](HeapId Id, const TraceServices::IAllocationsProvider::FHeapSpec& Spec) { FTableTreeNodePtr RootHeapGroup = MakeGroupNodeHierarchy(Spec, InParentTable, HeapNodes); ParentGroup.AddChildAndSetParent(RootHeapGroup); })
132 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
134   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
136     Завершает вызов без значения
139   Если (NodePtr->IsGroup())
141     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
142     Переходит к следующей итерации — continue;
145   Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(*NodePtr);
146   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
148   Если (Alloc)
152     Объявляет — const uint8 HeapId = static_cast<uint8>(Alloc->GetRootHeap());
153     Объявляет — FTableTreeNodePtr GroupPtr = HeapNodes[HeapId];
154     Если (ensure(GroupPtr.IsValid()))
156       Объявляет — constexpr uint32 MaxRootHeaps = 16;
157       Если (Alloc->IsHeap() && HeapId < MaxRootHeaps)
159         Вызывает GroupPtr->GetParent()->GetChildren()[0]->AddChildAndSetParent(NodePtr)
161       Иначе
163         Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-974016"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes::__anonc51c97fb0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.cpp, строка 125 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes::__anonc51c97fb0102(HeapId Id, const TraceServices::IAllocationsProvider::FHeapSpec& Spec)
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — [&]
126 Объявляет — FTableTreeNodePtr RootHeapGroup = MakeGroupNodeHierarchy(Spec, InParentTable, HeapNodes);
127 Вызывает ParentGroup.AddChildAndSetParent(RootHeapGroup)
```

<a id="sym-974017"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::FMemAllocGroupingByHeap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::FMemAllocGroupingByHeap(const TraceServices::IAllocationsProvider & AllocProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-974018"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByHeap.h, строка 26 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByHeap::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974015)

<a id="sym-974019"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.cpp, строка 20 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemAllocGroupingBySize)
```

Передаёт управление ResetThresholdsPow2 без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–32

```
31 Вызывает ResetThresholdsPow2()
```

<a id="sym-974020"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::~FMemAllocGroupingBySize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.cpp, строка 36 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::~FMemAllocGroupingBySize()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-974021"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::ResetThresholdsPow2

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.cpp, строка 42 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::ResetThresholdsPow2()
```

AST · строки 42–73

```
44 Записывает в bIsPow2 значение true
46 Объявляет — constexpr uint32 NumThresholds = 65;
48 Объявляет — FNumberFormattingOptions FormattingOptions;
49 Записывает в FormattingOptions.MinimumIntegralDigits значение 2
51 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
52 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 1
54 Вызывает Thresholds.Reset(65)
56 Вызывает Thresholds.Add({ 0, LOCTEXT("Grouping_BySize_0", "00 : 0 bytes") })
57 Вызывает Thresholds.Add({ 1, LOCTEXT("Grouping_BySize_1", "01 : 1 byte") })
58 Вызывает Thresholds.Add({ 3, LOCTEXT("Grouping_BySize_2", "02 : 2 or 3 bytes") })
60 Цикл — for (uint32 Index = 3; Index < 64; ++Index)
62   Объявляет — const uint64 Size1 = 1ULL << (Index - 1);
63   Объявляет — const uint64 Size2 = 1ULL << Index;
64   Объявляет — const FText Name = FText::Format(LOCTEXT("Grouping_BySize_Pow2_Fmt", "{0} : [{1} .. {2})"), FText::AsNumber(Index, &FormattingOptions), FText::AsMemory(Size1, &FormattingOptionsMem), FText::AsMemory(Size2, &FormattingOptionsMem));
68   Вызывает Thresholds.Add({ Size2 - 1ULL, Name })
71 Объявляет — const FText Name64 = FText::Format(LOCTEXT("Grouping_BySize_64_Fmt", "64 : [{0} .. MAX]"), FText::AsMemory(1ULL << 63, &FormattingOptionsMem));
72 Вызывает Thresholds.Add({ ~0ULL, Name64 })
```

<a id="sym-974022"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.cpp, строка 77 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 77–148

```
83 Объявляет — TArray<FTableTreeNodePtr> GroupMap;
84 Вызывает GroupMap.AddDefaulted(Thresholds.Num())
86 Вызывает ParentGroup.ClearChildren()
88 Объявляет — FTableTreeNodePtr UnsetGroupPtr = nullptr;
89 Объявляет — static FName NotAvailableName(TEXT("N/A"));
91 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
93   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
95     Завершает вызов без значения
98   Если (NodePtr->IsGroup())
100     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
101     Переходит к следующей итерации — continue;
104   Объявляет — FTableTreeNodePtr GroupPtr = nullptr;
106   Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(*NodePtr);
107   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
108   Если (Alloc)
110     Объявляет — const uint64 Size = FMath::Abs(Alloc->GetSize());
112     Объявляет — uint32 ThresholdIndex;
113     Если (bIsPow2)
115       Записывает в ThresholdIndex значение 64u - static_cast<uint32>(FMath::CountLeadingZeros64(Size))
117     Иначе
119       Записывает в ThresholdIndex значение Algo::UpperBoundBy(Thresholds, Size, &FThreshold::Size) - 1
122     Записывает в GroupPtr значение GroupMap[ThresholdIndex]
123     Если (!GroupPtr)
125       Объявляет — const FThreshold& Threshold = Thresholds[ThresholdIndex];
126       Записывает в GroupPtr значение MakeShared<FTableTreeNode>(FName(Threshold.Name.ToString(), 0), InParentTable)
127       Вызывает GroupPtr->SetExpansion(false)
128       Вызывает ParentGroup.AddChildAndSetParent(GroupPtr)
129       Записывает в GroupMap[ThresholdIndex] значение GroupPtr
133   Если (GroupPtr != nullptr)
135     Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
137   Иначе
139     Если (!UnsetGroupPtr)
141       Записывает в UnsetGroupPtr значение MakeShared<FTableTreeNode>(NotAvailableName, InParentTable)
142       Вызывает UnsetGroupPtr->SetExpansion(false)
143       Вызывает ParentGroup.AddChildAndSetParent(UnsetGroupPtr)
145     Вызывает UnsetGroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-974023"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::FMemAllocGroupingBySize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 28 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::FMemAllocGroupingBySize()
```

Реализация для этой записи пока не установлена.

<a id="sym-974024"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::~FMemAllocGroupingBySize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 29 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::~FMemAllocGroupingBySize()
```

[Разбор связанной реализации](symbols-0975.md#sym-974020)

<a id="sym-974025"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GetThresholds

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 31 · function

```
const TArray<FThreshold> & UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GetThresholds() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Thresholds
```

<a id="sym-974026"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::EditThresholds

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 32 · function

```
TArray<FThreshold> & UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::EditThresholds()
```

Границы Ctags · строки 32–32

```
32 Записывает в bIsPow2 значение false
32 Возвращает Thresholds
```

<a id="sym-974027"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::IsPow2

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 34 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::IsPow2() const
```

AST · строки 34–34

```
34 Возвращает bIsPow2
```

<a id="sym-974028"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::ResetThresholdsPow2

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 35 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::ResetThresholdsPow2()
```

[Разбор связанной реализации](symbols-0975.md#sym-974021)

<a id="sym-974029"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySize.h, строка 37 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySize::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974022)

<a id="sym-974030"></a>

## UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::GetSetKey

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 23 · function

```
uint64 UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::GetSetKey(const TPair<uint64,FTableTreeNodePtr> & Element)
```

AST · строки 23–26

```
25 Возвращает Element.Key
```

<a id="sym-974031"></a>

## UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::GetKeyHash

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 27 · function

```
uint32 UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::GetKeyHash(const uint64 Key)
```

AST · строки 27–31

```
30 Возвращает (uint32)(Key >> 12)
```

<a id="sym-974032"></a>

## UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::Matches

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 32 · function

```
bool UE::Insights::MemoryProfiler::TMemoryPageMapKeyFuncs::Matches(const uint64 A,const uint64 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 32–35

```
34 Возвращает A == B
```

<a id="sym-974033"></a>

## UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::FMemSwapPageTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 48 · function

```
UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::FMemSwapPageTreeNode(const FName InName,TWeakPtr<FTable> InParentTable)
```

AST · строки 48–51

```
49 Инициализирует — : FTableTreeNode(InName, InParentTable)
50 Пустое тело функции.
```

<a id="sym-974034"></a>

## UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::~FMemSwapPageTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 53 · function

```
UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::~FMemSwapPageTreeNode()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-974035"></a>

## UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 57 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.8f, 0.4f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FLinearColor(0.3f, 0.8f, 0.4f, 1.0f)
```

<a id="sym-974036"></a>

## UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 62 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemSwapPageTreeNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.8f, 0.4f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FLinearColor(0.2f, 0.8f, 0.4f, 1.0f)
```

<a id="sym-974037"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 78 · prototype

```
UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::INSIGHTS_DECLARE_RTTI(FMemSwappedAllocsTreeNode,FMemAllocValueNode)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-974038"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::FMemSwappedAllocsTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 84 · function

```
UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::FMemSwappedAllocsTreeNode(const FName InName,int64 InSwappedSize,TWeakPtr<FTable> InParentTable)
```

AST · строки 84–88

```
85 Инициализирует — : FMemAllocValueNode(InName, InParentTable) , SwappedSize(InSwappedSize)
87 Пустое тело функции.
```

<a id="sym-974039"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::~FMemSwappedAllocsTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 90 · function

```
UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::~FMemSwappedAllocsTreeNode()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-974040"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 94 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.8f, 0.4f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FLinearColor(0.3f, 0.8f, 0.4f, 1.0f)
```

<a id="sym-974041"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 99 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.4f, 0.5f, 0.4f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FLinearColor(0.4f, 0.5f, 0.4f, 1.0f)
```

<a id="sym-974042"></a>

## UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetValueI64

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 104 · function

```
int64 UE::Insights::MemoryProfiler::FMemSwappedAllocsTreeNode::GetValueI64() const
```

AST · строки 104–107

```
106 Возвращает SwappedSize
```

<a id="sym-974043"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 118 · function

```
FMemSwappedAllocsTreeNode UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemAllocGroupingBySwapPage)
```

Границы Ctags · строки 118–136

```
135 Вызывает SetColor(FLinearColor(0.2f, 0.8f, 0.4f, 1.0f))
```

<a id="sym-974044"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::~FMemAllocGroupingBySwapPage

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 140 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::~FMemAllocGroupingBySwapPage()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-974045"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 146 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 146–158

```
152 Вызывает ParentGroup.ClearChildren()
154 Объявляет — FSwapNodeMap SwapNodes;
155 Вызывает GatherSwapNodes(Nodes, SwapNodes, InParentTable, InAsyncOperationProgress)
157 Вызывает GroupNodesInternal(Nodes, ParentGroup, InParentTable, InAsyncOperationProgress, [this,InParentTable, SwapNodes](FTableTreeNodePtr& InTableTreeNodePtr) { return ProcessNodeForSwapInfo(InTableTreeNodePtr, InParentTable, SwapNodes); })
```

<a id="sym-974046"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes::__anondd671dd50102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 157 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes::__anondd671dd50102(FTableTreeNodePtr& InTableTreeNodePtr)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this,InParentTable, SwapNodes]
157 Возвращает ProcessNodeForSwapInfo(InTableTreeNodePtr, InParentTable, SwapNodes)
```

<a id="sym-974047"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GatherSwapNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 162 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GatherSwapNodes(const TArray<FTableTreeNodePtr> & Nodes,FSwapNodeMap & SwapNodeMap,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 162–188

```
164 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
166   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
168     Завершает вызов без значения
171   Если (!NodePtr->Is<FMemAllocNode>())
173     Переходит к следующей итерации — continue;
175   Объявляет — const FMemAllocNode& MemAllocNode = NodePtr->As<FMemAllocNode>();
176   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
178   Если (Alloc && Alloc->IsSwap())
180     Объявляет — auto SwapEntry = MakeShared<FMemSwapPageTreeNode>(FName(FString::Printf(TEXT("0x%016llx"), Alloc->GetAddress())), InParentTable);
181     Вызывает NodePtr->SetExpansion(false)
182     Вызывает SwapEntry->AddChildAndSetParent(NodePtr)
184     Вызывает ensure(SwapNodeMap.Find(Alloc->GetAddress()) == nullptr)
185     Вызывает SwapNodeMap.Add(Alloc->GetAddress(), SwapEntry)
```

<a id="sym-974048"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 192 · function

```
FTableTreeNodePtr UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo(FTableTreeNodePtr & NodePtr,TWeakPtr<FTable> InParentTable,const FSwapNodeMap & SwapNodeMap) const
```

AST · строки 192–293

```
194 Если (!NodePtr->Is<FMemAllocNode>())
196   Возвращает FTableTreeNodePtr()
199 Объявляет — const FMemAllocNode& MemAllocNode = NodePtr->As<FMemAllocNode>();
200 Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
202 Объявляет — const bool bIsInSwap = Alloc && Alloc->IsSwap();
203 Если (bIsInSwap || !Alloc)
205   Возвращает FTableTreeNodePtr()
208 Объявляет — int64 SwappedSize = 0;
210 Объявляет — const uint64 PageSize = AllocProvider.GetPlatformPageSize();
211 Объявляет — const uint64 PageMask = ~(PageSize - 1);
213 Объявляет — const uint64 AllocStart = Alloc->GetAddress();
214 Объявляет — const uint64 AllocEnd = AllocStart + FMath::Max(Alloc->GetSize(), 1);
215 Объявляет — const uint64 PageRangeStart = AllocStart & PageMask;
216 Объявляет — const uint64 PageRangeEnd = (AllocEnd + PageSize - 1) & PageMask;
217 Объявляет — const uint64 PageAmount = (PageRangeEnd - PageRangeStart) / PageSize;
219 Объявляет — TArray<FMemSwapPageTreeNodePtr> SwapPagesEncountered;
221 Цикл — for (uint64 PageAddress = PageRangeStart; PageAddress < PageRangeEnd; PageAddress += PageSize)
223   Объявляет — const FMemSwapPageTreeNodePtr* SwapNodePtrPtr = SwapNodeMap.Find(PageAddress);
224   Если (!SwapNodePtrPtr)
226     Переходит к следующей итерации — continue;
228   Объявляет — uint64 AllocSizeInPage = PageSize;
230   Если (PageAddress < AllocStart)
233     Обновляет AllocSizeInPage операцией -= с AllocStart - PageAddress
235   Если (PageAddress + PageSize > AllocEnd)
238     Обновляет AllocSizeInPage операцией -= с PageAddress + PageSize - AllocEnd
241   Если (AllocSizeInPage)
243     Вызывает SwapPagesEncountered.Add(*SwapNodePtrPtr)
246   Обновляет SwappedSize операцией += с AllocSizeInPage
249 Если (SwapPagesEncountered.IsEmpty())
252   Возвращает FTableTreeNodePtr()
256 Если (SwappedSize)
258   Вызывает ensure(SwappedSize <= FMath::Max(Alloc->GetSize(), 1))
259   Объявляет — auto SwappedWrapper = MakeShared<FMemSwappedAllocsTreeNode>(FName(FString::Printf(TEXT("%s swap info"), *NodePtr->GetName().ToString())), SwappedSize, InParentTable);
260   Вызывает SwappedWrapper->AddChildAndSetParent(NodePtr)
262   Если (TSharedPtr<FTable> SharedTable = InParentTable.Pin())
264     Объявляет — auto SwapEventsGroup = MakeShared<FMemSwapPageTreeNode>(FName(FString::Printf(TEXT("Swap events"))), InParentTable);
265     Вызывает SwappedWrapper->AddChildAndSetParent(SwapEventsGroup)
268     Перебор — for (FMemSwapPageTreeNodePtr& SwapPage : SwapPagesEncountered)
270       Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = StaticCastSharedPtr<FMemAllocTable>(SharedTable);
271       Если (!MemAllocTable.IsValid())
273         Переходит к следующей итерации — continue;
276       Вызывает SwapPage->EnumerateChildren([&SwapEventsGroup, &MemAllocTable](const FBaseTreeNodePtr& ChildNode) -> bool { // duplicate swap alloc nodes if (ChildNode->Is<FMemAllocNode>()) { const FMemAllocNode& SwapAllocNode = ChildNode->As<FMemAllocNode>(); FMemAllocNodePtr DupeSwapNodePtr = MakeShared<FMemAllocNode>(ChildNode->GetName(), MemAllocTable, SwapAllocNode.GetRowIndex()); SwapEventsGroup->AddChildAndSetParent(DupeSwapNodePtr); } return true; })
288     Записывает в NodePtr значение SwappedWrapper
292 Возвращает NodePtr
```

<a id="sym-974049"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo::__anondd671dd50202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.cpp, строка 277 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo::__anondd671dd50202(const FBaseTreeNodePtr& ChildNode)
```

Лямбда AST · строки 277–286

```
276 Захват лямбды — [&SwapEventsGroup, &MemAllocTable]
279 Если (ChildNode->Is<FMemAllocNode>())
281   Объявляет — const FMemAllocNode& SwapAllocNode = ChildNode->As<FMemAllocNode>();
282   Объявляет — FMemAllocNodePtr DupeSwapNodePtr = MakeShared<FMemAllocNode>(ChildNode->GetName(), MemAllocTable, SwapAllocNode.GetRowIndex());
283   Вызывает SwapEventsGroup->AddChildAndSetParent(DupeSwapNodePtr)
285 Возвращает true
```

<a id="sym-974050"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::FMemAllocGroupingBySwapPage

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 27 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::FMemAllocGroupingBySwapPage(const TraceServices::IAllocationsProvider & AllocProvider,bool bInIsInverted,bool bInIsGroupingByFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-974051"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 30 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974045)

<a id="sym-974052"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::Matches

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 35 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::Matches(const uint64 A,const uint64 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 35–35

```
35 Возвращает A == B
```

<a id="sym-974053"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::GetSetKey

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 36 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::GetSetKey(const TPair<uint64,FMemSwapPageTreeNodePtr> & Element)
```

AST · строки 36–36

```
36 Возвращает Element.Key
```

<a id="sym-974054"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::GetKeyHash

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 37 · function

```
uint32 UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::TMemoryPageMapKeyFuncs::GetKeyHash(const uint64 Key)
```

AST · строки 37–41

```
40 Возвращает (uint32)(Key >> 12)
```

<a id="sym-974055"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 45 · prototype

```
FTableTreeNodePtr UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::ProcessNodeForSwapInfo(FTableTreeNodePtr & NodePtr,TWeakPtr<FTable> InParentTable,const FSwapNodeMap & SwapNodeMap) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974048)

<a id="sym-974056"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GatherSwapNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingBySwapPage.h, строка 47 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingBySwapPage::GatherSwapNodes(const TArray<FTableTreeNodePtr> & Nodes,FSwapNodeMap & SwapNodeMap,TWeakPtr<FTable> ParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974047)

<a id="sym-974057"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 26 · function

```
FMemAllocGroupingByTag UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemTagTableTreeNode)
```

Границы Ctags · строки 26–41

```
40 Вызывает SetColor(FLinearColor(0.75f, 0.5f, 1.0f, 1.0f))
```

<a id="sym-974058"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 45 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 45–267

```
51 Операция — using TagIdType = TraceServices::TagIdType;
53 Вызывает ParentGroup.ClearChildren()
55 Объявляет — constexpr TagIdType InvalidTagId = ~0u;
56 Операция — struct FTagNode { FTagNode(const TCHAR* InName, TagIdType InId, TagIdType InParentId, FTableTreeNodePtr InTreeNode) : Name(InName), Id(InId), ParentId(InParentId), TreeNode(InTreeNode), Parent(nullptr), AllocCount(0) {} void MergeTagNodesByName(TMap<TagIdType, FTagNode*>& IdToNodeMap) { const int32 ChildrenCount = Children.Num(); for (int32 Index = 0; Index < ChildrenCount; ++Index) { FTagNode* CurrentNode = Children[Index]; for (int32 TargetIndex = 0; TargetIndex < Index; ++TargetIndex) { FTagNode* TargetNode = Children[TargetIndex]; //if (FCString::Strcmp(TargetNode->Name, CurrentNode->Name) == 0) // Name is persistent string so we can compare pointers directly. if (TargetNode->Name == CurrentNode->Name) { // Move children from CurrentNode to TargetNode. for (FTagNode* Child : CurrentNode->Children) { TargetNode->Children.Add(Child); Child->Parent = TargetNode; } CurrentNode->Children.Reset(); // Allocs with CurrentNode's tag id will go to TargetNode.
						IdToNodeMap.Emplace(CurrentNode->Id, TargetNode);

						break;
					}
				}
			}
			for (FTagNode* Child : Children)
			{
				Child->MergeTagNodesByName(IdToNodeMap);
			}
		};

		const TCHAR* Name; // persistent string (from Session's StringStore or static string) TagIdType Id; TagIdType ParentId; FTableTreeNodePtr TreeNode; FTagNode* Parent; TArray<FTagNode*> Children; uint64 AllocCount; }
107 Объявляет — TArray<FTagNode*> TagNodes;
108 Объявляет — TMap<TagIdType, FTagNode*> IdToNodeMap;
110 Операция — class FScopedMemory { public: FScopedMemory(TArray<FTagNode*>& InTagNodes) : TagNodes(InTagNodes) { } ~FScopedMemory() { for (FTagNode* TagNode : TagNodes) { delete TagNode; } } private: TArray<FTagNode*>& TagNodes; }
128 Объявляет — FScopedMemory _(TagNodes);
132 Объявляет — TraceServices::FProviderReadScopeLock TagProviderReadScopeLock(TagProvider);
133 Вызывает TagProvider.EnumerateTags([&](const TCHAR* Name, const TCHAR* FullName, TagIdType Id, TagIdType ParentId) { FTableTreeNodePtr TreeNode = MakeShared<FMemTagTableTreeNode>(InParentTable, FullName, Name); FTagNode* TagNode = new FTagNode(Name, Id, ParentId, TreeNode); TagNodes.Add(TagNode); IdToNodeMap.Add(Id, TagNode); })
143 Объявляет — constexpr TagIdType UntaggedNodeId = 0;
144 Объявляет — FTagNode* UntaggedNode = IdToNodeMap.FindRef(UntaggedNodeId);
145 Если (!UntaggedNode)
147   Объявляет — const TCHAR* UntaggedNodeName = TEXT("Untagged");
148   Объявляет — FTableTreeNodePtr UntaggedTreeNode = MakeShared<FMemTagTableTreeNode>(InParentTable, UntaggedNodeName, UntaggedNodeName);
149   Записывает в UntaggedNode значение new FTagNode(UntaggedNodeName, UntaggedNodeId, InvalidTagId, UntaggedTreeNode)
150   Вызывает TagNodes.Add(UntaggedNode)
151   Вызывает IdToNodeMap.Add(UntaggedNodeId, UntaggedNode)
155 Объявляет — constexpr TagIdType UnknownTagNodeId = ~0u - 1;
156 Объявляет — FTagNode* UnknownTagNode = IdToNodeMap.FindRef(UnknownTagNodeId);
157 Если (!UnknownTagNode)
159   Объявляет — const TCHAR* UnknownNodeName = TEXT("Unknown");
160   Объявляет — FTableTreeNodePtr UnknownTagTreeNode = MakeShared<FMemTagTableTreeNode>(InParentTable, UnknownNodeName, UnknownNodeName);
161   Записывает в UnknownTagNode значение new FTagNode(UnknownNodeName, UnknownTagNodeId, InvalidTagId, UnknownTagTreeNode)
162   Вызывает TagNodes.Add(UnknownTagNode)
163   Вызывает IdToNodeMap.Add(UnknownTagNodeId, UnknownTagNode)
167 Объявляет — const TCHAR* RootNodeName = TEXT("Root");
168 Объявляет — FTagNode Root(RootNodeName, InvalidTagId, InvalidTagId, nullptr);
169 Перебор — for (FTagNode* TagNode : TagNodes)
171   Если (TagNode->ParentId == InvalidTagId)
173     Записывает в TagNode->Parent значение &Root
175   Иначе
177     Записывает в TagNode->Parent значение IdToNodeMap.FindRef(TagNode->ParentId)
178     Если (!TagNode->Parent)
180       Записывает в TagNode->Parent значение UnknownTagNode
184   Вызывает TagNode->Parent->Children.Add(TagNode)
187 Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
189   Завершает вызов без значения
192 Ветка препроцессора — #if INSIGHTS_MERGE_MEM_TAGS_BY_NAME
194   Вызывает Root.MergeTagNodesByName(IdToNodeMap)
198 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
200   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
202     Завершает вызов без значения
205   Если (NodePtr->IsGroup())
207     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
208     Переходит к следующей итерации — continue;
211   Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(*NodePtr);
212   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
213   Если (Alloc)
215     Объявляет — const TagIdType TagId = Alloc->GetTagId();
216     Объявляет — FTagNode* TagNode = IdToNodeMap.FindRef(TagId);
217     Если (!TagNode)
219       Записывает в TagNode значение UnknownTagNode
221     Вызывает TagNode->TreeNode->AddChildAndSetParent(NodePtr)
222     Операция — TagNode->AllocCount++
224   Иначе
226     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
230 Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
232   Завершает вызов без значения
235 Перебор — for (FTagNode* TagNode : TagNodes)
237   Объявляет — FTagNode* Parent = TagNode->Parent;
238   Цикл с условием — while (Parent)
240     Обновляет Parent->AllocCount операцией += с TagNode->AllocCount
241     Записывает в Parent значение Parent->Parent
245 Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
247   Завершает вызов без значения
251 Перебор — for (FTagNode* TagNode : TagNodes)
253   Если (TagNode->AllocCount > 0)
255     Вызывает check(TagNode->TreeNode)
256     Если (TagNode->Parent->TreeNode)
258       Вызывает TagNode->Parent->TreeNode->AddChildAndSetParent(TagNode->TreeNode)
260     Иначе
262       Вызывает check(TagNode->Parent == &Root)
263       Вызывает ParentGroup.AddChildAndSetParent(TagNode->TreeNode)
```

<a id="sym-974059"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FTagNode::FTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 58 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FTagNode::FTagNode(const TCHAR * InName,TagIdType InId,TagIdType InParentId,FTableTreeNodePtr InTreeNode)
```

AST · строки 58–60

```
59 Инициализирует — : Name(InName), Id(InId), ParentId(InParentId), TreeNode(InTreeNode), Parent(nullptr), AllocCount(0)
60 Пустое тело функции.
```

<a id="sym-974060"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FTagNode::MergeTagNodesByName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 62 · function

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FTagNode::MergeTagNodesByName(TMap<TagIdType,FTagNode * > & IdToNodeMap)
```

AST · строки 62–95

```
64 Объявляет — const int32 ChildrenCount = Children.Num();
65 Цикл — for (int32 Index = 0; Index < ChildrenCount; ++Index)
67   Объявляет — FTagNode* CurrentNode = Children[Index];
68   Цикл — for (int32 TargetIndex = 0; TargetIndex < Index; ++TargetIndex)
70     Объявляет — FTagNode* TargetNode = Children[TargetIndex];
74     Если (TargetNode->Name == CurrentNode->Name)
77       Перебор — for (FTagNode* Child : CurrentNode->Children)
79         Вызывает TargetNode->Children.Add(Child)
80         Записывает в Child->Parent значение TargetNode
82       Вызывает CurrentNode->Children.Reset()
85       Вызывает IdToNodeMap.Emplace(CurrentNode->Id, TargetNode)
87       Выходит из ближайшего цикла или switch — break;
91 Перебор — for (FTagNode* Child : Children)
93   Вызывает Child->MergeTagNodesByName(IdToNodeMap)
```

<a id="sym-974061"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FScopedMemory::FScopedMemory

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 113 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FScopedMemory::FScopedMemory(TArray<FTagNode * > & InTagNodes)
```

AST · строки 113–116

```
114 Инициализирует — : TagNodes(InTagNodes)
115 Пустое тело функции.
```

<a id="sym-974062"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FScopedMemory::~FScopedMemory

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 117 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::FScopedMemory::~FScopedMemory()
```

AST · строки 117–123

```
119 Перебор — for (FTagNode* TagNode : TagNodes)
121   Операция — delete TagNode
```

<a id="sym-974063"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::__anonfd81cdd90102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 134 · function

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes::__anonfd81cdd90102(const TCHAR* Name, const TCHAR* FullName, TagIdType Id, TagIdType ParentId)
```

Лямбда AST · строки 134–139

```
133 Захват лямбды — [&]
135 Объявляет — FTableTreeNodePtr TreeNode = MakeShared<FMemTagTableTreeNode>(InParentTable, FullName, Name);
136 Объявляет — FTagNode* TagNode = new FTagNode(Name, Id, ParentId, TreeNode);
137 Вызывает TagNodes.Add(TagNode)
138 Вызывает IdToNodeMap.Add(Id, TagNode)
```

<a id="sym-974064"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 273 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize() const
```

AST · строки 273–348

```
275 Записывает в LLMSize значение 0
277 Объявляет — TSharedPtr<FTable> Table = ParentTable.Pin();
278 Если (!Table.IsValid())
280   Завершает вызов без значения
283 Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = StaticCastSharedPtr<FMemAllocTable>(Table);
284 Если (!MemAllocTable.IsValid())
286   Завершает вызов без значения
289 Объявляет — double Time = MemAllocTable->GetTimeMarkerA();
291 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
292 Если (!Session.IsValid())
294   Завершает вызов без значения
297 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
298 Если (!SharedState)
300   Завершает вызов без значения
303 Объявляет — TraceServices::FMemoryTrackerId TrackerId = FMemoryTracker::InvalidTrackerId;
304 Объявляет — TraceServices::FMemoryTagId TagId = FMemoryTag::InvalidTagId;
306 Объявляет — const FMemoryTagList& TagList = SharedState->GetTagList();
307 Перебор — for (const FMemoryTag* MemTag : TagList.GetTags())
309   Если (MemTag)
311     Объявляет — const FString& FullName = MemTag->GetStatFullName();
312     Если (FCString::Stricmp(*FullName, TagFullName) == 0)
314       Записывает в TrackerId значение MemTag->GetTrackerId()
315       Записывает в TagId значение MemTag->GetId()
316       Выходит из ближайшего цикла или switch — break;
320 Если (TrackerId == FMemoryTracker::InvalidTrackerId || TagId == FMemoryTag::InvalidTagId)
322   Завершает вызов без значения
325 Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
326 Если (MemoryProvider)
328   Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
330   Объявляет — const uint64 TotalSampleCount = MemoryProvider->GetTagSampleCount(TrackerId, TagId);
331   Если (TotalSampleCount > 0)
333     Объявляет — int64 LocalLLMSize = INT64_MAX;
334     Вызывает MemoryProvider->EnumerateTagSamples(TrackerId, TagId, Time, Time, true, [&LocalLLMSize](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { if (LocalLLMSize == INT64_MAX) { LocalLLMSize = Sample.Value; } })
342     Если (LocalLLMSize != INT64_MAX)
344       Записывает в LLMSize значение LocalLLMSize
```

<a id="sym-974065"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize::__anonfd81cdd90202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.cpp, строка 336 · function

```
UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize::__anonfd81cdd90202(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 336–341

```
335 Захват лямбды — [&LocalLLMSize]
337 Если (LocalLLMSize == INT64_MAX)
339   Записывает в LocalLLMSize значение Sample.Value
```

<a id="sym-974066"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::INSIGHTS_DECLARE_RTTI(FMemAllocGroupingByTag,FTreeNodeGrouping)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-974067"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::FMemAllocGroupingByTag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 26 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::FMemAllocGroupingByTag(const TraceServices::IAllocationsProvider & TagProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-974068"></a>

## UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 28 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocGroupingByTag::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974058)

<a id="sym-974069"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::FMemTagTableTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 42 · function

```
UE::Insights::MemoryProfiler::FMemTagTableTreeNode::FMemTagTableTreeNode(TWeakPtr<FTable> InParentTable,int32 InRowIndex,const TCHAR * InTagFullName,const TCHAR * InName,bool IsGroup)
```

AST · строки 42–47

```
43 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex, IsGroup) , DisplayName(FText::FromString(InName)) , TagFullName(InTagFullName)
46 Пустое тело функции.
```

<a id="sym-974070"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::FMemTagTableTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 50 · function

```
UE::Insights::MemoryProfiler::FMemTagTableTreeNode::FMemTagTableTreeNode(TWeakPtr<FTable> InParentTable,const TCHAR * InTagFullName,const TCHAR * InName)
```

AST · строки 50–55

```
51 Инициализирует — : FTableTreeNode(InParentTable) , DisplayName(FText::FromString(InName)) , TagFullName(InTagFullName)
54 Пустое тело функции.
```

<a id="sym-974071"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::~FMemTagTableTreeNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 57 · prototype

```
UE::Insights::MemoryProfiler::FMemTagTableTreeNode::~FMemTagTableTreeNode()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974072"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 59 · function

```
const FText UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetDisplayName() const
```

AST · строки 59–62

```
61 Возвращает DisplayName
```

<a id="sym-974073"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 64 · function

```
const FText UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetTooltipText() const
```

Возвращает результат FText::FromString с аргументами TagFullName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FText::FromString(TagFullName)
```

<a id="sym-974074"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 69 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.5f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FLinearColor(0.75f, 0.5f, 1.0f, 1.0f)
```

<a id="sym-974075"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 74 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.5f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FLinearColor(0.75f, 0.5f, 1.0f, 1.0f)
```

<a id="sym-974076"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetLLMSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 79 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagTableTreeNode::GetLLMSize() const
```

AST · строки 79–86

```
81 Если (LLMSize == INT64_MAX)
83   Вызывает UpdateLLMSize()
85 Возвращает LLMSize
```

<a id="sym-974077"></a>

## UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocGroupingByTag.h, строка 89 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagTableTreeNode::UpdateLLMSize() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974064)

<a id="sym-974078"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 16 · function

```
UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemAllocNode)
```

Границы Ctags · строки 16–23

```
22 Возвращает IsValidMemAlloc() ? GetMemAllocChecked().GetAllocCallstackId() : 0u
```

<a id="sym-974079"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFreeCallstackId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 27 · function

```
uint32 UE::Insights::MemoryProfiler::FMemAllocNode::GetFreeCallstackId() const
```

AST · строки 27–30

```
29 Возвращает IsValidMemAlloc() ? GetMemAllocChecked().GetFreeCallstackId() : 0u
```

<a id="sym-974080"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 34 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstack(ECallstackType InCallstackType) const
```

AST · строки 34–37

```
36 Возвращает GetFullCallstackOrSourceFiles(InCallstackType, (uint8)EStackFrameFormatFlags::ModuleSymbolFileAndLine)
```

<a id="sym-974081"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 41 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackSourceFiles(ECallstackType InCallstackType) const
```

AST · строки 41–44

```
43 Возвращает GetFullCallstackOrSourceFiles(InCallstackType, (uint8)EStackFrameFormatFlags::File)
```

<a id="sym-974082"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 48 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunction(ECallstackType InCallstackType) const
```

AST · строки 48–51

```
50 Возвращает GetTopFunctionOrSourceFile(InCallstackType, (uint8)EStackFrameFormatFlags::ModuleAndSymbol)
```

<a id="sym-974083"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionEx

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 55 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionEx(ECallstackType InCallstackType) const
```

AST · строки 55–58

```
57 Возвращает GetTopFunctionOrSourceFile(InCallstackType, (uint8)EStackFrameFormatFlags::ModuleSymbolFileAndLine)
```

<a id="sym-974084"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 62 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFile(ECallstackType InCallstackType) const
```

AST · строки 62–65

```
64 Возвращает GetTopFunctionOrSourceFile(InCallstackType, (uint8)EStackFrameFormatFlags::File)
```

<a id="sym-974085"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFileEx

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 69 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFileEx(ECallstackType InCallstackType) const
```

AST · строки 69–72

```
71 Возвращает GetTopFunctionOrSourceFile(InCallstackType, (uint8)EStackFrameFormatFlags::FileAndLine)
```

<a id="sym-974086"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackOrSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 76 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackOrSourceFiles(ECallstackType InCallstackType,uint8 Flags) const
```

AST · строки 76–120

```
78 Если (!IsValidMemAlloc())
80   Возвращает FText()
83 Объявляет — const FMemoryAlloc& Alloc = GetMemAllocChecked();
84 Объявляет — const TraceServices::FCallstack* Callstack = InCallstackType == ECallstackType::AllocCallstack ? Alloc.GetAllocCallstack() : Alloc.GetFreeCallstack();
89 Если (!Callstack)
91   Возвращает GetCallstackNotAvailableString()
94 Если (Callstack->Num() == 0)
96   Если (Callstack->GetEmptyId() == 0)
98     Возвращает GetNoCallstackString()
100   Иначе
102     Возвращает GetEmptyCallstackString()
106 Объявляет — TStringBuilder<1024> Tooltip;
107 Объявляет — const uint32 NumCallstackFrames = Callstack->Num();
108 Вызывает check(NumCallstackFrames <= 256)
109 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumCallstackFrames; ++FrameIndex)
111   Если (FrameIndex != 0)
113     Операция — Tooltip << TEXT("\n")
115   Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(static_cast<uint8>(FrameIndex));
116   Вызывает check(Frame != nullptr)
117   Вызывает FormatStackFrame(*Frame, Tooltip, (EStackFrameFormatFlags)Flags)
119 Возвращает FText::FromString(FString(Tooltip))
```

<a id="sym-974087"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionOrSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.cpp, строка 124 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionOrSourceFile(ECallstackType InCallstackType,uint8 Flags) const
```

AST · строки 124–174

```
126 Если (!IsValidMemAlloc())
128   Возвращает FText()
131 Объявляет — const FMemoryAlloc& Alloc = GetMemAllocChecked();
132 Объявляет — const TraceServices::FCallstack* Callstack = InCallstackType == ECallstackType::AllocCallstack ? Alloc.GetAllocCallstack() : Alloc.GetFreeCallstack();
137 Если (!Callstack)
139   Возвращает GetCallstackNotAvailableString()
142 Если (Callstack->Num() == 0)
144   Если (Callstack->GetEmptyId() == 0)
146     Возвращает GetNoCallstackString()
148   Иначе
150     Возвращает GetEmptyCallstackString()
154 Объявляет — const TraceServices::FStackFrame* Frame = nullptr;
155 Объявляет — const uint32 NumCallstackFrames = Callstack->Num();
156 Вызывает check(NumCallstackFrames <= 256)
157 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumCallstackFrames; ++FrameIndex)
159   Записывает в Frame значение Callstack->Frame(static_cast<uint8>(FrameIndex))
160   Вызывает check(Frame != nullptr)
162   Если (Frame->Symbol && Frame->Symbol->Name && Frame->Symbol->FilterStatus != TraceServices::EResolvedSymbolFilterStatus::Filtered)
166     Выходит из ближайшего цикла или switch — break;
169 Вызывает check(Frame != nullptr)
171 Объявляет — TStringBuilder<1024> Str;
172 Вызывает FormatStackFrame(*Frame, Str, (EStackFrameFormatFlags)Flags)
173 Возвращает FText::FromString(FString(Str))
```

<a id="sym-974088"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::FMemAllocNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 57 · function

```
UE::Insights::MemoryProfiler::FMemAllocNode::FMemAllocNode(const FName InName,TWeakPtr<FMemAllocTable> InParentTable,int32 InRowIndex)
```

AST · строки 57–61

```
58 Инициализирует — : FTableTreeNode(InName, InParentTable, InRowIndex) , MemAllocTable(InParentTable.Pin().Get())
60 Пустое тело функции.
```

<a id="sym-974089"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::FMemAllocNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 64 · function

```
UE::Insights::MemoryProfiler::FMemAllocNode::FMemAllocNode(const FName InGroupName,TWeakPtr<FMemAllocTable> InParentTable)
```

AST · строки 64–68

```
65 Инициализирует — : FTableTreeNode(InGroupName, InParentTable) , MemAllocTable(InParentTable.Pin().Get())
67 Пустое тело функции.
```

<a id="sym-974090"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetMemTableChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 70 · function

```
FMemAllocTable & UE::Insights::MemoryProfiler::FMemAllocNode::GetMemTableChecked() const
```

Границы Ctags · строки 70–70

```
70 Возвращает *MemAllocTable
```

<a id="sym-974091"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetMemTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 71 · function

```
FMemAllocTable * UE::Insights::MemoryProfiler::FMemAllocNode::GetMemTable() const
```

AST · строки 71–71

```
71 Возвращает MemAllocTable
```

<a id="sym-974092"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::IsValidMemAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 73 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocNode::IsValidMemAlloc() const
```

AST · строки 73–73

```
73 Возвращает GetMemTableChecked().IsValidRowIndex(GetRowIndex())
```

<a id="sym-974093"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetMemAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 74 · function

```
const FMemoryAlloc * UE::Insights::MemoryProfiler::FMemAllocNode::GetMemAlloc() const
```

AST · строки 74–74

```
74 Возвращает GetMemTableChecked().GetMemAlloc(GetRowIndex())
```

<a id="sym-974094"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetMemAllocChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 75 · function

```
const FMemoryAlloc & UE::Insights::MemoryProfiler::FMemAllocNode::GetMemAllocChecked() const
```

Границы Ctags · строки 75–75

```
75 Возвращает GetMemTableChecked().GetMemAllocChecked(GetRowIndex())
```

<a id="sym-974095"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetAllocCallstackId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 77 · prototype

```
uint32 UE::Insights::MemoryProfiler::FMemAllocNode::GetAllocCallstackId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-974096"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFreeCallstackId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 78 · prototype

```
uint32 UE::Insights::MemoryProfiler::FMemAllocNode::GetFreeCallstackId() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974079)

<a id="sym-974097"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 80 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstack(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974080)

<a id="sym-974098"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 81 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackSourceFiles(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974081)

<a id="sym-974099"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 82 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunction(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974082)

<a id="sym-974100"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionEx

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 83 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionEx(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974083)

<a id="sym-974101"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 84 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFile(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974084)

<a id="sym-974102"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFileEx

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 85 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopSourceFileEx(ECallstackType InCallstackType) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974085)

<a id="sym-974103"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackOrSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 88 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetFullCallstackOrSourceFiles(ECallstackType InCallstackType,uint8 Flags) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974086)

<a id="sym-974104"></a>

## UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionOrSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocNode.h, строка 89 · prototype

```
FText UE::Insights::MemoryProfiler::FMemAllocNode::GetTopFunctionOrSourceFile(ECallstackType InCallstackType,uint8 Flags) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974087)

<a id="sym-974105"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::FMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 69 · function

```
UE::Insights::MemoryProfiler::FMemAllocTable::FMemAllocTable()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-974106"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::~FMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 75 · function

```
UE::Insights::MemoryProfiler::FMemAllocTable::~FMemAllocTable()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-974107"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 81 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTable::Reset()
```

AST · строки 81–86

```
83 Вызывает FTable::Reset()
85 Вызывает AddDefaultColumns()
```

<a id="sym-974108"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 90 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns()
```

AST · строки 90–1832

```
92 Операция — class FAggregatedValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { return TOptional<FTableCellValue>(); } virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.IsGroup() && Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(Column.GetId())) { return TableTreeNode.GetAggregatedValue(Column.GetId()); } } return GetNodeValue(Node); } }
117 Объявляет — const int32 HierarchyColumnIndex = -1;
118 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
119 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
121 Объявляет — FTableColumn& HierarchyColumn = *GetColumns()[0];
122 Вызывает HierarchyColumn.SetInitialWidth(200.0f)
123 Вызывает HierarchyColumn.SetShortName(LOCTEXT("AllocationColumnName", "Hierarchy"))
124 Вызывает HierarchyColumn.SetTitleName(LOCTEXT("AllocationColumnTitle", "Allocation Hierarchy"))
125 Вызывает HierarchyColumn.SetDescription(LOCTEXT("AllocationColumnDesc", "Hierarchy of the allocation's tree"))
128 Объявляет — int32 ColumnIndex = 0;
133 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::StartEventIndexColumnId);
134 Объявляет — FTableColumn& Column = *ColumnRef;
136 Вызывает Column.SetIndex(ColumnIndex++)
138 Вызывает Column.SetShortName(LOCTEXT("StartEventIndexColumnName", "Start Index"))
139 Вызывает Column.SetTitleName(LOCTEXT("StartEventIndexColumnTitle", "Start Event Index"))
140 Вызывает Column.SetDescription(LOCTEXT("StartEventIndexColumnDesc", "The event index when the allocation was allocated."))
142 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
144 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
145 Вызывает Column.SetInitialWidth(100.0f)
147 Вызывает Column.SetDataType(ETableCellDataType::Int64)
149 Операция — class FMemAllocStartEventIndexValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetStartEventIndex()); } } return TOptional<FTableCellValue>(); } }
166 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocStartEventIndexValueGetter>();
167 Вызывает Column.SetValueGetter(Getter)
169 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
170 Вызывает Column.SetValueFormatter(Formatter)
172 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
173 Вызывает Column.SetValueSorter(Sorter)
175 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
177 Вызывает AddColumn(ColumnRef)
182 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::EndEventIndexColumnId);
183 Объявляет — FTableColumn& Column = *ColumnRef;
185 Вызывает Column.SetIndex(ColumnIndex++)
187 Вызывает Column.SetShortName(LOCTEXT("EndEventIndexColumnName", "End Index"))
188 Вызывает Column.SetTitleName(LOCTEXT("EndEventIndexColumnTitle", "End Event Index"))
189 Вызывает Column.SetDescription(LOCTEXT("EndEventIndexColumnDesc", "The event index when the allocation was freed."))
191 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
193 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
194 Вызывает Column.SetInitialWidth(100.0f)
196 Вызывает Column.SetDataType(ETableCellDataType::Int64)
198 Операция — class FMemAllocEndEventIndexValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetEndEventIndex()); } } return TOptional<FTableCellValue>(); } }
215 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocEndEventIndexValueGetter>();
216 Вызывает Column.SetValueGetter(Getter)
218 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsUInt32InfiniteNumber>();
219 Вызывает Column.SetValueFormatter(Formatter)
221 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
222 Вызывает Column.SetValueSorter(Sorter)
224 Вызывает Column.SetAggregation(ETableColumnAggregation::Max)
226 Вызывает AddColumn(ColumnRef)
231 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::EventDistanceColumnId);
232 Объявляет — FTableColumn& Column = *ColumnRef;
234 Вызывает Column.SetIndex(ColumnIndex++)
236 Вызывает Column.SetShortName(LOCTEXT("EventDistanceColumnName", "Event Distance"))
237 Вызывает Column.SetTitleName(LOCTEXT("EventDistanceColumnTitle", "Event Distance"))
238 Вызывает Column.SetDescription(LOCTEXT("EventDistanceColumnDesc", "The event distance (index of free event minus index of alloc event)."))
240 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
242 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
243 Вызывает Column.SetInitialWidth(100.0f)
245 Вызывает Column.SetDataType(ETableCellDataType::Int64)
247 Операция — class FMemAllocEventDistanceValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetEventDistance()); } } return TOptional<FTableCellValue>(); } }
264 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocEventDistanceValueGetter>();
265 Вызывает Column.SetValueGetter(Getter)
267 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsUInt32InfiniteNumber>();
268 Вызывает Column.SetValueFormatter(Formatter)
270 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
271 Вызывает Column.SetValueSorter(Sorter)
273 Вызывает Column.SetAggregation(ETableColumnAggregation::Max)
275 Вызывает AddColumn(ColumnRef)
280 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::StartTimeColumnId);
281 Объявляет — FTableColumn& Column = *ColumnRef;
283 Вызывает Column.SetIndex(ColumnIndex++)
285 Вызывает Column.SetShortName(LOCTEXT("StartTimeColumnName", "Start Time"))
286 Вызывает Column.SetTitleName(LOCTEXT("StartTimeColumnTitle", "Start Time"))
287 Вызывает Column.SetDescription(LOCTEXT("StartTimeColumnDesc", "The time when the allocation was allocated."))
289 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
291 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
292 Вызывает Column.SetInitialWidth(100.0f)
294 Вызывает Column.SetDataType(ETableCellDataType::Double)
296 Операция — class FMemAllocStartTimeValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetStartTime()); } } return TOptional<FTableCellValue>(); } }
313 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocStartTimeValueGetter>();
314 Вызывает Column.SetValueGetter(Getter)
316 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
317 Вызывает Column.SetValueFormatter(Formatter)
319 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
320 Вызывает Column.SetValueSorter(Sorter)
322 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FTimeFilterValueConverter>();
323 Вызывает Column.SetValueConverter(Converter)
325 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
327 Вызывает AddColumn(ColumnRef)
332 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::EndTimeColumnId);
333 Объявляет — FTableColumn& Column = *ColumnRef;
335 Вызывает Column.SetIndex(ColumnIndex++)
337 Вызывает Column.SetShortName(LOCTEXT("EndTimeColumnName", "End Time"))
338 Вызывает Column.SetTitleName(LOCTEXT("EndTimeColumnTitle", "End Time"))
339 Вызывает Column.SetDescription(LOCTEXT("EndTimeColumnDesc", "The time when the allocation was freed."))
341 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
343 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
344 Вызывает Column.SetInitialWidth(100.0f)
346 Вызывает Column.SetDataType(ETableCellDataType::Double)
348 Операция — class FMemAllocEndTimeValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetEndTime()); } } return TOptional<FTableCellValue>(); } }
365 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocEndTimeValueGetter>();
366 Вызывает Column.SetValueGetter(Getter)
368 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
369 Вызывает Column.SetValueFormatter(Formatter)
371 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
372 Вызывает Column.SetValueSorter(Sorter)
374 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FTimeFilterValueConverter>();
375 Вызывает Column.SetValueConverter(Converter)
377 Вызывает Column.SetAggregation(ETableColumnAggregation::Max)
379 Вызывает AddColumn(ColumnRef)
384 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::DurationColumnId);
385 Объявляет — FTableColumn& Column = *ColumnRef;
387 Вызывает Column.SetIndex(ColumnIndex++)
389 Вызывает Column.SetShortName(LOCTEXT("DurationColumnName", "Duration"))
390 Вызывает Column.SetTitleName(LOCTEXT("DurationColumnTitle", "Duration"))
391 Вызывает Column.SetDescription(LOCTEXT("DurationColumnDesc", "The duration of the allocation's life."))
393 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
395 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
396 Вызывает Column.SetInitialWidth(100.0f)
398 Вызывает Column.SetDataType(ETableCellDataType::Double)
400 Операция — class FMemAllocDurationValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetDuration()); } } return TOptional<FTableCellValue>(); } }
417 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocDurationValueGetter>();
418 Вызывает Column.SetValueGetter(Getter)
420 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
421 Вызывает Column.SetValueFormatter(Formatter)
423 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
424 Вызывает Column.SetValueSorter(Sorter)
426 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FTimeFilterValueConverter>();
427 Вызывает Column.SetValueConverter(Converter)
429 Вызывает AddColumn(ColumnRef)
434 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AllocThreadColumnId);
435 Объявляет — FTableColumn& Column = *ColumnRef;
437 Вызывает Column.SetIndex(ColumnIndex++)
439 Вызывает Column.SetShortName(LOCTEXT("AllocThreadColumnName", "Alloc Thread"))
440 Вызывает Column.SetTitleName(LOCTEXT("AllocThreadColumnTitle", "Alloc Thread"))
441 Вызывает Column.SetDescription(LOCTEXT("AllocThreadColumnDesc", "The thread the allocation was made on"))
443 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden)
445 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
446 Вызывает Column.SetInitialWidth(80.0f)
448 Вызывает Column.SetDataType(ETableCellDataType::Int64)
450 Операция — class FAllocThreadValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(static_cast<int64>(Alloc->GetAllocThreadId())); } } return TOptional<FTableCellValue>(); } }
467 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAllocThreadValueGetter>();
468 Вызывает Column.SetValueGetter(Getter)
470 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
471 Вызывает Column.SetValueFormatter(Formatter)
473 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
474 Вызывает Column.SetValueSorter(Sorter)
476 Вызывает AddColumn(ColumnRef)
481 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::FreeThreadColumnId);
482 Объявляет — FTableColumn& Column = *ColumnRef;
484 Вызывает Column.SetIndex(ColumnIndex++)
486 Вызывает Column.SetShortName(LOCTEXT("FreeThreadColumnName", "Free Thread"))
487 Вызывает Column.SetTitleName(LOCTEXT("FreeThreadColumnTitle", "Free Thread"))
488 Вызывает Column.SetDescription(LOCTEXT("FreeThreadColumnDesc", "The thread the allocation was freed on"))
490 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden)
492 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
493 Вызывает Column.SetInitialWidth(80.0f)
495 Вызывает Column.SetDataType(ETableCellDataType::Int64)
497 Операция — class FAllocThreadValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(static_cast<int64>(Alloc->GetFreeThreadId())); } } return TOptional<FTableCellValue>(); } }
514 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAllocThreadValueGetter>();
515 Вызывает Column.SetValueGetter(Getter)
517 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
518 Вызывает Column.SetValueFormatter(Formatter)
520 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
521 Вызывает Column.SetValueSorter(Sorter)
523 Вызывает AddColumn(ColumnRef)
528 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AddressColumnId);
529 Объявляет — FTableColumn& Column = *ColumnRef;
531 Вызывает Column.SetIndex(ColumnIndex++)
533 Вызывает Column.SetShortName(LOCTEXT("AddressColumnName", "Address"))
534 Вызывает Column.SetTitleName(LOCTEXT("AddressColumnTitle", "Address"))
535 Вызывает Column.SetDescription(LOCTEXT("AddressColumnDesc", "Address of allocation"))
537 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
539 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
540 Вызывает Column.SetInitialWidth(120.0f)
542 Вызывает Column.SetDataType(ETableCellDataType::Int64)
544 Операция — class FMemAllocAddressValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(static_cast<int64>(Alloc->GetAddress())); } } return TOptional<FTableCellValue>(); } }
561 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocAddressValueGetter>();
562 Вызывает Column.SetValueGetter(Getter)
564 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsHex64>();
565 Вызывает Column.SetValueFormatter(Formatter)
567 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
568 Вызывает Column.SetValueSorter(Sorter)
570 Вызывает AddColumn(ColumnRef)
575 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::MemoryPageColumnId);
576 Объявляет — FTableColumn& Column = *ColumnRef;
578 Вызывает Column.SetIndex(ColumnIndex++)
580 Вызывает Column.SetShortName(LOCTEXT("MemoryPageColumnName", "Memory Page"))
581 Вызывает Column.SetTitleName(LOCTEXT("MemoryPageColumnTitle", "Memory Page"))
582 Вызывает Column.SetDescription(LOCTEXT("MemoryPageColumnDesc", "Memory Page of allocation"))
584 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
586 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
587 Вызывает Column.SetInitialWidth(120.0f)
589 Вызывает Column.SetDataType(ETableCellDataType::Int64)
591 Операция — class FMemAllocPageValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const FMemAllocTable& MemAllocTable = MemAllocNode.GetMemTableChecked(); return FTableCellValue(static_cast<int64>(MemAllocTable.GetAddressPage(Alloc->GetAddress()))); } } return TOptional<FTableCellValue>(); } }
609 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocPageValueGetter>();
610 Вызывает Column.SetValueGetter(Getter)
612 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsHex64>();
613 Вызывает Column.SetValueFormatter(Formatter)
615 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
616 Вызывает Column.SetValueSorter(Sorter)
618 Вызывает AddColumn(ColumnRef)
623 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::CountColumnId);
624 Объявляет — FTableColumn& Column = *ColumnRef;
626 Вызывает Column.SetIndex(ColumnIndex++)
628 Вызывает Column.SetShortName(LOCTEXT("CountColumnName", "Count"))
629 Вызывает Column.SetTitleName(LOCTEXT("CountColumnTitle", "Allocation Count"))
630 Вызывает Column.SetDescription(LOCTEXT("CountColumnDesc", "Number of allocations"))
632 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
634 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
635 Вызывает Column.SetInitialWidth(100.0f)
637 Вызывает Column.SetDataType(ETableCellDataType::Int64)
639 Операция — class FMemAllocCountValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(static_cast<int64>(1)); } } return TOptional<FTableCellValue>(); } }
656 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocCountValueGetter>();
657 Вызывает Column.SetValueGetter(Getter)
659 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
660 Вызывает Column.SetValueFormatter(Formatter)
662 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
663 Вызывает Column.SetValueSorter(Sorter)
664 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
666 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
668 Вызывает AddColumn(ColumnRef)
673 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::CompressedSwapSizeColumnId);
674 Объявляет — FTableColumn& Column = *ColumnRef;
676 Вызывает Column.SetIndex(ColumnIndex++)
678 Вызывает Column.SetShortName(LOCTEXT("CompressedSwapSizeColumnName", "Compressed Swap Size"))
679 Вызывает Column.SetTitleName(LOCTEXT("CompressedSwapSizeColumnTitle", "Compressed Swap Size"))
680 Вызывает Column.SetDescription(LOCTEXT("CompressedSwapSizeColumnDesc", "Shows compressed size of swap page."))
682 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
684 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
685 Вызывает Column.SetInitialWidth(100.0f)
687 Вызывает Column.SetDataType(ETableCellDataType::Int64)
689 Операция — class FSwapCompressedSizeColumnValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc && Alloc->IsSwap()) { return FTableCellValue(static_cast<int64>(Alloc->GetSize())); } } return TOptional<FTableCellValue>(); } }
706 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSwapCompressedSizeColumnValueGetter>();
707 Вызывает Column.SetValueGetter(Getter)
709 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
710 Вызывает Column.SetValueFormatter(Formatter)
712 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
713 Вызывает Column.SetValueSorter(Sorter)
714 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
716 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FMemoryFilterValueConverter>();
717 Вызывает Column.SetValueConverter(Converter)
719 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
721 Вызывает AddColumn(ColumnRef)
726 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::SwapSizeColumnId);
727 Объявляет — FTableColumn& Column = *ColumnRef;
729 Вызывает Column.SetIndex(ColumnIndex++)
731 Вызывает Column.SetShortName(LOCTEXT("SwapSizeColumnName", "Swap Size"))
732 Вызывает Column.SetTitleName(LOCTEXT("SwapSizeColumnTitle", "Swap Size"))
733 Вызывает Column.SetDescription(LOCTEXT("SwapSizeColumnDesc", "Shows (partial) size of allocation which is stored in the corresponding swap page."))
735 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
737 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
738 Вызывает Column.SetInitialWidth(100.0f)
740 Вызывает Column.SetDataType(ETableCellDataType::Int64)
742 Операция — class FSizeInSwapColumnValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocValueNode>()) { const FMemAllocValueNode& SwappedNode = Node.As<FMemAllocValueNode>(); return FTableCellValue(SwappedNode.GetValueI64()); } else { return FAggregatedValueGetter::GetValue(Column, Node); } } virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc && Alloc->IsSwap()) { return FTableCellValue(static_cast<int64>(Alloc->GetSize())); } } return TOptional<FTableCellValue>(); } }
772 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSizeInSwapColumnValueGetter>();
773 Вызывает Column.SetValueGetter(Getter)
775 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
776 Вызывает Column.SetValueFormatter(Formatter)
778 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
779 Вызывает Column.SetValueSorter(Sorter)
780 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
782 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FMemoryFilterValueConverter>();
783 Вызывает Column.SetValueConverter(Converter)
785 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
787 Вызывает AddColumn(ColumnRef)
792 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::SizeColumnId);
793 Объявляет — FTableColumn& Column = *ColumnRef;
795 Вызывает Column.SetIndex(ColumnIndex++)
797 Вызывает Column.SetShortName(LOCTEXT("SizeColumnName", "Size"))
798 Вызывает Column.SetTitleName(LOCTEXT("SizeColumnTitle", "Size"))
799 Вызывает Column.SetDescription(LOCTEXT("SizeColumnDesc", "Size of allocation"))
801 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
803 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
804 Вызывает Column.SetInitialWidth(100.0f)
806 Вызывает Column.SetDataType(ETableCellDataType::Int64)
808 Операция — class FMemAllocSizeValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { if (Alloc->IsSwap()) { //Do not give swap nodes a size. The size is aggregated with allocations and pollutes the column. return FTableCellValue(0LL); // const FMemAllocTable& MemAllocTable = MemAllocNode.GetMemTableChecked(); // return FTableCellValue(static_cast<int64>(MemAllocTable.GetPlatformPageSize())); } else { return FTableCellValue(static_cast<int64>(Alloc->GetSize())); } } } return TOptional<FTableCellValue>(); } }
835 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemAllocSizeValueGetter>();
836 Вызывает Column.SetValueGetter(Getter)
838 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
839 Вызывает Column.SetValueFormatter(Formatter)
841 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
842 Вызывает Column.SetValueSorter(Sorter)
843 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
845 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FMemoryFilterValueConverter>();
846 Вызывает Column.SetValueConverter(Converter)
848 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
850 Вызывает AddColumn(ColumnRef)
855 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::LLMSizeColumnId);
856 Объявляет — FTableColumn& Column = *ColumnRef;
858 Вызывает Column.SetIndex(ColumnIndex++)
860 Вызывает Column.SetShortName(LOCTEXT("LLMSizeColumnName", "LLM Size"))
861 Вызывает Column.SetTitleName(LOCTEXT("LLMSizeColumnTitle", "LLM Size"))
862 Вызывает Column.SetDescription(LOCTEXT("LLMSizeColumnDesc", "Size reported by LLM (only for Mem Tag group nodes)"))
864 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
866 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
867 Вызывает Column.SetInitialWidth(100.0f)
869 Вызывает Column.SetDataType(ETableCellDataType::Int64)
871 Операция — class FLLMSizeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.IsGroup()) { if (Node.Is<FMemTagTableTreeNode>()) { const FMemTagTableTreeNode& MemTagNode = Node.As<FMemTagTableTreeNode>(); int64 LLMSize = MemTagNode.GetLLMSize(); return FTableCellValue(LLMSize); } else if (Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(Column.GetId())) { return TableTreeNode.GetAggregatedValue(Column.GetId()); } } } return TOptional<FTableCellValue>(); } }
896 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FLLMSizeValueGetter>();
897 Вызывает Column.SetValueGetter(Getter)
899 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
900 Вызывает Column.SetValueFormatter(Formatter)
902 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
903 Вызывает Column.SetValueSorter(Sorter)
904 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
906 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FMemoryFilterValueConverter>();
907 Вызывает Column.SetValueConverter(Converter)
909 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
911 Вызывает AddColumn(ColumnRef)
916 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::LLMDeltaSizeColumnId);
917 Объявляет — FTableColumn& Column = *ColumnRef;
919 Вызывает Column.SetIndex(ColumnIndex++)
921 Вызывает Column.SetShortName(LOCTEXT("LLMDeltaSizeColumnName", "LLM Delta"))
922 Вызывает Column.SetTitleName(LOCTEXT("LLMDeltaSizeColumnTitle", "LLM Delta Size"))
923 Вызывает Column.SetDescription(LOCTEXT("LLMDeltaSizeColumnDesc", "Difference from size reported by LLM (only for Mem Tag group nodes)"))
925 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
927 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
928 Вызывает Column.SetInitialWidth(100.0f)
930 Вызывает Column.SetDataType(ETableCellDataType::Int64)
932 Операция — class FLLMDeltaSizeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.IsGroup()) { if (Node.Is<FMemTagTableTreeNode>()) { const FMemTagTableTreeNode& MemTagNode = Node.As<FMemTagTableTreeNode>(); int64 LLMSize = MemTagNode.GetLLMSize(); int64 Size = 0; if (MemTagNode.HasAggregatedValue(FMemAllocTableColumns::SizeColumnId)) { const FTableCellValue& Value = MemTagNode.GetAggregatedValue(FMemAllocTableColumns::SizeColumnId); if (Value.DataType == ETableCellDataType::Int64) { Size = Value.AsInt64(); } } return FTableCellValue(Size - LLMSize); } else if (Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(Column.GetId())) { return TableTreeNode.GetAggregatedValue(Column.GetId()); } } } return TOptional<FTableCellValue>(); } }
966 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FLLMDeltaSizeValueGetter>();
967 Вызывает Column.SetValueGetter(Getter)
969 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
970 Вызывает Column.SetValueFormatter(Formatter)
972 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
973 Вызывает Column.SetValueSorter(Sorter)
974 Вызывает Column.SetInitialSortMode(EColumnSortMode::Ascending)
976 Объявляет — TSharedRef<IFilterValueConverter> Converter = MakeShared<FMemoryFilterValueConverter>();
977 Вызывает Column.SetValueConverter(Converter)
979 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
981 Вызывает AddColumn(ColumnRef)
986 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::TagColumnId);
987 Объявляет — FTableColumn& Column = *ColumnRef;
989 Вызывает Column.SetIndex(ColumnIndex++)
991 Вызывает Column.SetShortName(LOCTEXT("TagColumnName", "LLM Tag"))
992 Вызывает Column.SetTitleName(LOCTEXT("TagColumnTitle", "LLM Tag"))
993 Вызывает Column.SetDescription(LOCTEXT("TagColumnDesc", "LLM tag of allocation"))
997 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden)
999 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1000 Вызывает Column.SetInitialWidth(120.0f)
1002 Вызывает Column.SetDataType(ETableCellDataType::CString)
1004 Операция — class FMemTagValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetTag()); } } return TOptional<FTableCellValue>(); } }
1021 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagValueGetter>();
1022 Вызывает Column.SetValueGetter(Getter)
1024 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
1025 Вызывает Column.SetValueFormatter(Formatter)
1027 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
1028 Вызывает Column.SetValueSorter(Sorter)
1030 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1032 Вызывает AddColumn(ColumnRef)
1037 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::PackageColumnId);
1038 Объявляет — FTableColumn& Column = *ColumnRef;
1040 Вызывает Column.SetIndex(ColumnIndex++)
1042 Вызывает Column.SetShortName(LOCTEXT("PackageColumnName", "Package"))
1043 Вызывает Column.SetTitleName(LOCTEXT("PackageColumnTitle", "Package"))
1044 Вызывает Column.SetDescription(LOCTEXT("PackageColumnDesc", "Asset package associated with allocation"))
1046 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1048 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1049 Вызывает Column.SetInitialWidth(320.0f)
1051 Вызывает Column.SetDataType(ETableCellDataType::CString)
1053 Операция — class FPackageMetadataValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetPackage()); } } return TOptional<FTableCellValue>(); } }
1070 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPackageMetadataValueGetter>();
1071 Вызывает Column.SetValueGetter(Getter)
1073 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
1074 Вызывает Column.SetValueFormatter(Formatter)
1076 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
1077 Вызывает Column.SetValueSorter(Sorter)
1079 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1081 Вызывает AddColumn(ColumnRef)
1086 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AssetColumnId);
1087 Объявляет — FTableColumn& Column = *ColumnRef;
1089 Вызывает Column.SetIndex(ColumnIndex++)
1091 Вызывает Column.SetShortName(LOCTEXT("AssetColumnName", "Asset"))
1092 Вызывает Column.SetTitleName(LOCTEXT("AssetColumnTitle", "Asset"))
1093 Вызывает Column.SetDescription(LOCTEXT("AssetColumnDesc", "Asset associated with allocation"))
1095 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1097 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1098 Вызывает Column.SetInitialWidth(320.0f)
1100 Вызывает Column.SetDataType(ETableCellDataType::CString)
1102 Операция — class FAssetMetadataValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetAsset()); } } return TOptional<FTableCellValue>(); } }
1119 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAssetMetadataValueGetter>();
1120 Вызывает Column.SetValueGetter(Getter)
1122 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
1123 Вызывает Column.SetValueFormatter(Formatter)
1125 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
1126 Вызывает Column.SetValueSorter(Sorter)
1128 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1130 Вызывает AddColumn(ColumnRef)
1135 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::ClassNameColumnId);
1136 Объявляет — FTableColumn& Column = *ColumnRef;
1138 Вызывает Column.SetIndex(ColumnIndex++)
1140 Вызывает Column.SetShortName(LOCTEXT("ClassNameColumnName", "Class Name"))
1141 Вызывает Column.SetTitleName(LOCTEXT("ClassNameColumnTitle", "Class Name"))
1142 Вызывает Column.SetDescription(LOCTEXT("ClassNameColumnDesc", "Class of asset associated with allocation"))
1144 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1146 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1147 Вызывает Column.SetInitialWidth(120.0f)
1149 Вызывает Column.SetDataType(ETableCellDataType::CString)
1151 Операция — class FClassNameMetadataValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(Alloc->GetClassName()); } } return TOptional<FTableCellValue>(); } }
1168 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FClassNameMetadataValueGetter>();
1169 Вызывает Column.SetValueGetter(Getter)
1171 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
1172 Вызывает Column.SetValueFormatter(Formatter)
1174 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
1175 Вызывает Column.SetValueSorter(Sorter)
1177 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1179 Вызывает AddColumn(ColumnRef)
1183 Операция — class FCallstackValueFormatter : public FTableCellValueFormatter { public: FCallstackValueFormatter(FMemAllocNode::ECallstackType InCallstackType) : CallstackType(InCallstackType) { } virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { return InValue.IsSet() ? FText::AsNumber(InValue.GetValue().Int64) : FText::GetEmpty(); } FText GetHeaderText(const FMemAllocNode& MemAllocNode) const { FText HeaderText; if (CallstackType == FMemAllocNode::ECallstackType::AllocCallstack) { int64 CallstackSize = 0; const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const TraceServices::FCallstack* Callstack = Alloc->GetAllocCallstack(); if (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) { CallstackSize = Callstack->Num(); } } HeaderText = FText::Format(LOCTEXT("AllocCallstackHeaderFmt", "AllocCallstackId={0} ({1} frames)"), FText::AsNumber(MemAllocNode.GetAllocCallstackId(), &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CallstackSize)); } else { int64 CallstackSize = 0; const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const TraceServices::FCallstack* Callstack = Alloc->GetFreeCallstack(); if (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) { CallstackSize = Callstack->Num(); } } HeaderText = FText::Format(LOCTEXT("FreeCallstackHeaderFmt", "FreeCallstackId={0} ({1} frames)"), FText::AsNumber(MemAllocNode.GetFreeCallstackId(), &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CallstackSize)); } return HeaderText; } virtual TSharedPtr<IToolTip> GetCustomTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (!Node.Is<FMemAllocNode>()) { return FTableCellValueFormatter::GetCustomTooltip(Column, Node); } const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>(); FText HeaderText = GetHeaderText(MemAllocNode); return SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(HeaderText) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstack, CallstackType) ] ]; } virtual FText FormatValueForGrouping(const FTableColumn& Column, const FBaseTreeNode& Node) const override { return FormatValue(Column.GetValue(Node)); } virtual FText CopyTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>(); return MemAllocNode.GetFullCallstack(CallstackType); } else { return FTableCellValueFormatter::CopyTooltip(Column, Node); } } protected: FMemAllocNode::ECallstackType CallstackType; }
1289 Операция — class FFunctionValueFormatter : public FTextValueFormatter { public: FFunctionValueFormatter(FMemAllocNode::ECallstackType InCallstackType) : CallstackType(InCallstackType) { } virtual TSharedPtr<IToolTip> GetCustomTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (!Node.Is<FMemAllocNode>()) { return FTextValueFormatter::GetCustomTooltip(Column, Node); } const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>(); return SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetTopFunction, CallstackType) .ColorAndOpacity(FSlateColor(EStyleColor::AccentBlue)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 6.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstack, CallstackType) ] ]; } virtual FText FormatValueForTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(Node); return MemAllocNode.GetTopFunction(CallstackType); } protected: FMemAllocNode::ECallstackType CallstackType; }
1339 Операция — class FSourceValueFormatter : public FTextValueFormatter { public: FSourceValueFormatter(FMemAllocNode::ECallstackType InCallstackType) : CallstackType(InCallstackType) { } virtual TSharedPtr<IToolTip> GetCustomTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (!Node.Is<FMemAllocNode>()) { return FTextValueFormatter::GetCustomTooltip(Column, Node); } const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>(); return SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetTopSourceFileEx, CallstackType) .ColorAndOpacity(FSlateColor(EStyleColor::AccentBlue)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 6.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstackSourceFiles, CallstackType) ] ]; } virtual FText FormatValueForTooltip(const FTableColumn& Column, const FBaseTreeNode& Node) const override { const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(Node); return MemAllocNode.GetTopSourceFileEx(CallstackType); } protected: FMemAllocNode::ECallstackType CallstackType; }
1390 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AllocFunctionColumnId);
1391 Объявляет — FTableColumn& Column = *ColumnRef;
1393 Вызывает Column.SetIndex(ColumnIndex++)
1395 Вызывает Column.SetShortName(LOCTEXT("FunctionColumnName_Alloc", "Function (Alloc)"))
1396 Вызывает Column.SetTitleName(LOCTEXT("FunctionColumnTitle_Alloc", "Top Function (Alloc Callstack)"))
1397 Вызывает Column.SetDescription(LOCTEXT("FunctionColumnDesc_Alloc", "Resolved top function from the callstack of allocation"))
1399 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1401 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1402 Вызывает Column.SetInitialWidth(550.0f)
1404 Вызывает Column.SetDataType(ETableCellDataType::Text)
1406 Операция — class FFunctionValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const uint64 CallstackId = MemAllocNode.GetAllocCallstackId(); const FText CallstackText = MemAllocNode.GetTopFunction(FMemAllocNode::ECallstackType::AllocCallstack); return FTableCellValue(CallstackText, CallstackId); } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetAllocCallstackId(); } return 0; } }
1430 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FFunctionValueGetter>();
1431 Вызывает Column.SetValueGetter(Getter)
1433 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FFunctionValueFormatter>(FMemAllocNode::ECallstackType::AllocCallstack);
1434 Вызывает Column.SetValueFormatter(Formatter)
1436 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValueWithId>(ColumnRef);
1437 Вызывает Column.SetValueSorter(Sorter)
1439 Вызывает AddColumn(ColumnRef)
1444 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AllocSourceFileColumnId);
1445 Объявляет — FTableColumn& Column = *ColumnRef;
1447 Вызывает Column.SetIndex(ColumnIndex++)
1449 Вызывает Column.SetShortName(LOCTEXT("SourceFileColumnName_Alloc", "Source (Alloc)"))
1450 Вызывает Column.SetTitleName(LOCTEXT("SourceFileColumnTitle_Alloc", "Top Source File (Alloc Callstack)"))
1451 Вызывает Column.SetDescription(LOCTEXT("SourceFileColumnDesc_Alloc", "Source file of the top function from the callstack of allocation"))
1453 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1455 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1456 Вызывает Column.SetInitialWidth(550.0f)
1458 Вызывает Column.SetDataType(ETableCellDataType::Text)
1460 Операция — class FSourceValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const uint64 CallstackId = MemAllocNode.GetAllocCallstackId(); const FText CallstackText = MemAllocNode.GetTopSourceFile(FMemAllocNode::ECallstackType::AllocCallstack); return FTableCellValue(CallstackText, CallstackId); } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetAllocCallstackId(); } return 0; } }
1484 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSourceValueGetter>();
1485 Вызывает Column.SetValueGetter(Getter)
1487 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FSourceValueFormatter>(FMemAllocNode::ECallstackType::AllocCallstack);
1488 Вызывает Column.SetValueFormatter(Formatter)
1490 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValueWithId>(ColumnRef);
1491 Вызывает Column.SetValueSorter(Sorter)
1493 Вызывает AddColumn(ColumnRef)
1498 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AllocCallstackIdColumnId);
1499 Объявляет — FTableColumn& Column = *ColumnRef;
1501 Вызывает Column.SetIndex(ColumnIndex++)
1503 Вызывает Column.SetShortName(LOCTEXT("CallstackIdColumnName_Alloc", "Alloc Callstack"))
1504 Вызывает Column.SetTitleName(LOCTEXT("CallstackIdColumnTitle_Alloc", "Alloc Callstack Id"))
1505 Вызывает Column.SetDescription(LOCTEXT("CallstackIdColumnDesc_Alloc", "Id of alloc callstack.\nTooltip shows the entire alloc callstack."))
1507 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1509 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1510 Вызывает Column.SetInitialWidth(100.0f)
1512 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1514 Операция — class FCallstackIdValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(int64(Alloc->GetAllocCallstackId())); } } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetAllocCallstackId(); } return 0; } }
1540 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FCallstackIdValueGetter>();
1541 Вызывает Column.SetValueGetter(Getter)
1543 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCallstackValueFormatter>(FMemAllocNode::ECallstackType::AllocCallstack);
1544 Вызывает Column.SetValueFormatter(Formatter)
1546 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1547 Вызывает Column.SetValueSorter(Sorter)
1549 Вызывает AddColumn(ColumnRef)
1554 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::AllocCallstackSizeColumnId);
1555 Объявляет — FTableColumn& Column = *ColumnRef;
1557 Вызывает Column.SetIndex(ColumnIndex++)
1559 Вызывает Column.SetShortName(LOCTEXT("CallstackSizeColumnName_Alloc", "Alloc Callstack Size"))
1560 Вызывает Column.SetTitleName(LOCTEXT("CallstackSizeColumnTitle_Alloc", "Alloc Callstack Size"))
1561 Вызывает Column.SetDescription(LOCTEXT("CallstackSizeColumnDesc_Alloc", "Number of alloc callstack frames.\nTooltip shows the entire alloc callstack."))
1563 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1565 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1566 Вызывает Column.SetInitialWidth(100.0f)
1568 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1570 Операция — class FCallstackSizeValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const TraceServices::FCallstack* Callstack = Alloc->GetAllocCallstack(); const int64 CallstackSize = (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) ? Callstack->Num() : 0; return FTableCellValue(CallstackSize); } } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetAllocCallstackId(); } return 0; } }
1598 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FCallstackSizeValueGetter>();
1599 Вызывает Column.SetValueGetter(Getter)
1601 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCallstackValueFormatter>(FMemAllocNode::ECallstackType::AllocCallstack);
1602 Вызывает Column.SetValueFormatter(Formatter)
1604 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1605 Вызывает Column.SetValueSorter(Sorter)
1607 Вызывает AddColumn(ColumnRef)
1612 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::FreeFunctionColumnId);
1613 Объявляет — FTableColumn& Column = *ColumnRef;
1615 Вызывает Column.SetIndex(ColumnIndex++)
1617 Вызывает Column.SetShortName(LOCTEXT("FunctionColumnName_Free", "Function (Free)"))
1618 Вызывает Column.SetTitleName(LOCTEXT("FunctionColumnTitle_Free", "Top Function (Free Callstack)"))
1619 Вызывает Column.SetDescription(LOCTEXT("FunctionColumnDesc_Free", "Resolved top function from the callstack of freeing an allocation"))
1621 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1623 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1624 Вызывает Column.SetInitialWidth(550.0f)
1626 Вызывает Column.SetDataType(ETableCellDataType::Text)
1628 Операция — class FFunctionValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const uint64 CallstackId = MemAllocNode.GetFreeCallstackId(); const FText CallstackText = MemAllocNode.GetTopFunction(FMemAllocNode::ECallstackType::FreeCallstack); return FTableCellValue(CallstackText, CallstackId); } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetFreeCallstackId(); } return 0; } }
1652 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FFunctionValueGetter>();
1653 Вызывает Column.SetValueGetter(Getter)
1655 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FFunctionValueFormatter>(FMemAllocNode::ECallstackType::FreeCallstack);
1656 Вызывает Column.SetValueFormatter(Formatter)
1658 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValueWithId>(ColumnRef);
1659 Вызывает Column.SetValueSorter(Sorter)
1661 Вызывает AddColumn(ColumnRef)
1666 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::FreeSourceFileColumnId);
1667 Объявляет — FTableColumn& Column = *ColumnRef;
1669 Вызывает Column.SetIndex(ColumnIndex++)
1671 Вызывает Column.SetShortName(LOCTEXT("SourceFileColumnName_Free", "Source (Free)"))
1672 Вызывает Column.SetTitleName(LOCTEXT("SourceFileColumnTitle_Free", "Top Source File (Free Callstack)"))
1673 Вызывает Column.SetDescription(LOCTEXT("SourceFileColumnDesc_Free", "Source file of the top function from the callstack of freeing an allocation"))
1675 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1677 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1678 Вызывает Column.SetInitialWidth(550.0f)
1680 Вызывает Column.SetDataType(ETableCellDataType::Text)
1682 Операция — class FSourceValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const uint64 CallstackId = MemAllocNode.GetFreeCallstackId(); const FText CallstackText = MemAllocNode.GetTopSourceFile(FMemAllocNode::ECallstackType::FreeCallstack); return FTableCellValue(CallstackText, CallstackId); } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetFreeCallstackId(); } return 0; } }
1706 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSourceValueGetter>();
1707 Вызывает Column.SetValueGetter(Getter)
1709 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FSourceValueFormatter>(FMemAllocNode::ECallstackType::FreeCallstack);
1710 Вызывает Column.SetValueFormatter(Formatter)
1712 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValueWithId>(ColumnRef);
1713 Вызывает Column.SetValueSorter(Sorter)
1715 Вызывает AddColumn(ColumnRef)
1720 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::FreeCallstackIdColumnId);
1721 Объявляет — FTableColumn& Column = *ColumnRef;
1723 Вызывает Column.SetIndex(ColumnIndex++)
1725 Вызывает Column.SetShortName(LOCTEXT("CallstackIdColumnName_Free", "Free Callstack"))
1726 Вызывает Column.SetTitleName(LOCTEXT("CallstackIdColumnTitle_Free", "Free Callstack Id"))
1727 Вызывает Column.SetDescription(LOCTEXT("CallstackIdColumnDesc_Free", "Id of free callstack.\nTooltip shows the entire alloc callstack."))
1729 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1731 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1732 Вызывает Column.SetInitialWidth(100.0f)
1734 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1736 Операция — class FCallstackIdValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { return FTableCellValue(int64(Alloc->GetFreeCallstackId())); } } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetFreeCallstackId(); } return 0; } }
1762 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FCallstackIdValueGetter>();
1763 Вызывает Column.SetValueGetter(Getter)
1765 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCallstackValueFormatter>(FMemAllocNode::ECallstackType::FreeCallstack);
1766 Вызывает Column.SetValueFormatter(Formatter)
1768 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1769 Вызывает Column.SetValueSorter(Sorter)
1771 Вызывает AddColumn(ColumnRef)
1776 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemAllocTableColumns::FreeCallstackSizeColumnId);
1777 Объявляет — FTableColumn& Column = *ColumnRef;
1779 Вызывает Column.SetIndex(ColumnIndex++)
1781 Вызывает Column.SetShortName(LOCTEXT("CallstackSizeColumnName_Free", "Free Callstack Size"))
1782 Вызывает Column.SetTitleName(LOCTEXT("CallstackSizeColumnTitle_Free", "Free Callstack Size"))
1783 Вызывает Column.SetDescription(LOCTEXT("CallstackSizeColumnDesc_Free", "Number of free callstack frames.\nTooltip shows the entire free callstack."))
1785 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1787 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1788 Вызывает Column.SetInitialWidth(100.0f)
1790 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1792 Операция — class FCallstackSizeValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const TraceServices::FCallstack* Callstack = Alloc->GetFreeCallstack(); const int64 CallstackSize = (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) ? Callstack->Num() : 0; return FTableCellValue(CallstackSize); } } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FMemAllocNode>()) { const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); return MemAllocNode.GetFreeCallstackId(); } return 0; } }
1820 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FCallstackSizeValueGetter>();
1821 Вызывает Column.SetValueGetter(Getter)
1823 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCallstackValueFormatter>(FMemAllocNode::ECallstackType::FreeCallstack);
1824 Вызывает Column.SetValueFormatter(Formatter)
1826 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1827 Вызывает Column.SetValueSorter(Sorter)
1829 Вызывает AddColumn(ColumnRef)
```

<a id="sym-974109"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 95 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 95–98

```
97 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974110"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAggregatedValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 100 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAggregatedValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 100–111

```
102 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
104   Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
105   Если (TableTreeNode.HasAggregatedValue(Column.GetId()))
107     Возвращает TableTreeNode.GetAggregatedValue(Column.GetId())
110 Возвращает GetNodeValue(Node)
```

<a id="sym-974111"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocStartEventIndexValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 152 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocStartEventIndexValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 152–164

```
154 Если (Node.Is<FMemAllocNode>())
156   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
157   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
158   Если (Alloc)
160     Возвращает FTableCellValue(Alloc->GetStartEventIndex())
163 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974112"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEndEventIndexValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 201 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEndEventIndexValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 201–213

```
203 Если (Node.Is<FMemAllocNode>())
205   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
206   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
207   Если (Alloc)
209     Возвращает FTableCellValue(Alloc->GetEndEventIndex())
212 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974113"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEventDistanceValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 250 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEventDistanceValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 250–262

```
252 Если (Node.Is<FMemAllocNode>())
254   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
255   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
256   Если (Alloc)
258     Возвращает FTableCellValue(Alloc->GetEventDistance())
261 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974114"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocStartTimeValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 299 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocStartTimeValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 299–311

```
301 Если (Node.Is<FMemAllocNode>())
303   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
304   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
305   Если (Alloc)
307     Возвращает FTableCellValue(Alloc->GetStartTime())
310 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974115"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEndTimeValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 351 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocEndTimeValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 351–363

```
353 Если (Node.Is<FMemAllocNode>())
355   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
356   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
357   Если (Alloc)
359     Возвращает FTableCellValue(Alloc->GetEndTime())
362 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974116"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocDurationValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 403 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocDurationValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 403–415

```
405 Если (Node.Is<FMemAllocNode>())
407   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
408   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
409   Если (Alloc)
411     Возвращает FTableCellValue(Alloc->GetDuration())
414 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974117"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAllocThreadValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 453 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAllocThreadValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 453–465

```
455 Если (Node.Is<FMemAllocNode>())
457   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
458   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
459   Если (Alloc)
461     Возвращает FTableCellValue(static_cast<int64>(Alloc->GetAllocThreadId()))
464 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974118"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAllocThreadValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 500 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAllocThreadValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 500–512

```
502 Если (Node.Is<FMemAllocNode>())
504   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
505   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
506   Если (Alloc)
508     Возвращает FTableCellValue(static_cast<int64>(Alloc->GetFreeThreadId()))
511 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974119"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocAddressValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 547 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocAddressValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 547–559

```
549 Если (Node.Is<FMemAllocNode>())
551   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
552   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
553   Если (Alloc)
555     Возвращает FTableCellValue(static_cast<int64>(Alloc->GetAddress()))
558 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974120"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocPageValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 594 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocPageValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 594–607

```
596 Если (Node.Is<FMemAllocNode>())
598   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
599   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
600   Если (Alloc)
602     Объявляет — const FMemAllocTable& MemAllocTable = MemAllocNode.GetMemTableChecked();
603     Возвращает FTableCellValue(static_cast<int64>(MemAllocTable.GetAddressPage(Alloc->GetAddress())))
606 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974121"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocCountValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 642 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocCountValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 642–654

```
644 Если (Node.Is<FMemAllocNode>())
646   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
647   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
648   Если (Alloc)
650     Возвращает FTableCellValue(static_cast<int64>(1))
653 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974122"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSwapCompressedSizeColumnValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 692 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSwapCompressedSizeColumnValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 692–704

```
694 Если (Node.Is<FMemAllocNode>())
696   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
697   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
698   Если (Alloc && Alloc->IsSwap())
700     Возвращает FTableCellValue(static_cast<int64>(Alloc->GetSize()))
703 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974123"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSizeInSwapColumnValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 745 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSizeInSwapColumnValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 745–756

```
747 Если (Node.Is<FMemAllocValueNode>())
749   Объявляет — const FMemAllocValueNode& SwappedNode = Node.As<FMemAllocValueNode>();
750   Возвращает FTableCellValue(SwappedNode.GetValueI64())
752 Иначе
754   Возвращает FAggregatedValueGetter::GetValue(Column, Node)
```

<a id="sym-974124"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSizeInSwapColumnValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 758 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSizeInSwapColumnValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 758–770

```
760 Если (Node.Is<FMemAllocNode>())
762   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
763   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
764   Если (Alloc && Alloc->IsSwap())
766     Возвращает FTableCellValue(static_cast<int64>(Alloc->GetSize()))
769 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974125"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocSizeValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 811 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemAllocSizeValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 811–833

```
813 Если (Node.Is<FMemAllocNode>())
815   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
816   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
817   Если (Alloc)
819     Если (Alloc->IsSwap())
822       Возвращает FTableCellValue(0LL)
826     Иначе
828       Возвращает FTableCellValue(static_cast<int64>(Alloc->GetSize()))
832 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974126"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FLLMSizeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 874 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FLLMSizeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 874–894

```
876 Если (Node.IsGroup())
878   Если (Node.Is<FMemTagTableTreeNode>())
880     Объявляет — const FMemTagTableTreeNode& MemTagNode = Node.As<FMemTagTableTreeNode>();
881     Объявляет — int64 LLMSize = MemTagNode.GetLLMSize();
882     Возвращает FTableCellValue(LLMSize)
884   Иначе
884     Если (Node.Is<FTableTreeNode>())
886       Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
887       Если (TableTreeNode.HasAggregatedValue(Column.GetId()))
889         Возвращает TableTreeNode.GetAggregatedValue(Column.GetId())
893 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974127"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FLLMDeltaSizeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 935 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FLLMDeltaSizeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 935–964

```
937 Если (Node.IsGroup())
939   Если (Node.Is<FMemTagTableTreeNode>())
941     Объявляет — const FMemTagTableTreeNode& MemTagNode = Node.As<FMemTagTableTreeNode>();
942     Объявляет — int64 LLMSize = MemTagNode.GetLLMSize();
943     Объявляет — int64 Size = 0;
944     Если (MemTagNode.HasAggregatedValue(FMemAllocTableColumns::SizeColumnId))
946       Объявляет — const FTableCellValue& Value = MemTagNode.GetAggregatedValue(FMemAllocTableColumns::SizeColumnId);
947       Если (Value.DataType == ETableCellDataType::Int64)
949         Записывает в Size значение Value.AsInt64()
952     Возвращает FTableCellValue(Size - LLMSize)
954   Иначе
954     Если (Node.Is<FTableTreeNode>())
956       Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
957       Если (TableTreeNode.HasAggregatedValue(Column.GetId()))
959         Возвращает TableTreeNode.GetAggregatedValue(Column.GetId())
963 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974128"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemTagValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1007 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FMemTagValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1007–1019

```
1009 Если (Node.Is<FMemAllocNode>())
1011   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1012   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1013   Если (Alloc)
1015     Возвращает FTableCellValue(Alloc->GetTag())
1018 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974129"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FPackageMetadataValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1056 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FPackageMetadataValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1056–1068

```
1058 Если (Node.Is<FMemAllocNode>())
1060   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1061   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1062   Если (Alloc)
1064     Возвращает FTableCellValue(Alloc->GetPackage())
1067 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974130"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAssetMetadataValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1105 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FAssetMetadataValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1105–1117

```
1107 Если (Node.Is<FMemAllocNode>())
1109   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1110   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1111   Если (Alloc)
1113     Возвращает FTableCellValue(Alloc->GetAsset())
1116 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974131"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FClassNameMetadataValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1154 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FClassNameMetadataValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1154–1166

```
1156 Если (Node.Is<FMemAllocNode>())
1158   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1159   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1160   Если (Alloc)
1162     Возвращает FTableCellValue(Alloc->GetClassName())
1165 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974132"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FCallstackValueFormatter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1186 · function

```
UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FCallstackValueFormatter(FMemAllocNode::ECallstackType InCallstackType)
```

AST · строки 1186–1189

```
1187 Инициализирует — : CallstackType(InCallstackType)
1188 Пустое тело функции.
```

<a id="sym-974133"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1191 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1191–1194

```
1193 Возвращает InValue.IsSet() ? FText::AsNumber(InValue.GetValue().Int64) : FText::GetEmpty()
```

<a id="sym-974134"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::GetHeaderText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1196 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::GetHeaderText(const FMemAllocNode & MemAllocNode) const
```

AST · строки 1196–1232

```
1198 Объявляет — FText HeaderText;
1199 Если (CallstackType == FMemAllocNode::ECallstackType::AllocCallstack)
1201   Объявляет — int64 CallstackSize = 0;
1202   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1203   Если (Alloc)
1205     Объявляет — const TraceServices::FCallstack* Callstack = Alloc->GetAllocCallstack();
1206     Если (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0))
1208       Записывает в CallstackSize значение Callstack->Num()
1211   Записывает в HeaderText значение FText::Format(LOCTEXT("AllocCallstackHeaderFmt", "AllocCallstackId={0} ({1} frames)"), FText::AsNumber(MemAllocNode.GetAllocCallstackId(), &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CallstackSize))
1215 Иначе
1217   Объявляет — int64 CallstackSize = 0;
1218   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1219   Если (Alloc)
1221     Объявляет — const TraceServices::FCallstack* Callstack = Alloc->GetFreeCallstack();
1222     Если (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0))
1224       Записывает в CallstackSize значение Callstack->Num()
1227   Записывает в HeaderText значение FText::Format(LOCTEXT("FreeCallstackHeaderFmt", "FreeCallstackId={0} ({1} frames)"), FText::AsNumber(MemAllocNode.GetFreeCallstackId(), &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(CallstackSize))
1231 Возвращает HeaderText
```

<a id="sym-974135"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::GetCustomTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1234 · function

```
TSharedPtr<IToolTip> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1234–1263

```
1236 Если (!Node.Is<FMemAllocNode>())
1238   Возвращает FTableCellValueFormatter::GetCustomTooltip(Column, Node)
1240 Объявляет — const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>();
1242 Объявляет — FText HeaderText = GetHeaderText(MemAllocNode);
1243 Возвращает SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(HeaderText) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstack, CallstackType) ] ]
```

<a id="sym-974136"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FormatValueForGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1265 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::FormatValueForGrouping(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1265–1268

```
1267 Возвращает FormatValue(Column.GetValue(Node))
```

<a id="sym-974137"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::CopyTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1270 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackValueFormatter::CopyTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1270–1281

```
1272 Если (Node.Is<FMemAllocNode>())
1274   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>();
1275   Возвращает MemAllocNode.GetFullCallstack(CallstackType)
1277 Иначе
1279   Возвращает FTableCellValueFormatter::CopyTooltip(Column, Node)
```

<a id="sym-974138"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::FFunctionValueFormatter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1292 · function

```
UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::FFunctionValueFormatter(FMemAllocNode::ECallstackType InCallstackType)
```

AST · строки 1292–1295

```
1293 Инициализирует — : CallstackType(InCallstackType)
1294 Пустое тело функции.
```

<a id="sym-974139"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::GetCustomTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1297 · function

```
TSharedPtr<IToolTip> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1297–1325

```
1299 Если (!Node.Is<FMemAllocNode>())
1301   Возвращает FTextValueFormatter::GetCustomTooltip(Column, Node)
1303 Объявляет — const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>();
1305 Возвращает SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetTopFunction, CallstackType) .ColorAndOpacity(FSlateColor(EStyleColor::AccentBlue)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 6.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstack, CallstackType) ] ]
```

<a id="sym-974140"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1327 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueFormatter::FormatValueForTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1327–1331

```
1329 Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(Node);
1330 Возвращает MemAllocNode.GetTopFunction(CallstackType)
```

<a id="sym-974141"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::FSourceValueFormatter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1342 · function

```
UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::FSourceValueFormatter(FMemAllocNode::ECallstackType InCallstackType)
```

AST · строки 1342–1345

```
1343 Инициализирует — : CallstackType(InCallstackType)
1344 Пустое тело функции.
```

<a id="sym-974142"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::GetCustomTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1347 · function

```
TSharedPtr<IToolTip> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1347–1375

```
1349 Если (!Node.Is<FMemAllocNode>())
1351   Возвращает FTextValueFormatter::GetCustomTooltip(Column, Node)
1353 Объявляет — const FMemAllocNode& MemAllocNode = Node.As<const FMemAllocNode>();
1355 Возвращает SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetTopSourceFileEx, CallstackType) .ColorAndOpacity(FSlateColor(EStyleColor::AccentBlue)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 6.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(&MemAllocNode, &FMemAllocNode::GetFullCallstackSourceFiles, CallstackType) ] ]
```

<a id="sym-974143"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1377 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueFormatter::FormatValueForTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1377–1381

```
1379 Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(Node);
1380 Возвращает MemAllocNode.GetTopSourceFileEx(CallstackType)
```

<a id="sym-974144"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1409 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1409–1419

```
1411 Если (Node.Is<FMemAllocNode>())
1413   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1414   Объявляет — const uint64 CallstackId = MemAllocNode.GetAllocCallstackId();
1415   Объявляет — const FText CallstackText = MemAllocNode.GetTopFunction(FMemAllocNode::ECallstackType::AllocCallstack);
1416   Возвращает FTableCellValue(CallstackText, CallstackId)
1418 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974145"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1420 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1420–1428

```
1422 Если (Node.Is<FMemAllocNode>())
1424   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1425   Возвращает MemAllocNode.GetAllocCallstackId()
1427 Возвращает 0
```

<a id="sym-974146"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1463 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1463–1473

```
1465 Если (Node.Is<FMemAllocNode>())
1467   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1468   Объявляет — const uint64 CallstackId = MemAllocNode.GetAllocCallstackId();
1469   Объявляет — const FText CallstackText = MemAllocNode.GetTopSourceFile(FMemAllocNode::ECallstackType::AllocCallstack);
1470   Возвращает FTableCellValue(CallstackText, CallstackId)
1472 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974147"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1474 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1474–1482

```
1476 Если (Node.Is<FMemAllocNode>())
1478   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1479   Возвращает MemAllocNode.GetAllocCallstackId()
1481 Возвращает 0
```

<a id="sym-974148"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1517 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1517–1529

```
1519 Если (Node.Is<FMemAllocNode>())
1521   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1522   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1523   Если (Alloc)
1525     Возвращает FTableCellValue(int64(Alloc->GetAllocCallstackId()))
1528 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974149"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1530 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1530–1538

```
1532 Если (Node.Is<FMemAllocNode>())
1534   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1535   Возвращает MemAllocNode.GetAllocCallstackId()
1537 Возвращает 0
```

<a id="sym-974150"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1573 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1573–1587

```
1575 Если (Node.Is<FMemAllocNode>())
1577   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1578   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1579   Если (Alloc)
1581     Объявляет — const TraceServices::FCallstack* Callstack = Alloc->GetAllocCallstack();
1582     Объявляет — const int64 CallstackSize = (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) ? Callstack->Num() : 0;
1583     Возвращает FTableCellValue(CallstackSize)
1586 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974151"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1588 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1588–1596

```
1590 Если (Node.Is<FMemAllocNode>())
1592   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1593   Возвращает MemAllocNode.GetAllocCallstackId()
1595 Возвращает 0
```

<a id="sym-974152"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1631 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1631–1641

```
1633 Если (Node.Is<FMemAllocNode>())
1635   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1636   Объявляет — const uint64 CallstackId = MemAllocNode.GetFreeCallstackId();
1637   Объявляет — const FText CallstackText = MemAllocNode.GetTopFunction(FMemAllocNode::ECallstackType::FreeCallstack);
1638   Возвращает FTableCellValue(CallstackText, CallstackId)
1640 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974153"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1642 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FFunctionValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1642–1650

```
1644 Если (Node.Is<FMemAllocNode>())
1646   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1647   Возвращает MemAllocNode.GetFreeCallstackId()
1649 Возвращает 0
```

<a id="sym-974154"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1685 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1685–1695

```
1687 Если (Node.Is<FMemAllocNode>())
1689   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1690   Объявляет — const uint64 CallstackId = MemAllocNode.GetFreeCallstackId();
1691   Объявляет — const FText CallstackText = MemAllocNode.GetTopSourceFile(FMemAllocNode::ECallstackType::FreeCallstack);
1692   Возвращает FTableCellValue(CallstackText, CallstackId)
1694 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974155"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1696 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FSourceValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1696–1704

```
1698 Если (Node.Is<FMemAllocNode>())
1700   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1701   Возвращает MemAllocNode.GetFreeCallstackId()
1703 Возвращает 0
```

<a id="sym-974156"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1739 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1739–1751

```
1741 Если (Node.Is<FMemAllocNode>())
1743   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1744   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1745   Если (Alloc)
1747     Возвращает FTableCellValue(int64(Alloc->GetFreeCallstackId()))
1750 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974157"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1752 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackIdValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1752–1760

```
1754 Если (Node.Is<FMemAllocNode>())
1756   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1757   Возвращает MemAllocNode.GetFreeCallstackId()
1759 Возвращает 0
```

<a id="sym-974158"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1795 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1795–1809

```
1797 Если (Node.Is<FMemAllocNode>())
1799   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1800   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1801   Если (Alloc)
1803     Объявляет — const TraceServices::FCallstack* Callstack = Alloc->GetFreeCallstack();
1804     Объявляет — const int64 CallstackSize = (Callstack && (Callstack->Num() != 1 || Callstack->Addr(0) != 0)) ? Callstack->Num() : 0;
1805     Возвращает FTableCellValue(CallstackSize)
1808 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974159"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.cpp, строка 1810 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns::FCallstackSizeValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1810–1818

```
1812 Если (Node.Is<FMemAllocNode>())
1814   Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1815   Возвращает MemAllocNode.GetFreeCallstackId()
1817 Возвращает 0
```

<a id="sym-974160"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::FMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 61 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocTable::FMemAllocTable()
```

[Разбор связанной реализации](symbols-0975.md#sym-974105)

<a id="sym-974161"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::~FMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 62 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocTable::~FMemAllocTable()
```

[Разбор связанной реализации](symbols-0975.md#sym-974106)

<a id="sym-974162"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 64 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocTable::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974107)

<a id="sym-974163"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetAllocs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 66 · function

```
TArray<FMemoryAlloc> & UE::Insights::MemoryProfiler::FMemAllocTable::GetAllocs()
```

Границы Ctags · строки 66–66

```
66 Возвращает Allocs
```

<a id="sym-974164"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetAllocs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 67 · function

```
const TArray<FMemoryAlloc> & UE::Insights::MemoryProfiler::FMemAllocTable::GetAllocs() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Allocs
```

<a id="sym-974165"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::IsValidRowIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 69 · function

```
bool UE::Insights::MemoryProfiler::FMemAllocTable::IsValidRowIndex(int32 InIndex) const
```

AST · строки 69–69

```
69 Возвращает InIndex >= 0 && InIndex < Allocs.Num()
```

<a id="sym-974166"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetMemAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 70 · function

```
const FMemoryAlloc * UE::Insights::MemoryProfiler::FMemAllocTable::GetMemAlloc(int32 InIndex) const
```

AST · строки 70–70

```
70 Возвращает IsValidRowIndex(InIndex) ? &Allocs[InIndex] : nullptr
```

<a id="sym-974167"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetMemAllocChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 71 · function

```
const FMemoryAlloc & UE::Insights::MemoryProfiler::FMemAllocTable::GetMemAllocChecked(int32 InIndex) const
```

Границы Ctags · строки 71–71

```
71 Вызывает check(IsValidRowIndex(InIndex))
71 Возвращает Allocs[InIndex]
```

<a id="sym-974168"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetTimeMarkerA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 73 · function

```
double UE::Insights::MemoryProfiler::FMemAllocTable::GetTimeMarkerA() const
```

AST · строки 73–73

```
73 Возвращает TimeA
```

<a id="sym-974169"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::SetTimeMarkerA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 74 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTable::SetTimeMarkerA(double InTime)
```

Выполняет присваивание TimeA из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в TimeA значение InTime
```

<a id="sym-974170"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetAddressPage

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 76 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::GetAddressPage(uint64 Address) const
```

AST · строки 76–76

```
76 Возвращает Address & ~(PlatformPageSize - 1)
```

<a id="sym-974171"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::SetPlatformPageSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 78 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTable::SetPlatformPageSize(uint64 InPlatformPageSize)
```

Выполняет присваивание PlatformPageSize из InPlatformPageSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в PlatformPageSize значение InPlatformPageSize
```

<a id="sym-974172"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::GetPlatformPageSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 79 · function

```
uint64 UE::Insights::MemoryProfiler::FMemAllocTable::GetPlatformPageSize() const
```

AST · строки 79–79

```
79 Возвращает PlatformPageSize
```

<a id="sym-974173"></a>

## UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTable.h, строка 82 · prototype

```
void UE::Insights::MemoryProfiler::FMemAllocTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0975.md#sym-974108)

<a id="sym-974174"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 26 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 26–65

```
28 Операция — class FDefaultViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Default_PresetName", "Default"); } virtual FText GetToolTip() const override { return LOCTEXT("Default_PresetToolTip", "Default View\nConfigure the tree view to show default allocation info."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 550.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocCallstackSizeColumnId, true, 100.0f }); } }
64 Возвращает MakeShared<FDefaultViewPreset>()
```

<a id="sym-974175"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 31 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetName", "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("Default_PresetName", "Default")
```

<a id="sym-974176"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 35 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetToolTip", "Default View\nConfigure the tree view to show default allocation info.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("Default_PresetToolTip", "Default View\nConfigure the tree view to show default allocation info.")
```

<a id="sym-974177"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 39 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974178"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 43 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortMode() const
```

AST · строки 43–46

```
45 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974179"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 47 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 47–53

```
49 Вызывает InOutCurrentGroupings.Reset()
51 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
52 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-974180"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 54 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 54–62

```
56 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
57 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
58 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
59 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
60 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 550.0f })
61 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocCallstackSizeColumnId, true, 100.0f })
```

<a id="sym-974181"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 70 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 70–118

```
72 Операция — class FDetailedViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Detailed_PresetName", "Detailed"); } virtual FText GetToolTip() const override { return LOCTEXT("Detailed_PresetToolTip", "Detailed View\nConfigure the tree view to show detailed allocation info."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::StartEventIndexColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::EndEventIndexColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::EventDistanceColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::StartTimeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::EndTimeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::DurationColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::MemoryPageColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 550.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocSourceFileColumnId, true, 550.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocCallstackSizeColumnId, true, 100.0f }); } }
117 Возвращает MakeShared<FDetailedViewPreset>()
```

<a id="sym-974182"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 75 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Detailed_PresetName", "Detailed". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("Detailed_PresetName", "Detailed")
```

<a id="sym-974183"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 79 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Detailed_PresetToolTip", "Detailed View\nConfigure the tree view to show detailed allocation info.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("Detailed_PresetToolTip", "Detailed View\nConfigure the tree view to show detailed allocation info.")
```

<a id="sym-974184"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 83 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974185"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 87 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetSortMode() const
```

AST · строки 87–90

```
89 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974186"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 91 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 91–97

```
93 Вызывает InOutCurrentGroupings.Reset()
95 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
96 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-974187"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 98 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset::FDetailedViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 98–115

```
100 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
101 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::StartEventIndexColumnId, true, 100.0f })
102 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::EndEventIndexColumnId, true, 100.0f })
103 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::EventDistanceColumnId, true, 100.0f })
104 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::StartTimeColumnId, true, 100.0f })
105 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::EndTimeColumnId, true, 100.0f })
106 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::DurationColumnId, true, 100.0f })
107 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f })
108 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::MemoryPageColumnId, true, 120.0f })
109 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
110 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
111 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
112 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 550.0f })
113 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocSourceFileColumnId, true, 550.0f })
114 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocCallstackSizeColumnId, true, 100.0f })
```

<a id="sym-974188"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 123 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 123–171

```
125 Операция — class FHeapViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Heap_PresetName", "Heap"); } virtual FText GetToolTip() const override { return LOCTEXT("Heap_PresetToolTip", "Heap Breakdown View\nConfigure the tree view to show a breakdown of allocations by their parent heap type."); } virtual FName GetSortColumn() const override { return FMemAllocTableColumns::SizeColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); //check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); //InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* HeapGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByHeap>(); }); if (HeapGrouping) { InOutCurrentGroupings.Add(*HeapGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f }); } }
170 Возвращает MakeShared<FHeapViewPreset>()
```

<a id="sym-974189"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 128 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Heap_PresetName", "Heap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает LOCTEXT("Heap_PresetName", "Heap")
```

<a id="sym-974190"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 132 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Heap_PresetToolTip", "Heap Breakdown View\nConfigure the tree view to show a breakdown of allocations by their parent heap type.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LOCTEXT("Heap_PresetToolTip", "Heap Breakdown View\nConfigure the tree view to show a breakdown of allocations by their parent heap type.")
```

<a id="sym-974191"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 136 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetSortColumn() const
```

AST · строки 136–139

```
138 Возвращает FMemAllocTableColumns::SizeColumnId
```

<a id="sym-974192"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 140 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetSortMode() const
```

AST · строки 140–143

```
142 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-974193"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 144 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 144–160

```
146 Вызывает InOutCurrentGroupings.Reset()
151 Объявляет — const TSharedPtr<FTreeNodeGrouping>* HeapGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByHeap>(); });
156 Если (HeapGrouping)
158   Вызывает InOutCurrentGroupings.Add(*HeapGrouping)
```

<a id="sym-974194"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::SetCurrentGroupings::__anond42d2fc00102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 153 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::SetCurrentGroupings::__anond42d2fc00102(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает Grouping->Is<FMemAllocGroupingByHeap>()
```

<a id="sym-974195"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 161 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset::FHeapViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 161–168

```
163 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
164 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
165 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
166 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 200.0f })
167 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f })
```

<a id="sym-974196"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 176 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 176–225

```
178 Операция — class FSizeViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Size_PresetName", "Size"); } virtual FText GetToolTip() const override { return LOCTEXT("Size_PresetToolTip", "Size Breakdown View\nConfigure the tree view to show a breakdown of allocations by their size."); } virtual FName GetSortColumn() const override { return FMemAllocTableColumns::SizeColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* SizeGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingBySize>(); }); if (SizeGrouping) { InOutCurrentGroupings.Add(*SizeGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f }); } }
224 Возвращает MakeShared<FSizeViewPreset>()
```

<a id="sym-974197"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 181 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Size_PresetName", "Size". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает LOCTEXT("Size_PresetName", "Size")
```

<a id="sym-974198"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 185 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Size_PresetToolTip", "Size Breakdown View\nConfigure the tree view to show a breakdown of allocations by their size.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает LOCTEXT("Size_PresetToolTip", "Size Breakdown View\nConfigure the tree view to show a breakdown of allocations by their size.")
```

<a id="sym-974199"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 189 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetSortColumn() const
```

AST · строки 189–192

```
191 Возвращает FMemAllocTableColumns::SizeColumnId
```

<a id="sym-974200"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 193 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetSortMode() const
```

AST · строки 193–196

```
195 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-974201"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 197 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 197–213

```
199 Вызывает InOutCurrentGroupings.Reset()
201 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
202 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
204 Объявляет — const TSharedPtr<FTreeNodeGrouping>* SizeGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingBySize>(); });
209 Если (SizeGrouping)
211   Вызывает InOutCurrentGroupings.Add(*SizeGrouping)
```

<a id="sym-974202"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::SetCurrentGroupings::__anond42d2fc00202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 206 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::SetCurrentGroupings::__anond42d2fc00202(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — []
207 Возвращает Grouping->Is<FMemAllocGroupingBySize>()
```

<a id="sym-974203"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 214 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset::FSizeViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 214–222

```
216 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
217 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f })
218 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
219 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
220 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
221 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f })
```

<a id="sym-974204"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 230 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 230–277

```
232 Операция — class FTagViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Tag_PresetName", "Tags"); } virtual FText GetToolTip() const override { return LOCTEXT("Tag_PresetToolTip", "Tag Breakdown View\nConfigure the tree view to show a breakdown of allocations by their LLM tag."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* TagGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByTag>(); }); if (TagGrouping) { InOutCurrentGroupings.Add(*TagGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f }); } }
276 Возвращает MakeShared<FTagViewPreset>()
```

<a id="sym-974205"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 235 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Tag_PresetName", "Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает LOCTEXT("Tag_PresetName", "Tags")
```

<a id="sym-974206"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 239 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tag_PresetToolTip", "Tag Breakdown View\nConfigure the tree view to show a breakdown of allocations by their LLM tag.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("Tag_PresetToolTip", "Tag Breakdown View\nConfigure the tree view to show a breakdown of allocations by their LLM tag.")
```

<a id="sym-974207"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 243 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974208"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 247 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetSortMode() const
```

AST · строки 247–250

```
249 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974209"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 251 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 251–267

```
253 Вызывает InOutCurrentGroupings.Reset()
255 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
256 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
258 Объявляет — const TSharedPtr<FTreeNodeGrouping>* TagGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByTag>(); });
263 Если (TagGrouping)
265   Вызывает InOutCurrentGroupings.Add(*TagGrouping)
```

<a id="sym-974210"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::SetCurrentGroupings::__anond42d2fc00302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 260 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::SetCurrentGroupings::__anond42d2fc00302(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Возвращает Grouping->Is<FMemAllocGroupingByTag>()
```

<a id="sym-974211"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 268 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset::FTagViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 268–274

```
270 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
271 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
272 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
273 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f })
```

<a id="sym-974212"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 282 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 282–343

```
284 Операция — class FAssetViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Asset_PresetName", "Asset (Package)"); } virtual FText GetToolTip() const override { return LOCTEXT("Asset_PresetToolTip", "Asset (Package) Breakdown View\nConfigure the tree view to show a breakdown of allocations by Package and Asset Name metadata."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* PackageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FMemAllocTableColumns::PackageColumnId; }); if (PackageGrouping) { InOutCurrentGroupings.Add(*PackageGrouping); } const TSharedPtr<FTreeNodeGrouping>* AssetGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId; }); if (AssetGrouping) { InOutCurrentGroupings.Add(*AssetGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::ClassNameColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 300.0f }); } }
342 Возвращает MakeShared<FAssetViewPreset>()
```

<a id="sym-974213"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 287 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetName() const
```

AST · строки 287–290

```
289 Возвращает LOCTEXT("Asset_PresetName", "Asset (Package)")
```

<a id="sym-974214"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 291 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetToolTip() const
```

AST · строки 291–294

```
293 Возвращает LOCTEXT("Asset_PresetToolTip", "Asset (Package) Breakdown View\nConfigure the tree view to show a breakdown of allocations by Package and Asset Name metadata.")
```

<a id="sym-974215"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 295 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974216"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 299 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortMode() const
```

AST · строки 299–302

```
301 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974217"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 303 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 303–331

```
305 Вызывает InOutCurrentGroupings.Reset()
307 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
308 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
310 Объявляет — const TSharedPtr<FTreeNodeGrouping>* PackageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FMemAllocTableColumns::PackageColumnId; });
316 Если (PackageGrouping)
318   Вызывает InOutCurrentGroupings.Add(*PackageGrouping)
321 Объявляет — const TSharedPtr<FTreeNodeGrouping>* AssetGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId; });
327 Если (AssetGrouping)
329   Вызывает InOutCurrentGroupings.Add(*AssetGrouping)
```

<a id="sym-974218"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anond42d2fc00402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 312 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anond42d2fc00402(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — []
313 Возвращает Grouping->Is<FTreeNodeGroupingByPathBreakdown>() && Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId() == FMemAllocTableColumns::PackageColumnId
```

<a id="sym-974219"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anond42d2fc00502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 323 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anond42d2fc00502(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — []
324 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId
```

<a id="sym-974220"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 332 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 332–340

```
334 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
335 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
336 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
337 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
338 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::ClassNameColumnId, true, 120.0f })
339 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 300.0f })
```

<a id="sym-974221"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 348 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 348–419

```
350 Операция — class FClassNameViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("ClassName_PresetName", "Class Name"); } virtual FText GetToolTip() const override { return LOCTEXT("ClassName_PresetToolTip", "Class Name Breakdown View\nConfigure the tree view to show a breakdown of allocations by Asset's Class Name metadata."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* ClassNameGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::ClassNameColumnId; }); if (ClassNameGrouping) { InOutCurrentGroupings.Add(*ClassNameGrouping); } const TSharedPtr<FTreeNodeGrouping>* PackageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::PackageColumnId; }); if (PackageGrouping) { InOutCurrentGroupings.Add(*PackageGrouping); } const TSharedPtr<FTreeNodeGrouping>* AssetGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId; }); if (AssetGrouping) { InOutCurrentGroupings.Add(*AssetGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f }); } }
418 Возвращает MakeShared<FClassNameViewPreset>()
```

<a id="sym-974222"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 353 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "ClassName_PresetName", "Class Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает LOCTEXT("ClassName_PresetName", "Class Name")
```

<a id="sym-974223"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 357 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ClassName_PresetToolTip", "Class Name Breakdown View\nConfigure the tree view to show a breakdown of allocations by Asset's Class Name metadata.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает LOCTEXT("ClassName_PresetToolTip", "Class Name Breakdown View\nConfigure the tree view to show a breakdown of allocations by Asset's Class Name metadata.")
```

<a id="sym-974224"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 361 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974225"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 365 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetSortMode() const
```

AST · строки 365–368

```
367 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974226"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 369 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 369–408

```
371 Вызывает InOutCurrentGroupings.Reset()
373 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
374 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
376 Объявляет — const TSharedPtr<FTreeNodeGrouping>* ClassNameGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::ClassNameColumnId; });
382 Если (ClassNameGrouping)
384   Вызывает InOutCurrentGroupings.Add(*ClassNameGrouping)
387 Объявляет — const TSharedPtr<FTreeNodeGrouping>* PackageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::PackageColumnId; });
393 Если (PackageGrouping)
395   Вызывает InOutCurrentGroupings.Add(*PackageGrouping)
398 Объявляет — const TSharedPtr<FTreeNodeGrouping>* AssetGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId; });
404 Если (AssetGrouping)
406   Вызывает InOutCurrentGroupings.Add(*AssetGrouping)
```

<a id="sym-974227"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00602

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 378 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00602(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 378–381

```
377 Захват лямбды — []
379 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::ClassNameColumnId
```

<a id="sym-974228"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00702

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 389 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00702(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 389–392

```
388 Захват лямбды — []
390 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::PackageColumnId
```

<a id="sym-974229"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00802

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 400 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::SetCurrentGroupings::__anond42d2fc00802(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 400–403

```
399 Захват лямбды — []
401 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValueCString>() && Grouping->As<FTreeNodeGroupingByUniqueValueCString>().GetColumnId() == FMemAllocTableColumns::AssetColumnId
```

<a id="sym-974230"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 409 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset::FClassNameViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 409–416

```
411 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
412 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
413 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
414 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
415 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f })
```

<a id="sym-974231"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 424 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset(SMemAllocTableTreeView & TableTreeView,bool bIsInverted,bool bIsAlloc)
```

AST · строки 424–507

```
426 Операция — class FCallstackViewPreset : public ITableTreeViewPreset { public: FCallstackViewPreset(bool bIsInverted, bool bIsAlloc) : bIsInvertedCallstack(bIsInverted) , bIsAllocCallstack(bIsAlloc) { } virtual FText GetName() const override { return bIsAllocCallstack ? (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Alloc_PresetName", "Inverted Alloc Callstack") : LOCTEXT("Callstack_Alloc_PresetName", "Alloc Callstack")) : (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Free_PresetName", "Inverted Free Callstack") : LOCTEXT("Callstack_Free_PresetName", "Free Callstack")); } virtual FText GetToolTip() const override { return bIsAllocCallstack ? (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Alloc_PresetToolTip", "Inverted Alloc Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by inverted callstack.") : LOCTEXT("Callstack_Alloc_PresetToolTip", "Alloc Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by callstack.")) : (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Free_PresetToolTip", "Inverted Free Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by inverted callstack.") : LOCTEXT("Callstack_Free_PresetToolTip", "Free Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by callstack.")); } virtual FName GetSortColumn() const override { return FMemAllocTableColumns::SizeColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const bool bIsInverted = bIsInvertedCallstack; const bool bIsAlloc = bIsAllocCallstack; const TSharedPtr<FTreeNodeGrouping>* CallstackGrouping = InAvailableGroupings.FindByPredicate( [bIsInverted, bIsAlloc](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByCallstack>() && Grouping->As<FMemAllocGroupingByCallstack>().IsInverted() == bIsInverted && Grouping->As<FMemAllocGroupingByCallstack>().IsAllocCallstack() == bIsAlloc; }); if (CallstackGrouping) { InOutCurrentGroupings.Add(*CallstackGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 200.0f }); if (bIsAllocCallstack) { InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f }); } else { InOutConfigSet.Add({ FMemAllocTableColumns::FreeFunctionColumnId, true, 200.0f }); } } private: bool bIsInvertedCallstack; bool bIsAllocCallstack; }
506 Возвращает MakeShared<FCallstackViewPreset>(bIsInverted, bIsAlloc)
```

<a id="sym-974232"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::FCallstackViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 429 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::FCallstackViewPreset(bool bIsInverted,bool bIsAlloc)
```

AST · строки 429–433

```
430 Инициализирует — : bIsInvertedCallstack(bIsInverted) , bIsAllocCallstack(bIsAlloc)
432 Пустое тело функции.
```

<a id="sym-974233"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 435 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetName() const
```

AST · строки 435–445

```
437 Возвращает bIsAllocCallstack ? (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Alloc_PresetName", "Inverted Alloc Callstack") : LOCTEXT("Callstack_Alloc_PresetName", "Alloc Callstack")) : (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Free_PresetName", "Inverted Free Callstack") : LOCTEXT("Callstack_Free_PresetName", "Free Callstack"))
```

<a id="sym-974234"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 446 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetToolTip() const
```

AST · строки 446–456

```
448 Возвращает bIsAllocCallstack ? (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Alloc_PresetToolTip", "Inverted Alloc Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by inverted callstack.") : LOCTEXT("Callstack_Alloc_PresetToolTip", "Alloc Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by callstack.")) : (bIsInvertedCallstack ? LOCTEXT("InvertedCallstack_Free_PresetToolTip", "Inverted Free Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by inverted callstack.") : LOCTEXT("Callstack_Free_PresetToolTip", "Free Callstack Breakdown View\nConfigure the tree view to show a breakdown of allocations by callstack."))
```

<a id="sym-974235"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 457 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetSortColumn() const
```

AST · строки 457–460

```
459 Возвращает FMemAllocTableColumns::SizeColumnId
```

<a id="sym-974236"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 461 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetSortMode() const
```

AST · строки 461–464

```
463 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-974237"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 465 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 465–485

```
467 Вызывает InOutCurrentGroupings.Reset()
469 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
470 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
472 Объявляет — const bool bIsInverted = bIsInvertedCallstack;
473 Объявляет — const bool bIsAlloc = bIsAllocCallstack;
474 Объявляет — const TSharedPtr<FTreeNodeGrouping>* CallstackGrouping = InAvailableGroupings.FindByPredicate( [bIsInverted, bIsAlloc](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingByCallstack>() && Grouping->As<FMemAllocGroupingByCallstack>().IsInverted() == bIsInverted && Grouping->As<FMemAllocGroupingByCallstack>().IsAllocCallstack() == bIsAlloc; });
481 Если (CallstackGrouping)
483   Вызывает InOutCurrentGroupings.Add(*CallstackGrouping)
```

<a id="sym-974238"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::SetCurrentGroupings::__anond42d2fc00902

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 476 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::SetCurrentGroupings::__anond42d2fc00902(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 476–480

```
475 Захват лямбды — [bIsInverted, bIsAlloc]
477 Возвращает Grouping->Is<FMemAllocGroupingByCallstack>() && Grouping->As<FMemAllocGroupingByCallstack>().IsInverted() == bIsInverted && Grouping->As<FMemAllocGroupingByCallstack>().IsAllocCallstack() == bIsAlloc
```

<a id="sym-974239"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 486 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset::FCallstackViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 486–500

```
488 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
489 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
490 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
491 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 200.0f })
492 Если (bIsAllocCallstack)
494   Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f })
496 Иначе
498   Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::FreeFunctionColumnId, true, 200.0f })
```

<a id="sym-974240"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 512 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset(SMemAllocTableTreeView & TableTreeView)
```

AST · строки 512–562

```
514 Операция — class FPageViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Page_PresetName", "Address (Platform Page)"); } virtual FText GetToolTip() const override { return LOCTEXT("Page_PresetToolTip", "Platform Page Breakdown View\nConfigure the tree view to show a breakdown of allocations by their address.\nIt groups allocs into platform page size aligned memory pages."); } virtual FName GetSortColumn() const override { return FTable::GetHierarchyColumnId(); } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); const TSharedPtr<FTreeNodeGrouping>* MemoryPageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueInt64>() && Grouping->As<FTreeNodeGroupingByUniqueValueInt64>().GetColumnId() == FMemAllocTableColumns::MemoryPageColumnId; }); if (MemoryPageGrouping) { InOutCurrentGroupings.Add(*MemoryPageGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f }); } }
561 Возвращает MakeShared<FPageViewPreset>()
```

<a id="sym-974241"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 517 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetName() const
```

AST · строки 517–520

```
519 Возвращает LOCTEXT("Page_PresetName", "Address (Platform Page)")
```

<a id="sym-974242"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 521 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Page_PresetToolTip", "Platform Page Breakdown View\nConfigure the tree view to show a breakdown of allocations by their address.\nIt groups allocs into platform page size aligned memory pages.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает LOCTEXT("Page_PresetToolTip", "Platform Page Breakdown View\nConfigure the tree view to show a breakdown of allocations by their address.\nIt groups allocs into platform page size aligned memory pages.")
```

<a id="sym-974243"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 525 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetSortColumn() const
```

Возвращает результат FTable::GetHierarchyColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает FTable::GetHierarchyColumnId()
```

<a id="sym-974244"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 529 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetSortMode() const
```

AST · строки 529–532

```
531 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974245"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 533 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 533–550

```
535 Вызывает InOutCurrentGroupings.Reset()
537 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
538 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
540 Объявляет — const TSharedPtr<FTreeNodeGrouping>* MemoryPageGrouping = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValueInt64>() && Grouping->As<FTreeNodeGroupingByUniqueValueInt64>().GetColumnId() == FMemAllocTableColumns::MemoryPageColumnId; });
546 Если (MemoryPageGrouping)
548   Вызывает InOutCurrentGroupings.Add(*MemoryPageGrouping)
```

<a id="sym-974246"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::SetCurrentGroupings::__anond42d2fc00a02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 542 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::SetCurrentGroupings::__anond42d2fc00a02(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 542–545

```
541 Захват лямбды — []
543 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValueInt64>() && Grouping->As<FTreeNodeGroupingByUniqueValueInt64>().GetColumnId() == FMemAllocTableColumns::MemoryPageColumnId
```

<a id="sym-974247"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 551 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset::FPageViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 551–559

```
553 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 200.0f })
554 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 120.0f })
555 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
556 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
557 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 120.0f })
558 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 400.0f })
```

<a id="sym-974248"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 567 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset(SMemAllocTableTreeView & TableTreeView,bool bIsInverted)
```

AST · строки 567–626

```
569 Операция — class FSwapViewPreset : public ITableTreeViewPreset { public: FSwapViewPreset(bool bIsInverted) : bIsInvertedCallstack(bIsInverted) { } virtual FText GetName() const override { return bIsInvertedCallstack ? LOCTEXT("InvertedSwap_PresetName", "Inverted In-Swap Callstack") : LOCTEXT("Swap_PresetName", "In-Swap Callstack"); } virtual FText GetToolTip() const override { return bIsInvertedCallstack ? LOCTEXT("InvertedSwap_PresetToolTip", "Inverted Swap Usage Breakdown View\nConfigure the tree view to show a breakdown of allocations by their swap page.\nIt shows allocs by inverted callstack in which some or all of the allocation was moved into swap pages.") : LOCTEXT("Swap_PresetToolTip", "Swap Usage Breakdown View\nConfigure the tree view to show a breakdown of allocations by their swap page.\nIt shows allocs by callstack in which some or all of the allocation was moved into swap pages."); } virtual FName GetSortColumn() const override { return FMemAllocTableColumns::SwapSizeColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); const bool bIsInverted = bIsInvertedCallstack; const TSharedPtr<FTreeNodeGrouping>* HeapGrouping = InAvailableGroupings.FindByPredicate( [bIsInverted](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingBySwapPage>() && Grouping->As<FMemAllocGroupingBySwapPage>().IsInverted() == bIsInverted; }); if (HeapGrouping) { InOutCurrentGroupings.Add(*HeapGrouping); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::StartTimeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::EndTimeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SwapSizeColumnId, true, 120.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 130.0f }); InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f }); } private: bool bIsInvertedCallstack; }
625 Возвращает MakeShared<FSwapViewPreset>(bIsInverted)
```

<a id="sym-974249"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::FSwapViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 572 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::FSwapViewPreset(bool bIsInverted)
```

AST · строки 572–575

```
573 Инициализирует — : bIsInvertedCallstack(bIsInverted)
574 Пустое тело функции.
```

<a id="sym-974250"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 576 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetName() const
```

AST · строки 576–579

```
578 Возвращает bIsInvertedCallstack ? LOCTEXT("InvertedSwap_PresetName", "Inverted In-Swap Callstack") : LOCTEXT("Swap_PresetName", "In-Swap Callstack")
```

<a id="sym-974251"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 580 · function

```
FText UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetToolTip() const
```

AST · строки 580–585

```
582 Возвращает bIsInvertedCallstack ? LOCTEXT("InvertedSwap_PresetToolTip", "Inverted Swap Usage Breakdown View\nConfigure the tree view to show a breakdown of allocations by their swap page.\nIt shows allocs by inverted callstack in which some or all of the allocation was moved into swap pages.") : LOCTEXT("Swap_PresetToolTip", "Swap Usage Breakdown View\nConfigure the tree view to show a breakdown of allocations by their swap page.\nIt shows allocs by callstack in which some or all of the allocation was moved into swap pages.")
```

<a id="sym-974252"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 586 · function

```
FName UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetSortColumn() const
```

AST · строки 586–589

```
588 Возвращает FMemAllocTableColumns::SwapSizeColumnId
```

<a id="sym-974253"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 590 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetSortMode() const
```

AST · строки 590–593

```
592 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-974254"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 594 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 594–609

```
596 Вызывает InOutCurrentGroupings.Reset()
597 Объявляет — const bool bIsInverted = bIsInvertedCallstack;
599 Объявляет — const TSharedPtr<FTreeNodeGrouping>* HeapGrouping = InAvailableGroupings.FindByPredicate( [bIsInverted](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FMemAllocGroupingBySwapPage>() && Grouping->As<FMemAllocGroupingBySwapPage>().IsInverted() == bIsInverted; });
605 Если (HeapGrouping)
607   Вызывает InOutCurrentGroupings.Add(*HeapGrouping)
```

<a id="sym-974255"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::SetCurrentGroupings::__anond42d2fc00b02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 601 · function

```
UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::SetCurrentGroupings::__anond42d2fc00b02(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 601–604

```
600 Захват лямбды — [bIsInverted]
602 Возвращает Grouping->Is<FMemAllocGroupingBySwapPage>() && Grouping->As<FMemAllocGroupingBySwapPage>().IsInverted() == bIsInverted
```

<a id="sym-974256"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.cpp, строка 610 · function

```
void UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset::FSwapViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 610–621

```
612 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
613 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::StartTimeColumnId, true, 100.0f })
614 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::EndTimeColumnId, true, 100.0f })
615 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AddressColumnId, true, 100.0f })
616 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::CountColumnId, true, 100.0f })
617 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SwapSizeColumnId, true, 120.0f })
618 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::SizeColumnId, true, 100.0f })
619 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::TagColumnId, true, 130.0f })
620 Вызывает InOutConfigSet.Add({ FMemAllocTableColumns::AllocFunctionColumnId, true, 200.0f })
```

<a id="sym-974257"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 19 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDefaultViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974174)

<a id="sym-974258"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 20 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateDetailedViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974181)

<a id="sym-974259"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 21 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateHeapViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974188)

<a id="sym-974260"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 22 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSizeViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974196)

<a id="sym-974261"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 23 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateTagViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974204)

<a id="sym-974262"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 24 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateAssetViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974212)

<a id="sym-974263"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 25 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateClassNameViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974221)

<a id="sym-974264"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 26 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateCallstackViewPreset(SMemAllocTableTreeView & TableTreeView,bool bIsInverted,bool bIsAlloc)
```

[Разбор связанной реализации](symbols-0975.md#sym-974231)

<a id="sym-974265"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 27 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreatePlatformPageViewPreset(SMemAllocTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974240)

<a id="sym-974266"></a>

## UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocTableViewPresets.h, строка 28 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemAllocTableViewPresets::CreateSwapViewPreset(SMemAllocTableTreeView & TableTreeView,bool bIsInverted)
```

[Разбор связанной реализации](symbols-0975.md#sym-974248)

<a id="sym-974267"></a>

## UE::Insights::MemoryProfiler::FMemAllocValueNode::FMemAllocValueNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocValueNode.h, строка 28 · function

```
UE::Insights::MemoryProfiler::FMemAllocValueNode::FMemAllocValueNode(const FName InName,TWeakPtr<FTable> InParentTable)
```

AST · строки 28–31

```
29 Инициализирует — : FTableTreeNode(InName, InParentTable)
30 Пустое тело функции.
```

<a id="sym-974268"></a>

## UE::Insights::MemoryProfiler::FMemAllocValueNode::~FMemAllocValueNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocValueNode.h, строка 33 · prototype

```
UE::Insights::MemoryProfiler::FMemAllocValueNode::~FMemAllocValueNode()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974269"></a>

## UE::Insights::MemoryProfiler::FMemAllocValueNode::GetValueI64

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemAllocValueNode.h, строка 35 · prototype

```
int64 UE::Insights::MemoryProfiler::FMemAllocValueNode::GetValueI64() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-974270"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 32 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::Reset()
```

AST · строки 32–39

```
34 Перебор — for (FMemTagBudgetGroup* Group : Groups)
36   Операция — delete Group
38 Вызывает Groups.Reset()
```

<a id="sym-974271"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::EnumerateGroups

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 43 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::EnumerateGroups(TFunctionRef<void (const TCHAR * InCachedGroupName,const FMemTagBudgetGroup & InGroup)> Callback) const
```

AST · строки 43–49

```
45 Перебор — for (const FMemTagBudgetGroup* Group : Groups)
47   Вызывает Callback(Group->GetName(), *Group)
```

<a id="sym-974272"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FindGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 53 · function

```
const FMemTagBudgetGroup * UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FindGroup(const TCHAR * InCachedGroupName) const
```

AST · строки 53–63

```
55 Перебор — for (const FMemTagBudgetGroup* Group : Groups)
57   Если (Group->GetName() == InCachedGroupName)
59     Возвращает Group
62 Возвращает nullptr
```

<a id="sym-974273"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetOrAddGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 67 · function

```
FMemTagBudgetGroup & UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetOrAddGroup(const TCHAR * InCachedGroupName)
```

Границы Ctags · строки 67–79

```
69 Перебор — for (FMemTagBudgetGroup* Group : Groups)
71   Если (Group->GetName() == InCachedGroupName)
73     Возвращает *Group
76 Объявляет — FMemTagBudgetGroup* NewGroup = new FMemTagBudgetGroup(InCachedGroupName);
77 Вызывает Groups.Add(NewGroup)
78 Возвращает *NewGroup
```

<a id="sym-974274"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 85 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTracker::Reset()
```

Передаёт управление Values.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Values.Reset()
```

<a id="sym-974275"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 94 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::Reset()
```

AST · строки 94–107

```
96 Перебор — for (auto& KV : Trackers)
98   Операция — delete KV.Value
100 Вызывает Trackers.Reset()
102 Если (Grouping)
104   Операция — delete Grouping
105   Записывает в Grouping значение nullptr
```

<a id="sym-974276"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::EnumerateTrackers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 111 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::EnumerateTrackers(TFunctionRef<void (const TCHAR * InCachedTrackerName,const FMemTagBudgetTracker & InTracker)> Callback) const
```

AST · строки 111–117

```
113 Перебор — for (const auto& KV : Trackers)
115   Вызывает Callback((const TCHAR*)KV.Key, *KV.Value)
```

<a id="sym-974277"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FindTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 121 · function

```
const FMemTagBudgetTracker * UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FindTracker(const TCHAR * InCachedTrackerName) const
```

AST · строки 121–125

```
123 Объявляет — FMemTagBudgetTracker* const* Found = Trackers.Find(InCachedTrackerName);
124 Возвращает Found ? *Found : nullptr
```

<a id="sym-974278"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrAddTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 129 · function

```
FMemTagBudgetTracker & UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrAddTracker(const TCHAR * InCachedTrackerName)
```

Границы Ctags · строки 129–139

```
131 Объявляет — FMemTagBudgetTracker** Found = Trackers.Find(InCachedTrackerName);
132 Если (Found)
134   Возвращает **Found
136 Объявляет — FMemTagBudgetTracker* Tracker = new FMemTagBudgetTracker(InCachedTrackerName, this);
137 Вызывает Trackers.Add(InCachedTrackerName, Tracker)
138 Возвращает *Tracker
```

<a id="sym-974279"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrCreateGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 143 · function

```
FMemTagBudgetGrouping & UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrCreateGrouping()
```

Границы Ctags · строки 143–150

```
145 Если (!Grouping)
147   Записывает в Grouping значение new FMemTagBudgetGrouping()
149 Возвращает *Grouping
```

<a id="sym-974280"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 156 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::Reset()
```

AST · строки 156–163

```
158 Перебор — for (auto& KV : TagSets)
160   Операция — delete KV.Value
162 Вызывает TagSets.Reset()
```

<a id="sym-974281"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::EnumerateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 167 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::EnumerateTagSets(TFunctionRef<void (const TCHAR * InCachedTagSetName,const FMemTagBudgetTagSet & InTagSet)> Callback) const
```

AST · строки 167–173

```
169 Перебор — for (const auto& KV : TagSets)
171   Вызывает Callback((const TCHAR*)KV.Key, *KV.Value)
```

<a id="sym-974282"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FindTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 177 · function

```
const FMemTagBudgetTagSet * UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FindTagSet(const TCHAR * InCachedTagSetName) const
```

AST · строки 177–181

```
179 Объявляет — FMemTagBudgetTagSet* const* Found = TagSets.Find(InCachedTagSetName);
180 Возвращает Found ? *Found : nullptr
```

<a id="sym-974283"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetOrAddTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 185 · function

```
FMemTagBudgetTagSet & UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetOrAddTagSet(const TCHAR * InCachedTagSetName)
```

Границы Ctags · строки 185–195

```
187 Объявляет — FMemTagBudgetTagSet** Found = TagSets.Find(InCachedTagSetName);
188 Если (Found)
190   Возвращает **Found
192 Объявляет — FMemTagBudgetTagSet* TagSet = new FMemTagBudgetTagSet(InCachedTagSetName);
193 Вызывает TagSets.Add(InCachedTagSetName, TagSet)
194 Возвращает *TagSet
```

<a id="sym-974284"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 201 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::Reset()
```

AST · строки 201–209

```
203 Вызывает DefaultPlatform.Reset()
204 Перебор — for (auto& KV : PlatformOverrides)
206   Операция — delete KV.Value
208 Вызывает PlatformOverrides.Reset()
```

<a id="sym-974285"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatforms

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 213 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatforms(TFunctionRef<void (const TCHAR * InCachedPlatformName,const FMemTagBudgetPlatform & InPlatform)> Callback) const
```

AST · строки 213–221

```
215 Вызывает Callback(DefaultPlatform.GetName(), DefaultPlatform)
217 Перебор — for (const auto& KV : PlatformOverrides)
219   Вызывает Callback((const TCHAR*)KV.Key, *KV.Value)
```

<a id="sym-974286"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatformOverrides

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 225 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatformOverrides(TFunctionRef<void (const TCHAR * InCachedPlatformName,const FMemTagBudgetPlatform & InPlatform)> Callback) const
```

AST · строки 225–231

```
227 Перебор — for (const auto& KV : PlatformOverrides)
229   Вызывает Callback((const TCHAR*)KV.Key, *KV.Value)
```

<a id="sym-974287"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::FindPlatformOverride

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 235 · function

```
const FMemTagBudgetPlatform * UE::Insights::MemoryProfiler::FMemTagBudgetMode::FindPlatformOverride(const TCHAR * InCachedPlatformName) const
```

AST · строки 235–239

```
237 Объявляет — FMemTagBudgetPlatform*const* Found = PlatformOverrides.Find(InCachedPlatformName);
238 Возвращает Found ? *Found : nullptr
```

<a id="sym-974288"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetOrAddPlatformOverride

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 243 · function

```
FMemTagBudgetPlatform & UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetOrAddPlatformOverride(const TCHAR * InCachedPlatformName)
```

Границы Ctags · строки 243–253

```
245 Объявляет — FMemTagBudgetPlatform** Found = PlatformOverrides.Find(InCachedPlatformName);
246 Если (Found)
248   Возвращает **Found
250 Объявляет — FMemTagBudgetPlatform* Platform = new FMemTagBudgetPlatform(InCachedPlatformName);
251 Вызывает PlatformOverrides.Add(InCachedPlatformName, Platform)
252 Возвращает *Platform
```

<a id="sym-974289"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 259 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudget::Reset()
```

AST · строки 259–266

```
261 Перебор — for (const auto& KV : Modes)
263   Операция — delete KV.Value
265 Вызывает Modes.Reset()
```

<a id="sym-974290"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 270 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudget::FindString(const FStringView & InString) const
```

AST · строки 270–273

```
272 Возвращает StringStore ? StringStore->Find(InString) : nullptr
```

<a id="sym-974291"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::StoreString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 277 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudget::StoreString(const FStringView & InString)
```

AST · строки 277–280

```
279 Возвращает StringStore ? StringStore->Store(InString) : nullptr
```

<a id="sym-974292"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::EnumerateModes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 284 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudget::EnumerateModes(TFunctionRef<void (const TCHAR * InCachedModeName,const FMemTagBudgetMode & InMode)> Callback) const
```

AST · строки 284–290

```
286 Перебор — for (const auto& KV : Modes)
288   Вызывает Callback((const TCHAR*)KV.Key, *KV.Value)
```

<a id="sym-974293"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 294 · function

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::FMemTagBudget::FindMode(const TCHAR * InCachedModeName) const
```

AST · строки 294–298

```
296 Объявляет — FMemTagBudgetMode*const* Found = Modes.Find(InCachedModeName);
297 Возвращает Found ? *Found : nullptr
```

<a id="sym-974294"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 302 · function

```
FMemTagBudgetMode & UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode(const TCHAR * InCachedModeName)
```

Границы Ctags · строки 302–312

```
304 Объявляет — FMemTagBudgetMode** Found = Modes.Find(InCachedModeName);
305 Если (Found)
307   Возвращает **Found
309 Объявляет — FMemTagBudgetMode* Mode = new FMemTagBudgetMode(InCachedModeName);
310 Вызывает Modes.Add(InCachedModeName, Mode)
311 Возвращает *Mode
```

<a id="sym-974295"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 316 · function

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::FMemTagBudget::FindMode(const FString & InModeName) const
```

AST · строки 316–319

```
318 Возвращает FindMode(FindString(InModeName))
```

<a id="sym-974296"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 323 · function

```
FMemTagBudgetMode & UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode(const FString & InModeName)
```

Границы Ctags · строки 323–326

```
325 Возвращает GetOrAddMode(StoreString(InModeName))
```

<a id="sym-974297"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::LoadFromFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 330 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::LoadFromFile(const FString & InFilePath)
```

AST · строки 330–335

```
332 Вызывает Reset()
333 Записывает в FilePath значение InFilePath
334 Возвращает ReLoadFromFile()
```

<a id="sym-974298"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ReLoadFromFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 339 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ReLoadFromFile()
```

AST · строки 339–378

```
341 Записывает в DefaultCachedPlatformName значение StoreString(FString(TEXT("Default")))
343 Записывает в DefaultCachedTrackerName значение StoreString(FString(TEXT("Default")))
344 Записывает в PlatformCachedTrackerName значение StoreString(FString(TEXT("Platform")))
346 Записывает в SystemCachedTagSetName значение StoreString(FString(TEXT("Systems")))
347 Записывает в AssetCachedTagSetName значение StoreString(FString(TEXT("Assets")))
348 Записывает в AssetClassCachedTagSetName значение StoreString(FString(TEXT("AssetClasses")))
350 Объявляет — FXmlFile XmlFile;
351 Если (!XmlFile.LoadFile(FilePath, EConstructMethod::ConstructFromFile))
353   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Could not load memory budget file \"%ls\".", *FilePath)
354   Возвращает false
357 Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
358 Если (RootNode == nullptr)
360   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Could not parse memory budget file as an XML file; make sure it has only one root node.")
361   Возвращает false
364 Объявляет — const TArray<FXmlNode*>& ChildNodes = RootNode->GetChildrenNodes();
365 Перебор — for (FXmlNode* ChildNode : ChildNodes)
367   Если (ChildNode->GetTag() == STR_Budget)
369     Вызывает ProcessBudgetNode(ChildNode)
371   Иначе
373     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls>.", *ChildNode->GetTag())
377 Возвращает true
```

<a id="sym-974299"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessBudgetNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 382 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessBudgetNode(FXmlNode * BudgetNode)
```

AST · строки 382–407

```
384 Объявляет — FString ModeName = BudgetNode->GetAttribute(STR_Name);
385 Объявляет — FMemTagBudgetMode& BudgetMode = GetOrAddMode(ModeName);
387 Вызывает BudgetMode.GetDefaultPlatform().SetName(DefaultCachedPlatformName)
389 Объявляет — const TArray<FXmlNode*>& ChildNodes = BudgetNode->GetChildrenNodes();
390 Перебор — for (FXmlNode* ChildNode : ChildNodes)
392   Если (ChildNode->GetTag() == STR_Set)
394     Вызывает ProcessTagSetNode(ChildNode, BudgetMode.GetDefaultPlatform())
396   Иначе
396     Если (ChildNode->GetTag() == STR_Platform)
398       Вызывает ProcessPlatformNode(ChildNode, BudgetMode)
400     Иначе
402       Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls> in <%ls>.", *ChildNode->GetTag(), *STR_Budget)
406 Возвращает true
```

<a id="sym-974300"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessPlatformNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 411 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessPlatformNode(FXmlNode * PlatformNode,FMemTagBudgetMode & BudgetMode)
```

AST · строки 411–432

```
413 Объявляет — FString PlatformName = PlatformNode->GetAttribute(STR_Name);
414 Объявляет — const TCHAR* CachedPlatformName = StoreString(PlatformName);
416 Объявляет — FMemTagBudgetPlatform& BudgetPlatform = BudgetMode.GetOrAddPlatformOverride(CachedPlatformName);
418 Объявляет — const TArray<FXmlNode*>& ChildNodes = PlatformNode->GetChildrenNodes();
419 Перебор — for (FXmlNode* ChildNode : ChildNodes)
421   Если (ChildNode->GetTag() == STR_Set)
423     Вызывает ProcessTagSetNode(ChildNode, BudgetPlatform)
425   Иначе
427     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls> in <%ls>.", *ChildNode->GetTag(), *STR_Platform)
431 Возвращает true
```

<a id="sym-974301"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagSetNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 436 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagSetNode(FXmlNode * TagSetNode,FMemTagBudgetPlatform & BudgetPlatform)
```

AST с фрагментами · строки 436–493

```
438 Объявляет — FString TagSetName = TagSetNode->GetAttribute(STR_Name);
439 Объявляет — const TCHAR* CachedTagSetName = nullptr;
440 Если (!TagSetName.IsEmpty())
442   Если (!FCString::Stricmp(*TagSetName, TEXT("Asset")) || !FCString::Stricmp(*TagSetName, TEXT("Assets")))
445     Записывает в CachedTagSetName значение AssetCachedTagSetName
447   Иначе
448     Если (!FCString::Stricmp(*TagSetName, TEXT("AssetClass")) || !FCString::Stricmp(*TagSetName, TEXT("AssetClasses")))
451       Записывает в CachedTagSetName значение AssetClassCachedTagSetName
453     Иначе
454       Если (!FCString::Stricmp(*TagSetName, TEXT("System")) || !FCString::Stricmp(*TagSetName, TEXT("Systems")))
457         Записывает в CachedTagSetName значение SystemCachedTagSetName
459   Ветка препроцессора — #if 0
460     Операция — else { CachedTagSetName = StoreString(TagSetName)
463     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Unknown tag set \"%ls\".", *TagSetName)
464     Фрагмент с неоднозначным синтаксисом — }
467 Если (!CachedTagSetName)
469   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown tag set \"%ls\".", *TagSetName)
470   Возвращает false
473 Объявляет — FMemTagBudgetTagSet& BudgetTagSet = BudgetPlatform.GetOrAddTagSet(CachedTagSetName);
475 Объявляет — const TArray<FXmlNode*>& ChildNodes = TagSetNode->GetChildrenNodes();
476 Перебор — for (FXmlNode* ChildNode : ChildNodes)
478   Если (ChildNode->GetTag() == STR_Tracker)
480     Вызывает ProcessTrackerNode(ChildNode, BudgetTagSet)
482   Иначе
482     Если (ChildNode->GetTag() == STR_Grouping)
484       Вызывает ProcessGroupingNode(ChildNode, BudgetTagSet)
486     Иначе
488       Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls> in <%ls>.", *ChildNode->GetTag(), *STR_Set)
492 Возвращает true
```

<a id="sym-974302"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTrackerNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 497 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTrackerNode(FXmlNode * TrackerNode,FMemTagBudgetTagSet & BudgetTagSet)
```

AST с фрагментами · строки 497–541

```
499 Объявляет — FString TrackerName = TrackerNode->GetAttribute(STR_Name);
500 Объявляет — const TCHAR* CachedTrackerName = nullptr;
501 Если (!TrackerName.IsEmpty())
503   Если (!FCString::Stricmp(*TrackerName, DefaultCachedTrackerName))
505     Записывает в CachedTrackerName значение DefaultCachedTrackerName
507   Иначе
507     Если (!FCString::Stricmp(*TrackerName, PlatformCachedTrackerName))
509       Записывает в CachedTrackerName значение PlatformCachedTrackerName
511   Ветка препроцессора — #if 0
512     Операция — else { CachedTrackerName = StoreString(TrackerName)
515     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Unknown tracker \"%ls\" in tag set \"%ls\".", *TrackerName, BudgetTagSet.GetName())
516     Фрагмент с неоднозначным синтаксисом — }
519 Если (!CachedTrackerName)
521   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown tracker \"%ls\" in tag set \"%ls\".", *TrackerName, BudgetTagSet.GetName())
522   Возвращает false
525 Объявляет — FMemTagBudgetTracker& BudgetTracker = BudgetTagSet.GetOrAddTracker(CachedTrackerName);
527 Объявляет — const TArray<FXmlNode*>& ChildNodes = TrackerNode->GetChildrenNodes();
528 Перебор — for (FXmlNode* ChildNode : ChildNodes)
530   Если (ChildNode->GetTag() == STR_Tag)
532     Вызывает ProcessTagNode(ChildNode, BudgetTracker)
534   Иначе
536     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls> in <%ls>.", *ChildNode->GetTag(), *STR_Tracker)
540 Возвращает true
```

<a id="sym-974303"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 545 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagNode(FXmlNode * TagNode,FMemTagBudgetTracker & BudgetTracker)
```

AST · строки 545–574

```
547 Объявляет — FString TagName = TagNode->GetAttribute(STR_Name);
548 Если (TagName.IsEmpty())
550   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring budget value for empty tag.")
551   Возвращает false
553 Объявляет — const TCHAR* CachedTagName = StoreString(TagName);
554 Вызывает check(CachedTagName != nullptr)
559 Если (BudgetTracker.FindValue(CachedTagName) != nullptr)
561   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring budget value for tag \"%ls\" (defined multiple times).", *TagName)
562   Возвращает false
565 Объявляет — int64 Value;
566 Если (!ReadMemValue(TagNode, STR_TagMemMax, Value))
568   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Cannot parse value for tag \"%ls\".", *TagName)
569   Возвращает false
572 Вызывает BudgetTracker.AddValue(CachedTagName, Value)
573 Возвращает true
```

<a id="sym-974304"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupingNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 578 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupingNode(FXmlNode * TrackerNode,FMemTagBudgetTagSet & BudgetTagSet)
```

AST · строки 578–594

```
580 Объявляет — const TArray<FXmlNode*>& ChildNodes = TrackerNode->GetChildrenNodes();
581 Перебор — for (FXmlNode* ChildNode : ChildNodes)
583   Если (ChildNode->GetTag() == STR_Group)
585     Вызывает ProcessGroupNode(ChildNode, BudgetTagSet)
587   Иначе
589     Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unknown XML child node <%ls> in <%ls>.", *ChildNode->GetTag(), *STR_Grouping)
593 Возвращает true
```

<a id="sym-974305"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 598 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupNode(FXmlNode * GroupNode,FMemTagBudgetTagSet & BudgetTagSet)
```

AST · строки 598–634

```
600 Объявляет — FString GroupName = GroupNode->GetAttribute(STR_Name);
601 Если (GroupName.IsEmpty())
603   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Ignoring unnamed group.")
604   Возвращает false
606 Объявляет — const TCHAR* CachedGroupName = StoreString(GroupName);
607 Вызывает check(CachedGroupName != nullptr)
609 Объявляет — FString Include = GroupNode->GetAttribute(STR_Include);
610 Объявляет — FString Exclude = GroupNode->GetAttribute(STR_Exclude);
612 Объявляет — int64 Value;
613 Если (!ReadMemValue(GroupNode, STR_TagMemMax, Value))
615   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Cannot parse value for group \"%ls\".", *GroupName)
616   Возвращает false
619 Объявляет — FMemTagBudgetGrouping& Grouping = BudgetTagSet.GetOrCreateGrouping();
620 Объявляет — FMemTagBudgetGroup& Group = Grouping.GetOrAddGroup(CachedGroupName);
622 Если (!Include.IsEmpty())
624   Вызывает Group.SetInclude(Include)
627 Если (!Exclude.IsEmpty())
629   Вызывает Group.SetExclude(Exclude)
632 Вызывает Group.SetMemMax(Value)
633 Возвращает true
```

<a id="sym-974306"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ReadMemValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.cpp, строка 639 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS bool UE::Insights::MemoryProfiler::FMemTagBudget::ReadMemValue(FXmlNode * TagNode,const FString & Attribute,int64 & OutValue)
```

AST · строки 639–659

```
641 Объявляет — FString Value = TagNode->GetAttribute(Attribute);
643 Объявляет — TValueOrError<FNumericUnit<double>, FText> Result = FNumericUnit<double>::TryParseExpression(*Value, EUnit::Bytes, 0);
644 Если (!Result.IsValid())
646   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Failed to parse value. %ls", *(Result.GetError().ToString()))
647   Возвращает false
650 Объявляет — TOptional<FNumericUnit<double>> MemoryValueInBytes = Result.GetValue().ConvertTo(EUnit::Bytes);
651 Если (!MemoryValueInBytes.IsSet())
653   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "Failed to parse value.")
654   Возвращает false
657 Записывает в OutValue значение (int64)MemoryValueInBytes.GetValue().Value
658 Возвращает true
```

<a id="sym-974307"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::FMemTagBudgetGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 25 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetGroup::FMemTagBudgetGroup(const TCHAR * InCachedGroupName)
```

AST · строки 25–28

```
26 Инициализирует — : CachedGroupName(InCachedGroupName)
27 Пустое тело функции.
```

<a id="sym-974308"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::~FMemTagBudgetGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 30 · prototype

```
UE::Insights::MemoryProfiler::FMemTagBudgetGroup::~FMemTagBudgetGroup()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974309"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 32 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetName() const
```

AST · строки 32–32

```
32 Возвращает CachedGroupName
```

<a id="sym-974310"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 33 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetName(const TCHAR * InCachedGroupName)
```

Выполняет присваивание CachedGroupName из InCachedGroupName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в CachedGroupName значение InCachedGroupName
```

<a id="sym-974311"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetInclude

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 35 · function

```
const FString & UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetInclude() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Include
```

<a id="sym-974312"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetInclude

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 36 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetInclude(const FString & InInclude)
```

Выполняет присваивание Include из InInclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в Include значение InInclude
```

<a id="sym-974313"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetExclude

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 38 · function

```
const FString & UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetExclude() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Exclude
```

<a id="sym-974314"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetExclude

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 39 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetExclude(const FString & InExclude)
```

Выполняет присваивание Exclude из InExclude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в Exclude значение InExclude
```

<a id="sym-974315"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetMemMax

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 41 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagBudgetGroup::GetMemMax() const
```

AST · строки 41–41

```
41 Возвращает MemMax
```

<a id="sym-974316"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetMemMax

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 42 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroup::SetMemMax(int64 InMemMax)
```

Выполняет присваивание MemMax из InMemMax. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в MemMax значение InMemMax
```

<a id="sym-974317"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FMemTagBudgetGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 56 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FMemTagBudgetGrouping()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-974318"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::~FMemTagBudgetGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 59 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::~FMemTagBudgetGrouping()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Reset()
```

<a id="sym-974319"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 64 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974270)

<a id="sym-974320"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetNumGroups

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 66 · function

```
int32 UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetNumGroups() const
```

Возвращает результат Groups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает Groups.Num()
```

<a id="sym-974321"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::EnumerateGroups

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 67 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::EnumerateGroups(TFunctionRef<void (const TCHAR * InCachedGroupName,const FMemTagBudgetGroup & InGroup)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974271)

<a id="sym-974322"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FindGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 68 · prototype

```
const FMemTagBudgetGroup * UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::FindGroup(const TCHAR * InCachedGroupName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974272)

<a id="sym-974323"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetOrAddGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 69 · prototype

```
FMemTagBudgetGroup & UE::Insights::MemoryProfiler::FMemTagBudgetGrouping::GetOrAddGroup(const TCHAR * InCachedGroupName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974273)

<a id="sym-974324"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::FMemTagBudgetTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 82 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetTracker::FMemTagBudgetTracker(const TCHAR * InCachedTrackerName,FMemTagBudgetTagSet * InParentTagSet)
```

AST · строки 82–86

```
83 Инициализирует — : CachedTrackerName(InCachedTrackerName) , ParentTagSet(InParentTagSet)
85 Пустое тело функции.
```

<a id="sym-974325"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::~FMemTagBudgetTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 87 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetTracker::~FMemTagBudgetTracker()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Reset()
```

<a id="sym-974326"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 92 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTracker::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974274)

<a id="sym-974327"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 94 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetTracker::GetName() const
```

AST · строки 94–94

```
94 Возвращает CachedTrackerName
```

<a id="sym-974328"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::GetParentTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 95 · function

```
FMemTagBudgetTagSet * UE::Insights::MemoryProfiler::FMemTagBudgetTracker::GetParentTagSet() const
```

AST · строки 95–95

```
95 Возвращает ParentTagSet
```

<a id="sym-974329"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::FindValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 97 · function

```
const int64 * UE::Insights::MemoryProfiler::FMemTagBudgetTracker::FindValue(const TCHAR * InCachedTagName) const
```

Возвращает результат Values.Find с аргументами InCachedTagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Values.Find(InCachedTagName)
```

<a id="sym-974330"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTracker::AddValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 102 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTracker::AddValue(const TCHAR * InCachedTagName,int64 Value)
```

Передаёт управление Values.Add с аргументами InCachedTagName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Values.Add(InCachedTagName, Value)
```

<a id="sym-974331"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FMemTagBudgetTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 118 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FMemTagBudgetTagSet(const TCHAR * InCachedTagSetName)
```

AST · строки 118–121

```
119 Инициализирует — : CachedTagSetName(InCachedTagSetName)
120 Пустое тело функции.
```

<a id="sym-974332"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::~FMemTagBudgetTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 122 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::~FMemTagBudgetTagSet()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Reset()
```

<a id="sym-974333"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 127 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974275)

<a id="sym-974334"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 129 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetName() const
```

AST · строки 129–129

```
129 Возвращает CachedTagSetName
```

<a id="sym-974335"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::SetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 130 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::SetName(const TCHAR * InCachedTagSetName)
```

Выполняет присваивание CachedTagSetName из InCachedTagSetName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в CachedTagSetName значение InCachedTagSetName
```

<a id="sym-974336"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::EnumerateTrackers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 132 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::EnumerateTrackers(TFunctionRef<void (const TCHAR * InCachedTrackerName,const FMemTagBudgetTracker & InTracker)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974276)

<a id="sym-974337"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FindTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 133 · prototype

```
const FMemTagBudgetTracker * UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::FindTracker(const TCHAR * InCachedTrackerName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974277)

<a id="sym-974338"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrAddTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 134 · prototype

```
FMemTagBudgetTracker & UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrAddTracker(const TCHAR * InCachedTrackerName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974278)

<a id="sym-974339"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 136 · function

```
const FMemTagBudgetGrouping * UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetGrouping() const
```

AST · строки 136–136

```
136 Возвращает Grouping
```

<a id="sym-974340"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrCreateGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 137 · prototype

```
FMemTagBudgetGrouping & UE::Insights::MemoryProfiler::FMemTagBudgetTagSet::GetOrCreateGrouping()
```

[Разбор связанной реализации](symbols-0975.md#sym-974279)

<a id="sym-974341"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FMemTagBudgetPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 150 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FMemTagBudgetPlatform(const TCHAR * InCachedPlatformName)
```

AST · строки 150–153

```
151 Инициализирует — : CachedPlatformName(InCachedPlatformName)
152 Пустое тело функции.
```

<a id="sym-974342"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::~FMemTagBudgetPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 155 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::~FMemTagBudgetPlatform()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Reset()
```

<a id="sym-974343"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 160 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974280)

<a id="sym-974344"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 162 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetName() const
```

AST · строки 162–162

```
162 Возвращает CachedPlatformName
```

<a id="sym-974345"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::SetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 163 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::SetName(const TCHAR * InCachedPlatformName)
```

Выполняет присваивание CachedPlatformName из InCachedPlatformName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в CachedPlatformName значение InCachedPlatformName
```

<a id="sym-974346"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::EnumerateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 165 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::EnumerateTagSets(TFunctionRef<void (const TCHAR * InCachedTagSetName,const FMemTagBudgetTagSet & InTagSet)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974281)

<a id="sym-974347"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FindTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 166 · prototype

```
const FMemTagBudgetTagSet * UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::FindTagSet(const TCHAR * InCachedTagSetName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974282)

<a id="sym-974348"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetOrAddTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 167 · prototype

```
FMemTagBudgetTagSet & UE::Insights::MemoryProfiler::FMemTagBudgetPlatform::GetOrAddTagSet(const TCHAR * InCachedTagSetName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974283)

<a id="sym-974349"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::FMemTagBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 179 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetMode::FMemTagBudgetMode(const TCHAR * InCachedModeName)
```

AST · строки 179–183

```
180 Инициализирует — : CachedModeName(InCachedModeName) , DefaultPlatform(nullptr)
182 Пустое тело функции.
```

<a id="sym-974350"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::~FMemTagBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 185 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetMode::~FMemTagBudgetMode()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Reset()
```

<a id="sym-974351"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 190 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974284)

<a id="sym-974352"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 192 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetName() const
```

AST · строки 192–192

```
192 Возвращает CachedModeName
```

<a id="sym-974353"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::SetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 193 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::SetName(const TCHAR * InCachedModeName)
```

Выполняет присваивание CachedModeName из InCachedModeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в CachedModeName значение InCachedModeName
```

<a id="sym-974354"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatforms

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 195 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatforms(TFunctionRef<void (const TCHAR * InCachedPlatformName,const FMemTagBudgetPlatform & InPlatform)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974285)

<a id="sym-974355"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetDefaultPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 196 · function

```
const FMemTagBudgetPlatform & UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetDefaultPlatform() const
```

Границы Ctags · строки 196–196

```
196 Возвращает DefaultPlatform
```

<a id="sym-974356"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatformOverrides

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 197 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetMode::EnumeratePlatformOverrides(TFunctionRef<void (const TCHAR * InCachedPlatformName,const FMemTagBudgetPlatform & InPlatform)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974286)

<a id="sym-974357"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::FindPlatformOverride

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 198 · prototype

```
const FMemTagBudgetPlatform * UE::Insights::MemoryProfiler::FMemTagBudgetMode::FindPlatformOverride(const TCHAR * InCachedPlatformName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974287)

<a id="sym-974358"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetDefaultPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 199 · function

```
FMemTagBudgetPlatform & UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetDefaultPlatform()
```

Границы Ctags · строки 199–199

```
199 Возвращает DefaultPlatform
```

<a id="sym-974359"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetOrAddPlatformOverride

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 200 · prototype

```
FMemTagBudgetPlatform & UE::Insights::MemoryProfiler::FMemTagBudgetMode::GetOrAddPlatformOverride(const TCHAR * InCachedPlatformName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974288)

<a id="sym-974360"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FMemTagBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 212 · function

```
UE::Insights::MemoryProfiler::FMemTagBudget::FMemTagBudget(TraceServices::IStringStore * InStringStore)
```

AST · строки 212–215

```
213 Инициализирует — : StringStore(InStringStore)
214 Пустое тело функции.
```

<a id="sym-974361"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::~FMemTagBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 217 · function

```
UE::Insights::MemoryProfiler::FMemTagBudget::~FMemTagBudget()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Reset()
```

<a id="sym-974362"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 222 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudget::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974289)

<a id="sym-974363"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 224 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudget::FindString(const FStringView & InString) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974290)

<a id="sym-974364"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::StoreString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 225 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudget::StoreString(const FStringView & InString)
```

[Разбор связанной реализации](symbols-0975.md#sym-974291)

<a id="sym-974365"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::EnumerateModes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 227 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudget::EnumerateModes(TFunctionRef<void (const TCHAR * InCachedModeName,const FMemTagBudgetMode & InMode)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974292)

<a id="sym-974366"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 228 · prototype

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::FMemTagBudget::FindMode(const TCHAR * InCachedModeName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974293)

<a id="sym-974367"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 229 · prototype

```
FMemTagBudgetMode & UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode(const TCHAR * InCachedModeName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974294)

<a id="sym-974368"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::FindMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 231 · prototype

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::FMemTagBudget::FindMode(const FString & InModeName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974295)

<a id="sym-974369"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 232 · prototype

```
FMemTagBudgetMode & UE::Insights::MemoryProfiler::FMemTagBudget::GetOrAddMode(const FString & InModeName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974296)

<a id="sym-974370"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 234 · function

```
const FString & UE::Insights::MemoryProfiler::FMemTagBudget::GetName() const
```

Границы Ctags · строки 234–234

```
234 Возвращает Name
```

<a id="sym-974371"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::SetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 235 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudget::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–235

```
235 Записывает в Name значение InName
```

<a id="sym-974372"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::GetFilePath

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 237 · function

```
const FString & UE::Insights::MemoryProfiler::FMemTagBudget::GetFilePath() const
```

Границы Ctags · строки 237–237

```
237 Возвращает FilePath
```

<a id="sym-974373"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::LoadFromFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 238 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::LoadFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0975.md#sym-974297)

<a id="sym-974374"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ReLoadFromFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 239 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ReLoadFromFile()
```

[Разбор связанной реализации](symbols-0975.md#sym-974298)

<a id="sym-974375"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessBudgetNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 242 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessBudgetNode(FXmlNode * BudgetNode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974299)

<a id="sym-974376"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessPlatformNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 243 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessPlatformNode(FXmlNode * PlatformNode,FMemTagBudgetMode & BudgetMode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974300)

<a id="sym-974377"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagSetNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 244 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagSetNode(FXmlNode * TagSetNode,FMemTagBudgetPlatform & BudgetPlatform)
```

[Разбор связанной реализации](symbols-0975.md#sym-974301)

<a id="sym-974378"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTrackerNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 245 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTrackerNode(FXmlNode * TrackerNode,FMemTagBudgetTagSet & BudgetTagSet)
```

[Разбор связанной реализации](symbols-0975.md#sym-974302)

<a id="sym-974379"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 246 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessTagNode(FXmlNode * TagNode,FMemTagBudgetTracker & BudgetTracker)
```

[Разбор связанной реализации](symbols-0975.md#sym-974303)

<a id="sym-974380"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupingNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 247 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupingNode(FXmlNode * TrackerNode,FMemTagBudgetTagSet & BudgetTagSet)
```

[Разбор связанной реализации](symbols-0975.md#sym-974304)

<a id="sym-974381"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 248 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ProcessGroupNode(FXmlNode * GroupNode,FMemTagBudgetTagSet & BudgetTagSet)
```

[Разбор связанной реализации](symbols-0975.md#sym-974305)

<a id="sym-974382"></a>

## UE::Insights::MemoryProfiler::FMemTagBudget::ReadMemValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudget.h, строка 249 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagBudget::ReadMemValue(FXmlNode * TagNode,const FString & Attribute,int64 & OutValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-974383"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 25 · function

```
FMemTagBudgetNodeGrouping UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FMemTagBudgetGroupNode)
```

Границы Ctags · строки 25–40

```
39 Вызывает SetColor(FLinearColor(0.75f, 0.5f, 1.0f, 1.0f))
```

<a id="sym-974384"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 44 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 44–176

```
50 Вызывает ParentGroup.ClearChildren()
52 Операция — class FGroupRule { public: FGroupRule(const TCHAR* InCachedGroupName, int64 InSizeBudget, const FString& InInclude, const FString& InExclude) : CachedGroupName(InCachedGroupName) , SizeBudget(InSizeBudget) , Include(InInclude) , Exclude(InExclude) , bHasExclude(!InExclude.IsEmpty()) { } const TCHAR* GetGroupName() const { return CachedGroupName; } int64 GetSizeBudget() const { return SizeBudget; } void SetSizeBudget(int64 InSizeBudget) { SizeBudget = InSizeBudget; } bool Match(const FMemoryTag& MemTag) { FRegexMatcher IncludeMatcher(Include, MemTag.GetStatFullName()); if (IncludeMatcher.FindNext()) { FRegexMatcher ExcludeMatcher(Exclude, MemTag.GetStatFullName()); if (!bHasExclude || !ExcludeMatcher.FindNext()) { return true; } } return false; } private: const TCHAR* CachedGroupName = nullptr; int64 SizeBudget = 0; FRegexPattern Include; FRegexPattern Exclude; bool bHasExclude = false; }
90 Объявляет — TArray<FGroupRule> GroupRules;
92 Объявляет — const FMemTagBudgetGrouping* BudgetGrouping = nullptr;
93 Объявляет — const FMemTagBudgetGrouping* BudgetGroupingOverride = nullptr;
94 Объявляет — auto MemTagTreeViewPtr = MemTagTreeView.Pin();
95 Если (MemTagTreeViewPtr.IsValid())
97   Вызывает MemTagTreeViewPtr->GetBudgetGrouping(BudgetGrouping, BudgetGroupingOverride)
99 Если (BudgetGrouping)
101   Вызывает GroupRules.Reserve(BudgetGrouping->GetNumGroups())
102   Вызывает BudgetGrouping->EnumerateGroups([&GroupRules](const TCHAR* InCachedGroupName, const FMemTagBudgetGroup& InGroup) { GroupRules.Emplace(InCachedGroupName, InGroup.GetMemMax(), InGroup.GetInclude(), InGroup.GetExclude()); })
106   Если (BudgetGroupingOverride)
108     Вызывает BudgetGroupingOverride->EnumerateGroups([&GroupRules](const TCHAR* InCachedGroupName, const FMemTagBudgetGroup& InGroup) { FGroupRule* GroupRule = GroupRules.FindByPredicate([InCachedGroupName](const FGroupRule& Rule) { return Rule.GetGroupName() == InCachedGroupName; }); if (GroupRule) { GroupRule->SetSizeBudget(InGroup.GetMemMax()); } })
119 Объявляет — TMap<const void*, TSharedPtr<FMemTagBudgetGroupNode>> Groups;
120 Объявляет — TSharedPtr<FTableTreeNode> UngroupedTagsGroupNode;
122 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
124   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
126     Завершает вызов без значения
129   Если (NodePtr->IsGroup())
131     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
132     Переходит к следующей итерации — continue;
135   Если (NodePtr->Is<FMemTagNode>())
137     Объявляет — FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
138     Вызывает check(MemTagNode.GetMemTag() != nullptr)
139     Объявляет — FMemoryTag& MemTag = *MemTagNode.GetMemTag();
141     Объявляет — const TCHAR* CachedGroupName = nullptr;
142     Объявляет — int64 SizeBudget = 0;
143     Перебор — for (FGroupRule& Rule : GroupRules)
145       Если (Rule.Match(MemTag))
147         Записывает в CachedGroupName значение Rule.GetGroupName()
148         Записывает в SizeBudget значение Rule.GetSizeBudget()
149         Выходит из ближайшего цикла или switch — break;
152     Если (CachedGroupName)
154       Объявляет — TSharedPtr<FMemTagBudgetGroupNode> GroupNode = Groups.FindRef(CachedGroupName);
155       Если (!GroupNode)
157         Объявляет — FName GroupName(CachedGroupName);
158         Записывает в GroupNode значение MakeShared<FMemTagBudgetGroupNode>(GroupName, InParentTable, CachedGroupName)
159         Вызывает GroupNode->SetSizeBudget(SizeBudget)
160         Вызывает ParentGroup.AddChildAndSetParent(GroupNode)
161         Вызывает Groups.Add(CachedGroupName, GroupNode)
163       Вызывает GroupNode->AddChildAndSetParent(NodePtr)
164       Переходит к следующей итерации — continue;
168   Если (!UngroupedTagsGroupNode)
170     Объявляет — static FName UngroupedTagsGroupName("Ungrouped");
171     Записывает в UngroupedTagsGroupNode значение MakeShared<FTableTreeNode>(UngroupedTagsGroupName, InParentTable)
172     Вызывает ParentGroup.AddChildAndSetParent(UngroupedTagsGroupNode)
174   Вызывает UngroupedTagsGroupNode->AddChildAndSetParent(NodePtr)
```

<a id="sym-974385"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::FGroupRule

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 55 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::FGroupRule(const TCHAR * InCachedGroupName,int64 InSizeBudget,const FString & InInclude,const FString & InExclude)
```

AST · строки 55–62

```
56 Инициализирует — : CachedGroupName(InCachedGroupName) , SizeBudget(InSizeBudget) , Include(InInclude) , Exclude(InExclude) , bHasExclude(!InExclude.IsEmpty())
61 Пустое тело функции.
```

<a id="sym-974386"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::GetGroupName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 64 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::GetGroupName() const
```

AST · строки 64–64

```
64 Возвращает CachedGroupName
```

<a id="sym-974387"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::GetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 65 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::GetSizeBudget() const
```

AST · строки 65–65

```
65 Возвращает SizeBudget
```

<a id="sym-974388"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::SetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 66 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::SetSizeBudget(int64 InSizeBudget)
```

Выполняет присваивание SizeBudget из InSizeBudget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в SizeBudget значение InSizeBudget
```

<a id="sym-974389"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::Match

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 68 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::FGroupRule::Match(const FMemoryTag & MemTag)
```

AST · строки 68–80

```
70 Объявляет — FRegexMatcher IncludeMatcher(Include, MemTag.GetStatFullName());
71 Если (IncludeMatcher.FindNext())
73   Объявляет — FRegexMatcher ExcludeMatcher(Exclude, MemTag.GetStatFullName());
74   Если (!bHasExclude || !ExcludeMatcher.FindNext())
76     Возвращает true
79 Возвращает false
```

<a id="sym-974390"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 103 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0102(const TCHAR* InCachedGroupName, const FMemTagBudgetGroup& InGroup)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&GroupRules]
104 Вызывает GroupRules.Emplace(InCachedGroupName, InGroup.GetMemMax(), InGroup.GetInclude(), InGroup.GetExclude())
```

<a id="sym-974391"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 109 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0202(const TCHAR* InCachedGroupName, const FMemTagBudgetGroup& InGroup)
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — [&GroupRules]
110 Объявляет — FGroupRule* GroupRule = GroupRules.FindByPredicate([InCachedGroupName](const FGroupRule& Rule) { return Rule.GetGroupName() == InCachedGroupName; });
111 Если (GroupRule)
113   Вызывает GroupRule->SetSizeBudget(InGroup.GetMemMax())
```

<a id="sym-974392"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0202::__anond122ff4e0302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.cpp, строка 110 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes::__anond122ff4e0202::__anond122ff4e0302(const FGroupRule& Rule)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [InCachedGroupName]
110 Возвращает Rule.GetGroupName() == InCachedGroupName
```

<a id="sym-974393"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 20 · prototype

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::INSIGHTS_DECLARE_RTTI(FMemTagBudgetNodeGrouping,FTreeNodeGrouping)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-974394"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::FMemTagBudgetNodeGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::FMemTagBudgetNodeGrouping(TSharedPtr<SMemTagTreeView> InMemTagTreeView)
```

Реализация для этой записи пока не установлена.

<a id="sym-974395"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 25 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagBudgetNodeGrouping::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974384)

<a id="sym-974396"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::FMemTagBudgetGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 39 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::FMemTagBudgetGroupNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,const TCHAR * InCachedBudgetGroupName,bool IsGroup)
```

AST · строки 39–43

```
40 Инициализирует — : FTableTreeNode(InName, InParentTable, InRowIndex, IsGroup) , CachedBudgetGroupName(InCachedBudgetGroupName)
42 Пустое тело функции.
```

<a id="sym-974397"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::FMemTagBudgetGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 46 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::FMemTagBudgetGroupNode(const FName InName,TWeakPtr<FTable> InParentTable,const TCHAR * InCachedBudgetGroupName)
```

AST · строки 46–50

```
47 Инициализирует — : FTableTreeNode(InName, InParentTable) , CachedBudgetGroupName(InCachedBudgetGroupName)
49 Пустое тело функции.
```

<a id="sym-974398"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::~FMemTagBudgetGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 52 · prototype

```
UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::~FMemTagBudgetGroupNode()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974399"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 54 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.5f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FLinearColor(0.75f, 0.5f, 1.0f, 1.0f)
```

<a id="sym-974400"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 59 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.5f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FLinearColor(0.75f, 0.5f, 1.0f, 1.0f)
```

<a id="sym-974401"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetBudgetGroupName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 64 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetBudgetGroupName() const
```

AST · строки 64–67

```
66 Возвращает CachedBudgetGroupName
```

<a id="sym-974402"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::HasSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 69 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::HasSizeBudget() const
```

Результат определяет оператор != для левого операнда SizeBudget и правого операнда 0.

AST · строки 69–72

```
71 Возвращает SizeBudget != 0
```

<a id="sym-974403"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::ResetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 74 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::ResetSizeBudget()
```

Выполняет присваивание SizeBudget из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в SizeBudget значение 0
```

<a id="sym-974404"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 79 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::GetSizeBudget() const
```

AST · строки 79–82

```
81 Возвращает SizeBudget
```

<a id="sym-974405"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::SetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagBudgetGrouping.h, строка 84 · function

```
void UE::Insights::MemoryProfiler::FMemTagBudgetGroupNode::SetSizeBudget(int64 InValue)
```

Выполняет присваивание SizeBudget из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в SizeBudget значение InValue
```

<a id="sym-974406"></a>

## UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 17 · function

```
FMemTagNode UE::Insights::MemoryProfiler::INSIGHTS_IMPLEMENT_RTTI(FSystemMemTagNode)
```

Границы Ctags · строки 17–31

```
25 Если (MemTag)
27   Возвращает FText::FromString(MemTag->GetStatFullName())
30 Возвращает FText::GetEmpty()
```

<a id="sym-974407"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 35 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTagName() const
```

AST · строки 35–43

```
37 Если (MemTag)
39   Возвращает *MemTag->GetStatFullName()
42 Возвращает nullptr
```

<a id="sym-974408"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 47 · function

```
FText UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerText() const
```

AST · строки 47–61

```
49 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
50 Если (SharedState)
52   Объявляет — FMemoryTrackerId TrackerId = GetMemTrackerId();
53   Объявляет — const FMemoryTracker* Tracker = SharedState->GetTrackerById(TrackerId);
54   Если (Tracker)
56     Возвращает FText::FromString(Tracker->GetName())
60 Возвращает FText::GetEmpty()
```

<a id="sym-974409"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 65 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerName() const
```

AST · строки 65–79

```
67 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
68 Если (SharedState)
70   Объявляет — FMemoryTrackerId TrackerId = GetMemTrackerId();
71   Объявляет — const FMemoryTracker* Tracker = SharedState->GetTrackerById(TrackerId);
72   Если (Tracker)
74     Возвращает *Tracker->GetName()
78 Возвращает nullptr
```

<a id="sym-974410"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 83 · function

```
FText UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetText() const
```

AST · строки 83–97

```
85 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
86 Если (SharedState)
88   Объявляет — FMemoryTagSetId TagSetId = GetMemTagSetId();
89   Объявляет — const FMemoryTagSet* TagSet = SharedState->GetTagSetById(TagSetId);
90   Если (TagSet)
92     Возвращает FText::FromString(TagSet->GetName())
96 Возвращает FText::GetEmpty()
```

<a id="sym-974411"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 101 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetName() const
```

AST · строки 101–115

```
103 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
104 Если (SharedState)
106   Объявляет — FMemoryTagSetId TagSetId = GetMemTagSetId();
107   Объявляет — const FMemoryTagSet* TagSet = SharedState->GetTagSetById(TagSetId);
108   Если (TagSet)
110     Возвращает *TagSet->GetName()
114 Возвращает nullptr
```

<a id="sym-974412"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 119 · function

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetDisplayName() const
```

Возвращает результат GetTagText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает GetTagText()
```

<a id="sym-974413"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 126 · function

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetExtraDisplayName() const
```

AST · строки 126–137

```
128 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
129 Если (SharedState)
131   Если (MemTag && MemTag->GetTrackerId() != SharedState->GetDefaultTrackerId())
133     Возвращает FText::Format(LOCTEXT("MemTagNodeExtraDisplayNameFmt", "({0})"), GetTrackerText())
136 Возвращает FText::GetEmpty()
```

<a id="sym-974414"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 141 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNode::HasExtraDisplayName() const
```

AST · строки 141–152

```
143 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
144 Если (SharedState)
146   Если (MemTag && MemTag->GetTrackerId() != SharedState->GetDefaultTrackerId())
148     Возвращает true
151 Возвращает false
```

<a id="sym-974415"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 156 · function

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FText::GetEmpty()
```

<a id="sym-974416"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 163 · function

```
const FSlateBrush * UE::Insights::MemoryProfiler::FMemTagNode::GetIcon() const
```

AST · строки 163–173

```
165 Если (MemTag && MemTag->IsAddedToGraph())
167   Возвращает FInsightsStyle::GetBrush("Icons.HasGraph.TreeItem")
169 Иначе
171   Возвращает FInsightsStyle::GetBrush("Icons.MemTag.TreeItem")
```

<a id="sym-974417"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 177 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagNode::GetIconColor() const
```

AST · строки 177–187

```
179 Если (MemTag && MemTag->IsAddedToGraph())
181   Возвращает MemTag->GetColor()
183 Иначе
185   Возвращает GetDefaultColor(IsGroup())
```

<a id="sym-974418"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 191 · function

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagNode::GetColor() const
```

AST · строки 191–194

```
193 Возвращает GetDefaultColor(IsGroup())
```

<a id="sym-974419"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 198 · function

```
void UE::Insights::MemoryProfiler::FMemTagNode::ResetAggregatedStats()
```

AST · строки 198–201

```
200 Вызывает FMemory::Memzero<FMemTagStats>(Stats)
```

<a id="sym-974420"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 205 · function

```
const FSlateBrush * UE::Insights::MemoryProfiler::FSystemMemTagNode::GetIcon() const
```

AST · строки 205–215

```
207 Если (GetMemTag() && GetMemTag()->IsAddedToGraph())
209   Возвращает FInsightsStyle::GetBrush("Icons.HasGraph.TreeItem")
211 Иначе
213   Возвращает FInsightsStyle::GetBrush("Icons.SystemMemTag.TreeItem")
```

<a id="sym-974421"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 219 · function

```
const FSlateBrush * UE::Insights::MemoryProfiler::FAssetMemTagNode::GetIcon() const
```

AST · строки 219–229

```
221 Если (GetMemTag() && GetMemTag()->IsAddedToGraph())
223   Возвращает FInsightsStyle::GetBrush("Icons.HasGraph.TreeItem")
225 Иначе
227   Возвращает FInsightsStyle::GetBrush("Icons.AssetMemTag.TreeItem")
```

<a id="sym-974422"></a>

## UE::Insights::MemoryProfiler::FClassMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.cpp, строка 233 · function

```
const FSlateBrush * UE::Insights::MemoryProfiler::FClassMemTagNode::GetIcon() const
```

AST · строки 233–243

```
235 Если (GetMemTag() && GetMemTag()->IsAddedToGraph())
237   Возвращает FInsightsStyle::GetBrush("Icons.HasGraph.TreeItem")
239 Иначе
241   Возвращает FInsightsStyle::GetBrush("Icons.ClassMemTag.TreeItem")
```

<a id="sym-974423"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::FMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 59 · function

```
UE::Insights::MemoryProfiler::FMemTagNode::FMemTagNode(TWeakPtr<FMemTagTable> InParentTable,FMemoryTag & InMemTag)
```

AST · строки 59–63

```
60 Инициализирует — : FTableTreeNode(FName("tag", InMemTag.GetIndex() + 1), InParentTable, InMemTag.GetIndex()) , MemTag(&InMemTag)
62 Пустое тело функции.
```

<a id="sym-974424"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::FMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 66 · function

```
UE::Insights::MemoryProfiler::FMemTagNode::FMemTagNode(TWeakPtr<FMemTagTable> InParentTable,const FName InGroupName)
```

AST · строки 66–70

```
67 Инициализирует — : FTableTreeNode(InGroupName, InParentTable) , MemTag(nullptr)
69 Пустое тело функции.
```

<a id="sym-974425"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::IsValidMemTag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 72 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNode::IsValidMemTag() const
```

Результат определяет оператор != для левого операнда MemTag и правого операнда nullptr.

AST · строки 72–72

```
72 Возвращает MemTag != nullptr
```

<a id="sym-974426"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetMemTag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 73 · function

```
FMemoryTag * UE::Insights::MemoryProfiler::FMemTagNode::GetMemTag() const
```

AST · строки 73–73

```
73 Возвращает MemTag
```

<a id="sym-974427"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetMemTagId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 75 · function

```
FMemoryTagId UE::Insights::MemoryProfiler::FMemTagNode::GetMemTagId() const
```

AST · строки 75–75

```
75 Возвращает MemTag ? MemTag->GetId() : FMemoryTag::InvalidTagId
```

<a id="sym-974428"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 76 · prototype

```
FText UE::Insights::MemoryProfiler::FMemTagNode::GetTagText() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-0975.md#sym-974412)

<a id="sym-974429"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 77 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTagName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974407)

<a id="sym-974430"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetMemTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 79 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemTagNode::GetMemTrackerId() const
```

AST · строки 79–79

```
79 Возвращает MemTag ? MemTag->GetTrackerId() : FMemoryTracker::InvalidTrackerId
```

<a id="sym-974431"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 80 · prototype

```
FText UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974408)

<a id="sym-974432"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 81 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTrackerName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974409)

<a id="sym-974433"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetMemTagSetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 83 · function

```
FMemoryTagSetId UE::Insights::MemoryProfiler::FMemTagNode::GetMemTagSetId() const
```

AST · строки 83–83

```
83 Возвращает MemTag ? MemTag->GetTagSetId() : FMemoryTagSet::InvalidTagSetId
```

<a id="sym-974434"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 84 · prototype

```
FText UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974410)

<a id="sym-974435"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 85 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::FMemTagNode::GetTagSetName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974411)

<a id="sym-974436"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 87 · prototype

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974412)

<a id="sym-974437"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 88 · prototype

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974413)

<a id="sym-974438"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 89 · prototype

```
bool UE::Insights::MemoryProfiler::FMemTagNode::HasExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974414)

<a id="sym-974439"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 90 · prototype

```
const FText UE::Insights::MemoryProfiler::FMemTagNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974415)

<a id="sym-974440"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::IsAddedToGraph

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 92 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNode::IsAddedToGraph() const
```

AST · строки 92–92

```
92 Возвращает MemTag && MemTag->IsAddedToGraph()
```

<a id="sym-974441"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 94 · prototype

```
const FSlateBrush * UE::Insights::MemoryProfiler::FMemTagNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974416)

<a id="sym-974442"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 95 · prototype

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974417)

<a id="sym-974443"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 96 · prototype

```
FLinearColor UE::Insights::MemoryProfiler::FMemTagNode::GetColor() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974418)

<a id="sym-974444"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 98 · function

```
const FMemTagStats & UE::Insights::MemoryProfiler::FMemTagNode::GetStats() const
```

Границы Ctags · строки 98–98

```
98 Возвращает Stats
```

<a id="sym-974445"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 99 · function

```
FMemTagStats & UE::Insights::MemoryProfiler::FMemTagNode::GetStats()
```

Границы Ctags · строки 99–99

```
99 Возвращает Stats
```

<a id="sym-974446"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 101 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeA() const
```

AST · строки 101–101

```
101 Возвращает Stats.SizeA
```

<a id="sym-974447"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 102 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeB() const
```

AST · строки 102–102

```
102 Возвращает Stats.SizeB
```

<a id="sym-974448"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeDiff

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 103 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeDiff() const
```

AST · строки 103–103

```
103 Возвращает Stats.SizeB - Stats.SizeA
```

<a id="sym-974449"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 104 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeBudget() const
```

AST · строки 104–104

```
104 Возвращает Stats.SizeBudget
```

<a id="sym-974450"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSampleCount

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 105 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSampleCount() const
```

AST · строки 105–105

```
105 Возвращает Stats.SampleCount
```

<a id="sym-974451"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeMin

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 106 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeMin() const
```

AST · строки 106–106

```
106 Возвращает Stats.SizeMin
```

<a id="sym-974452"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeMax

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 107 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeMax() const
```

AST · строки 107–107

```
107 Возвращает Stats.SizeMax
```

<a id="sym-974453"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::GetSizeAverage

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 108 · function

```
int64 UE::Insights::MemoryProfiler::FMemTagNode::GetSizeAverage() const
```

AST · строки 108–108

```
108 Возвращает Stats.SizeAverage
```

<a id="sym-974454"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::HasSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 110 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNode::HasSizeBudget() const
```

Результат определяет оператор != для левого операнда Stats.SizeBudget и правого операнда 0.

AST · строки 110–110

```
110 Возвращает Stats.SizeBudget != 0
```

<a id="sym-974455"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::ResetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 111 · function

```
void UE::Insights::MemoryProfiler::FMemTagNode::ResetSizeBudget()
```

Выполняет присваивание Stats.SizeBudget из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в Stats.SizeBudget значение 0
```

<a id="sym-974456"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::SetSizeBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 112 · function

```
void UE::Insights::MemoryProfiler::FMemTagNode::SetSizeBudget(int64 InSizeBudget)
```

Выполняет присваивание Stats.SizeBudget из InSizeBudget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в Stats.SizeBudget значение InSizeBudget
```

<a id="sym-974457"></a>

## UE::Insights::MemoryProfiler::FMemTagNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 113 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagNode::ResetAggregatedStats()
```

[Разбор связанной реализации](symbols-0975.md#sym-974419)

<a id="sym-974458"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::FSystemMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 128 · function

```
UE::Insights::MemoryProfiler::FSystemMemTagNode::FSystemMemTagNode(TWeakPtr<FMemTagTable> InParentTable,FMemoryTag & InMemTag)
```

AST · строки 128–131

```
129 Инициализирует — : FMemTagNode(InParentTable, InMemTag)
130 Пустое тело функции.
```

<a id="sym-974459"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 133 · prototype

```
const FSlateBrush * UE::Insights::MemoryProfiler::FSystemMemTagNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974420)

<a id="sym-974460"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::GetParentTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 135 · function

```
TSharedPtr<FMemTagNode> UE::Insights::MemoryProfiler::FSystemMemTagNode::GetParentTagNode() const
```

AST · строки 135–135

```
135 Возвращает ParentTagNode
```

<a id="sym-974461"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::GetParentMemTag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 136 · function

```
FMemoryTag * UE::Insights::MemoryProfiler::FSystemMemTagNode::GetParentMemTag() const
```

AST · строки 136–136

```
136 Возвращает ParentTagNode.IsValid() ? ParentTagNode->GetMemTag() : nullptr
```

<a id="sym-974462"></a>

## UE::Insights::MemoryProfiler::FSystemMemTagNode::SetParentTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 137 · function

```
void UE::Insights::MemoryProfiler::FSystemMemTagNode::SetParentTagNode(TSharedPtr<FMemTagNode> NodePtr)
```

Выполняет присваивание ParentTagNode из NodePtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в ParentTagNode значение NodePtr
```

<a id="sym-974463"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::FAssetMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 151 · function

```
UE::Insights::MemoryProfiler::FAssetMemTagNode::FAssetMemTagNode(TWeakPtr<FMemTagTable> InParentTable,FMemoryTag & InMemTag)
```

AST · строки 151–154

```
152 Инициализирует — : FMemTagNode(InParentTable, InMemTag)
153 Пустое тело функции.
```

<a id="sym-974464"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 156 · prototype

```
const FSlateBrush * UE::Insights::MemoryProfiler::FAssetMemTagNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974421)

<a id="sym-974465"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::GetObjectSerial

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 158 · function

```
int32 UE::Insights::MemoryProfiler::FAssetMemTagNode::GetObjectSerial() const
```

AST · строки 158–158

```
158 Возвращает ObjectSerial
```

<a id="sym-974466"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::SetObjectSerial

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 159 · function

```
void UE::Insights::MemoryProfiler::FAssetMemTagNode::SetObjectSerial(int32 InObjectSerial)
```

Выполняет присваивание ObjectSerial из InObjectSerial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в ObjectSerial значение InObjectSerial
```

<a id="sym-974467"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::GetInclusiveSizeA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 161 · function

```
int64 UE::Insights::MemoryProfiler::FAssetMemTagNode::GetInclusiveSizeA() const
```

AST · строки 161–161

```
161 Возвращает InclusiveSizeA
```

<a id="sym-974468"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::SetInclusiveSizeA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 162 · function

```
void UE::Insights::MemoryProfiler::FAssetMemTagNode::SetInclusiveSizeA(int64 Size)
```

Выполняет присваивание InclusiveSizeA из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в InclusiveSizeA значение Size
```

<a id="sym-974469"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::GetInclusiveSizeB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 164 · function

```
int64 UE::Insights::MemoryProfiler::FAssetMemTagNode::GetInclusiveSizeB() const
```

AST · строки 164–164

```
164 Возвращает InclusiveSizeB
```

<a id="sym-974470"></a>

## UE::Insights::MemoryProfiler::FAssetMemTagNode::SetInclusiveSizeB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 165 · function

```
void UE::Insights::MemoryProfiler::FAssetMemTagNode::SetInclusiveSizeB(int64 Size)
```

Выполняет присваивание InclusiveSizeB из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в InclusiveSizeB значение Size
```

<a id="sym-974471"></a>

## UE::Insights::MemoryProfiler::FClassMemTagNode::FClassMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 181 · function

```
UE::Insights::MemoryProfiler::FClassMemTagNode::FClassMemTagNode(TWeakPtr<FMemTagTable> InParentTable,FMemoryTag & InMemTag)
```

AST · строки 181–184

```
182 Инициализирует — : FMemTagNode(InParentTable, InMemTag)
183 Пустое тело функции.
```

<a id="sym-974472"></a>

## UE::Insights::MemoryProfiler::FClassMemTagNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 186 · prototype

```
const FSlateBrush * UE::Insights::MemoryProfiler::FClassMemTagNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974422)

<a id="sym-974473"></a>

## UE::Insights::MemoryProfiler::FClassMemTagNode::SetClassSerial

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 188 · function

```
void UE::Insights::MemoryProfiler::FClassMemTagNode::SetClassSerial(int32 InClassSerial)
```

Выполняет присваивание ClassSerial из InClassSerial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–188

```
188 Записывает в ClassSerial значение InClassSerial
```

<a id="sym-974474"></a>

## UE::Insights::MemoryProfiler::FClassMemTagNode::GetClassSerial

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNode.h, строка 189 · function

```
int32 UE::Insights::MemoryProfiler::FClassMemTagNode::GetClassSerial() const
```

AST · строки 189–189

```
189 Возвращает ClassSerial
```

<a id="sym-974475"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::FMemTagNodeSortingByTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.cpp, строка 37 · function

```
UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::FMemTagNodeSortingByTracker(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 37–45

```
38 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTracker")), LOCTEXT("Sorting_ByTracker_Name", "By Tracker"), LOCTEXT("Sorting_ByTracker_Title", "Sort By Tracker"), LOCTEXT("Sorting_ByTracker_Desc", "Sort by memory tracker."), InColumnRef)
44 Пустое тело функции.
```

<a id="sym-974476"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.cpp, строка 49 · function

```
void UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 49–97

```
51 Если (SortMode == ESortMode::Ascending)
53   Вызывает NodesToSort.Sort([this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B); INSIGHTS_ENSURE(A.IsValid() && A->Is<FMemTagNode>()); const TSharedPtr<FMemTagNode> MemTagNodeA = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(A); INSIGHTS_ENSURE(B.IsValid() && B->Is<FMemTagNode>()); const TSharedPtr<FMemTagNode> MemTagNodeB = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(B); if (MemTagNodeA->GetMemTrackerId() == MemTagNodeB->GetMemTrackerId()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by trackers (ascending). return int32(MemTagNodeA->GetMemTrackerId()) < int32(MemTagNodeB->GetMemTrackerId()); } })
74 Иначе
76   Вызывает NodesToSort.Sort([this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B); INSIGHTS_ENSURE(A.IsValid() && A->Is<FMemTagNode>()); const TSharedPtr<FMemTagNode> MemTagNodeA = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(A); INSIGHTS_ENSURE(B.IsValid() && B->Is<FMemTagNode>()); const TSharedPtr<FMemTagNode> MemTagNodeB = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(B); if (MemTagNodeA->GetMemTrackerId() == MemTagNodeB->GetMemTrackerId()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by trackers (descending). return int32(MemTagNodeB->GetMemTrackerId()) < int32(MemTagNodeA->GetMemTrackerId()); } })
```

<a id="sym-974477"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort::__anonc1c334520102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.cpp, строка 54 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort::__anonc1c334520102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 54–72

```
53 Захват лямбды — [this]
55 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A, B)
57 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FMemTagNode>())
58 Объявляет — const TSharedPtr<FMemTagNode> MemTagNodeA = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(A);
60 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FMemTagNode>())
61 Объявляет — const TSharedPtr<FMemTagNode> MemTagNodeB = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(B);
63 Если (MemTagNodeA->GetMemTrackerId() == MemTagNodeB->GetMemTrackerId())
65   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
67 Иначе
70   Возвращает int32(MemTagNodeA->GetMemTrackerId()) < int32(MemTagNodeB->GetMemTrackerId())
```

<a id="sym-974478"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort::__anonc1c334520202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.cpp, строка 77 · function

```
bool UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort::__anonc1c334520202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 77–95

```
76 Захват лямбды — [this]
78 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A, B)
80 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FMemTagNode>())
81 Объявляет — const TSharedPtr<FMemTagNode> MemTagNodeA = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(A);
83 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FMemTagNode>())
84 Объявляет — const TSharedPtr<FMemTagNode> MemTagNodeB = StaticCastSharedPtr<FMemTagNode, FBaseTreeNode>(B);
86 Если (MemTagNodeA->GetMemTrackerId() == MemTagNodeB->GetMemTrackerId())
88   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
90 Иначе
93   Возвращает int32(MemTagNodeB->GetMemTrackerId()) < int32(MemTagNodeA->GetMemTrackerId())
```

<a id="sym-974479"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::FMemTagNodeSortingByTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.h, строка 25 · prototype

```
UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::FMemTagNodeSortingByTracker(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0975.md#sym-974475)

<a id="sym-974480"></a>

## UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagNodeGroupingAndSorting.h, строка 27 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagNodeSortingByTracker::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974476)

<a id="sym-974481"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::FMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 47 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::FMemTagTable()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-974482"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::~FMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 53 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::~FMemTagTable()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-974483"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 59 · function

```
void UE::Insights::MemoryProfiler::FMemTagTable::Reset()
```

AST · строки 59–64

```
61 Вызывает FTable::Reset()
63 Вызывает AddDefaultColumns()
```

<a id="sym-974484"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 68 · function

```
void UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns()
```

AST · строки 68–797

```
70 Операция — class FAggregatedValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { return TOptional<FTableCellValue>(); } virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.IsGroup() && Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(Column.GetId())) { return TableTreeNode.GetAggregatedValue(Column.GetId()); } } return GetNodeValue(Node); } }
92 Операция — class FBudgetedMemoryValueFormatter : public FInt64ValueFormatterAsMemory { public: FBudgetedMemoryValueFormatter() { GetFormattingOptions().MaximumFractionalDigits = 2; } virtual ~FBudgetedMemoryValueFormatter() {} virtual TSharedPtr<SWidget> GenerateCustomWidget(const FTableColumn& Column, const FBaseTreeNode& Node) const override { return SNew(SBox) .ToolTip(GetCustomTooltip(Column, Node)) .HAlign(Column.GetHorizontalAlignment()) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text_Lambda([this, &Column, &Node]() { return FormatValue(Column.GetValue(Node)); }) .ColorAndOpacity_Lambda([&Column, &Node] { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); if (MemTagNode.HasSizeBudget()) { TOptional<FTableCellValue> Value = Column.GetValue(Node); if (Value.IsSet()) { int64 SizeValue = Value.GetValue().AsInt64(); if (SizeValue > MemTagNode.GetSizeBudget()) { return FLinearColor(1.0f, 0.3f, 0.3f, 1.0f); } else { return FLinearColor(0.1f, 0.5f, 0.1f, 1.0f); } } } else { return FLinearColor(0.5f, 0.5f, 0.5f, 1.0f); } } else if (Node.Is<FMemTagBudgetGroupNode>()) { const FMemTagBudgetGroupNode& GroupNode = Node.As<FMemTagBudgetGroupNode>(); if (GroupNode.HasSizeBudget()) { if (GroupNode.HasAggregatedValue(Column.GetId())) { int64 SizeValue = GroupNode.GetAggregatedValue(Column.GetId()).AsInt64(); if (SizeValue > GroupNode.GetSizeBudget()) { return FLinearColor(1.0f, 0.3f, 0.3f, 1.0f); } else { return FLinearColor(0.1f, 0.5f, 0.1f, 1.0f); } } } } return FLinearColor(1.0f, 0.7f, 0.3f, 1.0f); }) ]; } }
168 Объявляет — const int32 HierarchyColumnIndex = -1;
169 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
170 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
172 Объявляет — FTableColumn& HierarchyColumn = *GetColumns()[0];
173 Вызывает HierarchyColumn.SetInitialWidth(200.0f)
174 Вызывает HierarchyColumn.SetShortName(LOCTEXT("HierarchyColumnName", "Hierarchy"))
175 Вызывает HierarchyColumn.SetTitleName(LOCTEXT("HierarchyColumnTitle", "LLM Tag Hierarchy"))
176 Вызывает HierarchyColumn.SetDescription(LOCTEXT("HierarchyColumnDesc", "Hierarchy of the LLM tag's tree"))
179 Объявляет — int32 ColumnIndex = 0;
184 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::TagNameColumnId);
185 Объявляет — FTableColumn& Column = *ColumnRef;
187 Вызывает Column.SetIndex(ColumnIndex++)
189 Вызывает Column.SetShortName(LOCTEXT("TagNameColumnName", "Name"))
190 Вызывает Column.SetTitleName(LOCTEXT("TagNameColumnTitle", "Tag Name"))
191 Вызывает Column.SetDescription(LOCTEXT("TagNameColumnDesc", "The name of the LLM tag"))
193 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
196 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
197 Вызывает Column.SetInitialWidth(120.0f)
199 Вызывает Column.SetDataType(ETableCellDataType::CString)
201 Операция — class FMemTagNameValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetTagName()); } return TOptional<FTableCellValue>(); } }
214 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagNameValueGetter>();
215 Вызывает Column.SetValueGetter(Getter)
217 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
218 Вызывает Column.SetValueFormatter(Formatter)
220 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
221 Вызывает Column.SetValueSorter(Sorter)
223 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
225 Вызывает AddColumn(ColumnRef)
228 Объявляет — FTableColumn& HierarchyColumn = *GetColumns()[0];
229 Вызывает HierarchyColumn.SetValueSorter(Sorter)
234 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::TagIdColumnId);
235 Объявляет — FTableColumn& Column = *ColumnRef;
237 Вызывает Column.SetIndex(ColumnIndex++)
239 Вызывает Column.SetShortName(LOCTEXT("TagIdColumnName", "Tag Id"))
240 Вызывает Column.SetTitleName(LOCTEXT("TagIdColumnTitle", "Tag Id"))
241 Вызывает Column.SetDescription(LOCTEXT("TagIdColumnDesc", "The id of the LLM tag"))
243 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
246 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
247 Вызывает Column.SetInitialWidth(120.0f)
249 Вызывает Column.SetDataType(ETableCellDataType::Int64)
251 Операция — class FMemTagIdValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(int64(MemTagNode.GetMemTagId())); } return TOptional<FTableCellValue>(); } }
264 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagIdValueGetter>();
265 Вызывает Column.SetValueGetter(Getter)
267 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsHex64>();
268 Вызывает Column.SetValueFormatter(Formatter)
270 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
271 Вызывает Column.SetValueSorter(Sorter)
272 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
279 Вызывает AddColumn(ColumnRef)
284 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeAColumnId);
285 Объявляет — FTableColumn& Column = *ColumnRef;
287 Вызывает Column.SetIndex(ColumnIndex++)
289 Вызывает Column.SetShortName(LOCTEXT("SizeAColumnName", "Size A"))
290 Вызывает Column.SetTitleName(LOCTEXT("SizeAColumnTitle", "Size at TimeMarker A"))
291 Вызывает Column.SetDescription(LOCTEXT("SizeAColumnDesc", "The memory size (bytes) of the LLM tag at the time marker A"))
293 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
298 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
299 Вызывает Column.SetInitialWidth(100.0f)
301 Вызывает Column.SetDataType(ETableCellDataType::Int64)
303 Операция — class FMemTagSizeAValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeA()); } return TOptional<FTableCellValue>(); } }
316 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeAValueGetter>();
317 Вызывает Column.SetValueGetter(Getter)
319 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FBudgetedMemoryValueFormatter>();
320 Вызывает Column.SetValueFormatter(Formatter)
322 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
323 Вызывает Column.SetValueSorter(Sorter)
324 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
329 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
331 Вызывает AddColumn(ColumnRef)
336 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeBColumnId);
337 Объявляет — FTableColumn& Column = *ColumnRef;
339 Вызывает Column.SetIndex(ColumnIndex++)
341 Вызывает Column.SetShortName(LOCTEXT("SizeBColumnName", "Size B"))
342 Вызывает Column.SetTitleName(LOCTEXT("SizeBColumnTitle", "Size at TimeMarker B"))
343 Вызывает Column.SetDescription(LOCTEXT("SizeBColumnDesc", "The memory size (bytes) of the LLM tag at the time marker B"))
345 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
349 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
350 Вызывает Column.SetInitialWidth(100.0f)
352 Вызывает Column.SetDataType(ETableCellDataType::Int64)
354 Операция — class FMemTagSizeAValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeB()); } return TOptional<FTableCellValue>(); } }
367 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeAValueGetter>();
368 Вызывает Column.SetValueGetter(Getter)
370 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FBudgetedMemoryValueFormatter>();
371 Вызывает Column.SetValueFormatter(Formatter)
373 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
374 Вызывает Column.SetValueSorter(Sorter)
375 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
380 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
382 Вызывает AddColumn(ColumnRef)
387 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeDiffColumnId);
388 Объявляет — FTableColumn& Column = *ColumnRef;
390 Вызывает Column.SetIndex(ColumnIndex++)
392 Вызывает Column.SetShortName(LOCTEXT("SizeDiffColumnName", "Diff (B - A)"))
393 Вызывает Column.SetTitleName(LOCTEXT("SizeDiffColumnTitle", "Size Difference (B - A)"))
394 Вызывает Column.SetDescription(LOCTEXT("SizeDiffColumnDesc", "The memory size variation (in bytes) of the LLM tag between time marker B and time marker A"))
396 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
400 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
401 Вызывает Column.SetInitialWidth(100.0f)
403 Вызывает Column.SetDataType(ETableCellDataType::Int64)
405 Операция — class FMemTagSizeDiffValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeDiff()); } return TOptional<FTableCellValue>(); } }
418 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeDiffValueGetter>();
419 Вызывает Column.SetValueGetter(Getter)
421 Объявляет — TSharedRef<FInt64ValueFormatterAsMemory> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
422 Записывает в Formatter->GetFormattingOptions().MaximumFractionalDigits значение 2
423 Вызывает Column.SetValueFormatter(Formatter)
425 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
426 Вызывает Column.SetValueSorter(Sorter)
427 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
432 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
434 Вызывает AddColumn(ColumnRef)
439 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SampleCountColumnId);
440 Объявляет — FTableColumn& Column = *ColumnRef;
442 Вызывает Column.SetIndex(ColumnIndex++)
444 Вызывает Column.SetShortName(LOCTEXT("SampleCountColumnName", "Samples"))
445 Вызывает Column.SetTitleName(LOCTEXT("SampleCountColumnTitle", "Sample Count"))
446 Вызывает Column.SetDescription(LOCTEXT("SampleCountColumnDesc", "The number of snapshots the LLM tag has in the selected time range"))
448 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
452 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
453 Вызывает Column.SetInitialWidth(100.0f)
455 Вызывает Column.SetDataType(ETableCellDataType::Int64)
457 Операция — class FMemTagSampleCountValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSampleCount()); } return TOptional<FTableCellValue>(); } }
470 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSampleCountValueGetter>();
471 Вызывает Column.SetValueGetter(Getter)
473 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
474 Вызывает Column.SetValueFormatter(Formatter)
476 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
477 Вызывает Column.SetValueSorter(Sorter)
478 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
485 Вызывает AddColumn(ColumnRef)
490 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeMinColumnId);
491 Объявляет — FTableColumn& Column = *ColumnRef;
493 Вызывает Column.SetIndex(ColumnIndex++)
495 Вызывает Column.SetShortName(LOCTEXT("SizeMinColumnName", "Min"))
496 Вызывает Column.SetTitleName(LOCTEXT("SizeMinColumnTitle", "Min Size"))
497 Вызывает Column.SetDescription(LOCTEXT("SizeMinColumnDesc", "The minimum size value (in bytes) the LLM tag has in the selected time range"))
499 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
503 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
504 Вызывает Column.SetInitialWidth(100.0f)
506 Вызывает Column.SetDataType(ETableCellDataType::Int64)
508 Операция — class FMemTagSizeMinValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeMin()); } return TOptional<FTableCellValue>(); } }
521 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeMinValueGetter>();
522 Вызывает Column.SetValueGetter(Getter)
524 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FBudgetedMemoryValueFormatter>();
525 Вызывает Column.SetValueFormatter(Formatter)
527 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
528 Вызывает Column.SetValueSorter(Sorter)
529 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
534 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
536 Вызывает AddColumn(ColumnRef)
541 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeMaxColumnId);
542 Объявляет — FTableColumn& Column = *ColumnRef;
544 Вызывает Column.SetIndex(ColumnIndex++)
546 Вызывает Column.SetShortName(LOCTEXT("SizeMaxColumnName", "Max"))
547 Вызывает Column.SetTitleName(LOCTEXT("SizeMaxColumnTitle", "Max Size"))
548 Вызывает Column.SetDescription(LOCTEXT("SizeMaxColumnDesc", "The maximum size value (in bytes) the LLM tag has in the selected time range"))
550 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
554 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
555 Вызывает Column.SetInitialWidth(100.0f)
557 Вызывает Column.SetDataType(ETableCellDataType::Int64)
559 Операция — class FMemTagSizeMaxValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeMax()); } return TOptional<FTableCellValue>(); } }
572 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeMaxValueGetter>();
573 Вызывает Column.SetValueGetter(Getter)
575 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FBudgetedMemoryValueFormatter>();
576 Вызывает Column.SetValueFormatter(Formatter)
578 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
579 Вызывает Column.SetValueSorter(Sorter)
580 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
585 Вызывает Column.SetAggregation(ETableColumnAggregation::Max)
587 Вызывает AddColumn(ColumnRef)
592 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeAverageColumnId);
593 Объявляет — FTableColumn& Column = *ColumnRef;
595 Вызывает Column.SetIndex(ColumnIndex++)
597 Вызывает Column.SetShortName(LOCTEXT("SizeAverageColumnName", "Avg."))
598 Вызывает Column.SetTitleName(LOCTEXT("SizeAverageColumnTitle", "Average Size"))
599 Вызывает Column.SetDescription(LOCTEXT("SizeAverageColumnDesc", "The average size value (in bytes) the LLM tag has in the selected time range"))
601 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
605 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
606 Вызывает Column.SetInitialWidth(100.0f)
608 Вызывает Column.SetDataType(ETableCellDataType::Int64)
610 Операция — class FMemTagSizeAverageValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetSizeAverage()); } return TOptional<FTableCellValue>(); } }
623 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSizeAverageValueGetter>();
624 Вызывает Column.SetValueGetter(Getter)
626 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FBudgetedMemoryValueFormatter>();
627 Вызывает Column.SetValueFormatter(Formatter)
629 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
630 Вызывает Column.SetValueSorter(Sorter)
631 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
638 Вызывает AddColumn(ColumnRef)
643 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::SizeBudgetColumnId);
644 Объявляет — FTableColumn& Column = *ColumnRef;
646 Вызывает Column.SetIndex(ColumnIndex++)
648 Вызывает Column.SetShortName(LOCTEXT("BudgetColumnName", "Budget"))
649 Вызывает Column.SetTitleName(LOCTEXT("BudgetColumnTitle", "Budget"))
650 Вызывает Column.SetDescription(LOCTEXT("BudgetColumnDesc", "The budget (max size value, in bytes) of the LLM tag"))
652 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
657 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
658 Вызывает Column.SetInitialWidth(100.0f)
660 Вызывает Column.SetDataType(ETableCellDataType::Int64)
662 Операция — class FMemTagBudgetValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); if (MemTagNode.HasSizeBudget()) { return FTableCellValue(MemTagNode.GetSizeBudget()); } } else if (Node.Is<FMemTagBudgetGroupNode>()) { const FMemTagBudgetGroupNode& GroupNode = Node.As<FMemTagBudgetGroupNode>(); if (GroupNode.HasSizeBudget()) { return FTableCellValue(GroupNode.GetSizeBudget()); } } return TOptional<FTableCellValue>(); } }
686 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagBudgetValueGetter>();
687 Вызывает Column.SetValueGetter(Getter)
689 Объявляет — TSharedRef<FInt64ValueFormatterAsMemory> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
690 Записывает в Formatter->GetFormattingOptions().MaximumFractionalDigits значение 2
691 Вызывает Column.SetValueFormatter(Formatter)
693 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
694 Вызывает Column.SetValueSorter(Sorter)
695 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
702 Вызывает AddColumn(ColumnRef)
707 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::TrackerColumnId);
708 Объявляет — FTableColumn& Column = *ColumnRef;
710 Вызывает Column.SetIndex(ColumnIndex++)
712 Вызывает Column.SetShortName(LOCTEXT("TrackerColumnName", "Tracker"))
713 Вызывает Column.SetTitleName(LOCTEXT("TrackerColumnTitle", "Tracker"))
714 Вызывает Column.SetDescription(LOCTEXT("TrackerColumnDesc", "The LLM tracker using the LLM tag"))
716 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
719 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
720 Вызывает Column.SetInitialWidth(100.0f)
722 Вызывает Column.SetDataType(ETableCellDataType::Text)
724 Операция — class FMemTagTrackerValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetTrackerText()); } return TOptional<FTableCellValue>(); } }
737 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagTrackerValueGetter>();
738 Вызывает Column.SetValueGetter(Getter)
740 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
741 Вызывает Column.SetValueFormatter(Formatter)
743 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FMemTagNodeSortingByTracker>(ColumnRef);
744 Вызывает Column.SetValueSorter(Sorter)
746 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
748 Вызывает AddColumn(ColumnRef)
753 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FMemTagTableColumns::TagSetColumnId);
754 Объявляет — FTableColumn& Column = *ColumnRef;
756 Вызывает Column.SetIndex(ColumnIndex++)
758 Вызывает Column.SetShortName(LOCTEXT("TagSetColumnName", "Tag Set"))
759 Вызывает Column.SetTitleName(LOCTEXT("TagSetColumnTitle", "Tag Set"))
760 Вызывает Column.SetDescription(LOCTEXT("TagSetColumnDesc", "The LLM tag set of the LLM tag"))
762 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
765 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
766 Вызывает Column.SetInitialWidth(100.0f)
768 Вызывает Column.SetDataType(ETableCellDataType::CString)
770 Операция — class FMemTagSetNameValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); return FTableCellValue(MemTagNode.GetTagSetName()); } return TOptional<FTableCellValue>(); } }
783 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMemTagSetNameValueGetter>();
784 Вызывает Column.SetValueGetter(Getter)
786 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
787 Вызывает Column.SetValueFormatter(Formatter)
789 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
790 Вызывает Column.SetValueSorter(Sorter)
792 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
794 Вызывает AddColumn(ColumnRef)
```

<a id="sym-974485"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 73 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 73–76

```
75 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974486"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FAggregatedValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 78 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FAggregatedValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 78–89

```
80 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
82   Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
83   Если (TableTreeNode.HasAggregatedValue(Column.GetId()))
85     Возвращает TableTreeNode.GetAggregatedValue(Column.GetId())
88 Возвращает GetNodeValue(Node)
```

<a id="sym-974487"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::FBudgetedMemoryValueFormatter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 95 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::FBudgetedMemoryValueFormatter()
```

AST · строки 95–98

```
97 Записывает в GetFormattingOptions().MaximumFractionalDigits значение 2
```

<a id="sym-974488"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::~FBudgetedMemoryValueFormatter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 99 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::~FBudgetedMemoryValueFormatter()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-974489"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 101 · function

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 101–162

```
103 Возвращает SNew(SBox) .ToolTip(GetCustomTooltip(Column, Node)) .HAlign(Column.GetHorizontalAlignment()) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text_Lambda([this, &Column, &Node]() { return FormatValue(Column.GetValue(Node)); }) .ColorAndOpacity_Lambda([&Column, &Node] { if (Node.Is<FMemTagNode>()) { const FMemTagNode& MemTagNode = Node.As<FMemTagNode>(); if (MemTagNode.HasSizeBudget()) { TOptional<FTableCellValue> Value = Column.GetValue(Node); if (Value.IsSet()) { int64 SizeValue = Value.GetValue().AsInt64(); if (SizeValue > MemTagNode.GetSizeBudget()) { return FLinearColor(1.0f, 0.3f, 0.3f, 1.0f); } else { return FLinearColor(0.1f, 0.5f, 0.1f, 1.0f); } } } else { return FLinearColor(0.5f, 0.5f, 0.5f, 1.0f); } } else if (Node.Is<FMemTagBudgetGroupNode>()) { const FMemTagBudgetGroupNode& GroupNode = Node.As<FMemTagBudgetGroupNode>(); if (GroupNode.HasSizeBudget()) { if (GroupNode.HasAggregatedValue(Column.GetId())) { int64 SizeValue = GroupNode.GetAggregatedValue(Column.GetId()).AsInt64(); if (SizeValue > GroupNode.GetSizeBudget()) { return FLinearColor(1.0f, 0.3f, 0.3f, 1.0f); } else { return FLinearColor(0.1f, 0.5f, 0.1f, 1.0f); } } } } return FLinearColor(1.0f, 0.7f, 0.3f, 1.0f); }) ]
```

<a id="sym-974490"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget::__anon056a1af00102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 111 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget::__anon056a1af00102()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this, &Column, &Node]
112 Возвращает FormatValue(Column.GetValue(Node))
```

<a id="sym-974491"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget::__anon056a1af00202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 115 · function

```
UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FBudgetedMemoryValueFormatter::GenerateCustomWidget::__anon056a1af00202
```

Лямбда AST · строки 115–160

```
114 Захват лямбды — [&Column, &Node]
116 Если (Node.Is<FMemTagNode>())
118   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
119   Если (MemTagNode.HasSizeBudget())
121     Объявляет — TOptional<FTableCellValue> Value = Column.GetValue(Node);
122     Если (Value.IsSet())
124       Объявляет — int64 SizeValue = Value.GetValue().AsInt64();
125       Если (SizeValue > MemTagNode.GetSizeBudget())
127         Возвращает FLinearColor(1.0f, 0.3f, 0.3f, 1.0f)
129       Иначе
131         Возвращает FLinearColor(0.1f, 0.5f, 0.1f, 1.0f)
135   Иначе
137     Возвращает FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
140 Иначе
140   Если (Node.Is<FMemTagBudgetGroupNode>())
142     Объявляет — const FMemTagBudgetGroupNode& GroupNode = Node.As<FMemTagBudgetGroupNode>();
143     Если (GroupNode.HasSizeBudget())
145       Если (GroupNode.HasAggregatedValue(Column.GetId()))
147         Объявляет — int64 SizeValue = GroupNode.GetAggregatedValue(Column.GetId()).AsInt64();
148         Если (SizeValue > GroupNode.GetSizeBudget())
150           Возвращает FLinearColor(1.0f, 0.3f, 0.3f, 1.0f)
152         Иначе
154           Возвращает FLinearColor(0.1f, 0.5f, 0.1f, 1.0f)
159 Возвращает FLinearColor(1.0f, 0.7f, 0.3f, 1.0f)
```

<a id="sym-974492"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagNameValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 204 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagNameValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 204–212

```
206 Если (Node.Is<FMemTagNode>())
208   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
209   Возвращает FTableCellValue(MemTagNode.GetTagName())
211 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974493"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagIdValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 254 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagIdValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 254–262

```
256 Если (Node.Is<FMemTagNode>())
258   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
259   Возвращает FTableCellValue(int64(MemTagNode.GetMemTagId()))
261 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974494"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 306 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 306–314

```
308 Если (Node.Is<FMemTagNode>())
310   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
311   Возвращает FTableCellValue(MemTagNode.GetSizeA())
313 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974495"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 357 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 357–365

```
359 Если (Node.Is<FMemTagNode>())
361   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
362   Возвращает FTableCellValue(MemTagNode.GetSizeB())
364 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974496"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeDiffValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 408 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeDiffValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 408–416

```
410 Если (Node.Is<FMemTagNode>())
412   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
413   Возвращает FTableCellValue(MemTagNode.GetSizeDiff())
415 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974497"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSampleCountValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 460 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSampleCountValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 460–468

```
462 Если (Node.Is<FMemTagNode>())
464   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
465   Возвращает FTableCellValue(MemTagNode.GetSampleCount())
467 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974498"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeMinValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 511 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeMinValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 511–519

```
513 Если (Node.Is<FMemTagNode>())
515   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
516   Возвращает FTableCellValue(MemTagNode.GetSizeMin())
518 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974499"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeMaxValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 562 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeMaxValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 562–570

```
564 Если (Node.Is<FMemTagNode>())
566   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
567   Возвращает FTableCellValue(MemTagNode.GetSizeMax())
569 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974500"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAverageValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 613 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSizeAverageValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 613–621

```
615 Если (Node.Is<FMemTagNode>())
617   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
618   Возвращает FTableCellValue(MemTagNode.GetSizeAverage())
620 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974501"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagBudgetValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 665 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagBudgetValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 665–684

```
667 Если (Node.Is<FMemTagNode>())
669   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
670   Если (MemTagNode.HasSizeBudget())
672     Возвращает FTableCellValue(MemTagNode.GetSizeBudget())
675 Иначе
675   Если (Node.Is<FMemTagBudgetGroupNode>())
677     Объявляет — const FMemTagBudgetGroupNode& GroupNode = Node.As<FMemTagBudgetGroupNode>();
678     Если (GroupNode.HasSizeBudget())
680       Возвращает FTableCellValue(GroupNode.GetSizeBudget())
683 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974502"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagTrackerValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 727 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagTrackerValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 727–735

```
729 Если (Node.Is<FMemTagNode>())
731   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
732   Возвращает FTableCellValue(MemTagNode.GetTrackerText())
734 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974503"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSetNameValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.cpp, строка 773 · function

```
const TOptional<FTableCellValue> UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns::FMemTagSetNameValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 773–781

```
775 Если (Node.Is<FMemTagNode>())
777   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
778   Возвращает FTableCellValue(MemTagNode.GetTagSetName())
780 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-974504"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::FMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.h, строка 38 · prototype

```
UE::Insights::MemoryProfiler::FMemTagTable::FMemTagTable()
```

[Разбор связанной реализации](symbols-0975.md#sym-974481)

<a id="sym-974505"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::~FMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.h, строка 39 · prototype

```
UE::Insights::MemoryProfiler::FMemTagTable::~FMemTagTable()
```

[Разбор связанной реализации](symbols-0975.md#sym-974482)

<a id="sym-974506"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.h, строка 41 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagTable::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974483)

<a id="sym-974507"></a>

## UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTable.h, строка 51 · prototype

```
void UE::Insights::MemoryProfiler::FMemTagTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0975.md#sym-974484)

<a id="sym-974508"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 23 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset(SMemTagTreeView & TableTreeView)
```

AST · строки 23–71

```
25 Операция — class FDefaultViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Default_PresetName", "Time A"); } virtual FText GetToolTip() const override { return LOCTEXT("Default_PresetToolTip", "Time A View\nConfigure the tree view to show the LLM tags and their values at time A."); } virtual FName GetSortColumn() const override { return FMemTagTableColumns::TagNameColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeAColumnId, true, 100.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 100.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView; TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow(); if (ProfilerWindow.IsValid()) { const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0); MarkerA->SetVisibility(true); const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1); MarkerB->SetVisibility(false); } } }
70 Возвращает MakeShared<FDefaultViewPreset>()
```

<a id="sym-974509"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 28 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetName", "Time A". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Default_PresetName", "Time A")
```

<a id="sym-974510"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 32 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Default_PresetToolTip", "Time A View\nConfigure the tree view to show the LLM tags and their values at time A.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("Default_PresetToolTip", "Time A View\nConfigure the tree view to show the LLM tags and their values at time A.")
```

<a id="sym-974511"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 36 · function

```
FName UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortColumn() const
```

AST · строки 36–39

```
38 Возвращает FMemTagTableColumns::TagNameColumnId
```

<a id="sym-974512"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 40 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetSortMode() const
```

AST · строки 40–43

```
42 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974513"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 44 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 44–50

```
46 Вызывает InOutCurrentGroupings.Reset()
48 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
49 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-974514"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 51 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 51–56

```
53 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
54 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeAColumnId, true, 100.0f })
55 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 100.0f })
```

<a id="sym-974515"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 57 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset::FDefaultViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 57–68

```
59 Объявляет — SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView;
60 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow();
61 Если (ProfilerWindow.IsValid())
63   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0);
64   Вызывает MarkerA->SetVisibility(true)
65   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1);
66   Вызывает MarkerB->SetVisibility(false)
```

<a id="sym-974516"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 76 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset(SMemTagTreeView & TableTreeView)
```

AST · строки 76–126

```
78 Операция — class FDiffViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Diff_PresetName", "Diff B-A"); } virtual FText GetToolTip() const override { return LOCTEXT("Diff_PresetToolTip", "Difference View\nConfigure the tree view to investigate variation of LLM tags between two snapshots."); } virtual FName GetSortColumn() const override { return FMemTagTableColumns::TagNameColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeAColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeBColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeDiffColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 80.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView; TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow(); if (ProfilerWindow.IsValid()) { const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0); MarkerA->SetVisibility(true); const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1); MarkerB->SetVisibility(true); } } }
125 Возвращает MakeShared<FDiffViewPreset>()
```

<a id="sym-974517"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 81 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Diff_PresetName", "Diff B-A". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает LOCTEXT("Diff_PresetName", "Diff B-A")
```

<a id="sym-974518"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 85 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Diff_PresetToolTip", "Difference View\nConfigure the tree view to investigate variation of LLM tags between two snapshots.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("Diff_PresetToolTip", "Difference View\nConfigure the tree view to investigate variation of LLM tags between two snapshots.")
```

<a id="sym-974519"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 89 · function

```
FName UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetSortColumn() const
```

AST · строки 89–92

```
91 Возвращает FMemTagTableColumns::TagNameColumnId
```

<a id="sym-974520"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 93 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetSortMode() const
```

AST · строки 93–96

```
95 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974521"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 97 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 97–103

```
99 Вызывает InOutCurrentGroupings.Reset()
101 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
102 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-974522"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 104 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 104–111

```
106 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
107 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeAColumnId, true, 80.0f })
108 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeBColumnId, true, 80.0f })
109 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeDiffColumnId, true, 80.0f })
110 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 80.0f })
```

<a id="sym-974523"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 112 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset::FDiffViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 112–123

```
114 Объявляет — SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView;
115 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow();
116 Если (ProfilerWindow.IsValid())
118   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0);
119   Вызывает MarkerA->SetVisibility(true)
120   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1);
121   Вызывает MarkerB->SetVisibility(true)
```

<a id="sym-974524"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 131 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset(SMemTagTreeView & TableTreeView)
```

AST · строки 131–181

```
133 Операция — class FTimeRangeViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("TimeRange_PresetName", "Time Range"); } virtual FText GetToolTip() const override { return LOCTEXT("TimeRange_PresetToolTip", "Time Range View\nConfigure the tree view to investigate the aggregated LLM stats for the selected time range."); } virtual FName GetSortColumn() const override { return FMemTagTableColumns::TagNameColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeMinColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeMaxColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeAverageColumnId, true, 80.0f }); InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 80.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView; TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow(); if (ProfilerWindow.IsValid()) { const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0); MarkerA->SetVisibility(false); const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1); MarkerB->SetVisibility(false); } } }
180 Возвращает MakeShared<FTimeRangeViewPreset>()
```

<a id="sym-974525"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 136 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "TimeRange_PresetName", "Time Range". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает LOCTEXT("TimeRange_PresetName", "Time Range")
```

<a id="sym-974526"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 140 · function

```
FText UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "TimeRange_PresetToolTip", "Time Range View\nConfigure the tree view to investigate the aggregated LLM stats for the selected time range.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает LOCTEXT("TimeRange_PresetToolTip", "Time Range View\nConfigure the tree view to investigate the aggregated LLM stats for the selected time range.")
```

<a id="sym-974527"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 144 · function

```
FName UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetSortColumn() const
```

AST · строки 144–147

```
146 Возвращает FMemTagTableColumns::TagNameColumnId
```

<a id="sym-974528"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 148 · function

```
EColumnSortMode::Type UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetSortMode() const
```

AST · строки 148–151

```
150 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-974529"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 152 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 152–158

```
154 Вызывает InOutCurrentGroupings.Reset()
156 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
157 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-974530"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 159 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 159–166

```
161 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
162 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeMinColumnId, true, 80.0f })
163 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeMaxColumnId, true, 80.0f })
164 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeAverageColumnId, true, 80.0f })
165 Вызывает InOutConfigSet.Add({ FMemTagTableColumns::SizeBudgetColumnId, true, 80.0f })
```

<a id="sym-974531"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.cpp, строка 167 · function

```
void UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset::FTimeRangeViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 167–178

```
169 Объявляет — SMemTagTreeView& MemTagTreeView = (SMemTagTreeView&)TableTreeView;
170 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = MemTagTreeView.GetProfilerWindow();
171 Если (ProfilerWindow.IsValid())
173   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0);
174   Вызывает MarkerA->SetVisibility(false)
175   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1);
176   Вызывает MarkerB->SetVisibility(false)
```

<a id="sym-974532"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.h, строка 19 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDefaultViewPreset(SMemTagTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974508)

<a id="sym-974533"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.h, строка 20 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateDiffViewPreset(SMemTagTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974516)

<a id="sym-974534"></a>

## UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemTagTableViewPresets.h, строка 21 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::MemoryProfiler::FMemTagTableViewPresets::CreateTimeRangeViewPreset(SMemTagTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0975.md#sym-974524)

<a id="sym-974535"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::FMemoryAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.cpp, строка 10 · function

```
UE::Insights::MemoryProfiler::FMemoryAlloc::FMemoryAlloc()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-974536"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::~FMemoryAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.cpp, строка 16 · function

```
UE::Insights::MemoryProfiler::FMemoryAlloc::~FMemoryAlloc()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-974537"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::FMemoryAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 22 · prototype

```
UE::Insights::MemoryProfiler::FMemoryAlloc::FMemoryAlloc()
```

[Разбор связанной реализации](symbols-0975.md#sym-974535)

<a id="sym-974538"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::~FMemoryAlloc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 23 · prototype

```
UE::Insights::MemoryProfiler::FMemoryAlloc::~FMemoryAlloc()
```

[Разбор связанной реализации](symbols-0975.md#sym-974536)

<a id="sym-974539"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetStartEventIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 25 · function

```
int64 UE::Insights::MemoryProfiler::FMemoryAlloc::GetStartEventIndex() const
```

Возвращает результат int64 с аргументами StartEventIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает int64(StartEventIndex)
```

<a id="sym-974540"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetEndEventIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 26 · function

```
int64 UE::Insights::MemoryProfiler::FMemoryAlloc::GetEndEventIndex() const
```

Возвращает результат int64 с аргументами EndEventIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает int64(EndEventIndex)
```

<a id="sym-974541"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetEventDistance

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 27 · function

```
int64 UE::Insights::MemoryProfiler::FMemoryAlloc::GetEventDistance() const
```

AST · строки 27–27

```
27 Возвращает EndEventIndex == ~0 ? int64(EndEventIndex) : int64(EndEventIndex) - int64(StartEventIndex)
```

<a id="sym-974542"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetStartTime

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 29 · function

```
double UE::Insights::MemoryProfiler::FMemoryAlloc::GetStartTime() const
```

AST · строки 29–29

```
29 Возвращает StartTime
```

<a id="sym-974543"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetEndTime

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 30 · function

```
double UE::Insights::MemoryProfiler::FMemoryAlloc::GetEndTime() const
```

AST · строки 30–30

```
30 Возвращает EndTime
```

<a id="sym-974544"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetDuration

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 31 · function

```
double UE::Insights::MemoryProfiler::FMemoryAlloc::GetDuration() const
```

AST · строки 31–31

```
31 Возвращает EndTime - StartTime
```

<a id="sym-974545"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetAddress

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 33 · function

```
uint64 UE::Insights::MemoryProfiler::FMemoryAlloc::GetAddress() const
```

AST · строки 33–33

```
33 Возвращает Address
```

<a id="sym-974546"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetSize

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 35 · function

```
int64 UE::Insights::MemoryProfiler::FMemoryAlloc::GetSize() const
```

AST · строки 35–35

```
35 Возвращает Size
```

<a id="sym-974547"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetTagId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 37 · function

```
TraceServices::TagIdType UE::Insights::MemoryProfiler::FMemoryAlloc::GetTagId() const
```

AST · строки 37–37

```
37 Возвращает TagId
```

<a id="sym-974548"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetTag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 38 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemoryAlloc::GetTag() const
```

AST · строки 38–38

```
38 Возвращает Tag
```

<a id="sym-974549"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetAsset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 40 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemoryAlloc::GetAsset() const
```

AST · строки 40–40

```
40 Возвращает Asset
```

<a id="sym-974550"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetPackage

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 41 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemoryAlloc::GetPackage() const
```

AST · строки 41–41

```
41 Возвращает Package
```

<a id="sym-974551"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetClassName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 42 · function

```
const TCHAR * UE::Insights::MemoryProfiler::FMemoryAlloc::GetClassName() const
```

AST · строки 42–42

```
42 Возвращает ClassName
```

<a id="sym-974552"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocThreadId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 44 · function

```
uint16 UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocThreadId() const
```

AST · строки 44–44

```
44 Возвращает AllocThreadId
```

<a id="sym-974553"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeThreadId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 45 · function

```
uint16 UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeThreadId() const
```

AST · строки 45–45

```
45 Возвращает FreeThreadId
```

<a id="sym-974554"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocCallstackId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 47 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocCallstackId() const
```

AST · строки 47–47

```
47 Возвращает AllocCallstackId
```

<a id="sym-974555"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeCallstackId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 48 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeCallstackId() const
```

AST · строки 48–48

```
48 Возвращает FreeCallstackId
```

<a id="sym-974556"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 49 · function

```
const TraceServices::FCallstack * UE::Insights::MemoryProfiler::FMemoryAlloc::GetAllocCallstack() const
```

AST · строки 49–49

```
49 Возвращает AllocCallstack
```

<a id="sym-974557"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 50 · function

```
const TraceServices::FCallstack * UE::Insights::MemoryProfiler::FMemoryAlloc::GetFreeCallstack() const
```

AST · строки 50–50

```
50 Возвращает FreeCallstack
```

<a id="sym-974558"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::GetRootHeap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 52 · function

```
HeapId UE::Insights::MemoryProfiler::FMemoryAlloc::GetRootHeap() const
```

AST · строки 52–52

```
52 Возвращает RootHeap
```

<a id="sym-974559"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::IsHeap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 53 · function

```
bool UE::Insights::MemoryProfiler::FMemoryAlloc::IsHeap() const
```

AST · строки 53–53

```
53 Возвращает bIsHeap
```

<a id="sym-974560"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::IsSwap

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 54 · function

```
bool UE::Insights::MemoryProfiler::FMemoryAlloc::IsSwap() const
```

AST · строки 54–54

```
54 Возвращает bIsSwap
```

<a id="sym-974561"></a>

## UE::Insights::MemoryProfiler::FMemoryAlloc::IsDecline

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryAlloc.h, строка 56 · function

```
bool UE::Insights::MemoryProfiler::FMemoryAlloc::IsDecline() const
```

AST · строки 56–56

```
56 Возвращает bIsDecline
```

<a id="sym-974562"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMemoryExporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-974563"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FMemoryExporter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 45 · function

```
UE::Insights::MemoryProfiler::FMemoryExporter::FMemoryExporter(const TraceServices::IAnalysisSession & InSession)
```

AST · строки 45–48

```
46 Инициализирует — : Session(InSession)
47 Пустое тело функции.
```

<a id="sym-974564"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::~FMemoryExporter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 52 · function

```
UE::Insights::MemoryProfiler::FMemoryExporter::~FMemoryExporter()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-974565"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::InitAvailableColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 58 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::InitAvailableColumns()
```

AST · строки 58–86

```
60 Если (!AvailableColumns.IsEmpty())
62   Завершает вызов без значения
65 Вызывает AvailableColumns.Add(FMemAllocTableColumns::StartEventIndexColumnId)
66 Вызывает AvailableColumns.Add(FMemAllocTableColumns::EndEventIndexColumnId)
67 Вызывает AvailableColumns.Add(FMemAllocTableColumns::EventDistanceColumnId)
68 Вызывает AvailableColumns.Add(FMemAllocTableColumns::StartTimeColumnId)
69 Вызывает AvailableColumns.Add(FMemAllocTableColumns::EndTimeColumnId)
70 Вызывает AvailableColumns.Add(FMemAllocTableColumns::DurationColumnId)
71 Вызывает AvailableColumns.Add(FMemAllocTableColumns::AddressColumnId)
72 Вызывает AvailableColumns.Add(FMemAllocTableColumns::MemoryPageColumnId)
73 Вызывает AvailableColumns.Add(FMemAllocTableColumns::SizeColumnId)
74 Вызывает AvailableColumns.Add(FMemAllocTableColumns::TagColumnId)
75 Вызывает AvailableColumns.Add(FMemAllocTableColumns::AssetColumnId)
76 Вызывает AvailableColumns.Add(FMemAllocTableColumns::ClassNameColumnId)
77 Вызывает AvailableColumns.Add(FMemAllocTableColumns::PackageColumnId)
78 Вызывает AvailableColumns.Add(FMemAllocTableColumns::AllocThreadColumnId)
79 Вызывает AvailableColumns.Add(FMemAllocTableColumns::FreeThreadColumnId)
80 Вызывает AvailableColumns.Add(FMemAllocTableColumns::AllocFunctionColumnId)
81 Вызывает AvailableColumns.Add(FMemAllocTableColumns::FreeFunctionColumnId)
82 Вызывает AvailableColumns.Add(FMemAllocTableColumns::AllocSourceFileColumnId)
83 Вызывает AvailableColumns.Add(FMemAllocTableColumns::FreeSourceFileColumnId)
84 Вызывает AvailableColumns.Add(FMemoryExporter::AllocCallstackColumnId)
85 Вызывает AvailableColumns.Add(FMemoryExporter::FreeCallstackColumnId)
```

<a id="sym-974566"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::InitDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 90 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::InitDefaultColumns()
```

AST · строки 90–98

```
92 Вызывает InitAvailableColumns()
94 Если (DefaultColumns.IsEmpty())
96   Записывает в DefaultColumns значение AvailableColumns
```

<a id="sym-974567"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::MakeColumnList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 102 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::MakeColumnList(const FString & InColumnsString,TArray<FName> & OutColumnList)
```

AST · строки 102–135

```
104 Вызывает InitAvailableColumns()
106 Объявляет — TArray<FString> Columns;
107 Вызывает InColumnsString.ParseIntoArray(Columns, TEXT(","), true)
110 Если (InColumnsString.StartsWith(TEXT(",")) || InColumnsString.EndsWith(TEXT(",")))
112   Вызывает UE_LOGF(LogMemoryExporter, Warning, "Column list has leading/trailing comma: '%ls'", *InColumnsString)
113   Вызывает UE_LOGF(LogMemoryExporter, Warning, "Check you didn't separate the list of columns with white spaces or remove extra commas.")
117 Перебор — for (const FString& ColumnWildcard : Columns)
119   Объявляет — FName ColumnName(*ColumnWildcard);
120   Если (AvailableColumns.Contains(ColumnName))
122     Вызывает OutColumnList.Add(ColumnName)
124   Иначе
126     Перебор — for (const FName& Column : AvailableColumns)
128       Если (Column.GetPlainNameString().MatchesWildcard(ColumnWildcard))
130         Вызывает OutColumnList.Add(Column)
```

<a id="sym-974568"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExportMemoryAllocsAsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 139 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryExporter::ExportMemoryAllocsAsText(FExportMemoryAllocsParams & Params)
```

AST · строки 139–186

```
141 Вызывает UE_LOGF(LogMemoryExporter, Log, "Memory Exporter Started")
142 Вызывает UE_LOGF(LogMemoryExporter, Log, "Rule: %ls", LexToString(Params.Rule))
143 Вызывает UE_LOGF(LogMemoryExporter, Log, "Output CSV file will be saved at: %ls", *Params.OutputPathName)
144 Вызывает UE_LOGF(LogMemoryExporter, Log, "Time Markers: A=%.2f, B=%.2f, C=%.2f, D=%.2f", Params.TimeA, Params.TimeB, Params.TimeC, Params.TimeD)
147 Вызывает UE_LOGF(LogMemoryExporter, Log, "Querying allocations...")
148 Объявляет — TArray<const TraceServices::IAllocationsProvider::FAllocation*> Allocations;
149 Если (!QueryAllocations(Params, Allocations))
151   Вызывает UE_LOGF(LogMemoryExporter, Error, "Failed to query allocations")
152   Возвращает -1
154 Вызывает UE_LOGF(LogMemoryExporter, Log, "Found %d allocations", Allocations.Num())
157 Объявляет — TArray<FName> ExportColumns;
158 Если (Params.Columns.IsEmpty())
160   Вызывает InitDefaultColumns()
161   Записывает в ExportColumns значение DefaultColumns
162   Вызывает UE_LOGF(LogMemoryExporter, Log, "Using all %d columns available by default", ExportColumns.Num())
164 Иначе
166   Вызывает MakeColumnList(Params.Columns, ExportColumns)
167   Вызывает UE_LOGF(LogMemoryExporter, Log, "Using the %d columns passed in -Columns: %ls", ExportColumns.Num(), *Params.Columns)
172 Если (Params.MaxResults > 0 && Allocations.Num() > Params.MaxResults)
174   Вызывает Allocations.SetNum(Params.MaxResults)
175   Вызывает UE_LOGF(LogMemoryExporter, Log, "Export limited by the user to %d allocations", Params.MaxResults)
179 Если (!ExportAllocations(Params.OutputPathName, Allocations, ExportColumns))
181   Вызывает UE_LOGF(LogMemoryExporter, Error, "Failed to write CSV")
182   Возвращает -1
185 Возвращает Allocations.Num()
```

<a id="sym-974569"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::QueryAllocations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 190 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::QueryAllocations(const FExportMemoryAllocsParams & Params,TArray<const TraceServices::IAllocationsProvider::FAllocation * > & OutAllocations)
```

AST · строки 190–253

```
194 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
195 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(Session);
196 Если (!AllocationsProvider)
198   Вызывает UE_LOGF(LogMemoryExporter, Error, "Nullptr: AllocationsProvider not available")
199   Возвращает false
201 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadLock(*AllocationsProvider);
202 Если (!AllocationsProvider->IsInitialized())
204   Вызывает UE_LOGF(LogMemoryExporter, Error, "AllocationsProvider exists but not initialized")
205   Возвращает false
209 Объявляет — TraceServices::IAllocationsProvider::FQueryParams QueryParams;
210 Записывает в QueryParams.Rule значение Params.Rule
211 Записывает в QueryParams.TimeA значение Params.TimeA
212 Записывает в QueryParams.TimeB значение Params.TimeB
213 Записывает в QueryParams.TimeC значение Params.TimeC
214 Записывает в QueryParams.TimeD значение Params.TimeD
214 Операция — ;
217 Объявляет — TraceServices::IAllocationsProvider::FQueryHandle QueryHandle = AllocationsProvider->StartQuery(QueryParams);
219 Объявляет — TraceServices::IAllocationsProvider::FQueryStatus Status;
220 Объявляет — int BatchCount = 0;
221 Тело цикла — do
223   Записывает в Status значение AllocationsProvider->PollQuery(QueryHandle)
224   Если (Status.Status == TraceServices::IAllocationsProvider::EQueryStatus::Available)
226     Объявляет — TraceServices::IAllocationsProvider::FQueryResult Result = Status.NextResult();
227     Если (Result)
229       Объявляет — const int NumAllocations = Result->Num();
230       Вызывает UE_LOGF(LogMemoryExporter, Log, "Batch %d: %d allocations", BatchCount, NumAllocations)
231       Цикл — for (int i = 0; i < NumAllocations; ++i)
233         Вызывает OutAllocations.Add(Result->Get(i))
238   Операция — ++BatchCount
241   Если (BatchCount > 10000)
243     Вызывает UE_LOGF(LogMemoryExporter, Error, "Query timeout after %d batches iterated", BatchCount)
244     Вызывает AllocationsProvider->CancelQuery(QueryHandle)
245     Возвращает false
249   Вызывает FPlatformProcess::Sleep(0.001f)
221 Условие продолжения — (Status.Status != TraceServices::IAllocationsProvider::EQueryStatus::Done)
252 Возвращает true
```

<a id="sym-974570"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::WriteColumnValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 259 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::WriteColumnValue(FUtf8FileWriter & Writer,const FName & ColumnId,const TraceServices::IAllocationsProvider::FAllocation * Alloc,const FMemoryExporter::FWriteColumnValueParams & Params)
```

AST · строки 259–408

```
265 Объявляет — constexpr uint32 InfiniteEventIndex = std::numeric_limits<uint32>::max();
267 Если (ColumnId == FMemAllocTableColumns::StartEventIndexColumnId)
269   Вызывает Writer.AppendValue(Alloc->GetStartEventIndex())
271 Иначе
271   Если (ColumnId == FMemAllocTableColumns::EndEventIndexColumnId)
273     Если (Alloc->GetEndEventIndex() == InfiniteEventIndex)
275       Вызывает Writer.AppendValue(UTF8TEXTVIEW("inf"))
277     Иначе
279       Вызывает Writer.AppendValue(Alloc->GetEndEventIndex())
282   Иначе
282     Если (ColumnId == FMemAllocTableColumns::EventDistanceColumnId)
284       Если (Alloc->GetEndEventIndex() == InfiniteEventIndex)
286         Вызывает Writer.AppendValue(UTF8TEXTVIEW("inf"))
288       Иначе
290         Объявляет — const uint32 StartEventIndex = Alloc->GetStartEventIndex();
291         Объявляет — const uint32 EndEventIndex = Alloc->GetEndEventIndex();
292         Объявляет — const uint32 EventDistance = EndEventIndex - StartEventIndex;
293         Вызывает Writer.AppendValue(EventDistance)
296     Иначе
296       Если (ColumnId == FMemAllocTableColumns::StartTimeColumnId)
298         Вызывает Writer.AppendValueAsTimestamp(Alloc->GetStartTime())
300       Иначе
300         Если (ColumnId == FMemAllocTableColumns::EndTimeColumnId)
302           Вызывает Writer.AppendValueAsTimestamp(Alloc->GetEndTime())
304         Иначе
304           Если (ColumnId == FMemAllocTableColumns::DurationColumnId)
306             Вызывает Writer.AppendValueAsDuration(Alloc->GetEndTime() - Alloc->GetStartTime())
308           Иначе
308             Если (ColumnId == FMemAllocTableColumns::AddressColumnId)
310               Вызывает Writer.AppendValueAsHex64(Alloc->GetAddress())
312             Иначе
312               Если (ColumnId == FMemAllocTableColumns::MemoryPageColumnId)
314                 Вызывает Writer.AppendValueAsHex64(Alloc->GetAddress() & ~(Params.PageSize - 1))
316               Иначе
316                 Если (ColumnId == FMemAllocTableColumns::SizeColumnId)
318                   Вызывает Writer.AppendValue(Alloc->GetSize())
320                 Иначе
320                   Если (ColumnId == FMemAllocTableColumns::TagColumnId)
322                     Объявляет — const TCHAR* LLMTagPath = Params.AllocationsProvider->GetTagFullPath(Alloc->GetTag());
323                     Если (LLMTagPath)
325                       Вызывает Writer.AppendValue(LLMTagPath)
328                   Иначе
328                     Если (ColumnId == FMemAllocTableColumns::AssetColumnId)
330                       Вызывает Writer.AppendValue(Params.AssetName)
332                     Иначе
332                       Если (ColumnId == FMemAllocTableColumns::ClassNameColumnId)
334                         Вызывает Writer.AppendValue(Params.ClassName)
336                       Иначе
336                         Если (ColumnId == FMemAllocTableColumns::PackageColumnId)
338                           Вызывает Writer.AppendValue(Params.PackageName)
340                         Иначе
340                           Если (ColumnId == FMemAllocTableColumns::AllocThreadColumnId)
342                             Вызывает Writer.AppendValue(Alloc->GetAllocThreadId())
344                           Иначе
344                             Если (ColumnId == FMemAllocTableColumns::FreeThreadColumnId)
346                               Вызывает Writer.AppendValue(Alloc->GetFreeThreadId())
348                             Иначе
348                               Если (ColumnId == FMemAllocTableColumns::AllocFunctionColumnId)
350                                 Вызывает Writer.AppendValue(GetTopFunction(Params.AllocCallstack))
352                               Иначе
352                                 Если (ColumnId == FMemAllocTableColumns::FreeFunctionColumnId)
354                                   Вызывает Writer.AppendValue(GetTopFunction(Params.FreeCallstack))
356                                 Иначе
356                                   Если (ColumnId == FMemAllocTableColumns::AllocSourceFileColumnId)
358                                     Вызывает Writer.AppendValue(GetTopSourceFile(Params.AllocCallstack))
360                                   Иначе
360                                     Если (ColumnId == FMemAllocTableColumns::FreeSourceFileColumnId)
362                                       Вызывает Writer.AppendValue(GetTopSourceFile(Params.FreeCallstack))
364                                     Иначе
364                                       Если (ColumnId == FMemoryExporter::AllocCallstackColumnId)
366                                         Если (Writer.IsCSV())
368                                           Ветка препроцессора — #if 0
370                                             Вызывает Writer.AppendValue(FormatCallstack(Params.AllocCallstack))
371                                             Ветка препроцессора — #else
374                                               Вызывает Writer.AppendDoubleQuotationMark()
375                                               Вызывает AppendCallstack(Writer, Params.AllocCallstack)
376                                               Вызывает Writer.AppendDoubleQuotationMark()
379                                         Иначе
381                                           Вызывает AppendCallstack(Writer, Params.AllocCallstack)
384                                       Иначе
384                                         Если (ColumnId == FMemoryExporter::FreeCallstackColumnId)
386                                           Если (Writer.IsCSV())
388                                             Ветка препроцессора — #if 0
390                                               Вызывает Writer.AppendValue(FormatCallstack(Params.FreeCallstack))
391                                               Ветка препроцессора — #else
394                                                 Вызывает Writer.AppendDoubleQuotationMark()
395                                                 Вызывает AppendCallstack(Writer, Params.FreeCallstack)
396                                                 Вызывает Writer.AppendDoubleQuotationMark()
399                                           Иначе
401                                             Вызывает AppendCallstack(Writer, Params.FreeCallstack)
404                                         Иначе
```

<a id="sym-974571"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 412 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata(const TraceServices::IAllocationsProvider::FAllocation * Alloc,FMemoryExporter::FWriteColumnValueParams & InOutParams)
```

AST · строки 412–469

```
416 Записывает в InOutParams.AssetName значение nullptr
417 Записывает в InOutParams.ClassName значение nullptr
418 Записывает в InOutParams.PackageName значение nullptr
420 Объявляет — const uint32 MetadataId = Alloc->GetMetadataId();
421 Если (MetadataId == TraceServices::IMetadataProvider::InvalidMetadataId)
423   Завершает вызов без значения
426 Вызывает check(InOutParams.MetadataProvider)
427 Вызывает check(InOutParams.DefinitionProvider)
428 Вызывает check(InOutParams.MetadataSchema)
430 Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderReadLock(*InOutParams.MetadataProvider);
431 Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*InOutParams.DefinitionProvider);
433 Вызывает InOutParams.MetadataProvider->EnumerateMetadata(Alloc->GetAllocThreadId(), MetadataId, [&InOutParams] (uint32 StackDepth, uint16 Type, const void* Data, uint32 Size) -> bool { if (Type == InOutParams.AssetMetadataType) { const auto Reader = InOutParams.MetadataSchema->Reader(); // Asset Name const auto AssetNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0); const auto AssetNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*AssetNameRef); if (AssetNameDef) { InOutParams.AssetName = AssetNameDef->Display; } // Class Name const auto ClassNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 1); const auto ClassNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*ClassNameRef); if (ClassNameDef) { InOutParams.ClassName = ClassNameDef->Display; } // Package Name const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2); const auto PackageNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef); if (PackageNameDef) { InOutParams.PackageName = PackageNameDef->Display; } return false; } return true; })
```

<a id="sym-974572"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata::__anon93f60b7f0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 436 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata::__anon93f60b7f0102(uint32 StackDepth, uint16 Type, const void* Data, uint32 Size)
```

Лямбда AST · строки 436–468

```
434 Захват лямбды — [&InOutParams]
437 Если (Type == InOutParams.AssetMetadataType)
439   Объявляет — const auto Reader = InOutParams.MetadataSchema->Reader();
442   Объявляет — const auto AssetNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0);
443   Объявляет — const auto AssetNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*AssetNameRef);
444   Если (AssetNameDef)
446     Записывает в InOutParams.AssetName значение AssetNameDef->Display
450   Объявляет — const auto ClassNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 1);
451   Объявляет — const auto ClassNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*ClassNameRef);
452   Если (ClassNameDef)
454     Записывает в InOutParams.ClassName значение ClassNameDef->Display
458   Объявляет — const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2);
459   Объявляет — const auto PackageNameDef = InOutParams.DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef);
460   Если (PackageNameDef)
462     Записывает в InOutParams.PackageName значение PackageNameDef->Display
465   Возвращает false
467 Возвращает true
```

<a id="sym-974573"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExportAllocations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 473 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::ExportAllocations(const FString & FilePath,const TArray<const TraceServices::IAllocationsProvider::FAllocation * > & Allocations,const TArray<FName> & ExportColumns)
```

AST · строки 473–605

```
478 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(Session);
479 Если (!AllocationsProvider)
481   Вызывает UE_LOGF(LogMemoryExporter, Error, "AllocationsProvider not available")
482   Возвращает false
485 Объявляет — const TraceServices::ICallstacksProvider* CallstacksProvider = TraceServices::ReadCallstacksProvider(Session);
486 Объявляет — const TraceServices::IMetadataProvider* MetadataProvider = TraceServices::ReadMetadataProvider(Session);
487 Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session);
489 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
490 Объявляет — TraceServices::FProviderReadScopeLock AllocProviderLock(*AllocationsProvider);
493 Объявляет — uint16 AssetMetadataType = TraceServices::IMetadataProvider::InvalidMetadataType;
494 Объявляет — const TraceServices::FMetadataSchema* MetadataSchema = nullptr;
495 Если (MetadataProvider)
497   Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderLock(*MetadataProvider);
498   Записывает в AssetMetadataType значение MetadataProvider->GetRegisteredMetadataType(TEXT("Asset"))
499   Если (AssetMetadataType != TraceServices::IMetadataProvider::InvalidMetadataType)
501     Записывает в MetadataSchema значение MetadataProvider->GetRegisteredMetadataSchema(AssetMetadataType)
503   Иначе
506     Записывает в MetadataProvider значение nullptr
509 Объявляет — const bool bCanAccessMetadata = MetadataProvider && MetadataSchema && DefinitionProvider;
511 Объявляет — FStopwatch Stopwatch;
512 Вызывает Stopwatch.Start()
514 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*FilePath));
515 Если (!ExportFileHandle)
517   Вызывает UE_LOGF(LogMemoryExporter, Error, "Failed to open file for writing: %ls", *FilePath)
518   Возвращает false
520 Объявляет — bool bIsCSV = FilePath.EndsWith(TEXT(".csv"));
521 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
523 Объявляет — constexpr uint64 PageSize = 65536;
525 Объявляет — FWriteColumnValueParams Params { PageSize, AllocationsProvider, MetadataProvider, MetadataSchema, DefinitionProvider, AssetMetadataType, };
536 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ExportColumns.Num(); ++ColumnIndex)
538   Если (ColumnIndex > 0)
540     Вызывает Writer.AppendSeparator()
542   Вызывает Writer.Append(ExportColumns[ColumnIndex].ToString())
544 Вызывает Writer.AppendLineEnd()
546 Объявляет — const uint32 NumAllocations = Allocations.Num();
547 Объявляет — uint32 NumWrittenAllocations = 0;
548 Объявляет — uint32 StepNumWrittenAllocations = 0;
549 Объявляет — int32 StepProgress = 0;
550 Объявляет — FStopwatch StepProgressStopwatch;
551 Вызывает StepProgressStopwatch.Start()
554 Перебор — for (const TraceServices::IAllocationsProvider::FAllocation* Alloc : Allocations)
557   Если (CallstacksProvider)
559     Записывает в Params.AllocCallstack значение CallstacksProvider->GetCallstack(Alloc->GetAllocCallstackId())
560     Записывает в Params.FreeCallstack значение CallstacksProvider->GetCallstack(Alloc->GetFreeCallstackId())
564   Если (bCanAccessMetadata)
566     Вызывает ExtractMetadata(Alloc, Params)
569   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ExportColumns.Num(); ++ColumnIndex)
571     Если (ColumnIndex > 0)
573       Вызывает Writer.AppendSeparator()
575     Вызывает WriteColumnValue(Writer, ExportColumns[ColumnIndex], Alloc, Params)
577   Вызывает Writer.AppendLineEnd()
579   Операция — ++NumWrittenAllocations
580   Объявляет — double Progress = ((double)NumWrittenAllocations / (double)NumAllocations) * 100.0f;
581   Объявляет — int32 RoundedProgress = FMath::FloorToInt32(Progress);
582   Если (RoundedProgress != StepProgress)
584     Вызывает StepProgressStopwatch.Stop()
585     Объявляет — const double Duration = StepProgressStopwatch.GetAccumulatedTime();
586     Объявляет — const double AllocsPerSecond = (double)(NumWrittenAllocations - StepNumWrittenAllocations) / Duration;
587     Вызывает UE_LOGF(LogMemoryExporter, Log, "Export progress: %i%% (%u / %u) -> %.0f allocs/s", RoundedProgress, NumWrittenAllocations, NumAllocations, AllocsPerSecond)
588     Записывает в StepNumWrittenAllocations значение NumWrittenAllocations
589     Записывает в StepProgress значение RoundedProgress
590     Вызывает StepProgressStopwatch.Restart()
593 Вызывает check(NumWrittenAllocations == NumAllocations)
595 Вызывает Writer.Flush()
596 Вызывает ExportFileHandle->Flush()
597 Вызывает ExportFileHandle.Reset()
599 Вызывает Stopwatch.Stop()
600 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
601 Объявляет — const double TotalAllocsPerSecond = (double)NumWrittenAllocations / TotalTime;
602 Вызывает UE_LOGF(LogMemoryExporter, Log, "Exported %d allocations to file in %.3fs (\"%ls\") -> %.0f allocs/s", NumWrittenAllocations, TotalTime, *FilePath, TotalAllocsPerSecond)
604 Возвращает true
```

<a id="sym-974574"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::GetTopFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 609 · function

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::GetTopFunction(const TraceServices::FCallstack * Callstack)
```

AST · строки 609–644

```
611 Если (!Callstack || Callstack->IsEmpty())
613   Возвращает UTF8TEXT("No Callstack Recorded")
616 Если (Callstack->Num() > 0)
618   Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(0);
619   Если (Frame && Frame->Symbol)
621     Объявляет — TUtf8StringBuilder<512> Builder;
624     Если (Frame->Symbol->Module)
626       Вызывает Builder.Append(Frame->Symbol->Module)
627       Вызывает Builder.Append(UTF8TEXTVIEW("!"))
629     Если (Frame->Symbol->Name)
631       Вызывает Builder.Append(Frame->Symbol->Name)
633     Иначе
636       Вызывает Builder.Appendf(UTF8TEXT("0x%llX"), Frame->Addr)
639     Возвращает Builder.ToString()
643 Возвращает UTF8TEXT("Empty Callstack")
```

<a id="sym-974575"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::GetTopSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 648 · function

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::GetTopSourceFile(const TraceServices::FCallstack * Callstack)
```

AST · строки 648–665

```
650 Если (!Callstack || Callstack->IsEmpty())
652   Возвращает UTF8TEXT("No Callstack Recorded")
655 Если (Callstack->Num() > 0)
657   Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(0);
658   Если (Frame && Frame->Symbol && Frame->Symbol->File)
660     Возвращает FUtf8String(Frame->Symbol->File)
664 Возвращает UTF8TEXT("Empty Callstack")
```

<a id="sym-974576"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FormatCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 669 · function

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::FormatCallstack(const TraceServices::FCallstack * Callstack)
```

AST · строки 669–714

```
671 Если (!Callstack || Callstack->IsEmpty())
673   Возвращает UTF8TEXT("No Callstack Recorded")
676 Объявляет — TUtf8StringBuilder<4096> Builder;
677 Объявляет — const uint32 NumFrames = Callstack->Num();
678 Вызывает check(NumFrames < 256)
680 Цикл — for (uint8 i = 0; i < NumFrames; ++i)
682   Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(i);
683   Если (Frame && Frame->Symbol)
685     Если (i > 0)
687       Вызывает Builder.Append(UTF8TEXTVIEW("/"))
691     Если (Frame->Symbol->Module)
693       Вызывает Builder.Append(Frame->Symbol->Module)
694       Вызывает Builder.Append(UTF8TEXTVIEW("!"))
696     Если (Frame->Symbol->Name)
698       Вызывает Builder.Append(Frame->Symbol->Name)
700     Иначе
703       Вызывает Builder.Appendf(UTF8TEXT("0x%llX"), Frame->Addr)
708 Если (Builder.Len() == 0)
710   Возвращает UTF8TEXT("Empty Callstack")
713 Возвращает Builder.ToString()
```

<a id="sym-974577"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::AppendCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 718 · function

```
void UE::Insights::MemoryProfiler::FMemoryExporter::AppendCallstack(FUtf8FileWriter & Writer,const TraceServices::FCallstack * Callstack)
```

AST · строки 718–763

```
720 Если (!Callstack || Callstack->IsEmpty())
722   Вызывает Writer.Append(UTF8TEXTVIEW("No Callstack Recorded"))
723   Завершает вызов без значения
726 Объявляет — const uint32 NumFrames = Callstack->Num();
727 Вызывает check(NumFrames < 256)
728 Объявляет — bool bIsEmpty = true;
730 Цикл — for (uint8 i = 0; i < NumFrames; ++i)
732   Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(i);
733   Если (Frame && Frame->Symbol)
735     Если (i > 0)
737       Вызывает Writer.Append(UTF8TEXTVIEW("/"))
741     Если (Frame->Symbol->Module)
743       Вызывает Writer.Append(Frame->Symbol->Module)
744       Вызывает Writer.Append(UTF8TEXTVIEW("!"))
746     Если (Frame->Symbol->Name)
748       Вызывает Writer.Append(Frame->Symbol->Name)
750     Иначе
753       Вызывает Writer.Appendf(UTF8TEXT("0x%llX"), Frame->Addr)
755     Записывает в bIsEmpty значение false
759 Если (bIsEmpty)
761   Вызывает Writer.Append(UTF8TEXTVIEW("Empty Callstack"))
```

<a id="sym-974578"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 767 · function

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName(const FString & BookmarkName,double & OutTime) const
```

AST · строки 767–804

```
769 Объявляет — const TraceServices::IBookmarkProvider& BookmarkProvider = TraceServices::ReadBookmarkProvider(Session);
771 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
773 Объявляет — const uint64 TotalBookmarks = BookmarkProvider.GetBookmarkCount();
774 Если (TotalBookmarks == 0)
776   Вызывает UE_LOGF(LogMemoryExporter, Warning, "No bookmarks found in trace")
777   Возвращает false
780 Объявляет — bool BookmarkExists = false;
781 Вызывает BookmarkProvider.EnumerateBookmarks( 0.0, std::numeric_limits<double>::max(), [&BookmarkName, &OutTime, &BookmarkExists] (const TraceServices::FBookmark& Bookmark) { if (Bookmark.Text && FCString::Strcmp(Bookmark.Text, *BookmarkName) == 0) { OutTime = Bookmark.Time; BookmarkExists = true; } })
794 Если (BookmarkExists)
796   Вызывает UE_LOGF(LogMemoryExporter, Log, "Found bookmark '%ls' at time %.3f", *BookmarkName, OutTime)
798 Иначе
800   Вызывает UE_LOGF(LogMemoryExporter, Warning, "Bookmark '%ls' not found", *BookmarkName)
803 Возвращает BookmarkExists
```

<a id="sym-974579"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName::__anon93f60b7f0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.cpp, строка 786 · function

```
UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName::__anon93f60b7f0202(const TraceServices::FBookmark& Bookmark)
```

Лямбда AST · строки 786–792

```
784 Захват лямбды — [&BookmarkName, &OutTime, &BookmarkExists]
787 Если (Bookmark.Text && FCString::Strcmp(Bookmark.Text, *BookmarkName) == 0)
789   Записывает в OutTime значение Bookmark.Time
790   Записывает в BookmarkExists значение true
```

<a id="sym-974580"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FMemoryExporter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 48 · prototype

```
UE::Insights::MemoryProfiler::FMemoryExporter::FMemoryExporter(const TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0975.md#sym-974563)

<a id="sym-974581"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::~FMemoryExporter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 49 · prototype

```
UE::Insights::MemoryProfiler::FMemoryExporter::~FMemoryExporter()
```

[Разбор связанной реализации](symbols-0975.md#sym-974564)

<a id="sym-974582"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExportMemoryAllocsAsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 54 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemoryExporter::ExportMemoryAllocsAsText(FExportMemoryAllocsParams & Params)
```

[Разбор связанной реализации](symbols-0975.md#sym-974568)

<a id="sym-974583"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 59 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::FindBookmarkByName(const FString & BookmarkName,double & OutTime) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974578)

<a id="sym-974584"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::InitDefaultColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 62 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::InitDefaultColumns()
```

[Разбор связанной реализации](symbols-0975.md#sym-974566)

<a id="sym-974585"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::InitAvailableColumns

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 63 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::InitAvailableColumns()
```

[Разбор связанной реализации](symbols-0975.md#sym-974565)

<a id="sym-974586"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::MakeColumnList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 64 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::MakeColumnList(const FString & InColumnsString,TArray<FName> & OutColumnList)
```

[Разбор связанной реализации](symbols-0975.md#sym-974567)

<a id="sym-974587"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::QueryAllocations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 66 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::QueryAllocations(const FExportMemoryAllocsParams & Params,TArray<const TraceServices::IAllocationsProvider::FAllocation * > & OutAllocations)
```

[Разбор связанной реализации](symbols-0975.md#sym-974569)

<a id="sym-974588"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExportAllocations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 70 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryExporter::ExportAllocations(const FString & FilePath,const TArray<const TraceServices::IAllocationsProvider::FAllocation * > & Allocations,const TArray<FName> & ExportColumns)
```

[Разбор связанной реализации](symbols-0975.md#sym-974573)

<a id="sym-974589"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::GetTopFunction

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 75 · prototype

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::GetTopFunction(const TraceServices::FCallstack * Callstack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974574)

<a id="sym-974590"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::GetTopSourceFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 76 · prototype

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::GetTopSourceFile(const TraceServices::FCallstack * Callstack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974575)

<a id="sym-974591"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::FormatCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 77 · prototype

```
FUtf8String UE::Insights::MemoryProfiler::FMemoryExporter::FormatCallstack(const TraceServices::FCallstack * Callstack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974576)

<a id="sym-974592"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::AppendCallstack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 78 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::AppendCallstack(FUtf8FileWriter & InWriter,const TraceServices::FCallstack * Callstack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974577)

<a id="sym-974593"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 95 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::ExtractMetadata(const TraceServices::IAllocationsProvider::FAllocation * Alloc,FWriteColumnValueParams & InOutParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 566](symbols-0975.md#sym-974573)

<a id="sym-974594"></a>

## UE::Insights::MemoryProfiler::FMemoryExporter::WriteColumnValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryExporter.h, строка 99 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryExporter::WriteColumnValue(FUtf8FileWriter & InWriter,const FName & InColumnId,const TraceServices::IAllocationsProvider::FAllocation * Alloc,const FWriteColumnValueParams & InParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 575](symbols-0975.md#sym-974573)

<a id="sym-974595"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.cpp, строка 19 · function

```
bool UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

AST · строки 19–57

```
21 Если (Input.IsNumeric() && !Input.Contains(TEXT(".")))
23   Записывает в Output значение FCString::Atoi(*Input)
24   Возвращает true
27 Объявляет — int32 Pos = Input.Find(TEXT(" (id:"));
28 Объявляет — FString ThreadName = Input;
29 Если (Pos > 0)
31   Записывает в ThreadName значение Input.Left(Pos)
34 Объявляет — bool bIsFound = false;
35 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
36 Если (Session.IsValid())
38   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
39   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
41   Вызывает ThreadProvider.EnumerateThreads([&ThreadName, &Output, &bIsFound](const TraceServices::FThreadInfo& ThreadInfo) { if (FCString::Strcmp(ThreadInfo.Name, *ThreadName) == 0) { Output = ThreadInfo.Id; bIsFound = true; } })
51 Если (!bIsFound)
53   Записывает в OutError значение LOCTEXT("NoThreadFound", "No thread with this name was found!")
56 Возвращает bIsFound
```

<a id="sym-974596"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert::__anonb5c81b270102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.cpp, строка 42 · function

```
UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert::__anonb5c81b270102(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 42–48

```
41 Захват лямбды — [&ThreadName, &Output, &bIsFound]
43 Если (FCString::Strcmp(ThreadInfo.Name, *ThreadName) == 0)
45   Записывает в Output значение ThreadInfo.Id
46   Записывает в bIsFound значение true
```

<a id="sym-974597"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.cpp, строка 61 · function

```
FText UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "FThreadConverterTooltipText", "Enter the name or the id of the thread.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("FThreadConverterTooltipText", "Enter the name or the id of the thread.")
```

<a id="sym-974598"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.cpp, строка 68 · function

```
FText UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "FThreadConverterHint", "Start typing or press arrow down or up to see options.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("FThreadConverterHint", "Start typing or press arrow down or up to see options.")
```

<a id="sym-974599"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.h, строка 14 · prototype

```
bool UE::Insights::MemoryProfiler::FThreadFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974595)

<a id="sym-974600"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.h, строка 15 · prototype

```
FText UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974597)

<a id="sym-974601"></a>

## UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryFiltersValueConverters.h, строка 16 · prototype

```
FText UE::Insights::MemoryProfiler::FThreadFilterValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974598)

<a id="sym-974602"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::FMemoryTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 50 · function

```
UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::FMemoryTimingViewCommands()
```

AST · строки 50–57

```
51 Инициализирует — : TCommands<FMemoryTimingViewCommands>( TEXT("MemoryTimingViewCommands"), NSLOCTEXT("Contexts", "MemoryTimingViewCommands", "Insights - Timing View - Memory"), NAME_None, FInsightsStyle::GetStyleSetName())
56 Пустое тело функции.
```

<a id="sym-974603"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::~FMemoryTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 61 · function

```
UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::~FMemoryTimingViewCommands()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-974604"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 69 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::RegisterCommands()
```

AST · строки 69–76

```
71 Вызывает UI_COMMAND(ShowHideAllMemoryTracks, "Memory Tracks", "Shows/hides the Memory tracks.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::M))
```

<a id="sym-974605"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::FMemorySharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 83 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::MemoryProfiler::FMemorySharedState::FMemorySharedState()
```

AST · строки 83–89

```
85 Вызывает InitMemoryRules()
87 Записывает в CurrentQueryTarget значение MakeShared<FQueryTargetWindowSpec>(FQueryTargetWindowSpec::NewWindow, LOCTEXT("NewWindow", "New Window"))
88 Вызывает QueryTargetSpecs.Add(CurrentQueryTarget)
```

<a id="sym-974606"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::~FMemorySharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 93 · function

```
UE::Insights::MemoryProfiler::FMemorySharedState::~FMemorySharedState()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-974607"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ResetMemoryTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 99 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ResetMemoryTags()
```

AST · строки 99–110

```
101 Вызывает TagList.Reset()
103 Вызывает Trackers.Reset()
104 Записывает в DefaultTracker значение nullptr
105 Записывает в PlatformTracker значение nullptr
107 Вызывает TagSets.Reset()
108 Записывает в NumSyncedTagSets значение 0
109 Записывает в NumValidTagSets значение 0
```

<a id="sym-974608"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::UpdateMemoryTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 114 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::UpdateMemoryTags()
```

AST · строки 114–124

```
116 Вызывает TagList.Update()
118 Если (!DefaultTracker)
120   Вызывает SyncTrackers()
123 Вызывает UpdateTagSets()
```

<a id="sym-974609"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ResetTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 128 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ResetTimingView()
```

AST · строки 128–145

```
130 Записывает в MainGraphTrack значение nullptr
131 Записывает в LiveAllocsGraphTrack значение nullptr
132 Записывает в AllocFreeGraphTrack значение nullptr
133 Записывает в SwapMemoryGraphTrack значение nullptr
134 Записывает в PageSwapGraphTrack значение nullptr
135 Вызывает AllTracks.Reset()
136 Перебор — for (FMemoryTag* TagPtr : TagList.GetTags())
138   Вызывает TagPtr->RemoveAllTracks()
141 Записывает в bShowHideAllMemoryTracks значение true
143 Вызывает CreatedDefaultTracks.Reset()
144 Записывает в LastTagCountForDefaultTracks значение 0
```

<a id="sym-974610"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 149 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 149–158

```
151 Объявляет — TimingProfiler::STimingView* TimingView = GetTimingView().Get();
152 Если (&InSession != TimingView)
154   Завершает вызов без значения
157 Вызывает ResetTimingView()
```

<a id="sym-974611"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 162 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 162–171

```
164 Объявляет — TimingProfiler::STimingView* TimingView = GetTimingView().Get();
165 Если (&InSession != TimingView)
167   Завершает вызов без значения
170 Вызывает ResetTimingView()
```

<a id="sym-974612"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 175 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 175–313

```
177 Объявляет — TimingProfiler::STimingView* TimingView = GetTimingView().Get();
178 Если (&InSession != TimingView)
180   Завершает вызов без значения
183 Объявляет — bool bHasAllocationEvents = false;
184 Объявляет — bool bHasSwapOpEvents = false;
186 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
187 Если (Session.IsValid())
189   Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
190   Если (AllocationsProvider)
192     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AllocationsProvider);
193     Записывает в bHasAllocationEvents значение AllocationsProvider->IsInitialized() && AllocationsProvider->HasAllocationEvents()
194     Записывает в bHasSwapOpEvents значение AllocationsProvider->IsInitialized() && AllocationsProvider->HasSwapOpEvents()
198 Объявляет — constexpr int32 GraphTrackOrder = FTimingTrackOrder::First + FTimingTrackOrder::GroupRange / 2;
200 Если (!MainGraphTrack.IsValid())
202   Записывает в MainGraphTrack значение CreateMemoryGraphTrack()
203   Вызывает check(MainGraphTrack)
205   Вызывает MainGraphTrack->SetOrder(GraphTrackOrder)
206   Вызывает MainGraphTrack->SetName(TEXT("MAIN MEMORY GRAPH"))
208   Вызывает MainGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MaxTotalMem)
209   Вызывает MainGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MinTotalMem)
211   Вызывает MainGraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
213   Вызывает MainGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 100.0f)
214   Вызывает MainGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 200.0f)
215   Вызывает MainGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 400.0f)
216   Вызывает MainGraphTrack->SetCurrentTrackHeight(TrackHeightMode)
218   Вызывает TimingView->InvalidateScrollableTracksOrder()
221 Если (!LiveAllocsGraphTrack.IsValid() && bHasAllocationEvents)
223   Записывает в LiveAllocsGraphTrack значение CreateMemoryGraphTrack()
224   Вызывает check(LiveAllocsGraphTrack)
226   Вызывает LiveAllocsGraphTrack->SetOrder(GraphTrackOrder + 1)
227   Вызывает LiveAllocsGraphTrack->SetName(TEXT("Live Allocation Count"))
228   Вызывает LiveAllocsGraphTrack->SetLabelUnit(EGraphTrackLabelUnit::Count, 0)
230   Вызывает LiveAllocsGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MaxLiveAllocs)
231   Вызывает LiveAllocsGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MinLiveAllocs)
233   Вызывает LiveAllocsGraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
235   Вызывает LiveAllocsGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 50.0f)
236   Вызывает LiveAllocsGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 100.0f)
237   Вызывает LiveAllocsGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 200.0f)
238   Вызывает LiveAllocsGraphTrack->SetCurrentTrackHeight(TrackHeightMode)
240   Вызывает TimingView->InvalidateScrollableTracksOrder()
243 Если (!AllocFreeGraphTrack.IsValid() && bHasAllocationEvents)
245   Записывает в AllocFreeGraphTrack значение CreateMemoryGraphTrack()
246   Вызывает check(AllocFreeGraphTrack)
248   Вызывает AllocFreeGraphTrack->SetOrder(GraphTrackOrder + 2)
249   Вызывает AllocFreeGraphTrack->SetName(TEXT("Alloc/Free Event Count"))
250   Вызывает AllocFreeGraphTrack->SetLabelUnit(EGraphTrackLabelUnit::Count, 0)
252   Вызывает AllocFreeGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::AllocEvents)
253   Вызывает AllocFreeGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::FreeEvents)
255   Вызывает AllocFreeGraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
257   Вызывает AllocFreeGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 50.0f)
258   Вызывает AllocFreeGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 100.0f)
259   Вызывает AllocFreeGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 200.0f)
260   Вызывает AllocFreeGraphTrack->SetCurrentTrackHeight(TrackHeightMode)
262   Вызывает TimingView->InvalidateScrollableTracksOrder()
265 Если (!SwapMemoryGraphTrack.IsValid() && bHasSwapOpEvents)
267   Записывает в SwapMemoryGraphTrack значение CreateMemoryGraphTrack()
268   Вызывает check(SwapMemoryGraphTrack)
270   Вызывает SwapMemoryGraphTrack->SetOrder(GraphTrackOrder + 3)
271   Вызывает SwapMemoryGraphTrack->SetName(TEXT("Swap Memory Graph"))
273   Вызывает SwapMemoryGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MaxSwapMem)
274   Вызывает SwapMemoryGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MinSwapMem)
275   Вызывает SwapMemoryGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MaxCompressedSwapMem)
276   Вызывает SwapMemoryGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::MinCompressedSwapMem)
277   Вызывает SwapMemoryGraphTrack->SetLabelUnit(EGraphTrackLabelUnit::MiB, 1)
279   Вызывает SwapMemoryGraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
281   Вызывает SwapMemoryGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 50.0f)
282   Вызывает SwapMemoryGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 100.0f)
283   Вызывает SwapMemoryGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 200.0f)
284   Вызывает SwapMemoryGraphTrack->SetCurrentTrackHeight(TrackHeightMode)
286   Вызывает TimingView->InvalidateScrollableTracksOrder()
289 Если (!PageSwapGraphTrack.IsValid() && bHasSwapOpEvents)
291   Записывает в PageSwapGraphTrack значение CreateMemoryGraphTrack()
292   Вызывает check(PageSwapGraphTrack)
294   Вызывает PageSwapGraphTrack->SetOrder(GraphTrackOrder + 4)
295   Вызывает PageSwapGraphTrack->SetName(TEXT("Page In/Out Event Count"))
296   Вызывает PageSwapGraphTrack->SetLabelUnit(EGraphTrackLabelUnit::Count, 0)
298   Вызывает PageSwapGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::PageInEvents)
299   Вызывает PageSwapGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::PageOutEvents)
300   Вызывает PageSwapGraphTrack->AddTimelineSeries(FAllocationsGraphSeries::ETimeline::SwapFreeEvents)
302   Вызывает PageSwapGraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
304   Вызывает PageSwapGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 50.0f)
305   Вызывает PageSwapGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 100.0f)
306   Вызывает PageSwapGraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 200.0f)
307   Вызывает PageSwapGraphTrack->SetCurrentTrackHeight(TrackHeightMode)
309   Вызывает TimingView->InvalidateScrollableTracksOrder()
312 Вызывает CreateDefaultTracks()
```

<a id="sym-974613"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateDefaultTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 317 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateDefaultTracks()
```

AST · строки 317–374

```
319 Если (!DefaultTracker)
321   Завершает вызов без значения
324 Объявляет — const auto Tags = TagList.GetTags();
325 Если (Tags.Num() == LastTagCountForDefaultTracks)
328   Завершает вызов без значения
330 Записывает в LastTagCountForDefaultTracks значение Tags.Num()
332 Объявляет — static const TCHAR* DefaultTags[] = { TEXT("Total"), TEXT("TrackedTotal"), TEXT("Untracked"), TEXT("Meshes"), TEXT("Textures"), TEXT("Physics"), TEXT("Audio"), TEXT("Animation"), TEXT("Lumen"), TEXT("Nanite"), TEXT("ProgramSize"), TEXT("RenderTargets"), TEXT("SceneRender"), TEXT("UObject") };
349 Объявляет — constexpr int32 DefaultTagCount = UE_ARRAY_COUNT(DefaultTags);
351 Если (CreatedDefaultTracks.Num() != DefaultTagCount)
353   Вызывает CreatedDefaultTracks.Init(false, DefaultTagCount)
356 Объявляет — const FMemoryTrackerId DefaultTrackerId = DefaultTracker->GetId();
358 Цикл — for (int32 DefaultTagIndex = 0; DefaultTagIndex < DefaultTagCount; ++DefaultTagIndex)
360   Если (!CreatedDefaultTracks[DefaultTagIndex])
362     Перебор — for (const FMemoryTag* Tag : Tags)
364       Если (Tag->GetTrackerId() == DefaultTrackerId && // is it used by the default tracker? Tag->GetGraphTracks().Num() == 0 && // a graph isn't already added for this LLM tag? FCString::Stricmp(*Tag->GetStatName(), DefaultTags[DefaultTagIndex]) == 0)
368         Вызывает CreateMemTagGraphTrack(DefaultTrackerId, Tag->GetId())
369         Записывает в CreatedDefaultTracks[DefaultTagIndex] значение true
```

<a id="sym-974614"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::TrackersToString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 378 · function

```
FString UE::Insights::MemoryProfiler::FMemorySharedState::TrackersToString(uint64 Flags,const TCHAR * Conjunction) const
```

AST · строки 378–402

```
380 Объявляет — FString Str;
381 Если (Flags != 0)
383   Перебор — for (const TSharedPtr<FMemoryTracker>& Tracker : Trackers)
385     Объявляет — const uint64 TrackerFlag = FMemoryTracker::AsFlag(Tracker->GetId());
386     Если ((Flags & TrackerFlag) != 0)
388       Если (!Str.IsEmpty())
390         Вызывает Str.Append(Conjunction)
392       Вызывает Str.Append(Tracker->GetName())
393       Обновляет Flags операцией &= с ~TrackerFlag
394       Если (Flags == 0)
396         Выходит из ближайшего цикла или switch — break;
401 Возвращает Str
```

<a id="sym-974615"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 406 · function

```
const FMemoryTracker * UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById(FMemoryTrackerId InMemTrackerId) const
```

AST · строки 406–410

```
408 Объявляет — const TSharedPtr<FMemoryTracker>* TrackerPtr = Trackers.FindByPredicate([InMemTrackerId](TSharedPtr<FMemoryTracker>& Tracker) { return Tracker->GetId() == InMemTrackerId; });
409 Возвращает TrackerPtr ? TrackerPtr->Get() : nullptr
```

<a id="sym-974616"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById::__anone2ae731e0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 408 · function

```
UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById::__anone2ae731e0102(TSharedPtr<FMemoryTracker>& Tracker)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — [InMemTrackerId]
408 Возвращает Tracker->GetId() == InMemTrackerId
```

<a id="sym-974617"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 414 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers()
```

AST · строки 414–452

```
416 Записывает в DefaultTracker значение nullptr
417 Записывает в PlatformTracker значение nullptr
418 Вызывает Trackers.Reset()
420 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
421 Если (Session.IsValid())
423   Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
424   Если (MemoryProvider)
427     Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
428     Вызывает MemoryProvider->EnumerateTrackers([this](const TraceServices::FMemoryTrackerInfo& Tracker) { Trackers.Add(MakeShared<FMemoryTracker>(Tracker.Id, Tracker.Name)); })
434     Вызывает Trackers.Sort([](const TSharedPtr<FMemoryTracker>& A, const TSharedPtr<FMemoryTracker>& B) { return A->GetId() < B->GetId(); })
438 Если (Trackers.Num() > 0)
440   Перебор — for (const TSharedPtr<FMemoryTracker>& Tracker : Trackers)
442     Если (FCString::Stricmp(*Tracker->GetName(), TEXT("Default")) == 0)
444       Записывает в DefaultTracker значение Tracker
446     Если (FCString::Stricmp(*Tracker->GetName(), TEXT("Platform")) == 0)
448       Записывает в PlatformTracker значение Tracker
```

<a id="sym-974618"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers::__anone2ae731e0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 429 · function

```
UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers::__anone2ae731e0202(const TraceServices::FMemoryTrackerInfo& Tracker)
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [this]
430 Вызывает Trackers.Add(MakeShared<FMemoryTracker>(Tracker.Id, Tracker.Name))
```

<a id="sym-974619"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers::__anone2ae731e0302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 434 · function

```
UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers::__anone2ae731e0302(const TSharedPtr<FMemoryTracker>& A, const TSharedPtr<FMemoryTracker>& B)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — []
434 Возвращает A->GetId() < B->GetId()
```

<a id="sym-974620"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 456 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets()
```

AST · строки 456–496

```
458 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
459 Если (Session.IsValid())
461   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
462   Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
463   Если (MemoryProvider)
465     Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
467     Объявляет — const uint32 NumProviderTagSets = MemoryProvider->GetTagSetCount();
468     Если (NumProviderTagSets != NumSyncedTagSets)
470       Записывает в NumSyncedTagSets значение NumProviderTagSets
471       Вызывает MemoryProvider->EnumerateTagSets([this](const TraceServices::FMemoryTagSetInfo& TagSet) { int32 Index = (int32)TagSet.Id; if (Index >= 0) { if (TagSets.Num() <= Index) { TagSets.AddDefaulted(Index - TagSets.Num() + 1); } if (!TagSets[Index].IsValid()) { ++NumValidTagSets; } TagSets[Index] = MakeShared<FMemoryTagSet>(static_cast<FMemoryTagSetId>(TagSet.Id), TagSet.Name); } })
490 Иначе
492   Вызывает TagSets.Reset()
493   Записывает в NumSyncedTagSets значение 0
494   Записывает в NumValidTagSets значение 0
```

<a id="sym-974621"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets::__anone2ae731e0402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 472 · function

```
UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets::__anone2ae731e0402(const TraceServices::FMemoryTagSetInfo& TagSet)
```

Лямбда AST · строки 472–486

```
471 Захват лямбды — [this]
473 Объявляет — int32 Index = (int32)TagSet.Id;
474 Если (Index >= 0)
476   Если (TagSets.Num() <= Index)
478     Вызывает TagSets.AddDefaulted(Index - TagSets.Num() + 1)
480   Если (!TagSets[Index].IsValid())
482     Операция — ++NumValidTagSets
484   Записывает в TagSets[Index] значение MakeShared<FMemoryTagSet>(static_cast<FMemoryTagSetId>(TagSet.Id), TagSet.Name)
```

<a id="sym-974622"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::EnumerateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 500 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::EnumerateTagSets(TFunctionRef<void (const FMemoryTagSet & InTagSet)> Callback) const
```

AST · строки 500–509

```
502 Перебор — for (const TSharedPtr<FMemoryTagSet>& TagSet : TagSets)
504   Если (TagSet.IsValid())
506     Вызывает Callback(*TagSet)
```

<a id="sym-974623"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTagSetById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 513 · function

```
const FMemoryTagSet * UE::Insights::MemoryProfiler::FMemorySharedState::GetTagSetById(FMemoryTagSetId InMemTagSetId) const
```

AST · строки 513–516

```
515 Возвращает (int32)InMemTagSetId >= 0 && (int32)InMemTagSetId < TagSets.Num() ? TagSets[(int32)InMemTagSetId].Get() : nullptr
```

<a id="sym-974624"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetTrackHeightMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 520 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetTrackHeightMode(EMemoryTrackHeightMode InTrackHeightMode)
```

AST · строки 520–528

```
522 Записывает в TrackHeightMode значение InTrackHeightMode
524 Перебор — for (TSharedPtr<FMemoryGraphTrack>& GraphTrack : AllTracks)
526   Вызывает GraphTrack->SetCurrentTrackHeight(InTrackHeightMode)
```

<a id="sym-974625"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 532 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 532–545

```
534 Объявляет — TimingProfiler::STimingView* TimingView = GetTimingView().Get();
535 Если (&InSession != TimingView)
537   Завершает вызов без значения
540 Вызывает InOutMenuBuilder.BeginSection("Memory", LOCTEXT("ContextMenu_Section_Memory", "Memory"))
542 Вызывает InOutMenuBuilder.AddMenuEntry(FMemoryTimingViewCommands::Get().ShowHideAllMemoryTracks)
544 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-974626"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 549 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::BindCommands()
```

AST · строки 549–567

```
551 Вызывает FMemoryTimingViewCommands::Register()
553 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
554 Если (!TimingView)
556   Завершает вызов без значения
559 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
560 Вызывает ensure(CommandList.IsValid())
562 Вызывает CommandList->MapAction( FMemoryTimingViewCommands::Get().ShowHideAllMemoryTracks, FExecuteAction::CreateSP(this, &FMemorySharedState::ShowHideAllMemoryTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMemorySharedState::IsAllMemoryTracksToggleOn))
```

<a id="sym-974627"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetAllMemoryTracksToggle

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 571 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetAllMemoryTracksToggle(bool bOnOff)
```

AST · строки 571–585

```
573 Записывает в bShowHideAllMemoryTracks значение bOnOff
575 Перебор — for (TSharedPtr<FMemoryGraphTrack>& GraphTrack : AllTracks)
577   Вызывает GraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
580 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
581 Если (TimingView)
583   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-974628"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetNextMemoryGraphTrackOrder

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 589 · function

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::GetNextMemoryGraphTrackOrder()
```

AST · строки 589–597

```
591 Объявляет — int32 Order = FTimingTrackOrder::Memory;
592 Перебор — for (const TSharedPtr<FMemoryGraphTrack>& GraphTrack : AllTracks)
594   Записывает в Order значение FMath::Max(Order, GraphTrack->GetOrder() + 1)
596 Возвращает Order
```

<a id="sym-974629"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 601 · function

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemoryGraphTrack()
```

AST · строки 601–628

```
603 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
604 Если (!TimingView.IsValid())
606   Возвращает nullptr
609 Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrack = MakeShared<FMemoryGraphTrack>(*this);
611 Объявляет — const int32 Order = GetNextMemoryGraphTrackOrder();
612 Вызывает GraphTrack->SetOrder(Order)
613 Вызывает GraphTrack->SetName(TEXT("Memory Graph"))
614 Вызывает GraphTrack->SetVisibilityFlag(bShowHideAllMemoryTracks)
616 Вызывает GraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 100.0f)
617 Вызывает GraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 300.0f)
618 Вызывает GraphTrack->SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 600.0f)
619 Вызывает GraphTrack->SetCurrentTrackHeight(TrackHeightMode)
621 Вызывает GraphTrack->SetLabelUnit(EGraphTrackLabelUnit::MiB, 1)
622 Вызывает GraphTrack->EnableAutoZoom()
624 Вызывает TimingView->AddScrollableTrack(GraphTrack)
625 Вызывает AllTracks.Add(GraphTrack)
627 Возвращает GraphTrack
```

<a id="sym-974630"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 632 · function

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemoryGraphTrack(TSharedPtr<FMemoryGraphTrack> GraphTrack)
```

AST · строки 632–668

```
634 Если (!GraphTrack)
636   Возвращает 0
639 Если (GraphTrack == MainGraphTrack)
641   Вызывает RemoveTrackFromMemTags(GraphTrack)
642   Вызывает GraphTrack->RemoveAllMemTagSeries()
643   Если (GraphTrack->GetSeries().Num() == 0)
645     Вызывает GraphTrack->Hide()
646     Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
647     Если (TimingView)
649       Вызывает TimingView->HandleTrackVisibilityChanged()
652   Возвращает -1
655 Если (AllTracks.Remove(GraphTrack))
657   Вызывает RemoveTrackFromMemTags(GraphTrack)
658   Вызывает GraphTrack->RemoveAllMemTagSeries()
659   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
660   Если (TimingView)
662     Вызывает TimingView->RemoveTrack(GraphTrack)
664   Возвращает 1
667 Возвращает 0
```

<a id="sym-974631"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveTrackFromMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 672 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::RemoveTrackFromMemTags(TSharedPtr<FMemoryGraphTrack> & GraphTrack)
```

AST · строки 672–686

```
674 Перебор — for (TSharedPtr<FGraphSeries>& Series : GraphTrack->GetSeries())
676   Если (Series->Is<FMemTagGraphSeries>())
678     Объявляет — FMemTagGraphSeries& MemTagSeries = Series->As<FMemTagGraphSeries>();
679     Объявляет — FMemoryTag* TagPtr = TagList.GetTagById(MemTagSeries.GetTrackerId(), MemTagSeries.GetTagId());
680     Если (TagPtr)
682       Вызывает TagPtr->RemoveTrack(GraphTrack)
```

<a id="sym-974632"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 690 · function

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::GetMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

AST · строки 690–713

```
692 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
693 Если (!TimingView.IsValid())
695   Возвращает nullptr
698 Объявляет — FMemoryTag* TagPtr = TagList.GetTagById(InMemTrackerId, InMemTagId);
699 Если (TagPtr)
701   Перебор — for (TSharedPtr<FMemoryGraphTrack> MemoryGraph : TagPtr->GetGraphTracks())
703     Если (MemoryGraph != MainGraphTrack && MemoryGraph->GetSeries().Num() == 1 && MemoryGraph->GetSeries()[0]->Is<FMemTagGraphSeries>())
707       Возвращает MemoryGraph
712 Возвращает nullptr
```

<a id="sym-974633"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 717 · function

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

AST · строки 717–816

```
719 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
720 Если (!TimingView.IsValid())
722   Возвращает nullptr
725 Объявляет — FMemoryTag* TagPtr = TagList.GetTagById(InMemTrackerId, InMemTagId);
726 Объявляет — FMemoryTagSetId MemTagSetId = FMemoryTagSet::InvalidTagSetId;
728 Объявляет — FString SeriesName;
729 Если (TagPtr)
731   Объявляет — const FMemoryTracker* Tracker = GetTrackerById(InMemTrackerId);
732   Если (Tracker && Tracker != DefaultTracker.Get())
734     Записывает в SeriesName значение FString::Printf(TEXT("LLM %s (%s)"), *TagPtr->GetStatFullName(), *Tracker->GetName())
736   Иначе
738     Записывает в SeriesName значение FString::Printf(TEXT("LLM %s"), *TagPtr->GetStatFullName())
740   Записывает в MemTagSetId значение TagPtr->GetTagSetId()
742 Иначе
744   Записывает в SeriesName значение FString::Printf(TEXT("Unknown LLM Tag (tag id: 0x%llX, tracker id: %i)"), uint64(InMemTagId), int32(InMemTrackerId))
747 Объявляет — const FLinearColor Color = TagPtr ? TagPtr->GetColor() : FLinearColor(0.5f, 0.5f, 0.5f, 1.0f);
748 Объявляет — const FLinearColor BorderColor(FMath::Min(Color.R + 0.4f, 1.0f), FMath::Min(Color.G + 0.4f, 1.0f), FMath::Min(Color.B + 0.4f, 1.0f), 1.0f);
751 Если (MainGraphTrack.IsValid())
753   Объявляет — TSharedPtr<FMemoryGraphSeries> Series = MainGraphTrack->AddMemTagSeries(InMemTrackerId, MemTagSetId, InMemTagId);
754   Вызывает Series->SetName(SeriesName)
755   Вызывает Series->SetColor(Color, BorderColor, Color.CopyWithNewOpacity(0.1f))
756   Вызывает Series->DisableAutoZoom()
757   Вызывает Series->SetScaleY(0.0000002)
759   Если (TagPtr)
761     Вызывает TagPtr->AddTrack(MainGraphTrack)
764   Вызывает MainGraphTrack->Show()
765   Вызывает TimingView->HandleTrackVisibilityChanged()
768 Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrackPtr = GetMemTagGraphTrack(InMemTrackerId, InMemTagId);
770 Если (!GraphTrackPtr.IsValid())
773   Записывает в GraphTrackPtr значение MakeShared<FMemoryGraphTrack>(*this)
774   Объявляет — FMemoryGraphTrack& GraphTrack = *GraphTrackPtr;
776   Вызывает GraphTrack.SetVisibleOptions(GraphTrack.GetVisibleOptions() | EGraphOptions::AutoZoomIncludesBaseline | EGraphOptions::AutoZoomIncludesThresholds)
777   Вызывает GraphTrack.SetEditableOptions(GraphTrack.GetEditableOptions() | EGraphOptions::AutoZoomIncludesBaseline | EGraphOptions::AutoZoomIncludesThresholds)
778   Вызывает GraphTrack.SetEnabledOptions(GraphTrack.GetEnabledOptions() | EGraphOptions::ShowThresholds)
780   Объявляет — const int32 Order = GetNextMemoryGraphTrackOrder();
781   Вызывает GraphTrack.SetOrder(Order)
782   Вызывает GraphTrack.SetName(SeriesName)
783   Вызывает GraphTrack.Show()
785   Вызывает GraphTrack.SetAvailableTrackHeight(EMemoryTrackHeightMode::Small, 32.0f)
786   Вызывает GraphTrack.SetAvailableTrackHeight(EMemoryTrackHeightMode::Medium, 100.0f)
787   Вызывает GraphTrack.SetAvailableTrackHeight(EMemoryTrackHeightMode::Large, 200.0f)
788   Вызывает GraphTrack.SetCurrentTrackHeight(TrackHeightMode)
790   Вызывает GraphTrack.EnableAutoZoom()
793   Объявляет — TSharedPtr<FMemTagGraphSeries> Series = GraphTrack.AddMemTagSeries(InMemTrackerId, MemTagSetId, InMemTagId);
794   Вызывает Series->SetName(SeriesName)
795   Вызывает Series->SetColor(Color, BorderColor)
796   Вызывает Series->SetBaselineY(GraphTrack.GetHeight() - 1.0f)
797   Вызывает Series->EnableAutoZoom()
799   Если (TagPtr)
801     Вызывает TagPtr->AddTrack(GraphTrackPtr)
805   Вызывает TimingView->AddScrollableTrack(GraphTrackPtr)
807   Вызывает AllTracks.Add(GraphTrackPtr)
809 Иначе
811   Вызывает GraphTrackPtr->Show()
812   Вызывает TimingView->HandleTrackVisibilityChanged()
815 Возвращает GraphTrackPtr
```

<a id="sym-974634"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 820 · function

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

AST · строки 820–855

```
822 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
823 Если (!TimingView.IsValid())
825   Возвращает -1
828 Объявляет — int32 TrackCount = 0;
830 Объявляет — FMemoryTag* TagPtr = TagList.GetTagById(InMemTrackerId, InMemTagId);
831 Если (TagPtr)
833   Перебор — for (TSharedPtr<FMemoryGraphTrack> GraphTrack : TagPtr->GetGraphTracks())
835     Вызывает GraphTrack->RemoveMemTagSeries(InMemTrackerId, TagPtr->GetTagSetId(), InMemTagId)
836     Если (GraphTrack->GetSeries().Num() == 0)
838       Если (GraphTrack == MainGraphTrack)
840         Вызывает GraphTrack->Hide()
841         Вызывает TimingView->HandleTrackVisibilityChanged()
843       Иначе
845         Операция — ++TrackCount
846         Вызывает AllTracks.Remove(GraphTrack)
847         Вызывает TimingView->RemoveTrack(GraphTrack)
851   Вызывает TagPtr->RemoveAllTracks()
854 Возвращает TrackCount
```

<a id="sym-974635"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveAllMemTagGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 859 · function

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveAllMemTagGraphTracks()
```

AST · строки 859–899

```
861 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
862 Если (!TimingView.IsValid())
864   Возвращает -1
867 Объявляет — int32 TrackCount = 0;
869 Объявляет — TArray<TSharedPtr<FMemoryGraphTrack>> TracksToRemove;
870 Перебор — for (TSharedPtr<FMemoryGraphTrack>& GraphTrack : AllTracks)
872   Вызывает GraphTrack->RemoveAllMemTagSeries()
873   Если (GraphTrack->GetSeries().Num() == 0)
875     Если (GraphTrack == MainGraphTrack)
877       Вызывает GraphTrack->Hide()
878       Вызывает TimingView->HandleTrackVisibilityChanged()
880     Иначе
882       Операция — ++TrackCount
883       Вызывает TimingView->RemoveTrack(GraphTrack)
884       Вызывает TracksToRemove.Add(GraphTrack)
888 Перебор — for (TSharedPtr<FMemoryGraphTrack>& GraphTrack : TracksToRemove)
890   Вызывает AllTracks.Remove(GraphTrack)
893 Перебор — for (FMemoryTag* TagPtr : TagList.GetTags())
895   Вызывает TagPtr->RemoveAllTracks()
898 Возвращает TrackCount
```

<a id="sym-974636"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ToggleMemTagGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 903 · function

```
TSharedPtr<FMemoryGraphSeries> UE::Insights::MemoryProfiler::FMemorySharedState::ToggleMemTagGraphSeries(TSharedPtr<FMemoryGraphTrack> InGraphTrack,FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

AST · строки 903–951

```
905 Если (!InGraphTrack.IsValid())
907   Возвращает nullptr
910 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
911 Если (!TimingView.IsValid())
913   Возвращает nullptr
916 Объявляет — FMemoryTag* TagPtr = TagList.GetTagById(InMemTrackerId, InMemTagId);
917 Объявляет — FMemoryTagSetId TagSetId = TagPtr ? TagPtr->GetTagSetId() : FMemoryTagSet::InvalidTagSetId;
919 Объявляет — TSharedPtr<FMemoryGraphSeries> Series = InGraphTrack->GetMemTagSeries(InMemTrackerId, TagSetId, InMemTagId);
920 Если (Series.IsValid())
923   Вызывает InGraphTrack->RemoveMemTagSeries(InMemTrackerId, TagSetId, InMemTagId)
924   Вызывает InGraphTrack->SetDirtyFlag()
925   Вызывает TimingView->HandleTrackVisibilityChanged()
927   Если (TagPtr)
929     Вызывает TagPtr->RemoveTrack(InGraphTrack)
932   Возвращает nullptr
934 Иначе
937   Записывает в Series значение InGraphTrack->AddMemTagSeries(InMemTrackerId, TagSetId, InMemTagId)
938   Вызывает Series->DisableAutoZoom()
940   Если (TagPtr)
942     Вызывает TagPtr->AddTrack(InGraphTrack)
945   Вызывает InGraphTrack->SetDirtyFlag()
946   Вызывает InGraphTrack->Show()
947   Вызывает TimingView->HandleTrackVisibilityChanged()
949   Возвращает Series
```

<a id="sym-974637"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 956 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FString & Filename)
```

AST · строки 956–971

```
958 Объявляет — FReportConfig ReportConfig;
960 Объявляет — FReportXmlParser ReportXmlParser;
962 Вызывает ReportXmlParser.LoadReportTypesXML(ReportConfig, Filename)
963 Если (ReportXmlParser.GetStatus() != FReportXmlParser::EStatus::Completed)
965   Объявляет — FMessageLog ReportMessageLog(FMemoryProfilerManager::Get()->GetLogListingName());
966   Вызывает ReportMessageLog.AddMessages(ReportXmlParser.GetErrorMessages())
967   Вызывает ReportMessageLog.Notify()
970 Вызывает CreateTracksFromReport(ReportConfig)
```

<a id="sym-974638"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 975 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FReportConfig & ReportConfig)
```

AST · строки 975–981

```
977 Перебор — for (const FReportTypeConfig& ReportTypeConfig : ReportConfig.ReportTypes)
979   Вызывает CreateTracksFromReport(ReportTypeConfig)
```

<a id="sym-974639"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 985 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FReportTypeConfig & ReportTypeConfig)
```

AST · строки 985–1010

```
987 Объявляет — int32 Order = GetNextMemoryGraphTrackOrder();
988 Объявляет — int32 NumAddedTracks = 0;
990 Объявляет — const bool bIsPlatformTracker = ReportTypeConfig.Name.StartsWith(TEXT("LLMPlatform"));
992 Перебор — for (const FReportTypeGraphConfig& ReportTypeGraphConfig : ReportTypeConfig.Graphs)
994   Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrack = CreateGraphTrack(ReportTypeGraphConfig, bIsPlatformTracker);
995   Если (GraphTrack)
997     Вызывает GraphTrack->SetOrder(Order++)
998     Операция — ++NumAddedTracks
1002 Если (NumAddedTracks > 0)
1004   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
1005   Если (TimingView)
1007     Вызывает TimingView->InvalidateScrollableTracksOrder()
```

<a id="sym-974640"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 1014 · function

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateGraphTrack(const FReportTypeGraphConfig & ReportTypeGraphConfig,bool bIsPlatformTracker)
```

AST · строки 1014–1127

```
1016 Если (ReportTypeGraphConfig.GraphConfig == nullptr)
1019   Возвращает nullptr
1022 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
1023 Если (!TimingView.IsValid())
1025   Возвращает nullptr
1028 Объявляет — const FGraphConfig& GraphConfig = *ReportTypeGraphConfig.GraphConfig;
1030 Объявляет — int32 CharIndex;
1031 Объявляет — const TCHAR* DelimStr;
1033 Если (GraphConfig.StatString.FindChar(TEXT(','), CharIndex))
1035   Записывает в DelimStr значение TEXT(",")
1037 Иначе
1037   Если (GraphConfig.StatString.FindChar(TEXT(';'), CharIndex))
1039     Записывает в DelimStr значение TEXT(";")
1041   Иначе
1043     Записывает в DelimStr значение TEXT(" ")
1045 Объявляет — TArray<FString> IncludeStats;
1046 Вызывает GraphConfig.StatString.ParseIntoArray(IncludeStats, DelimStr)
1048 Если (IncludeStats.Num() == 0)
1051   Возвращает nullptr
1054 Если (GraphConfig.IgnoreStats.FindChar(TEXT(';'), CharIndex))
1056   Записывает в DelimStr значение TEXT(";")
1058 Иначе
1058   Если (GraphConfig.IgnoreStats.FindChar(TEXT(','), CharIndex))
1060     Записывает в DelimStr значение TEXT(",")
1062   Иначе
1064     Записывает в DelimStr значение TEXT(" ")
1066 Объявляет — TArray<FString> IgnoreStats;
1067 Вызывает GraphConfig.IgnoreStats.ParseIntoArray(IgnoreStats, DelimStr)
1069 Объявляет — TArray<FMemoryTag*> Tags;
1070 Вызывает TagList.FilterTags(IncludeStats, IgnoreStats, Tags)
1072 Объявляет — FMemoryTrackerId MemTrackerId = bIsPlatformTracker ? (PlatformTracker ? PlatformTracker->GetId() : FMemoryTracker::InvalidTrackerId) : (DefaultTracker ? DefaultTracker->GetId() : FMemoryTracker::InvalidTrackerId);
1076 Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrack = CreateMemoryGraphTrack();
1077 Если (GraphTrack)
1079   Если (GraphConfig.Height > 0.0f)
1081     Объявляет — constexpr float MinGraphTrackHeight = 32.0f;
1082     Объявляет — constexpr float MaxGraphTrackHeight = 600.0f;
1083     Вызывает GraphTrack->SetHeight(FMath::Clamp(GraphConfig.Height, MinGraphTrackHeight, MaxGraphTrackHeight))
1086   Вызывает GraphTrack->SetName(ReportTypeGraphConfig.Title)
1088   Объявляет — const double MinValue = GraphConfig.MinY * 1024.0 * 1024.0;
1089   Объявляет — const double MaxValue = GraphConfig.MaxY * 1024.0 * 1024.0;
1090   Вызывает GraphTrack->SetDefaultValueRange(MinValue, MaxValue)
1092   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[Memory] Created graph \"%ls\" (H=%.1f%ls, MainStat=%ls, Stats=%ls)", *ReportTypeGraphConfig.Title, GraphTrack->GetHeight(), GraphConfig.bStacked ? TEXT(", stacked") : TEXT(""), *GraphConfig.MainStat, *GraphConfig.StatString)
1099   Объявляет — TSharedPtr<FMemoryGraphSeries> MainSeries;
1101   Перебор — for (FMemoryTag* TagPtr : Tags)
1103     Объявляет — FMemoryTag& Tag = *TagPtr;
1105     Объявляет — TSharedPtr<FMemoryGraphSeries> Series = GraphTrack->AddMemTagSeries(MemTrackerId, Tag.GetTagSetId(), Tag.GetId());
1106     Вызывает Series->SetName(FText::FromString(FString::Printf(TEXT("LLM %s"), *Tag.GetStatFullName())))
1107     Объявляет — const FLinearColor Color = Tag.GetColor();
1108     Объявляет — const FLinearColor BorderColor(FMath::Min(Color.R + 0.4f, 1.0f), FMath::Min(Color.G + 0.4f, 1.0f), FMath::Min(Color.B + 0.4f, 1.0f), 1.0f);
1109     Вызывает Series->SetColor(Color, BorderColor)
1111     Вызывает Tag.AddTrack(MainGraphTrack)
1113     Если (GraphConfig.MainStat == Tag.GetStatName())
1115       Записывает в MainSeries значение Series
1119   Если (GraphConfig.bStacked)
1121     Вызывает GraphTrack->SetStacked(true)
1122     Вызывает GraphTrack->SetMainSeries(MainSeries)
1126 Возвращает GraphTrack
```

<a id="sym-974641"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::InitMemoryRules

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 1131 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::InitMemoryRules()
```

AST · строки 1131–1255

```
1133 Операция — using ERule = TraceServices::IAllocationsProvider::EQueryRule;
1135 Вызывает MemoryRules.Reset()
1137 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::aAf, 1, LOCTEXT("MemRule_aAf_Short", "*A*"), LOCTEXT("MemRule_aAf_Verbose", "Active Allocs"), LOCTEXT("MemRule_aAf_Desc", "Identifies active allocations at time A.\n(a ≤ A ≤ f)")))
1143 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::afA, 1, LOCTEXT("MemRule_afA_Short", "**A"), LOCTEXT("MemRule_afA_Verbose", "Before"), LOCTEXT("MemRule_afA_Desc", "Identifies allocations allocated and freed before time A.\n(a ≤ f ≤ A)")))
1149 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::Aaf, 1, LOCTEXT("MemRule_Aaf_Short", "A**"), LOCTEXT("MemRule_Aaf_Verbose", "After"), LOCTEXT("MemRule_Aaf_Desc", "Identifies allocations allocated after time A.\n(A ≤ a ≤ f)")))
1155 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::aAfB, 2, LOCTEXT("MemRule_aAfB_Short", "*A*B"), LOCTEXT("MemRule_aAfB_Verbose", "Decline"), LOCTEXT("MemRule_aAfB_Desc", "Identifies allocations allocated before time A and freed between time A and time B.\n(a ≤ A ≤ f ≤ B)")))
1161 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AaBf, 2, LOCTEXT("MemRule_AaBf_Short", "A*B*"), LOCTEXT("MemRule_AaBf_Verbose", "Growth"), LOCTEXT("MemRule_AaBf_Desc", "Identifies allocations allocated between time A and time B and not freed until at least time B.\n(A ≤ a ≤ B ≤ f)")))
1167 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::aAfaBf, 2, LOCTEXT("MemRule_aAfaBf_Short", "A*B*/*A*B"), LOCTEXT("MemRule_aAfaBf_Verbose", "Growth vs. Decline"), LOCTEXT("MemRule_aAfaBf_Desc", "Identifies \"growth\" allocations, allocated between time A and time B and not freed until at least time B (A ≤ a ≤ B ≤ f)\nand \"decline\" allocations, allocated before time A and freed between time A and time B (a ≤ A ≤ f ≤ B).\nThe \"decline\" allocations are changed to have negative size, so the size aggregation shows variation between A and B.")))
1173 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AfB, 2, LOCTEXT("MemRule_AfB_Short", "*A**B"), LOCTEXT("MemRule_AfB_Verbose", "Free Events"), LOCTEXT("MemRule_AfB_Desc", "Identifies allocations freed between time A and time B.\n(A ≤ f ≤ B)")))
1179 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AaB, 2, LOCTEXT("MemRule_AaB_Short", "A**B*"), LOCTEXT("MemRule_AaB_Verbose", "Alloc Events"), LOCTEXT("MemRule_AaB_Desc", "Identifies allocations allocated between time A and time B.\n(A ≤ a ≤ B)")))
1185 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AafB, 2, LOCTEXT("MemRule_AafB_Short", "A**B"), LOCTEXT("MemRule_AafB_Verbose", "Short Living Allocs"), LOCTEXT("MemRule_AafB_Desc", "Identifies allocations allocated and freed between time A and time B.\n(A ≤ a ≤ f ≤ B)")))
1191 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::aABf, 2, LOCTEXT("MemRule_aABf_Short", "*A B*"), LOCTEXT("MemRule_aABf_Verbose", "Long Living Allocs"), LOCTEXT("MemRule_aABf_Desc", "Identifies allocations allocated before time A and not freed until at least time B.\n(a ≤ A ≤ B ≤ f)")))
1197 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AaBCf, 3, LOCTEXT("MemRule_AaBCf_Short", "A*B C*"), LOCTEXT("MemRule_AaBCf_Verbose", "Memory Leaks"), LOCTEXT("MemRule_AaBCf_Desc", "Identifies allocations allocated between time A and time B and not freed until at least time C.\n(A ≤ a ≤ B ≤ C ≤ f)")))
1203 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AaBfC, 3, LOCTEXT("MemRule_AaBfC_Short", "A*B*C"), LOCTEXT("MemRule_AaBfC_Verbose", "Limited Lifetime"), LOCTEXT("MemRule_AaBfC_Desc", "Identifies allocations allocated between time A and time B and freed between time B and time C.\n(A ≤ a ≤ B ≤ f ≤ C)")))
1209 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::aABfC, 3, LOCTEXT("MemRule_aABfC_Short", "*A B*C"), LOCTEXT("MemRule_aABfC_Verbose", "Decline of Long Living Allocs"), LOCTEXT("MemRule_aABfC_Desc", "Identifies allocations allocated before time A and freed between time B and time C.\n(a ≤ A ≤ B ≤ f ≤ C)")))
1215 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AaBCfD, 4, LOCTEXT("MemRule_AaBCfD_Short", "A*B C*D"), LOCTEXT("MemRule_AaBCfD_Verbose", "Specific Lifetime"), LOCTEXT("MemRule_AaBCfD_Desc", "Identifies allocations allocated between time A and time B and freed between time C and time D.\n(A ≤ a ≤ B ≤ C ≤ f ≤ D)")))
1221 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AoB, 2, LOCTEXT("MemRule_AoB_Short", "A ↓ B"), LOCTEXT("MemRule_AoB_Verbose", "Paged-Out Allocs"), LOCTEXT("MemRule_AoB_Desc", "Identifies allocations paged-out (swapped-out) between time A and time B.\n(A ≤ page-out ≤ B)")))
1227 Вызывает MemoryRules.Add(MakeShared<FMemoryRuleSpec>( ERule::AiB, 2, LOCTEXT("MemRule_AiB_Short", "A ↑ B"), LOCTEXT("MemRule_AiB_Verbose", "Paged-In Allocs"), LOCTEXT("MemRule_AiB_Desc", "Identifies allocations paged-in (swapped-in) between time A and time B.\n(A ≤ page-in ≤ B)")))
1254 Записывает в CurrentMemoryRule значение MemoryRules[0]
```

<a id="sym-974642"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnMemoryRuleChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 1259 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnMemoryRuleChanged()
```

AST · строки 1259–1261

```
1260 Пустое тело функции.
```

<a id="sym-974643"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::AddQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 1265 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::AddQueryTarget(TSharedPtr<FQueryTargetWindowSpec> InPtr)
```

Передаёт управление QueryTargetSpecs.Add с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 1265–1268

```
1267 Вызывает QueryTargetSpecs.Add(InPtr)
```

<a id="sym-974644"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.cpp, строка 1273 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::RemoveQueryTarget(TSharedPtr<FQueryTargetWindowSpec> InPtr)
```

Передаёт управление QueryTargetSpecs.Remove с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1276

```
1275 Вызывает QueryTargetSpecs.Remove(InPtr)
```

<a id="sym-974645"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::FMemoryRuleSpec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 35 · function

```
UE::Insights::MemoryProfiler::FMemoryRuleSpec::FMemoryRuleSpec(ERule InValue,uint32 InNumTimeMarkers,const FText & InShortName,const FText & InVerboseName,const FText & InDescription)
```

AST · строки 35–41

```
36 Инициализирует — : Value(InValue) , NumTimeMarkers(InNumTimeMarkers) , ShortName(InShortName) , VerboseName(InVerboseName) , Description(InDescription)
41 Пустое тело функции.
```

<a id="sym-974646"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetValue

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 43 · function

```
ERule UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetValue() const
```

AST · строки 43–43

```
43 Возвращает Value
```

<a id="sym-974647"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetNumTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 44 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetNumTimeMarkers() const
```

AST · строки 44–44

```
44 Возвращает NumTimeMarkers
```

<a id="sym-974648"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetShortName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 45 · function

```
FText UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetShortName() const
```

AST · строки 45–45

```
45 Возвращает ShortName
```

<a id="sym-974649"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetVerboseName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 46 · function

```
FText UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetVerboseName() const
```

AST · строки 46–46

```
46 Возвращает VerboseName
```

<a id="sym-974650"></a>

## UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetDescription

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 47 · function

```
FText UE::Insights::MemoryProfiler::FMemoryRuleSpec::GetDescription() const
```

AST · строки 47–47

```
47 Возвращает Description
```

<a id="sym-974651"></a>

## UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::FQueryTargetWindowSpec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 62 · function

```
UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::FQueryTargetWindowSpec(const FName & InName,const FText & InText)
```

AST · строки 62–65

```
63 Инициализирует — : Text(InText) , Name(InName)
65 Пустое тело функции.
```

<a id="sym-974652"></a>

## UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::GetText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 67 · function

```
FText UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::GetText() const
```

AST · строки 67–67

```
67 Возвращает Text
```

<a id="sym-974653"></a>

## UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 68 · function

```
FName UE::Insights::MemoryProfiler::FQueryTargetWindowSpec::GetName() const
```

AST · строки 68–68

```
68 Возвращает Name
```

<a id="sym-974654"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::FMemoryTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 83 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::FMemoryTimingViewCommands()
```

[Разбор связанной реализации](symbols-0975.md#sym-974602)

<a id="sym-974655"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::~FMemoryTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 84 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::~FMemoryTimingViewCommands()
```

[Разбор связанной реализации](symbols-0975.md#sym-974603)

<a id="sym-974656"></a>

## UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 85 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-974657"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::FMemorySharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 96 · prototype

```
UE::Insights::MemoryProfiler::FMemorySharedState::FMemorySharedState()
```

Реализация для этой записи пока не установлена.

<a id="sym-974658"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::~FMemorySharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 97 · prototype

```
UE::Insights::MemoryProfiler::FMemorySharedState::~FMemorySharedState()
```

[Разбор связанной реализации](symbols-0975.md#sym-974606)

<a id="sym-974659"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ResetMemoryTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 102 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ResetMemoryTags()
```

[Разбор связанной реализации](symbols-0975.md#sym-974607)

<a id="sym-974660"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::UpdateMemoryTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 103 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::UpdateMemoryTags()
```

[Разбор связанной реализации](symbols-0975.md#sym-974608)

<a id="sym-974661"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTagList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 105 · function

```
const FMemoryTagList & UE::Insights::MemoryProfiler::FMemorySharedState::GetTagList()
```

Границы Ctags · строки 105–105

```
105 Возвращает TagList
```

<a id="sym-974662"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 107 · function

```
const TArray<TSharedPtr<FMemoryTracker>> & UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackers() const
```

Границы Ctags · строки 107–107

```
107 Возвращает Trackers
```

<a id="sym-974663"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::TrackersToString

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 108 · prototype

```
FString UE::Insights::MemoryProfiler::FMemorySharedState::TrackersToString(uint64 Flags,const TCHAR * Conjunction) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974614)

<a id="sym-974664"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 109 · prototype

```
const FMemoryTracker * UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackerById(FMemoryTrackerId InMemTrackerId) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974615)

<a id="sym-974665"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetDefaultTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 110 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemorySharedState::GetDefaultTrackerId() const
```

AST · строки 110–113

```
112 Возвращает DefaultTracker.IsValid() ? DefaultTracker->GetId() : FMemoryTracker::InvalidTrackerId
```

<a id="sym-974666"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetPlatformTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 114 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemorySharedState::GetPlatformTrackerId() const
```

AST · строки 114–117

```
116 Возвращает PlatformTracker.IsValid() ? PlatformTracker->GetId() : FMemoryTracker::InvalidTrackerId
```

<a id="sym-974667"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetNumTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 119 · function

```
uint32 UE::Insights::MemoryProfiler::FMemorySharedState::GetNumTagSets() const
```

AST · строки 119–119

```
119 Возвращает NumValidTagSets
```

<a id="sym-974668"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::EnumerateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 120 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::EnumerateTagSets(TFunctionRef<void (const FMemoryTagSet & InTagSet)> Callback) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974622)

<a id="sym-974669"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTagSetById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 121 · prototype

```
const FMemoryTagSet * UE::Insights::MemoryProfiler::FMemorySharedState::GetTagSetById(FMemoryTagSetId InMemTagSetId) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974623)

<a id="sym-974670"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 126 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0975.md#sym-974610)

<a id="sym-974671"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 127 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0975.md#sym-974611)

<a id="sym-974672"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 128 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0975.md#sym-974612)

<a id="sym-974673"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 129 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0975.md#sym-974625)

<a id="sym-974674"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ResetTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 134 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ResetTimingView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974609)

<a id="sym-974675"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 136 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::MemoryProfiler::FMemorySharedState::GetTimingView() const
```

Возвращает результат TimingViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает TimingViewWeak.Pin()
```

<a id="sym-974676"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 140 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetTimingView(TWeakPtr<TimingProfiler::STimingView> InTimingView)
```

AST · строки 140–144

```
142 Записывает в TimingViewWeak значение InTimingView
143 Вызывает ResetTimingView()
```

<a id="sym-974677"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 146 · function

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::GetMainGraphTrack() const
```

AST · строки 146–146

```
146 Возвращает MainGraphTrack
```

<a id="sym-974678"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackHeightMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 148 · function

```
EMemoryTrackHeightMode UE::Insights::MemoryProfiler::FMemorySharedState::GetTrackHeightMode() const
```

AST · строки 148–148

```
148 Возвращает TrackHeightMode
```

<a id="sym-974679"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetTrackHeightMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 149 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetTrackHeightMode(EMemoryTrackHeightMode InTrackHeightMode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974624)

<a id="sym-974680"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::IsAllMemoryTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 151 · function

```
bool UE::Insights::MemoryProfiler::FMemorySharedState::IsAllMemoryTracksToggleOn() const
```

AST · строки 151–151

```
151 Возвращает bShowHideAllMemoryTracks
```

<a id="sym-974681"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetAllMemoryTracksToggle

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 152 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetAllMemoryTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0975.md#sym-974627)

<a id="sym-974682"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ShowAllMemoryTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 153 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ShowAllMemoryTracks()
```

Передаёт управление SetAllMemoryTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает SetAllMemoryTracksToggle(true)
```

<a id="sym-974683"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::HideAllMemoryTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 154 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::HideAllMemoryTracks()
```

Передаёт управление SetAllMemoryTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает SetAllMemoryTracksToggle(false)
```

<a id="sym-974684"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ShowHideAllMemoryTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 155 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ShowHideAllMemoryTracks()
```

AST · строки 155–155

```
155 Вызывает SetAllMemoryTracksToggle(!IsAllMemoryTracksToggleOn())
```

<a id="sym-974685"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateDefaultTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 157 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateDefaultTracks()
```

[Разбор связанной реализации](symbols-0975.md#sym-974613)

<a id="sym-974686"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 159 · prototype

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemoryGraphTrack()
```

[Разбор связанной реализации](symbols-0975.md#sym-974629)

<a id="sym-974687"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemoryGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 160 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemoryGraphTrack(TSharedPtr<FMemoryGraphTrack> GraphTrack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974630)

<a id="sym-974688"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 162 · prototype

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::GetMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0975.md#sym-974632)

<a id="sym-974689"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 163 · prototype

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0975.md#sym-974633)

<a id="sym-974690"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveTrackFromMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 164 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::RemoveTrackFromMemTags(TSharedPtr<FMemoryGraphTrack> & GraphTrack)
```

[Разбор связанной реализации](symbols-0975.md#sym-974631)

<a id="sym-974691"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemTagGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 165 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveMemTagGraphTrack(FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0975.md#sym-974634)

<a id="sym-974692"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveAllMemTagGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 166 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::RemoveAllMemTagGraphTracks()
```

[Разбор связанной реализации](symbols-0975.md#sym-974635)

<a id="sym-974693"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ResetAllMemTagGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 167 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::ResetAllMemTagGraphTracks()
```

Реализация для этой записи пока не установлена.

<a id="sym-974694"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::ToggleMemTagGraphSeries

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 169 · prototype

```
TSharedPtr<FMemoryGraphSeries> UE::Insights::MemoryProfiler::FMemorySharedState::ToggleMemTagGraphSeries(TSharedPtr<FMemoryGraphTrack> InGraphTrack,FMemoryTrackerId InMemTrackerId,FMemoryTagId InMemTagId)
```

[Разбор связанной реализации](symbols-0975.md#sym-974636)

<a id="sym-974695"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetMemoryRules

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 174 · function

```
const TArray<TSharedPtr<FMemoryRuleSpec>> & UE::Insights::MemoryProfiler::FMemorySharedState::GetMemoryRules() const
```

Границы Ctags · строки 174–174

```
174 Возвращает MemoryRules
```

<a id="sym-974696"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetCurrentMemoryRule

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 176 · function

```
TSharedPtr<FMemoryRuleSpec> UE::Insights::MemoryProfiler::FMemorySharedState::GetCurrentMemoryRule() const
```

AST · строки 176–176

```
176 Возвращает CurrentMemoryRule
```

<a id="sym-974697"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetCurrentMemoryRule

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 177 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetCurrentMemoryRule(TSharedPtr<FMemoryRuleSpec> InRule)
```

AST · строки 177–177

```
177 Записывает в CurrentMemoryRule значение InRule
177 Вызывает OnMemoryRuleChanged()
```

<a id="sym-974698"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetQueryTargets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 179 · function

```
const TArray<TSharedPtr<FQueryTargetWindowSpec>> & UE::Insights::MemoryProfiler::FMemorySharedState::GetQueryTargets() const
```

Границы Ctags · строки 179–179

```
179 Возвращает QueryTargetSpecs
```

<a id="sym-974699"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetCurrentQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 181 · function

```
TSharedPtr<FQueryTargetWindowSpec> UE::Insights::MemoryProfiler::FMemorySharedState::GetCurrentQueryTarget() const
```

AST · строки 181–181

```
181 Возвращает CurrentQueryTarget
```

<a id="sym-974700"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SetCurrentQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 182 · function

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SetCurrentQueryTarget(TSharedPtr<FQueryTargetWindowSpec> InTarget)
```

Выполняет присваивание CurrentQueryTarget из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в CurrentQueryTarget значение InTarget
```

<a id="sym-974701"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::AddQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 183 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::AddQueryTarget(TSharedPtr<FQueryTargetWindowSpec> InPtr)
```

[Разбор связанной реализации](symbols-0975.md#sym-974643)

<a id="sym-974702"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::RemoveQueryTarget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 184 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::RemoveQueryTarget(TSharedPtr<FQueryTargetWindowSpec> InPtr)
```

[Разбор связанной реализации](symbols-0975.md#sym-974644)

<a id="sym-974703"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 189 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0975.md#sym-974626)

<a id="sym-974704"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 191 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0975.md#sym-974637)

<a id="sym-974705"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 192 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FReportConfig & ReportConfig)
```

[Разбор связанной реализации](symbols-0975.md#sym-974638)

<a id="sym-974706"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 193 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::CreateTracksFromReport(const FReportTypeConfig & ReportTypeConfig)
```

[Разбор связанной реализации](symbols-0975.md#sym-974639)

<a id="sym-974707"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 198 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::SyncTrackers()
```

[Разбор связанной реализации](symbols-0975.md#sym-974617)

<a id="sym-974708"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 199 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::UpdateTagSets()
```

[Разбор связанной реализации](symbols-0975.md#sym-974620)

<a id="sym-974709"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::GetNextMemoryGraphTrackOrder

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 200 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemorySharedState::GetNextMemoryGraphTrackOrder()
```

[Разбор связанной реализации](symbols-0975.md#sym-974628)

<a id="sym-974710"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::CreateGraphTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 201 · prototype

```
TSharedPtr<FMemoryGraphTrack> UE::Insights::MemoryProfiler::FMemorySharedState::CreateGraphTrack(const FReportTypeGraphConfig & ReportTypeGraphConfig,bool bIsPlatformTracker)
```

[Разбор связанной реализации](symbols-0975.md#sym-974640)

<a id="sym-974711"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::InitMemoryRules

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 202 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::InitMemoryRules()
```

[Разбор связанной реализации](symbols-0975.md#sym-974641)

<a id="sym-974712"></a>

## UE::Insights::MemoryProfiler::FMemorySharedState::OnMemoryRuleChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemorySharedState.h, строка 203 · prototype

```
void UE::Insights::MemoryProfiler::FMemorySharedState::OnMemoryRuleChanged()
```

[Разбор связанной реализации](symbols-0975.md#sym-974642)

<a id="sym-974713"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::SetColorAuto

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 19 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::SetColorAuto()
```

AST · строки 19–32

```
21 Объявляет — uint32 Hash = 49;
22 Цикл — for (const TCHAR* c = *StatName; *c; ++c)
24   Записывает в Hash значение ((Hash << 5) + Hash + *c) * 0xfb23618f
27 Объявляет — const uint8 H = Hash & 0xFF;
28 Объявляет — const uint8 S = 155 + ((Hash >> 8) & 0xFF) * (255 - 155) / 255;
29 Объявляет — const uint8 V = 128 + ((Hash >> 16) & 0x7F);
30 Записывает в Color значение FLinearColor::MakeFromHSV8(H, S, V)
31 Записывает в Color.A значение 1.0f
```

<a id="sym-974714"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::SetRandomColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 36 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::SetRandomColor()
```

AST · строки 36–47

```
38 Объявляет — uint64 Time = FPlatformTime::Cycles64();
39 Объявляет — uint32 Hash = (Time & 0xFFFFFFFF) ^ (Time >> 32);
40 Записывает в Hash значение ((Hash << 5) + Hash) * 0xfb23618f
42 Объявляет — const uint8 H = Hash & 0xFF;
43 Объявляет — const uint8 S = 128 + ((Hash >> 8) & 0x7F);
44 Объявляет — const uint8 V = 128 + ((Hash >> 16) & 0x7F);
45 Записывает в Color значение FLinearColor::MakeFromHSV8(H, S, V)
46 Записывает в Color.A значение 1.0f
```

<a id="sym-974715"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 51 · function

```
bool UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard(const FString & FullName) const
```

Возвращает результат StatFullName.MatchesWildcard с аргументами FullName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает StatFullName.MatchesWildcard(FullName)
```

<a id="sym-974716"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 58 · function

```
bool UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard(const TArray<FString> & FullNames) const
```

AST · строки 58–68

```
60 Перебор — for (const FString& FullName : FullNames)
62   Если (StatFullName.MatchesWildcard(FullName))
64     Возвращает true
67 Возвращает false
```

<a id="sym-974717"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::FMemoryTagList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 74 · function

```
UE::Insights::MemoryProfiler::FMemoryTagList::FMemoryTagList()
```

AST · строки 74–79

```
75 Инициализирует — : LastTraceSerialNumber(0) , SerialNumber(0) , NextUpdateTimestamp(0)
78 Пустое тело функции.
```

<a id="sym-974718"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::~FMemoryTagList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 83 · function

```
UE::Insights::MemoryProfiler::FMemoryTagList::~FMemoryTagList()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Reset()
```

<a id="sym-974719"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::GetTagById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 90 · function

```
FMemoryTag * UE::Insights::MemoryProfiler::FMemoryTagList::GetTagById(FMemoryTrackerId InTrackerId,FMemoryTagId InTagId) const
```

AST · строки 90–98

```
92 Объявляет — const TMap<FMemoryTagId, FMemoryTag*>* TagsMapPtr = TrackersAndTagsMap.Find(InTrackerId);
93 Если (TagsMapPtr)
95   Возвращает TagsMapPtr->FindRef(InTagId)
97 Возвращает nullptr
```

<a id="sym-974720"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 102 · function

```
void UE::Insights::MemoryProfiler::FMemoryTagList::Reset()
```

AST · строки 102–114

```
104 Перебор — for (FMemoryTag* TagPtr : Tags)
106   Операция — delete TagPtr
108 Вызывает Tags.Reset()
109 Вызывает TrackersAndTagsMap.Reset()
111 Записывает в LastTraceSerialNumber значение 0
112 Записывает в SerialNumber значение 0
113 Записывает в NextUpdateTimestamp значение 0
```

<a id="sym-974721"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 118 · function

```
void UE::Insights::MemoryProfiler::FMemoryTagList::Update()
```

AST · строки 118–134

```
122 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
123 Если (Time > NextUpdateTimestamp)
125   Вызывает UpdateInternal()
130   Объявляет — const double WaitTimeSec = 0.1 + Tags.Num() / 20000.0;
131   Объявляет — const uint64 WaitTime = static_cast<uint64>(WaitTimeSec / FPlatformTime::GetSecondsPerCycle64());
132   Записывает в NextUpdateTimestamp значение Time + WaitTime
```

<a id="sym-974722"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 138 · function

```
void UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal()
```

AST · строки 138–217

```
140 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
141 Если (!Session.IsValid())
143   Завершает вызов без значения
146 Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
147 Если (!MemoryProvider)
149   Завершает вызов без значения
152 Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
154 Объявляет — const int32 TraceSerialNumber = MemoryProvider->GetTagSerial();
155 Если (LastTraceSerialNumber == TraceSerialNumber)
157   Завершает вызов без значения
159 Записывает в LastTraceSerialNumber значение TraceSerialNumber
161 Объявляет — uint32 AddedOrUpdatedTags = 0;
163 Вызывает MemoryProvider->EnumerateTags([this, &AddedOrUpdatedTags](const TraceServices::FMemoryTagInfo& TraceTag) { static_assert(FMemoryTag::InvalidTagId == static_cast<FMemoryTagId>(TraceServices::FMemoryTagInfo::InvalidTagId), "Memory TagId type mismatch!"); FMemoryTagId TagId = static_cast<FMemoryTagId>(TraceTag.Id); uint64 TrackerFlags = TraceTag.Trackers; int32 TrackerId = 0; while (TrackerFlags != 0) { if (TrackerFlags & 1) { TMap<FMemoryTagId, FMemoryTag*>& TagsMap = TrackersAndTagsMap.FindOrAdd(FMemoryTrackerId(TrackerId)); FMemoryTag* TagPtr = TagsMap.FindRef(TagId); if (!TagPtr) { TagPtr = new FMemoryTag(); FMemoryTag& Tag = *TagPtr; Tag.Index = Tags.Num(); Tag.Id = TagId; Tag.ParentId = static_cast<FMemoryTagId>(TraceTag.ParentId); Tag.StatName = TraceTag.Name; Tag.StatFullName = TraceTag.Name; Tag.TrackerId = static_cast<FMemoryTrackerId>(TrackerId); Tag.TagSetId = static_cast<FMemoryTagSetId>(TraceTag.TagSetId); Tag.SetColorAuto(); // Skip the parent prefix if it is already included in the name. int32 CharIndex; if (Tag.StatName.FindLastChar(TEXT('/'), CharIndex)) { Tag.StatName = Tag.StatName.RightChop(CharIndex + 1); } Tags.Add(TagPtr); TagsMap.Add(TagId, TagPtr); ++AddedOrUpdatedTags; } } TrackerFlags >>= 1; ++TrackerId; } })
207 Если (AddedOrUpdatedTags > 0)
209   Операция — ++SerialNumber
212   Перебор — for (FMemoryTag* TagPtr : Tags)
214     Вызывает UpdateParentAndStatFullName(*TagPtr)
```

<a id="sym-974723"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal::__anon56920a820102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 164 · function

```
UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal::__anon56920a820102(const TraceServices::FMemoryTagInfo& TraceTag)
```

Лямбда AST · строки 164–205

```
163 Захват лямбды — [this, &AddedOrUpdatedTags]
165 Операция — static_assert(FMemoryTag::InvalidTagId == static_cast<FMemoryTagId>(TraceServices::FMemoryTagInfo::InvalidTagId), "Memory TagId type mismatch!");
166 Объявляет — FMemoryTagId TagId = static_cast<FMemoryTagId>(TraceTag.Id);
168 Объявляет — uint64 TrackerFlags = TraceTag.Trackers;
169 Объявляет — int32 TrackerId = 0;
170 Цикл с условием — while (TrackerFlags != 0)
172   Если (TrackerFlags & 1)
174     Объявляет — TMap<FMemoryTagId, FMemoryTag*>& TagsMap = TrackersAndTagsMap.FindOrAdd(FMemoryTrackerId(TrackerId));
175     Объявляет — FMemoryTag* TagPtr = TagsMap.FindRef(TagId);
176     Если (!TagPtr)
178       Записывает в TagPtr значение new FMemoryTag()
180       Объявляет — FMemoryTag& Tag = *TagPtr;
181       Записывает в Tag.Index значение Tags.Num()
182       Записывает в Tag.Id значение TagId
183       Записывает в Tag.ParentId значение static_cast<FMemoryTagId>(TraceTag.ParentId)
184       Записывает в Tag.StatName значение TraceTag.Name
185       Записывает в Tag.StatFullName значение TraceTag.Name
186       Записывает в Tag.TrackerId значение static_cast<FMemoryTrackerId>(TrackerId)
187       Записывает в Tag.TagSetId значение static_cast<FMemoryTagSetId>(TraceTag.TagSetId)
188       Вызывает Tag.SetColorAuto()
191       Объявляет — int32 CharIndex;
192       Если (Tag.StatName.FindLastChar(TEXT('/'), CharIndex))
194         Записывает в Tag.StatName значение Tag.StatName.RightChop(CharIndex + 1)
197       Вызывает Tags.Add(TagPtr)
198       Вызывает TagsMap.Add(TagId, TagPtr)
199       Операция — ++AddedOrUpdatedTags
202   Обновляет TrackerFlags операцией >>= с 1
203   Операция — ++TrackerId
```

<a id="sym-974724"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::UpdateParentAndStatFullName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 221 · function

```
void UE::Insights::MemoryProfiler::FMemoryTagList::UpdateParentAndStatFullName(FMemoryTag & Tag)
```

AST · строки 221–245

```
223 Если (Tag.ParentId == FMemoryTag::InvalidTagId || Tag.Parent != nullptr)
226   Завершает вызов без значения
229 Перебор — for (FMemoryTag* ParentTagPtr : Tags)
231   Объявляет — FMemoryTag& ParentTag = *ParentTagPtr;
232   Если (ParentTag.Id == Tag.ParentId)
235     Вызывает UpdateParentAndStatFullName(ParentTag)
237     Вызывает ParentTag.Children.Add(&Tag)
239     Записывает в Tag.Parent значение ParentTagPtr
240     Записывает в Tag.StatFullName значение ParentTag.StatFullName + TEXT("/") + Tag.StatName
242     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-974725"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::FilterTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.cpp, строка 249 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryTagList::FilterTags(const TArray<FString> & InIncludeStats,const TArray<FString> & InIgnoreStats,TArray<FMemoryTag * > & OutTags) const
```

AST · строки 249–280

```
251 Объявляет — int32 AddedTags = 0;
253 Перебор — for (const FString& IncludeStat : InIncludeStats)
255   Если (IncludeStat == TEXT("*"))
257     Перебор — for (FMemoryTag* TagPtr : Tags)
259       Если (!TagPtr->MatchesWildcard(InIgnoreStats))
261         Вызывает OutTags.Add(TagPtr)
262         Операция — ++AddedTags
266   Иначе
268     Перебор — for (FMemoryTag* TagPtr : Tags)
270       Если (TagPtr->MatchesWildcard(IncludeStat) && !TagPtr->MatchesWildcard(InIgnoreStats))
272         Вызывает OutTags.Add(TagPtr)
273         Операция — ++AddedTags
279 Возвращает AddedTags
```

<a id="sym-974726"></a>

## UE::Insights::MemoryProfiler::FMemoryTagSet::FMemoryTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 32 · function

```
UE::Insights::MemoryProfiler::FMemoryTagSet::FMemoryTagSet(FMemoryTagSetId InId,const FString & InName)
```

AST · строки 32–32

```
32 Инициализирует — : Id(InId), Name(InName)
32 Пустое тело функции.
```

<a id="sym-974727"></a>

## UE::Insights::MemoryProfiler::FMemoryTagSet::~FMemoryTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 33 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTagSet::~FMemoryTagSet()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974728"></a>

## UE::Insights::MemoryProfiler::FMemoryTagSet::GetIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 35 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryTagSet::GetIndex() const
```

AST · строки 35–35

```
35 Возвращает (int32)Id
```

<a id="sym-974729"></a>

## UE::Insights::MemoryProfiler::FMemoryTagSet::GetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 36 · function

```
FMemoryTagSetId UE::Insights::MemoryProfiler::FMemoryTagSet::GetId() const
```

AST · строки 36–36

```
36 Возвращает Id
```

<a id="sym-974730"></a>

## UE::Insights::MemoryProfiler::FMemoryTagSet::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 37 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryTagSet::GetName() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Name
```

<a id="sym-974731"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 57 · function

```
int32 UE::Insights::MemoryProfiler::FMemoryTag::GetIndex() const
```

AST · строки 57–57

```
57 Возвращает Index
```

<a id="sym-974732"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 58 · function

```
FMemoryTagId UE::Insights::MemoryProfiler::FMemoryTag::GetId() const
```

AST · строки 58–58

```
58 Возвращает Id
```

<a id="sym-974733"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetParentId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 59 · function

```
FMemoryTagId UE::Insights::MemoryProfiler::FMemoryTag::GetParentId() const
```

AST · строки 59–59

```
59 Возвращает ParentId
```

<a id="sym-974734"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetStatName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 61 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryTag::GetStatName() const
```

Границы Ctags · строки 61–61

```
61 Возвращает StatName
```

<a id="sym-974735"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetStatFullName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 62 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryTag::GetStatFullName() const
```

Границы Ctags · строки 62–62

```
62 Возвращает StatFullName
```

<a id="sym-974736"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 64 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard(const FString & FullName) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974715)

<a id="sym-974737"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 65 · prototype

```
bool UE::Insights::MemoryProfiler::FMemoryTag::MatchesWildcard(const TArray<FString> & FullNames) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974716)

<a id="sym-974738"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 67 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemoryTag::GetTrackerId() const
```

AST · строки 67–67

```
67 Возвращает TrackerId
```

<a id="sym-974739"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetTagSetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 68 · function

```
FMemoryTagSetId UE::Insights::MemoryProfiler::FMemoryTag::GetTagSetId() const
```

AST · строки 68–68

```
68 Возвращает TagSetId
```

<a id="sym-974740"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 70 · function

```
const FLinearColor & UE::Insights::MemoryProfiler::FMemoryTag::GetColor() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Color
```

<a id="sym-974741"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::SetColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 71 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::SetColor(FLinearColor InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в Color значение InColor
```

<a id="sym-974742"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::SetColorAuto

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 72 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTag::SetColorAuto()
```

[Разбор связанной реализации](symbols-0975.md#sym-974713)

<a id="sym-974743"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::SetRandomColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 73 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTag::SetRandomColor()
```

[Разбор связанной реализации](symbols-0975.md#sym-974714)

<a id="sym-974744"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetParent

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 75 · function

```
FMemoryTag * UE::Insights::MemoryProfiler::FMemoryTag::GetParent() const
```

AST · строки 75–75

```
75 Возвращает Parent
```

<a id="sym-974745"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetChildren

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 76 · function

```
const TSet<FMemoryTag * > & UE::Insights::MemoryProfiler::FMemoryTag::GetChildren() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Children
```

<a id="sym-974746"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::IsAddedToGraph

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 78 · function

```
bool UE::Insights::MemoryProfiler::FMemoryTag::IsAddedToGraph() const
```

AST · строки 78–78

```
78 Возвращает Tracks.Num() > 0
```

<a id="sym-974747"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::GetGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 79 · function

```
const TSet<TSharedPtr<FMemoryGraphTrack>> & UE::Insights::MemoryProfiler::FMemoryTag::GetGraphTracks() const
```

Границы Ctags · строки 79–79

```
79 Возвращает Tracks
```

<a id="sym-974748"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::AddTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 80 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::AddTrack(TSharedPtr<FMemoryGraphTrack> InTrack)
```

Передаёт управление Tracks.Add с аргументами InTrack. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает Tracks.Add(InTrack)
```

<a id="sym-974749"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::RemoveTrack

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 81 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::RemoveTrack(TSharedPtr<FMemoryGraphTrack> InTrack)
```

Передаёт управление Tracks.Remove с аргументами InTrack. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает Tracks.Remove(InTrack)
```

<a id="sym-974750"></a>

## UE::Insights::MemoryProfiler::FMemoryTag::RemoveAllTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 82 · function

```
void UE::Insights::MemoryProfiler::FMemoryTag::RemoveAllTracks()
```

Передаёт управление Tracks.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает Tracks.Reset()
```

<a id="sym-974751"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::FMemoryTagList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 104 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTagList::FMemoryTagList()
```

[Разбор связанной реализации](symbols-0975.md#sym-974717)

<a id="sym-974752"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::~FMemoryTagList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 105 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTagList::~FMemoryTagList()
```

[Разбор связанной реализации](symbols-0975.md#sym-974718)

<a id="sym-974753"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::GetSerialNumber

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 107 · function

```
uint32 UE::Insights::MemoryProfiler::FMemoryTagList::GetSerialNumber() const
```

AST · строки 107–107

```
107 Возвращает SerialNumber
```

<a id="sym-974754"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::GetTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 108 · function

```
const TArray<FMemoryTag * > & UE::Insights::MemoryProfiler::FMemoryTagList::GetTags() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Tags
```

<a id="sym-974755"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::GetTagById

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 110 · prototype

```
FMemoryTag * UE::Insights::MemoryProfiler::FMemoryTagList::GetTagById(FMemoryTrackerId InTrackerId,FMemoryTagId InTagId) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974719)

<a id="sym-974756"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 112 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTagList::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974720)

<a id="sym-974757"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::Update

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 113 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTagList::Update()
```

[Разбор связанной реализации](symbols-0975.md#sym-974721)

<a id="sym-974758"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::FilterTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 119 · prototype

```
int32 UE::Insights::MemoryProfiler::FMemoryTagList::FilterTags(const TArray<FString> & InIncludeStats,const TArray<FString> & InIgnoreStats,TArray<FMemoryTag * > & OutTags) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974725)

Комментарий исходника

```
Filters the list of tags using wildcard matching (on tag's full name).
Returns the number of tags added to the output tags array.
```

<a id="sym-974759"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 122 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTagList::UpdateInternal()
```

[Разбор связанной реализации](symbols-0975.md#sym-974722)

<a id="sym-974760"></a>

## UE::Insights::MemoryProfiler::FMemoryTagList::UpdateParentAndStatFullName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTag.h, строка 123 · prototype

```
void UE::Insights::MemoryProfiler::FMemoryTagList::UpdateParentAndStatFullName(FMemoryTag & Tag)
```

[Разбор связанной реализации](symbols-0975.md#sym-974724)

<a id="sym-974761"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::FMemoryTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.cpp, строка 16 · function

```
UE::Insights::MemoryProfiler::FMemoryTracker::FMemoryTracker(FMemoryTrackerId InTrackerId,const FString InTrackerName)
```

AST · строки 16–21

```
17 Инициализирует — : Id(InTrackerId) , Name(InTrackerName)
19 Пустое тело функции.
```

<a id="sym-974762"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::~FMemoryTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.cpp, строка 25 · function

```
UE::Insights::MemoryProfiler::FMemoryTracker::~FMemoryTracker()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-974763"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::IsValidTrackerId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 23 · function

```
bool UE::Insights::MemoryProfiler::FMemoryTracker::IsValidTrackerId(FMemoryTrackerId InTrackerId)
```

AST · строки 23–23

```
23 Возвращает (uint32(InTrackerId) & ~0x3F) == 0
```

<a id="sym-974764"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::AsFlag

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 24 · function

```
uint64 UE::Insights::MemoryProfiler::FMemoryTracker::AsFlag(FMemoryTrackerId InTrackerId)
```

AST · строки 24–24

```
24 Возвращает IsValidTrackerId(InTrackerId) ? (1ULL << static_cast<uint32>(InTrackerId)) : 0
```

<a id="sym-974765"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::FMemoryTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 27 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTracker::FMemoryTracker(FMemoryTrackerId InTrackerId,const FString InTrackerName)
```

[Разбор связанной реализации](symbols-0975.md#sym-974761)

<a id="sym-974766"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::~FMemoryTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 28 · prototype

```
UE::Insights::MemoryProfiler::FMemoryTracker::~FMemoryTracker()
```

[Разбор связанной реализации](symbols-0975.md#sym-974762)

<a id="sym-974767"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::GetId

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 30 · function

```
FMemoryTrackerId UE::Insights::MemoryProfiler::FMemoryTracker::GetId() const
```

AST · строки 30–30

```
30 Возвращает Id
```

<a id="sym-974768"></a>

## UE::Insights::MemoryProfiler::FMemoryTracker::GetName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/MemoryTracker.h, строка 31 · function

```
const FString & UE::Insights::MemoryProfiler::FMemoryTracker::GetName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Name
```

<a id="sym-974769"></a>

## UE::Insights::MemoryProfiler::FReportTypeConfig::FReportTypeConfig

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/Report.h, строка 85 · prototype

```
UE::Insights::MemoryProfiler::FReportTypeConfig::FReportTypeConfig()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974770"></a>

## UE::Insights::MemoryProfiler::FReportTypeConfig::FReportTypeConfig

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/Report.h, строка 88 · prototype

```
UE::Insights::MemoryProfiler::FReportTypeConfig::FReportTypeConfig(const FReportTypeConfig &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-974771"></a>

## UE::Insights::MemoryProfiler::FReportConfig::FReportConfig

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/Report.h, строка 99 · prototype

```
UE::Insights::MemoryProfiler::FReportConfig::FReportConfig()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-974772"></a>

## UE::Insights::MemoryProfiler::FReportConfig::FReportConfig

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/Report.h, строка 102 · prototype

```
UE::Insights::MemoryProfiler::FReportConfig::FReportConfig(const FReportConfig &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-974773"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 21 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML(FReportConfig & ReportConfig,FString Path)
```

AST · строки 21–27

```
23 Записывает в Status значение EStatus::Completed
24 Вызывает ErrorMessages.Empty()
26 Вызывает LoadReportGraphsXML_Internal(ReportConfig, Path)
```

<a id="sym-974774"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML_Internal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 31 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML_Internal(FReportConfig & ReportConfig,FString Path)
```

AST · строки 31–112

```
33 Вызывает UE_LOGF(TraceInsights, Log, "[Report] Loading Report Graphs from \"%ls\"...", *Path)
35 Объявляет — FXmlFile XmlFile;
36 Если (XmlFile.LoadFile(Path))
38   Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
39   Если (RootNode)
41     Объявляет — const FString& RootNodeTag = RootNode->GetTag();
42     Если (RootNodeTag == TEXT("graphGroups"))
45       Объявляет — FGraphConfig BaseSettings1;
47       Перебор — for (const FXmlNode* Node : RootNode->GetChildrenNodes())
49         Объявляет — const FString& NodeTag = Node->GetTag();
50         Если (NodeTag == TEXT("baseSettings"))
52           Вызывает ParseGraph(BaseSettings1, Node)
54         Иначе
54           Если (NodeTag == TEXT("graphGroup"))
58             Объявляет — FGraphConfig BaseSettings2 = BaseSettings1;
60             Объявляет — FGraphGroupConfig& GraphGroupConfig = ReportConfig.GraphGroups.AddDefaulted_GetRef();
62             Записывает в GraphGroupConfig.Name значение Node->GetAttribute(TEXT("name"))
64             Перебор — for (const FXmlNode* GraphNode : Node->GetChildrenNodes())
66               Объявляет — const FString& GraphNodeTag = GraphNode->GetTag();
67               Если (GraphNodeTag == TEXT("baseSettings"))
69                 Вызывает ParseGraph(BaseSettings2, GraphNode)
71               Иначе
71                 Если (GraphNodeTag == TEXT("graph"))
73                   Объявляет — FGraphConfig GraphConfig = BaseSettings2;
74                   Вызывает ParseGraph(GraphConfig, GraphNode)
75                   Вызывает GraphGroupConfig.Graphs.Add(MoveTemp(GraphConfig))
77                 Иначе
79                   Вызывает UnknownXmlNode(GraphNode, Node)
83           Иначе
85             Вызывает UnknownXmlNode(Node, RootNode)
89     Иначе
91       Вызывает UnknownXmlNode(RootNode, nullptr)
94   Иначе
96     Объявляет — FText DetailMsg = FText::Format(LOCTEXT("FailedToLoad_ReportGraphsFmt", "Failed to load Report Graphs from \"{0}\".{1}No root xml node."), FText::FromString(Path), FText::FromString(LINE_TERMINATOR));
100     Вызывает LogError(DetailMsg)
103 Иначе
105   Объявляет — FText DetailMsg = FText::Format(LOCTEXT("FailedToLoad_ReportGraphsFmt2", "Failed to load Report Graphs from \"{0}\".{1}{2}"), FText::FromString(Path), FText::FromString(LINE_TERMINATOR), FText::FromString(XmlFile.GetLastError()));
110   Вызывает LogError(DetailMsg)
```

<a id="sym-974775"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseGraph

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 116 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseGraph(FGraphConfig & GraphConfig,const FXmlNode * XmlNode)
```

AST · строки 116–229

```
118 Перебор — for (const FXmlAttribute& XmlAttribute : XmlNode->GetAttributes())
120   Объявляет — const FString& Tag = XmlAttribute.GetTag();
121   Объявляет — const FString& Value = XmlAttribute.GetValue();
123   Если (Tag == TEXT("title"))
125     Записывает в GraphConfig.Title значение Value
127   Иначе
127     Если (Tag == TEXT("statString"))
129       Записывает в GraphConfig.StatString значение Value
131     Иначе
131       Если (Tag == TEXT("ignoreStats"))
133         Записывает в GraphConfig.IgnoreStats значение Value
135       Иначе
135         Если (Tag == TEXT("hideStatPrefix"))
137           Записывает в GraphConfig.HideStatPrefix значение Value
139         Иначе
139           Если (Tag == TEXT("mainStat"))
141             Записывает в GraphConfig.MainStat значение Value
143           Иначе
143             Если (Tag == TEXT("showEvents"))
145               Записывает в GraphConfig.ShowEvents значение Value
147             Иначе
147               Если (Tag == TEXT("maxHierarchyDepth"))
149                 Записывает в GraphConfig.MaxHierarchyDepth значение FCString::Atoi(*Value)
151               Иначе
151                 Если (Tag == TEXT("stacked"))
153                   Записывает в GraphConfig.bStacked значение FCString::Atoi(*Value) != 0
155                 Иначе
155                   Если (Tag == TEXT("requiresDetailedStats"))
157                     Записывает в GraphConfig.bRequiresDetailedStats значение FCString::Atoi(*Value) != 0
159                   Иначе
159                     Если (Tag == TEXT("showAverages"))
161                       Записывает в GraphConfig.bShowAverages значение FCString::Atoi(*Value) != 0
163                     Иначе
163                       Если (Tag == TEXT("smooth"))
165                         Записывает в GraphConfig.bSmooth значение FCString::Atoi(*Value) != 0
167                       Иначе
167                         Если (Tag == TEXT("vsync"))
169                           Записывает в GraphConfig.bVSync значение FCString::Atoi(*Value) != 0
171                         Иначе
171                           Если (Tag == TEXT("legendAverageThreshold"))
173                             Записывает в GraphConfig.LegendAverageThreshold значение FCString::Atod(*Value)
175                           Иначе
175                             Если (Tag == TEXT("smoothKernelSize"))
177                               Записывает в GraphConfig.SmoothKernelSize значение FCString::Atod(*Value)
179                             Иначе
179                               Если (Tag == TEXT("smoothKernelPercent"))
181                                 Записывает в GraphConfig.SmoothKernelPercent значение FCString::Atod(*Value)
183                               Иначе
183                                 Если (Tag == TEXT("thickness"))
185                                   Записывает в GraphConfig.Thickness значение FCString::Atod(*Value)
187                                 Иначе
187                                   Если (Tag == TEXT("compression"))
189                                     Записывает в GraphConfig.Compression значение FCString::Atod(*Value)
191                                   Иначе
191                                     Если (Tag == TEXT("width"))
193                                       Записывает в GraphConfig.Width значение FCString::Atof(*Value)
195                                     Иначе
195                                       Если (Tag == TEXT("height"))
197                                         Записывает в GraphConfig.Height значение FCString::Atof(*Value)
199                                       Иначе
199                                         Если (Tag == TEXT("miny"))
201                                           Записывает в GraphConfig.MinY значение FCString::Atod(*Value)
203                                         Иначе
203                                           Если (Tag == TEXT("maxy"))
205                                             Записывает в GraphConfig.MaxY значение FCString::Atod(*Value)
207                                           Иначе
207                                             Если (Tag == TEXT("budget"))
209                                               Записывает в GraphConfig.Budget значение FCString::Atod(*Value)
211                                             Иначе
213                                               Вызывает UnknownXmlAttribute(XmlNode, XmlAttribute)
217 Перебор — for (const FXmlNode* ChildXmlNode : XmlNode->GetChildrenNodes())
219   Объявляет — const FString& Tag = ChildXmlNode->GetTag();
220   Если (Tag == TEXT("statString"))
222     Записывает в GraphConfig.StatString значение ChildXmlNode->GetContent()
224   Иначе
226     Вызывает UnknownXmlNode(ChildXmlNode, XmlNode)
```

<a id="sym-974776"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 233 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML(FReportConfig & ReportConfig,FString Path)
```

AST · строки 233–239

```
235 Записывает в Status значение EStatus::Completed
236 Вызывает ErrorMessages.Empty()
238 Вызывает LoadReportTypesXML_Internal(ReportConfig, Path)
```

<a id="sym-974777"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML_Internal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 243 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML_Internal(FReportConfig & ReportConfig,FString Path)
```

AST · строки 243–365

```
245 Вызывает UE_LOGF(TraceInsights, Log, "[Report] Loading Report Types from \"%ls\"...", *Path)
247 Объявляет — FXmlFile XmlFile;
248 Если (XmlFile.LoadFile(Path))
250   Объявляет — FXmlNode* RootNode = XmlFile.GetRootNode();
251   Если (RootNode)
253     Объявляет — const FString& RootNodeTag = RootNode->GetTag();
255     Если (RootNodeTag == TEXT("root"))
257       Перебор — for (const FXmlNode* Node : RootNode->GetChildrenNodes())
259         Объявляет — const FString& NodeTag = Node->GetTag();
260         Если (NodeTag == TEXT("statDisplayNameMappings"))
264         Иначе
264           Если (NodeTag == TEXT("csvEventsToStrip"))
268           Иначе
268             Если (NodeTag == TEXT("summaryTables"))
270               Перебор — for (const FXmlNode* SummaryTableNode : Node->GetChildrenNodes())
272                 Объявляет — const FString& SummaryTableNodeTag = SummaryTableNode->GetTag();
273                 Если (SummaryTableNodeTag == TEXT("summaryTable"))
275                   Объявляет — FReportSummaryTableConfig& ReportSummaryTable = ReportConfig.SummaryTables.AddDefaulted_GetRef();
276                   Вызывает ParseReportSummaryTable(ReportSummaryTable, SummaryTableNode)
278                 Иначе
280                   Вызывает UnknownXmlNode(SummaryTableNode, Node)
284             Иначе
284               Если (NodeTag == TEXT("reporttypes"))
286                 Объявляет — FString ReportGraphsFile = Node->GetAttribute(TEXT("reportGraphsFile"));
287                 Вызывает LoadReportGraphsXML_Internal(ReportConfig, FPaths::GetPath(Path) / ReportGraphsFile)
289                 Перебор — for (const FXmlNode* ReportTypeNode : Node->GetChildrenNodes())
291                   Объявляет — const FString& ReportTypeNodeTag = ReportTypeNode->GetTag();
292                   Если (ReportTypeNodeTag == TEXT("reporttype"))
294                     Объявляет — FReportTypeConfig& ReportType = ReportConfig.ReportTypes.AddDefaulted_GetRef();
295                     Вызывает ParseReportType(ReportType, ReportTypeNode)
297                   Иначе
299                     Вызывает UnknownXmlNode(ReportTypeNode, Node)
303               Иначе
305                 Вызывает UnknownXmlNode(Node, RootNode)
309     Иначе
311       Вызывает UnknownXmlNode(RootNode, nullptr)
314   Иначе
316     Объявляет — FText DetailMsg = FText::Format(LOCTEXT("FailedToLoad_ReportTypesFmt", "Failed to load Report Types from \"{0}\".{1}No root xml node."), FText::FromString(Path), FText::FromString(LINE_TERMINATOR));
320     Вызывает LogError(DetailMsg)
323 Иначе
325   Объявляет — FText DetailMsg = FText::Format(LOCTEXT("FailedToLoad_ReportTypesFmt2", "Failed to load Report Types from \"{0}\".{1}{2}"), FText::FromString(Path), FText::FromString(LINE_TERMINATOR), FText::FromString(XmlFile.GetLastError()));
330   Вызывает LogError(DetailMsg)
334 Перебор — for (FReportTypeConfig& ReportType : ReportConfig.ReportTypes)
336   Перебор — for (FReportTypeGraphConfig& ReportTypeGraph : ReportType.Graphs)
338     Объявляет — bool bGraphFound = false;
339     Перебор — for (FGraphGroupConfig& GraphGroup : ReportConfig.GraphGroups)
341       Перебор — for (FGraphConfig& Graph : GraphGroup.Graphs)
343         Если (Graph.Title == ReportTypeGraph.Title)
345           Записывает в ReportTypeGraph.GraphConfig значение &Graph
346           Записывает в bGraphFound значение true
347           Выходит из ближайшего цикла или switch — break;
350       Если (bGraphFound)
352         Выходит из ближайшего цикла или switch — break;
355     Если (!bGraphFound)
357       Объявляет — FText DetailMsg = FText::Format(LOCTEXT("ReportGraphNotFoundFmt", "Report graph \"{0}\" not found (referenced in report type \"{1}\")!"), FText::FromString(*ReportTypeGraph.Title), FText::FromString(*ReportType.Name));
361       Вызывает LogWarning(DetailMsg)
```

<a id="sym-974778"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportSummaryTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 369 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportSummaryTable(FReportSummaryTableConfig & ReportSummaryTable,const FXmlNode * XmlNode)
```

AST · строки 369–372

```
370 Пустое тело функции.
```

<a id="sym-974779"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportType

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 376 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportType(FReportTypeConfig & ReportType,const FXmlNode * XmlNode)
```

AST · строки 376–456

```
378 Перебор — for (const FXmlAttribute& XmlAttribute : XmlNode->GetAttributes())
380   Объявляет — const FString& Tag = XmlAttribute.GetTag();
381   Объявляет — const FString& Value = XmlAttribute.GetValue();
383   Если (Tag == TEXT("name"))
385     Записывает в ReportType.Name значение Value
387   Иначе
387     Если (Tag == TEXT("title"))
389       Записывает в ReportType.Title значение Value
391     Иначе
391       Если (Tag == TEXT("ignoreList"))
393         Записывает в ReportType.IgnoreList значение Value
395       Иначе
395         Если (Tag == TEXT("vsync"))
397           Записывает в ReportType.bVSync значение (FCString::Atoi(*Value) != 0)
399         Иначе
401           Вызывает UnknownXmlAttribute(XmlNode, XmlAttribute)
405 Перебор — for (const FXmlNode* ChildXmlNode : XmlNode->GetChildrenNodes())
407   Объявляет — const FString& ChildXmlNodeTag = ChildXmlNode->GetTag();
408   Если (ChildXmlNodeTag == TEXT("autodetection"))
412   Иначе
412     Если (ChildXmlNodeTag == TEXT("metadataToShow"))
414       Записывает в ReportType.MetadataToShow значение ChildXmlNode->GetContent()
416     Иначе
416       Если (ChildXmlNodeTag == TEXT("summary"))
420       Иначе
420         Если (ChildXmlNodeTag == TEXT("graph"))
422           Объявляет — FReportTypeGraphConfig& ReportTypeGraph = ReportType.Graphs.AddDefaulted_GetRef();
424           Перебор — for (const FXmlAttribute& XmlAttribute : ChildXmlNode->GetAttributes())
426             Объявляет — const FString& Tag = XmlAttribute.GetTag();
427             Объявляет — const FString& Value = XmlAttribute.GetValue();
429             Если (Tag == TEXT("title"))
431               Записывает в ReportTypeGraph.Title значение Value
433             Иначе
433               Если (Tag == TEXT("budget"))
435                 Записывает в ReportTypeGraph.Budget значение FCString::Atod(*Value)
437               Иначе
437                 Если (Tag == TEXT("inSummary"))
439                   Записывает в ReportTypeGraph.bInSummary значение (FCString::Atoi(*Value) != 0)
441                 Иначе
441                   Если (Tag == TEXT("inMainSummary"))
443                     Записывает в ReportTypeGraph.bInMainSummary значение (FCString::Atoi(*Value) != 0)
445                   Иначе
447                     Вызывает UnknownXmlAttribute(ChildXmlNode, XmlAttribute)
451         Иначе
453           Вызывает UnknownXmlNode(ChildXmlNode, XmlNode)
```

<a id="sym-974780"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 460 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlNode(const FXmlNode * XmlChildNode,const FXmlNode * XmlParentNode)
```

AST · строки 460–474

```
462 Если (XmlParentNode != nullptr)
464   Объявляет — FText DetailMsg = FText::Format(LOCTEXT("UnknownXmlChildNodeFmt", "Unknown XML child node <{0}> in <{1}> node."), FText::FromString(*XmlChildNode->GetTag()), FText::FromString(*XmlParentNode->GetTag()));
468   Вызывает LogWarning(DetailMsg)
470 Иначе
472   Вызывает LogError(LOCTEXT("FailedToLoad_NoRootXmlNode", "Failed to load Report. No root xml node."))
```

<a id="sym-974781"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlAttribute

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 478 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlAttribute(const FXmlNode * XmlNode,const FXmlAttribute & XmlAttribute)
```

AST · строки 478–486

```
480 Объявляет — FText DetailMsg = FText::Format(LOCTEXT("UnknownXmlAttributeFmt", "Unknown XML attribute {0}=\"{1}\" in <{2}> node."), FText::FromString(*XmlAttribute.GetTag()), FText::FromString(*XmlAttribute.GetValue()), FText::FromString(*XmlNode->GetTag()));
485 Вызывает LogWarning(DetailMsg)
```

<a id="sym-974782"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::AutoLoadLLMReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 490 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::AutoLoadLLMReportXML(FReportConfig & ReportConfig)
```

AST · строки 490–497

```
495 Объявляет — FString ReportTypesFilename(TEXT("Engine/Binaries/DotNET/CsvTools/LLMReportTypes.xml"));
496 Вызывает LoadReportTypesXML(ReportConfig, FPaths::RootDir() / ReportTypesFilename)
```

<a id="sym-974783"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LogError

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 501 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LogError(const FText & Text)
```

AST · строки 501–508

```
503 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
504 Вызывает Message->AddToken(FDynamicTextToken::Create(Text))
506 Вызывает ErrorMessages.Add(Message)
507 Записывает в Status значение EStatus::Error
```

<a id="sym-974784"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LogWarning

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.cpp, строка 512 · function

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LogWarning(const FText & Text)
```

AST · строки 512–523

```
514 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning);
515 Вызывает Message->AddToken(FDynamicTextToken::Create(Text))
517 Вызывает ErrorMessages.Add(Message)
519 Если (Status == EStatus::Completed)
521   Записывает в Status значение EStatus::CompletedWithWarnings
```

<a id="sym-974785"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 30 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML(FReportConfig & ReportConfig,FString Filename)
```

[Разбор связанной реализации](symbols-0975.md#sym-974773)

<a id="sym-974786"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 31 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML(FReportConfig & ReportConfig,FString Filename)
```

[Разбор связанной реализации](symbols-0975.md#sym-974776)

<a id="sym-974787"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::AutoLoadLLMReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 32 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::AutoLoadLLMReportXML(FReportConfig & ReportConfig)
```

[Разбор связанной реализации](symbols-0975.md#sym-974782)

<a id="sym-974788"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::GetErrorMessages

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 33 · function

```
const TArray<TSharedRef<FTokenizedMessage>> UE::Insights::MemoryProfiler::FReportXmlParser::GetErrorMessages()
```

AST · строки 33–33

```
33 Возвращает ErrorMessages
```

<a id="sym-974789"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::GetStatus

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 34 · function

```
EStatus UE::Insights::MemoryProfiler::FReportXmlParser::GetStatus()
```

AST · строки 34–34

```
34 Возвращает Status
```

<a id="sym-974790"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML_Internal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 37 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportGraphsXML_Internal(FReportConfig & ReportConfig,FString Filename)
```

[Разбор связанной реализации](symbols-0975.md#sym-974774)

<a id="sym-974791"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML_Internal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 38 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LoadReportTypesXML_Internal(FReportConfig & ReportConfig,FString Filename)
```

[Разбор связанной реализации](symbols-0975.md#sym-974777)

<a id="sym-974792"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseGraph

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 39 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseGraph(FGraphConfig & GraphConfig,const FXmlNode * XmlNode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974775)

<a id="sym-974793"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportSummaryTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 40 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportSummaryTable(FReportSummaryTableConfig & ReportSummaryTable,const FXmlNode * XmlNode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974778)

<a id="sym-974794"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportType

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 41 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::ParseReportType(FReportTypeConfig & ReportType,const FXmlNode * XmlNode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974779)

<a id="sym-974795"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 42 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlNode(const FXmlNode * XmlNode,const FXmlNode * XmlParentNode=nullptr)
```

[Разбор связанной реализации](symbols-0975.md#sym-974780)

<a id="sym-974796"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlAttribute

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 43 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::UnknownXmlAttribute(const FXmlNode * XmlNode,const FXmlAttribute & XmlAttribute)
```

[Разбор связанной реализации](symbols-0975.md#sym-974781)

<a id="sym-974797"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LogError

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 44 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LogError(const FText & Text)
```

[Разбор связанной реализации](symbols-0975.md#sym-974783)

<a id="sym-974798"></a>

## UE::Insights::MemoryProfiler::FReportXmlParser::LogWarning

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/ViewModels/ReportXmlParser.h, строка 45 · prototype

```
void UE::Insights::MemoryProfiler::FReportXmlParser::LogWarning(const FText & Text)
```

[Разбор связанной реализации](symbols-0975.md#sym-974784)

<a id="sym-974799"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SMemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 70 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SMemAllocTableTreeView()
```

Выполняет присваивание bRunInAsyncMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bRunInAsyncMode значение true
```

<a id="sym-974800"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::~SMemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 77 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::~SMemAllocTableTreeView()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-974801"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 83 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FMemAllocTable> InTablePtr)
```

AST · строки 83–89

```
85 Вызывает ConstructWidget(InTablePtr)
88 Вызывает ApplyViewPreset(*(*GetAvailableViewPresets())[0])
```

<a id="sym-974802"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 94 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructToolbar()
```

AST · строки 94–108

```
96 Объявляет — TSharedPtr<SHorizontalBox> Box = SNew(SHorizontalBox);
98 Вызывает ConstructViewPreset(Box)
100 Операция — Box->AddSlot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ConstructFunctionToggleButton() ]
107 Возвращает Box
```

<a id="sym-974803"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 114 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFooter()
```

AST · строки 114–166

```
116 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(2.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemAllocTableTreeView::GetQueryInfo) .ToolTipText(this, &SMemAllocTableTreeView::GetQueryInfoTooltip) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("FooterSeparator", " : ")) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 2.0f, 8.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemAllocTableTreeView::GetFooterLeftText) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemAllocTableTreeView::GetFooterCenterText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(8.0f, 2.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemAllocTableTreeView::GetSymbolResolutionStatus) .ToolTipText(this, &SMemAllocTableTreeView::GetSymbolResolutionTooltip) ]
```

<a id="sym-974804"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 171 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings()
```

AST · строки 171–223

```
173 Вызывает STableTreeView::InternalCreateGroupings()
175 Вызывает AvailableGroupings.RemoveAll( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { if (Grouping->Is<FTreeNodeGroupingByUniqueValue>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId(); if (ColumnId == FMemAllocTableColumns::StartEventIndexColumnId || ColumnId == FMemAllocTableColumns::EndEventIndexColumnId || ColumnId == FMemAllocTableColumns::CountColumnId) { return true; } } else if (Grouping->Is<FTreeNodeGroupingByPathBreakdown>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId(); if (ColumnId == FMemAllocTableColumns::AllocFunctionColumnId || ColumnId == FMemAllocTableColumns::FreeFunctionColumnId || ColumnId == FMemAllocTableColumns::ClassNameColumnId) { return true; } } return false; })
201 Объявляет — int32 Index = 1;
203 Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingBySize>(), Index++)
205 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = Session.IsValid() ? TraceServices::ReadAllocationsProvider(*Session.Get()) : nullptr;
207 Если (AllocationsProvider)
209   Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByTag>(*AllocationsProvider), Index++)
212 Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByCallstack>(true, false, bIsCallstackGroupingByFunction), Index++)
213 Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByCallstack>(true, true, bIsCallstackGroupingByFunction), Index++)
214 Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByCallstack>(false, false, bIsCallstackGroupingByFunction), Index++)
215 Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByCallstack>(false, true, bIsCallstackGroupingByFunction), Index++)
217 Если (AllocationsProvider)
219   Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingByHeap>(*AllocationsProvider), Index++)
220   Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingBySwapPage>(*AllocationsProvider, true, bIsCallstackGroupingByFunction), Index++)
221   Вызывает AvailableGroupings.Insert(MakeShared<FMemAllocGroupingBySwapPage>(*AllocationsProvider, false, bIsCallstackGroupingByFunction), Index++)
```

<a id="sym-974805"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings::__anonc62800550102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 177 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings::__anonc62800550102(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 177–199

```
176 Захват лямбды — []
178 Если (Grouping->Is<FTreeNodeGroupingByUniqueValue>())
180   Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId();
181   Если (ColumnId == FMemAllocTableColumns::StartEventIndexColumnId || ColumnId == FMemAllocTableColumns::EndEventIndexColumnId || ColumnId == FMemAllocTableColumns::CountColumnId)
185     Возвращает true
188 Иначе
188   Если (Grouping->Is<FTreeNodeGroupingByPathBreakdown>())
190     Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId();
191     Если (ColumnId == FMemAllocTableColumns::AllocFunctionColumnId || ColumnId == FMemAllocTableColumns::FreeFunctionColumnId || ColumnId == FMemAllocTableColumns::ClassNameColumnId)
195       Возвращает true
198 Возвращает false
```

<a id="sym-974806"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 227 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitAvailableViewPresets()
```

AST · строки 227–245

```
229 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateDefaultViewPreset(*this))
230 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateDetailedViewPreset(*this))
231 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateHeapViewPreset(*this))
232 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateSizeViewPreset(*this))
233 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateTagViewPreset(*this))
234 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateAssetViewPreset(*this))
235 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateClassNameViewPreset(*this))
236 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateCallstackViewPreset(*this, false, true))
237 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateCallstackViewPreset(*this, true, true))
238 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateCallstackViewPreset(*this, false, false))
239 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateCallstackViewPreset(*this, true, false))
240 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreatePlatformPageViewPreset(*this))
241 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateSwapViewPreset(*this, true))
242 Вызывает AvailableViewPresets.Add(FMemAllocTableViewPresets::CreateSwapViewPreset(*this, false))
244 Записывает в SelectedViewPreset значение AvailableViewPresets[0]
```

<a id="sym-974807"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 249 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Reset()
```

Передаёт управление STableTreeView::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–253

```
252 Вызывает STableTreeView::Reset()
```

<a id="sym-974808"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 257 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 257–271

```
259 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
261 Если (bHasPendingQueryReset && !bIsUpdateRunning)
263   Вызывает ResetAndStartQuery()
264   Записывает в bHasPendingQueryReset значение false
267 Если (!bIsUpdateRunning)
269   Вызывает RebuildTree(false)
```

<a id="sym-974809"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 275 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree(bool bResync)
```

AST · строки 275–400

```
277 Объявляет — FStopwatch Stopwatch;
278 Вызывает Stopwatch.Start()
280 Объявляет — FStopwatch SyncStopwatch;
281 Вызывает SyncStopwatch.Start()
283 Если (bResync)
285   Вызывает TableRowNodes.Empty()
288 Объявляет — const int32 PreviousNodeCount = TableRowNodes.Num();
290 Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = GetMemAllocTable();
292 Если (Session.IsValid() && MemAllocTable.IsValid())
294   Объявляет — TraceServices::IAllocationsProvider::EQueryStatus QueryStatus;
295   Вызывает UpdateQuery(QueryStatus)
297   Если (QueryStatus == TraceServices::IAllocationsProvider::EQueryStatus::Done)
299     Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Rebuilding tree...")
300     Объявляет — TArray<FMemoryAlloc>& Allocs = MemAllocTable->GetAllocs();
302     Объявляет — const int32 TotalAllocCount = Allocs.Num();
303     Если (TotalAllocCount != TableRowNodes.Num())
305       Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Creating nodes (%d nodes --> %d allocs)...", TableRowNodes.Num(), TotalAllocCount)
307       Если (TableRowNodes.Num() > TotalAllocCount)
309         Вызывает TableRowNodes.Empty()
311       Вызывает TableRowNodes.Reserve(TotalAllocCount)
313       Объявляет — uint32 HeapAllocCount = 0;
314       Объявляет — uint32 SwapAllocCount = 0;
315       Объявляет — const FName BaseNodeName(TEXT("alloc"));
316       Объявляет — const FName BaseHeapName(TEXT("heap"));
317       Объявляет — const FName BaseSwapName(TEXT("swap"));
318       Цикл — for (int32 AllocIndex = TableRowNodes.Num(); AllocIndex < TotalAllocCount; ++AllocIndex)
320         Объявляет — const FMemoryAlloc* Alloc = MemAllocTable->GetMemAlloc(AllocIndex);
322         Если (Alloc->bIsHeap)
324           Операция — ++HeapAllocCount
325           Если (!bIncludeHeapAllocs)
327             Переходит к следующей итерации — continue;
331         Если (Alloc->bIsSwap)
333           Операция — ++SwapAllocCount
334           Если (!bIncludeSwapAllocs)
336             Переходит к следующей итерации — continue;
340         Если (!PackageFilter.IsEmpty())
342           Объявляет — const TCHAR* PackageString = Alloc->GetPackage();
343           Если (!PackageString || !PackageFilter.Contains(PackageString))
345             Переходит к следующей итерации — continue;
349         Объявляет — FName NodeName(Alloc->bIsHeap ? BaseHeapName : (Alloc->bIsSwap ? BaseSwapName : BaseNodeName), static_cast<int32>(Alloc->GetStartEventIndex() + 1));
350         Объявляет — FMemAllocNodePtr NodePtr = MakeShared<FMemAllocNode>(NodeName, MemAllocTable, AllocIndex);
351         Вызывает TableRowNodes.Add(NodePtr)
355       Если (PackageFilter.IsEmpty())
357         Вызывает ensure(TableRowNodes.Num() == TotalAllocCount - (bIncludeHeapAllocs ? 0 : HeapAllocCount) - (bIncludeSwapAllocs ? 0 : SwapAllocCount))
363 Вызывает SyncStopwatch.Stop()
365 Если (bResync || TableRowNodes.Num() != PreviousNodeCount)
368   Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
369   Вызывает TreeView->GetSelectedItems(SelectedItems)
371   Вызывает UpdateTree()
373   Вызывает TreeView->RebuildList()
376   Если (SelectedItems.Num() > 0)
378     Вызывает TreeView->ClearSelection()
379     Перебор — for (FTableTreeNodePtr& NodePtr : SelectedItems)
381       Записывает в NodePtr значение GetNodeByTableRowIndex(NodePtr->GetRowIndex())
383     Вызывает SelectedItems.RemoveAll([](const FTableTreeNodePtr& NodePtr) { return !NodePtr.IsValid(); })
384     Если (SelectedItems.Num() > 0)
386       Вызывает TreeView->SetItemSelection(SelectedItems, true)
387       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
392 Вызывает Stopwatch.Stop()
393 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
394 Если (TotalTime > 0.01)
396   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
397   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d nodes (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, TableRowNodes.Num(), TableRowNodes.Num() - PreviousNodeCount)
```

<a id="sym-974810"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree::__anonc62800550202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 383 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree::__anonc62800550202(const FTableTreeNodePtr& NodePtr)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — []
383 Возвращает !NodePtr.IsValid()
```

<a id="sym-974811"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OnQueryInvalidated

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 404 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OnQueryInvalidated()
```

AST · строки 404–418

```
406 Вызывает CancelQuery()
408 Если (bIsUpdateRunning)
410   Записывает в bHasPendingQueryReset значение true
412 Иначе
414   Вызывает ResetAndStartQuery()
417 Вызывает UpdateQueryInfo()
```

<a id="sym-974812"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ResetAndStartQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 422 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ResetAndStartQuery()
```

AST · строки 422–447

```
425 Объявляет — const TArray<TSharedRef<ITableTreeViewPreset>>* ViewPresets = GetAvailableViewPresets();
426 Если (ViewPresets && ViewPresets->Num() > 3)
428   Объявляет — constexpr int32 DefaultPresetIndex = 0;
429   Объявляет — constexpr int32 HeapPresetIndex = 2;
430   Вызывает SelectViewPreset((*ViewPresets)[HasHeapAllocs() ? HeapPresetIndex : DefaultPresetIndex].ToSharedPtr())
433 Вызывает TableRowNodes.Reset()
435 Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = GetMemAllocTable();
436 Если (MemAllocTable)
438   Вызывает MemAllocTable->SetTimeMarkerA(TimeMarkers[0])
440   Объявляет — TArray<FMemoryAlloc>& Allocs = MemAllocTable->GetAllocs();
441   Вызывает Allocs.Reset(10 * 1024 * 1024)
444 Вызывает StartQuery()
446 Вызывает RebuildTree(true)
```

<a id="sym-974813"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::StartQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 451 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::StartQuery()
```

AST · строки 451–499

```
453 Вызывает check(Query == 0)
455 Если (!Rule)
457   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemAlloc] Invalid query rule!")
458   Завершает вызов без значения
461 Если (!Session.IsValid())
463   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemAlloc] Invalid analysis session!")
464   Завершает вызов без значения
467 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
468 Если (!AllocationsProvider)
470   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemAlloc] Invalid allocations provider!")
471   Завершает вызов без значения
475 Объявляет — const TraceServices::IAllocationsProvider& Provider = *AllocationsProvider;
476 Объявляет — TraceServices::FProviderReadScopeLock _(Provider);
478 Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = GetMemAllocTable();
479 Если (MemAllocTable)
481   Вызывает MemAllocTable->SetPlatformPageSize(Provider.GetPlatformPageSize())
484 Объявляет — TraceServices::IAllocationsProvider::FQueryParams Params = { Rule->GetValue(), TimeMarkers[0], TimeMarkers[1], TimeMarkers[2], TimeMarkers[3] };
485 Записывает в Query значение Provider.StartQuery(Params)
488 Если (Query == 0)
490   Вызывает UE_LOGF(LogMemoryProfiler, Error, "[MemAlloc] Unsupported query rule (%ls)!", *Rule->GetShortName().ToString())
492 Иначе
494   Вызывает QueryStopwatch.Reset()
495   Вызывает QueryStopwatch.Start()
```

<a id="sym-974814"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 503 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery(TraceServices::IAllocationsProvider::EQueryStatus & OutStatus)
```

AST · строки 503–717

```
505 Если (Query == 0)
507   Записывает в OutStatus значение TraceServices::IAllocationsProvider::EQueryStatus::Unknown
508   Завершает вызов без значения
511 Если (!Session.IsValid())
513   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemAlloc] Invalid analysis session!")
514   Завершает вызов без значения
517 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
518 Если (!AllocationsProvider)
520   Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemAlloc] Invalid allocations provider!")
521   Завершает вызов без значения
523 Объявляет — const TraceServices::IAllocationsProvider& Provider = *AllocationsProvider;
525 Объявляет — const TraceServices::ICallstacksProvider* CallstacksProvider = TraceServices::ReadCallstacksProvider(*Session.Get());
527 Объявляет — const TraceServices::IMetadataProvider* MetadataProvider = TraceServices::ReadMetadataProvider(*Session.Get());
529 Объявляет — uint16 AssetMetadataType = 0;
530 Объявляет — const TraceServices::FMetadataSchema* Schema = nullptr;
531 Если (MetadataProvider)
533   Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderReadLock(*MetadataProvider);
534   Записывает в AssetMetadataType значение MetadataProvider->GetRegisteredMetadataType(TEXT("Asset"))
535   Если (AssetMetadataType == TraceServices::IMetadataProvider::InvalidMetadataId)
538     Записывает в MetadataProvider значение nullptr
540   Иначе
542     Записывает в Schema значение MetadataProvider->GetRegisteredMetadataSchema(AssetMetadataType)
546 Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(*Session.Get());
548 Объявляет — constexpr double MaxPollTime = 0.03;
549 Объявляет — FStopwatch TotalStopwatch;
550 Вызывает TotalStopwatch.Start()
552 Тело цикла — do
554   Объявляет — TraceServices::IAllocationsProvider::FQueryStatus Status = Provider.PollQuery(Query);
555   Записывает в OutStatus значение Status.Status
557   Если (Status.Status <= TraceServices::IAllocationsProvider::EQueryStatus::Done)
559     Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Query completed.")
560     Записывает в Query значение 0
561     Вызывает QueryStopwatch.Stop()
562     Завершает вызов без значения
565   Если (Status.Status == TraceServices::IAllocationsProvider::EQueryStatus::Working)
567     Выходит из ближайшего цикла или switch — break;
570   Вызывает check(Status.Status == TraceServices::IAllocationsProvider::EQueryStatus::Available)
572   Объявляет — TSharedPtr<FMemAllocTable> MemAllocTable = GetMemAllocTable();
573   Если (MemAllocTable)
575     Объявляет — TraceServices::FProviderReadScopeLock _(Provider);
577     Объявляет — TArray<FMemoryAlloc>& Allocs = MemAllocTable->GetAllocs();
579     Объявляет — FStopwatch ResultStopwatch;
580     Объявляет — FStopwatch PageStopwatch;
581     Вызывает ResultStopwatch.Start()
582     Объявляет — uint32 PageCount = 0;
583     Объявляет — uint32 TotalAllocCount = 0;
587     Объявляет — TraceServices::IAllocationsProvider::FQueryResult Result = Status.NextResult();
588     Цикл с условием — while (Result.IsValid())
590       Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Page with %u allocs...", Result->Num())
592       Операция — ++PageCount
593       Вызывает PageStopwatch.Restart()
595       Объявляет — const uint32 AllocCount = Result->Num();
596       Обновляет TotalAllocCount операцией += с AllocCount
598       Объявляет — int32 AllocsDestIndex = Allocs.Num();
599       Вызывает Allocs.AddUninitialized(AllocCount)
601       Цикл — for (uint32 AllocIndex = 0; AllocIndex < AllocCount; ++AllocIndex, ++AllocsDestIndex)
603         Объявляет — const TraceServices::IAllocationsProvider::FAllocation* Allocation = Result->Get(AllocIndex);
604         Объявляет — FMemoryAlloc& Alloc = Allocs[AllocsDestIndex];
606         Записывает в Alloc.StartEventIndex значение Allocation->GetStartEventIndex()
607         Записывает в Alloc.EndEventIndex значение Allocation->GetEndEventIndex()
609         Записывает в Alloc.StartTime значение Allocation->GetStartTime()
610         Записывает в Alloc.EndTime значение Allocation->GetEndTime()
612         Записывает в Alloc.Address значение Allocation->GetAddress()
613         Записывает в Alloc.Size значение int64(Allocation->GetSize())
615         Записывает в Alloc.TagId значение Allocation->GetTag()
616         Записывает в Alloc.Tag значение Provider.GetTagFullPath(Allocation->GetTag())
618         Записывает в Alloc.Asset значение nullptr
619         Записывает в Alloc.ClassName значение nullptr
620         Записывает в Alloc.Package значение nullptr
622         Объявляет — const uint32 MetadataId = Allocation->GetMetadataId();
623         Если (MetadataId != TraceServices::IMetadataProvider::InvalidMetadataId && MetadataProvider && DefinitionProvider)
625           Объявляет — TraceServices::FProviderReadScopeLock MetadataProviderReadLock(*MetadataProvider);
626           Вызывает MetadataProvider->EnumerateMetadata(Allocation->GetAllocThreadId(), MetadataId, [AssetMetadataType, Schema, &Alloc, DefinitionProvider](uint32 StackDepth, uint16 Type, const void* Data, uint32 Size) -> bool { if (Type == AssetMetadataType) { TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider); const auto Reader = Schema->Reader(); const auto AssetNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0); const auto AssetName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*AssetNameRef); if (AssetName) { Alloc.Asset = AssetName->Display; } const auto ClassNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 1); const auto ClassName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*ClassNameRef); if (ClassName) { Alloc.ClassName = ClassName->Display; } const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2); const auto PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef); if (PackageName) { Alloc.Package = PackageName->Display; } return false; } return true; })
657         Записывает в Alloc.AllocThreadId значение uint16(Allocation->GetAllocThreadId())
658         Записывает в Alloc.FreeThreadId значение uint16(Allocation->GetFreeThreadId())
660         Записывает в Alloc.AllocCallstackId значение Allocation->GetAllocCallstackId()
661         Записывает в Alloc.FreeCallstackId значение Allocation->GetFreeCallstackId()
663         Если (CallstacksProvider)
665           Записывает в Alloc.AllocCallstack значение CallstacksProvider->GetCallstack(Allocation->GetAllocCallstackId())
666           Вызывает check(Alloc.AllocCallstack != nullptr)
668           Записывает в Alloc.FreeCallstack значение CallstacksProvider->GetCallstack(Allocation->GetFreeCallstackId())
669           Вызывает check(Alloc.FreeCallstack != nullptr)
671         Иначе
673           Записывает в Alloc.AllocCallstack значение nullptr
674           Записывает в Alloc.FreeCallstack значение nullptr
677         Записывает в Alloc.RootHeap значение Allocation->GetRootHeap()
678         Записывает в Alloc.bIsHeap значение Allocation->IsHeap()
679         Записывает в Alloc.bIsSwap значение Allocation->IsSwap()
681         Записывает в Alloc.bIsDecline значение false
682         Если (Rule->GetValue() == TraceServices::IAllocationsProvider::EQueryRule::aAfaBf)
684           Если (Alloc.StartTime <= TimeMarkers[0] && Alloc.EndTime <= TimeMarkers[1])
686             Записывает в Alloc.Size значение -Alloc.Size
687             Записывает в Alloc.bIsDecline значение true
692       Вызывает PageStopwatch.Stop()
693       Объявляет — const double PageTime = PageStopwatch.GetAccumulatedTime();
694       Если (PageTime > 0.01)
696         Объявляет — const double Speed = (PageTime * 1000000.0) / AllocCount;
697         Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Query result for page %u (%u allocs, slack=%u) retrieved in %.3fs (speed: %.3f seconds per 1M allocs).", PageCount, AllocCount, Allocs.GetSlack(), PageTime, Speed)
700       Записывает в Result значение Status.NextResult()
703     Вызывает ResultStopwatch.Stop()
704     Объявляет — const double TotalTime = ResultStopwatch.GetAccumulatedTime();
705     Если (TotalTime > 0.01)
707       Объявляет — const double Speed = (TotalTime * 1000000.0) / TotalAllocCount;
708       Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Query results (%u pages, %u allocs, slack=%u) retrieved in %.3fs (speed: %.3f seconds per 1M allocs).", PageCount, TotalAllocCount, Allocs.GetSlack(), TotalTime, Speed)
712   Вызывает TotalStopwatch.Update()
552 Условие продолжения — (OutStatus == TraceServices::IAllocationsProvider::EQueryStatus::Available && TotalStopwatch.GetAccumulatedTime() < MaxPollTime)
716 Вызывает TotalStopwatch.Stop()
```

<a id="sym-974815"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery::__anonc62800550302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 628 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery::__anonc62800550302(uint32 StackDepth, uint16 Type, const void* Data, uint32 Size)
```

Лямбда AST · строки 628–654

```
627 Захват лямбды — [AssetMetadataType, Schema, &Alloc, DefinitionProvider]
629 Если (Type == AssetMetadataType)
631   Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider);
632   Объявляет — const auto Reader = Schema->Reader();
633   Объявляет — const auto AssetNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 0);
634   Объявляет — const auto AssetName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*AssetNameRef);
635   Если (AssetName)
637     Записывает в Alloc.Asset значение AssetName->Display
639   Объявляет — const auto ClassNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 1);
640   Объявляет — const auto ClassName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*ClassNameRef);
641   Если (ClassName)
643     Записывает в Alloc.ClassName значение ClassName->Display
645   Объявляет — const auto PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>((uint8*)Data, 2);
646   Объявляет — const auto PackageName = DefinitionProvider->Get<TraceServices::FStringDefinition>(*PackageNameRef);
647   Если (PackageName)
649     Записывает в Alloc.Package значение PackageName->Display
651   Возвращает false
653 Возвращает true
```

<a id="sym-974816"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CancelQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 721 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CancelQuery()
```

AST · строки 721–738

```
723 Если (Query != 0)
725   Если (Session.IsValid())
727     Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
728     Если (AllocationsProvider)
730       Вызывает AllocationsProvider->CancelQuery(Query)
731       Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemAlloc] Query canceled.")
735   Записывает в Query значение 0
736   Вызывает QueryStopwatch.Stop()
```

<a id="sym-974817"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 742 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsRunning() const
```

AST · строки 742–745

```
744 Возвращает Query != 0 || STableTreeView::IsRunning()
```

<a id="sym-974818"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 749 · function

```
double UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetAllOperationsDuration()
```

AST · строки 749–758

```
751 Если (Query != 0)
753   Вызывает QueryStopwatch.Update()
754   Возвращает QueryStopwatch.GetAccumulatedTime()
757 Возвращает STableTreeView::GetAllOperationsDuration()
```

<a id="sym-974819"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 762 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetCurrentOperationName() const
```

AST · строки 762–770

```
764 Если (Query != 0)
766   Возвращает LOCTEXT("CurrentOperationName", "Running Query")
769 Возвращает STableTreeView::GetCurrentOperationName()
```

<a id="sym-974820"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQueryInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 774 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQueryInfo()
```

AST · строки 774–802

```
776 Если (Rule.IsValid())
778   Объявляет — FText TimeMarkersText;
780   Объявляет — const int NumMarkers = Rule->GetNumTimeMarkers();
781   Выбор ветви — switch (NumMarkers)
783     Ветка 1
784       Записывает в TimeMarkersText значение FText::Format(LOCTEXT("OneTimeMarkersFmt", "A={0}"), FText::AsNumber(TimeMarkers[0]))
785       Выходит из ближайшего цикла или switch — break;
786     Ветка 2
787       Записывает в TimeMarkersText значение FText::Format(LOCTEXT("TwoTimeMarkersFmt", "A={0}  B={1}"), FText::AsNumber(TimeMarkers[0]), FText::AsNumber(TimeMarkers[1]))
788       Выходит из ближайшего цикла или switch — break;
789     Ветка 3
790       Записывает в TimeMarkersText значение FText::Format(LOCTEXT("ThreeTimeMarkersFmt", "A={0}  B={1}  C={2}"), FText::AsNumber(TimeMarkers[0]), FText::AsNumber(TimeMarkers[1]), FText::AsNumber(TimeMarkers[2]))
791       Выходит из ближайшего цикла или switch — break;
792     Ветка 4
793       Записывает в TimeMarkersText значение FText::Format(LOCTEXT("FourTimeMarkersFmt", "A={0}  B={1}  C={2}  D={3}"), FText::AsNumber(TimeMarkers[0]), FText::AsNumber(TimeMarkers[1]), FText::AsNumber(TimeMarkers[2]), FText::AsNumber(TimeMarkers[3]))
794       Выходит из ближайшего цикла или switch — break;
795     Ветка default
797       Вызывает check(false)
800   Записывает в QueryInfo значение FText::Format(LOCTEXT("QueryInfoFmt", "{0} ({1})"), Rule->GetVerboseName(), TimeMarkersText)
```

<a id="sym-974821"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 806 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfo() const
```

AST · строки 806–809

```
808 Возвращает QueryInfo
```

<a id="sym-974822"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfoTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 813 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfoTooltip() const
```

AST · строки 813–816

```
815 Возвращает Rule.IsValid() ? Rule->GetDescription() : FText::GetEmpty()
```

<a id="sym-974823"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterLeftText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 820 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterLeftText() const
```

AST · строки 820–840

```
822 Если (!Rule.IsValid())
824   Возвращает FText::GetEmpty()
827 Если (Query != 0)
829   Возвращает LOCTEXT("FooterLeftTextRunningQuery", "running query...")
832 Если (FilteredNodesPtr->Num() == TableRowNodes.Num())
834   Возвращает FText::Format(LOCTEXT("FooterLeftTextFmt1", "{0} {0}|plural(one=alloc,other=allocs)"), FText::AsNumber(TableRowNodes.Num()))
836 Иначе
838   Возвращает FText::Format(LOCTEXT("FooterLeftTextFmt2", "{0} / {1} {1}|plural(one=alloc,other=allocs)"), FilteredNodesPtr->Num(), FText::AsNumber(TableRowNodes.Num()))
```

<a id="sym-974824"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 844 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateSelectionStatsText()
```

AST · строки 844–882

```
846 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
847 Объявляет — const int32 NumSelectedNodes = TreeView->GetSelectedItems(SelectedNodes);
849 Если (NumSelectedNodes > 0)
851   Объявляет — int64 TotalAllocCount = 0;
852   Объявляет — int64 TotalAllocSize = 0;
854   Объявляет — TSharedRef<FTableColumn> CountColumn = Table->FindColumnChecked(FMemAllocTableColumns::CountColumnId);
855   Объявляет — TSharedRef<FTableColumn> SizeColumn = Table->FindColumnChecked(FMemAllocTableColumns::SizeColumnId);
857   Перебор — for (const FTableTreeNodePtr& Node : SelectedNodes)
859     Объявляет — const TOptional<FTableCellValue> CountValue = CountColumn->GetValue(*Node.Get());
860     Если (CountValue.IsSet())
862       Обновляет TotalAllocCount операцией += с CountValue.GetValue().AsInt64()
865     Объявляет — const TOptional<FTableCellValue> SizeValue = SizeColumn->GetValue(*Node.Get());
866     Если (SizeValue.IsSet())
868       Обновляет TotalAllocSize операцией += с SizeValue.GetValue().AsInt64()
872   Объявляет — FNumberFormattingOptions FormattingOptionsMem;
873   Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
875   Записывает в SelectionStatsText значение FText::Format(LOCTEXT("SelectionStatsFmt", "{0} selected {0}|plural(one=item,other=items) ({1} {1}|plural(one=alloc,other=allocs), {2})"), FText::AsNumber(NumSelectedNodes), FText::AsNumber(TotalAllocCount), FText::AsMemory(TotalAllocSize, &FormattingOptionsMem))
878 Иначе
880   Записывает в SelectionStatsText значение FText::GetEmpty()
```

<a id="sym-974825"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterCenterText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 886 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterCenterText() const
```

AST · строки 886–889

```
888 Возвращает SelectionStatsText
```

<a id="sym-974826"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionStatus

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 893 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionStatus() const
```

AST · строки 893–918

```
895 Если (Session.IsValid())
897   Объявляет — const TraceServices::IModuleProvider* ModuleProvider = ReadModuleProvider(*Session.Get());
898   Если (ModuleProvider)
900     Объявляет — TraceServices::IModuleProvider::FStats Stats;
901     Вызывает ModuleProvider->GetStats(&Stats)
903     Объявляет — const int32 SymbolsPending = Stats.SymbolsDiscovered - (Stats.SymbolsCached + Stats.SymbolsResolved + Stats.SymbolsFailed);
904     Если (SymbolsPending != 0)
906       Возвращает FText::Format(LOCTEXT("SymbolsResolved1", "Resolving {0} / {1} symbols ({2} cached + {3} resolved + {4} failed)"), SymbolsPending, Stats.SymbolsDiscovered, Stats.SymbolsCached, Stats.SymbolsResolved, Stats.SymbolsFailed)
909     Иначе
911       Возвращает FText::Format(LOCTEXT("SymbolsResolved2", "{0} symbols ({1} cached + {2} resolved + {3} failed)"), Stats.SymbolsDiscovered, Stats.SymbolsCached, Stats.SymbolsResolved, Stats.SymbolsFailed)
917 Возвращает LOCTEXT("SymbolsResolutionNotPossible", "Symbol resolution was not possible.")
```

<a id="sym-974827"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 922 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionTooltip() const
```

AST · строки 922–933

```
924 Если (Session.IsValid())
926   Объявляет — const TraceServices::IModuleProvider* ModuleProvider = ReadModuleProvider(*Session.Get());
927   Если (ModuleProvider)
929     Возвращает FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText(ModuleProvider)
932 Возвращает FText()
```

<a id="sym-974828"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 937 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateSelectionStatsText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 937–940

```
939 Вызывает UpdateSelectionStatsText()
```

<a id="sym-974829"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateFilterContext

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 944 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateFilterContext(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

AST · строки 944–973

```
946 Вызывает STableTreeView::UpdateFilterContext(InFilterConfigurator, InNode)
948 Если (InNode.Is<FMemAllocNode>())
950   Объявляет — const FMemAllocNode& MemNode = InNode.As<FMemAllocNode>();
953   Если (InFilterConfigurator.IsKeyUsed(FullCallStackIndex))
955     Вызывает FilterContext.SetFilterData<FString>(FullCallStackIndex, MemNode.GetFullCallstack(FMemAllocNode::ECallstackType::AllocCallstack).ToString())
958   Если (InFilterConfigurator.IsKeyUsed(LLMFilterIndex))
960     Вызывает FilterContext.SetFilterData<FString>(LLMFilterIndex, MemNode.GetMemAlloc()->GetTag())
963   Если (InFilterConfigurator.IsKeyUsed(AllocThreadFilterIndex))
965     Вызывает FilterContext.SetFilterData<int64>(AllocThreadFilterIndex, MemNode.GetMemAlloc()->GetAllocThreadId())
968   Если (InFilterConfigurator.IsKeyUsed(FreeThreadFilterIndex))
970     Вызывает FilterContext.SetFilterData<int64>(FreeThreadFilterIndex, MemNode.GetMemAlloc()->GetFreeThreadId())
```

<a id="sym-974830"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 977 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator(FFilterConfigurator & InOutFilterConfigurator)
```

AST · строки 977–1035

```
979 Вызывает STableTreeView::InitFilterConfigurator(InOutFilterConfigurator)
981 Объявляет — TSharedRef<FFilter> FullCallStackFilter = MakeShared<FFilter>( FullCallStackIndex, LOCTEXT("FullCallstack", "Full Alloc Callstack"), LOCTEXT("SearchFullCallstack", "Search in all the alloc callstack frames"), EFilterDataType::String, nullptr, FFilterService::Get()->GetStringOperators());
988 Вызывает FilterContext.AddFilterData<FString>(FullCallStackIndex, FString())
989 Вызывает InOutFilterConfigurator.Add(FullCallStackFilter)
991 Объявляет — TSharedRef<FFilterWithSuggestions> LLMTagFilter = MakeShared<FFilterWithSuggestions>( LLMFilterIndex, LOCTEXT("LLMTag", "LLM Tag"), LOCTEXT("LLMTag", "LLM Tag"), EFilterDataType::String, nullptr, FFilterService::Get()->GetStringOperators());
998 Вызывает FilterContext.AddFilterData<FString>(LLMFilterIndex, FString())
999 Вызывает LLMTagFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateLLMTagSuggestionList(Text, OutSuggestions); })
1003 Вызывает InOutFilterConfigurator.Add(LLMTagFilter)
1005 Объявляет — TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> AllocThreadFilterOperators = MakeShared<TArray<TSharedPtr<IFilterOperator>>>();
1006 Вызывает AllocThreadFilterOperators->Add(StaticCastSharedRef<IFilterOperator>(MakeShared<FFilterOperator<int64>>(EFilterOperator::Eq, TEXT("Is"), [](int64 lhs, int64 rhs) { return lhs == rhs; })))
1008 Объявляет — TSharedRef<FFilterWithSuggestions> AllocThreadFilter = MakeShared<FFilterWithSuggestions>( AllocThreadFilterIndex, LOCTEXT("AllocThread", "Alloc Thread"), LOCTEXT("AllocThreadDesc", "The allocation thread."), EFilterDataType::StringInt64Pair, MakeShared<FThreadFilterValueConverter>(), AllocThreadFilterOperators);
1015 Вызывает FilterContext.AddFilterData<int64>(AllocThreadFilterIndex, 0)
1016 Вызывает AllocThreadFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateThreadSuggestionList(Text, OutSuggestions); })
1020 Вызывает InOutFilterConfigurator.Add(AllocThreadFilter)
1022 Объявляет — TSharedRef<FFilterWithSuggestions> FreeThreadFilter = MakeShared<FFilterWithSuggestions>( FreeThreadFilterIndex, LOCTEXT("FreeThread", "Free Thread"), LOCTEXT("FreeThreadDesc", "The thread the allocation was freed on."), EFilterDataType::StringInt64Pair, MakeShared<FThreadFilterValueConverter>(), AllocThreadFilterOperators);
1029 Вызывает FilterContext.AddFilterData<int64>(FreeThreadFilterIndex, 0)
1030 Вызывает FreeThreadFilter->SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateThreadSuggestionList(Text, OutSuggestions); })
1034 Вызывает InOutFilterConfigurator.Add(FreeThreadFilter)
```

<a id="sym-974831"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1000 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550402(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 1000–1002

```
999 Захват лямбды — [this]
1001 Вызывает this->PopulateLLMTagSuggestionList(Text, OutSuggestions)
```

<a id="sym-974832"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1006 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550502(int64 lhs, int64 rhs)
```

Лямбда AST · строки 1006–1006

```
1006 Захват лямбды — []
1006 Возвращает lhs == rhs
```

<a id="sym-974833"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550602

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1017 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550602(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 1017–1019

```
1016 Захват лямбды — [this]
1018 Вызывает this->PopulateThreadSuggestionList(Text, OutSuggestions)
```

<a id="sym-974834"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550702

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1031 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator::__anonc62800550702(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 1031–1033

```
1030 Захват лямбды — [this]
1032 Вызывает this->PopulateThreadSuggestionList(Text, OutSuggestions)
```

<a id="sym-974835"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1039 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList(const FString & Text,TArray<FString> & OutSuggestions) const
```

AST · строки 1039–1065

```
1041 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(*Session.Get());
1042 Если (!AllocationsProvider)
1044   Завершает вызов без значения
1048 Объявляет — TSet<FString> Suggestions;
1051 Объявляет — TraceServices::FProviderReadScopeLock _(*AllocationsProvider);
1052 Вызывает AllocationsProvider->EnumerateTags([&Suggestions, &Text](const TCHAR* Display, const TCHAR* FullPath, TraceServices::TagIdType CurrentTag, TraceServices::TagIdType ParentTag) { if (Text.IsEmpty() || FCString::Stristr(FullPath, *Text)) { Suggestions.Add(FullPath); } return true; })
1063 Записывает в OutSuggestions значение Suggestions.Array()
1064 Вызывает OutSuggestions.Sort()
```

<a id="sym-974836"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList::__anonc62800550802

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1053 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList::__anonc62800550802(const TCHAR* Display, const TCHAR* FullPath, TraceServices::TagIdType CurrentTag, TraceServices::TagIdType ParentTag)
```

Лямбда AST · строки 1053–1060

```
1052 Захват лямбды — [&Suggestions, &Text]
1054 Если (Text.IsEmpty() || FCString::Stristr(FullPath, *Text))
1056   Вызывает Suggestions.Add(FullPath)
1059 Возвращает true
```

<a id="sym-974837"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1069 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList(const FString & Text,TArray<FString> & OutSuggestions) const
```

AST · строки 1069–1098

```
1071 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1072 Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
1074 Объявляет — bool bIsInteger = Text.IsNumeric() && !Text.Contains(TEXT("."));
1075 Объявляет — TStringBuilder<128> Builder;
1076 Вызывает ThreadProvider.EnumerateThreads([&Text, &OutSuggestions, &Builder, bIsInteger](const TraceServices::FThreadInfo& ThreadInfo) { bool bAddSuggestion = false; if (bIsInteger) { if (ThreadInfo.Id == FCString::Atoi(*Text)) { bAddSuggestion = true; } } if (FCString::Stristr(ThreadInfo.Name, *Text)) { bAddSuggestion = true; } if (bAddSuggestion) { Builder.Appendf(TEXT("%s (id:%d)"), ThreadInfo.Name, ThreadInfo.Id); OutSuggestions.Add(Builder.ToString()); Builder.Reset(); } })
```

<a id="sym-974838"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList::__anonc62800550902

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1077 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList::__anonc62800550902(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 1077–1097

```
1076 Захват лямбды — [&Text, &OutSuggestions, &Builder, bIsInteger]
1078 Объявляет — bool bAddSuggestion = false;
1079 Если (bIsInteger)
1081   Если (ThreadInfo.Id == FCString::Atoi(*Text))
1083     Записывает в bAddSuggestion значение true
1086 Если (FCString::Stristr(ThreadInfo.Name, *Text))
1088   Записывает в bAddSuggestion значение true
1091 Если (bAddSuggestion)
1093   Вызывает Builder.Appendf(TEXT("%s (id:%d)"), ThreadInfo.Name, ThreadInfo.Id)
1094   Вызывает OutSuggestions.Add(Builder.ToString())
1095   Вызывает Builder.Reset()
```

<a id="sym-974839"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFunctionToggleButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1103 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFunctionToggleButton()
```

AST · строки 1103–1167

```
1105 Объявляет — TSharedRef<SWidget> Widget = SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .OnCheckStateChanged(this, &SMemAllocTableTreeView::CallstackGroupingByFunction_OnCheckStateChanged) .IsChecked(this, &SMemAllocTableTreeView::CallstackGroupingByFunction_IsChecked) .ToolTip( SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("CallstackGroupingByFunction_Tooltip_Title", "Callstack Grouping by Function Name")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 8.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("CallstackGroupingByFunction_Tooltip_Content", "If enabled, the callstack grouping will create a single group node per function name.\nExample 1: When two callstack frames are located in same function, but at different line numbers; \nExample 2: When a function is called recursively.\nOtherwise it will create separate group nodes for each unique callstack frame.")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 8.0f, 2.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(STextBlock) .Text(LOCTEXT("CallstackGroupingByFunction_Warning", "Warning:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(FLinearColor(1.0f, 0.6f, 0.3f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("CallstackGroupingByFunction_Warning_Content", "When this option is enabled, the tree nodes that have merged multiple callstack frames\nwill show in their tooltips the source file name and the line number of an arbitrary\ncallstack frame from ones merged by respective tree node.")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] ]) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.Function")) ];
1166 Возвращает Widget
```

<a id="sym-974840"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1172 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 1172–1184

```
1174 Вызывает PreChangeGroupings()
1175 Записывает в bIsCallstackGroupingByFunction значение (NewRadioState == ECheckBoxState::Checked)
1176 Перебор — for (TSharedPtr<FTreeNodeGrouping>& Grouping : AvailableGroupings)
1178   Если (Grouping->Is<FMemAllocGroupingByCallstack>())
1180     Вызывает Grouping->As<FMemAllocGroupingByCallstack>().SetGroupingByFunction(bIsCallstackGroupingByFunction)
1183 Вызывает PostChangeGroupings()
```

<a id="sym-974841"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_IsChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1188 · function

```
ECheckBoxState UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_IsChecked() const
```

Выбирает возвращаемое выражение по условию bIsCallstackGroupingByFunction. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1188–1191

```
1190 Возвращает bIsCallstackGroupingByFunction ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-974842"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedMemAllocNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1195 · function

```
TSharedPtr<FMemAllocNode> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedMemAllocNode() const
```

AST · строки 1195–1210

```
1197 Если (TreeView->GetNumItemsSelected() == 1)
1199   Объявляет — FTableTreeNodePtr TreeNode = TreeView->GetSelectedItems()[0];
1200   Если (TreeNode.IsValid() && TreeNode->Is<FMemAllocNode>())
1202     Объявляет — TSharedPtr<FMemAllocNode> SelectedTreeNode = StaticCastSharedPtr<FMemAllocNode>(TreeNode);
1203     Если (SelectedTreeNode.IsValid() && !SelectedTreeNode->IsGroup())
1205       Возвращает SelectedTreeNode
1209 Возвращает nullptr
```

<a id="sym-974843"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedCallstackFrameGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1214 · function

```
TSharedPtr<FCallstackFrameGroupNode> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedCallstackFrameGroupNode() const
```

AST · строки 1214–1229

```
1216 Если (TreeView->GetNumItemsSelected() == 1)
1218   Объявляет — FTableTreeNodePtr TreeNode = TreeView->GetSelectedItems()[0];
1219   Если (TreeNode.IsValid() && TreeNode->Is<FCallstackFrameGroupNode>())
1221     Объявляет — TSharedPtr<FCallstackFrameGroupNode> SelectedTreeNode = StaticCastSharedPtr<FCallstackFrameGroupNode>(TreeNode);
1222     Если (SelectedTreeNode.IsValid() && SelectedTreeNode->IsGroup())
1224       Возвращает SelectedTreeNode
1228 Возвращает nullptr
```

<a id="sym-974844"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1233 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

AST · строки 1233–1238

```
1235 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMemAllocTableTreeView::ExtendMenuAllocation))
1236 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMemAllocTableTreeView::ExtendMenuCallstackFrame))
1237 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMemAllocTableTreeView::ExtendMenuExportSnapshot))
```

<a id="sym-974845"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuAllocation

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1242 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuAllocation(FMenuBuilder & MenuBuilder)
```

AST · строки 1242–1325

```
1244 Объявляет — FMemAllocNodePtr SingleSelectedMemAllocNode = GetSingleSelectedMemAllocNode();
1245 Если (!SingleSelectedMemAllocNode.IsValid())
1247   Завершает вызов без значения
1250 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1251 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1253 Вызывает MenuBuilder.BeginSection("Allocation", LOCTEXT("ContextMenu_Section_Allocation", "Allocation"))
1255 Объявляет — FText ItemLabel;
1256 Объявляет — FText ItemToolTip;
1258 Если (SourceCodeAccessor.CanAccessSourceCode())
1260   Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSourceAllocCallstack_SubMenu", "Open in {0} | Alloc Callstack"), SourceCodeAccessor.GetNameText())
1262   Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSourceAllocCallstack_SubMenu_Desc", "Opens the source file of the selected allocation callstack frame in {0}."), SourceCodeAccessor.GetNameText())
1265 Иначе
1267   Записывает в ItemLabel значение LOCTEXT("ContextMenu_AllocCallstack_SubMenu", "Alloc Callstack")
1268   Записывает в ItemToolTip значение LOCTEXT("ContextMenu_SourceCodeAccessorNA", "Source Code Accessor is not available.")
1272 Вызывает MenuBuilder.AddSubMenu ( ItemLabel, ItemToolTip, FNewMenuDelegate::CreateSP(this, &SMemAllocTableTreeView::BuildOpenSourceSubMenu, true, ESourceSubMenuType::OpenInSourceEditor), false, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()) )
1281 Если (SourceCodeAccessor.CanAccessSourceCode())
1283   Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSourceFreeCallstack_SubMenu", "Open in {0} | Free Callstack"), SourceCodeAccessor.GetNameText())
1285   Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSourceFreeCallstack_SubMenu_Desc", "Opens the source file of the selected free callstack frame in {0}."), SourceCodeAccessor.GetNameText())
1288 Иначе
1290   Записывает в ItemLabel значение LOCTEXT("ContextMenu_FreeCallstack_SubMenu", "Free Callstack")
1291   Записывает в ItemToolTip значение LOCTEXT("ContextMenu_SourceCodeAccessorNA", "Source Code Accessor is not available.")
1295 Вызывает MenuBuilder.AddSubMenu ( ItemLabel, ItemToolTip, FNewMenuDelegate::CreateSP(this, &SMemAllocTableTreeView::BuildOpenSourceSubMenu, false, ESourceSubMenuType::OpenInSourceEditor), false, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()) )
1305 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_CopyAllocCallstack_SubMenu", "Copy to Clipboard | Alloc Callstack"), LOCTEXT("ContextMenu_CopyAllocCallstack_SubMenu_Desc", "Copy the source file path and line of the selected allocation callstack frame to the clipboard."), FNewMenuDelegate::CreateSP(this, &SMemAllocTableTreeView::BuildOpenSourceSubMenu, true, ESourceSubMenuType::CopyToClipboard), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
1315 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_CopyFreeCallstack_SubMenu", "Copy to Clipboard | Free Callstack"), LOCTEXT("ContextMenu_CopyFreeCallstack_SubMenu_Desc", "Copy the source file path and line of the selected free callstack frame to the clipboard."), FNewMenuDelegate::CreateSP(this, &SMemAllocTableTreeView::BuildOpenSourceSubMenu, false, ESourceSubMenuType::CopyToClipboard), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy") )
1324 Вызывает MenuBuilder.EndSection()
```

<a id="sym-974846"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1329 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame(FMenuBuilder & MenuBuilder)
```

AST · строки 1329–1387

```
1331 Объявляет — TSharedPtr<FCallstackFrameGroupNode> SingleSelectedCallstackFrameGroupNode = GetSingleSelectedCallstackFrameGroupNode();
1332 Если (!SingleSelectedCallstackFrameGroupNode.IsValid())
1334   Завершает вызов без значения
1337 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1338 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1340 Вызывает MenuBuilder.BeginSection("CallstackFrame", LOCTEXT("ContextMenu_Section_CallstackFrame", "Callstack Frame"))
1342 Объявляет — FText FileName = GetSelectedCallstackFrameFileName();
1343 Если (SourceCodeAccessor.CanAccessSourceCode())
1345   Объявляет — FText ItemLabel = FText::Format(LOCTEXT("ContextMenu_OpenSourceFile", "Open Source File in {0}"), SourceCodeAccessor.GetNameText());
1348   Объявляет — FText ItemToolTip = FText::Format(LOCTEXT("ContextMenu_OpenSourceFile_Desc", "Opens the source file of the selected callstack frame in {0}.\n{1}"), SourceCodeAccessor.GetNameText(), FileName);
1352   Вызывает MenuBuilder.AddMenuEntry( ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()), FUIAction( FExecuteAction::CreateSP(this, &SMemAllocTableTreeView::OpenCallstackFrameSourceFileInIDE), FCanExecuteAction::CreateSP(this, &SMemAllocTableTreeView::CanOpenCallstackFrameSourceFileInIDE)))
1360 Иначе
1362   Объявляет — FText ItemLabel = LOCTEXT("ContextMenu_OpenSourceFile_NoAccessor", "Open Source File");
1364   Объявляет — FText ItemToolTip = FText::Format(LOCTEXT("ContextMenu_OpenSourceFile_NoAccessor_Desc_Fmt", "{0}\nSource Code Accessor is not available."), FileName);
1367   Вызывает MenuBuilder.AddMenuEntry( ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::None)
1377 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_CopySourceFilePath_ToClipboard", "Copy Source File Path to Clipboard"), FileName, FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &SMemAllocTableTreeView::CopySelectedFilePathToClipboard), FCanExecuteAction() ))
1386 Вызывает MenuBuilder.EndSection()
```

<a id="sym-974847"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame::__anonc62800550a02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1371 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame::__anonc62800550a02()
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — []
1371 Возвращает false
```

<a id="sym-974848"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuExportSnapshot

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1391 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuExportSnapshot(FMenuBuilder & MenuBuilder)
```

AST · строки 1391–1405

```
1393 Объявляет — const FText ItemLabel = LOCTEXT("ContextMenu_Export_SubMenu", "Export Snapshot...");
1394 Объявляет — const FText ItemToolTip = LOCTEXT("ContextMenu_Export_Desc_SubMenu", "Export memory snapshot to construct diff later.");
1396 Вызывает MenuBuilder.AddMenuEntry( ItemLabel, ItemToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FUIAction( FExecuteAction::CreateSP(this, &SMemAllocTableTreeView::ExportMemorySnapshot), FCanExecuteAction::CreateSP(this, &SMemAllocTableTreeView::IsExportMemorySnapshotAvailable)), NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-974849"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CountSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1409 · function

```
uint32 UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CountSourceFiles(FMemAllocNode & MemAllocNode)
```

AST · строки 1409–1434

```
1411 Если (MemAllocNode.IsGroup())
1413   Возвращает 0
1416 Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1417 Если (!Alloc || !Alloc->AllocCallstack)
1419   Возвращает 0
1422 Объявляет — uint32 NumSourceFiles = 0;
1423 Объявляет — const uint32 NumCallstackFrames = Alloc->AllocCallstack->Num();
1424 Вызывает check(NumCallstackFrames <= 256)
1425 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumCallstackFrames; ++FrameIndex)
1427   Объявляет — const TraceServices::FStackFrame* Frame = Alloc->AllocCallstack->Frame(static_cast<uint8>(FrameIndex));
1428   Если (Frame && Frame->Symbol && Frame->Symbol->File)
1430     Операция — ++NumSourceFiles
1433 Возвращает NumSourceFiles
```

<a id="sym-974850"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1438 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems(FMenuBuilder & MenuBuilder,const TraceServices::FCallstack & Callstack,ESourceSubMenuType SourceSubMenuType)
```

AST · строки 1438–1559

```
1440 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1441 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1443 Объявляет — uint32 NumSourceFiles = 0;
1444 Объявляет — const uint32 NumCallstackFrames = Callstack.Num();
1445 Вызывает check(NumCallstackFrames <= 256)
1446 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumCallstackFrames; ++FrameIndex)
1448   Объявляет — const TraceServices::FStackFrame* Frame = Callstack.Frame(static_cast<uint8>(FrameIndex));
1449   Если (Frame && Frame->Symbol && Frame->Symbol->File)
1451     Объявляет — FText ItemLabel;
1452     Объявляет — FText ItemToolTip;
1453     Объявляет — FString UsablePath;
1454     Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(Frame->Symbol->File, UsablePath);
1456     Если (Frame->Symbol->GetResult() == TraceServices::ESymbolQueryResult::OK)
1458       Объявляет — FText FileName;
1459       Объявляет — constexpr int32 MaxFileNameLen = 120;
1460       Объявляет — const int32 FileNameLen = UsablePath.Len();
1461       Если (FileNameLen > MaxFileNameLen)
1463         Объявляет — FString FileNameStr = TEXT("...") + UsablePath.Right(MaxFileNameLen);
1464         Записывает в FileName значение FText::FromString(FileNameStr)
1466       Иначе
1468         Записывает в FileName значение FText::FromString(UsablePath)
1471       Объявляет — FText SymbolName;
1472       Объявляет — constexpr int32 MaxSymbolNameLen = 100;
1473       Объявляет — const int32 SymbolNameLen = FCString::Strlen(Frame->Symbol->Name);
1474       Если (SymbolNameLen > MaxSymbolNameLen)
1476         Объявляет — FString SymbolNameStr = TEXT("...") + FString::ConstructFromPtrSize(Frame->Symbol->Name + (SymbolNameLen - MaxSymbolNameLen), MaxSymbolNameLen);
1477         Записывает в SymbolName значение FText::FromString(SymbolNameStr)
1479       Иначе
1481         Записывает в SymbolName значение FText::FromString(Frame->Symbol->Name)
1484       Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Fmt1", "{0} ({1}) \u2192 {2}"), FileName, FText::AsNumber(Frame->Symbol->Line, &FNumberFormattingOptions::DefaultNoGrouping()), SymbolName)
1489       Если (SourceCodeAccessor.CanAccessSourceCode())
1491         Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc_Fmt1", "Opens the source file of the selected callstack frame in {0}.\n{1} (line {2})\n\u2192 {3}"), SourceCodeAccessor.GetNameText(), FText::FromString(UsablePath), FText::AsNumber(Frame->Symbol->Line, &FNumberFormattingOptions::DefaultNoGrouping()), FText::FromString(Frame->Symbol->Name))
1497       Иначе
1499         Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_NoAccessor_Desc_Fmt1", "{0} (line {1})\n\u2192 {2}\nSource Code Accessor is not available."), FText::FromString(UsablePath), FText::AsNumber(Frame->Symbol->Line, &FNumberFormattingOptions::DefaultNoGrouping()), FText::FromString(Frame->Symbol->Name))
1505     Иначе
1507       Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Fmt2", "{0} ({1}) \u2192 {2}"), FText::FromString(Frame->Symbol->Module), FText::FromString(FString::Printf(TEXT("0x%llX"), Frame->Addr)), FText::FromString(TraceServices::QueryResultToString(Frame->Symbol->GetResult())))
1512       Если (SourceCodeAccessor.CanAccessSourceCode())
1514         Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc_Fmt2", "Opens the source file of the selected callstack frame in {0}."), SourceCodeAccessor.GetNameText())
1517       Иначе
1519         Записывает в ItemToolTip значение LOCTEXT("ContextMenu_SourceCodeAccessorNA", "Source Code Accessor is not available.")
1523     Объявляет — const bool bCanOpenSource = bPathExists && SourceCodeAccessor.CanAccessSourceCode();
1524     Выбор ветви — switch (SourceSubMenuType)
1526       Ветка ESourceSubMenuType::OpenInSourceEditor
1528         Вызывает MenuBuilder.AddMenuEntry( ItemLabel, ItemToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemAllocTableTreeView::OpenSourceFileInIDE, UsablePath, uint32(Frame->Symbol->Line)), FCanExecuteAction::CreateLambda([bCanOpenSource]() { return bCanOpenSource; })), NAME_None, EUserInterfaceActionType::Button)
1537         Выходит из ближайшего цикла или switch — break;
1539       Ветка ESourceSubMenuType::CopyToClipboard
1541         Вызывает MenuBuilder.AddMenuEntry( ItemLabel, LOCTEXT("ContextMenu_CopySourceCode_Desc", "Copy the source file path and line to the clipboard."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemAllocTableTreeView::CopySourceFileToClipboard, UsablePath, uint32(Frame->Symbol->Line)), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button)
1550         Выходит из ближайшего цикла или switch — break;
1554     Операция — ++NumSourceFiles
1558 Возвращает NumSourceFiles > 0
```

<a id="sym-974851"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems::__anonc62800550b02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1534 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems::__anonc62800550b02()
```

Лямбда AST · строки 1534–1534

```
1534 Захват лямбды — [bCanOpenSource]
1534 Возвращает bCanOpenSource
```

<a id="sym-974852"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1563 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu(FMenuBuilder & MenuBuilder,bool bIsAllocCallstack,ESourceSubMenuType SourceSubMenuType)
```

AST · строки 1563–1594

```
1565 Вызывает MenuBuilder.BeginSection("OpenSource")
1567 Объявляет — bool bHasAnySourceFilesToOpen = false;
1568 Объявляет — FMemAllocNodePtr MemAllocNode = GetSingleSelectedMemAllocNode();
1569 Если (MemAllocNode.IsValid())
1571   Объявляет — const FMemoryAlloc* Alloc = MemAllocNode->GetMemAlloc();
1572   Если (Alloc)
1574     Объявляет — const TraceServices::FCallstack* Callstack = bIsAllocCallstack ? Alloc->AllocCallstack : Alloc->FreeCallstack;
1575     Если (Callstack)
1577       Записывает в bHasAnySourceFilesToOpen значение BuildOpenSourceSubMenuItems(MenuBuilder, *Callstack, SourceSubMenuType)
1582 Если (!bHasAnySourceFilesToOpen)
1584   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_OpenSourceNA", "Not Available"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::None)
1593 Вызывает MenuBuilder.EndSection()
```

<a id="sym-974853"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu::__anonc62800550c02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1588 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu::__anonc62800550c02()
```

Лямбда AST · строки 1588–1588

```
1588 Захват лямбды — []
1588 Возвращает false
```

<a id="sym-974854"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1598 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenSourceFileInIDE(FString InFile,uint32 Line) const
```

AST · строки 1598–1610

```
1600 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1601 Если (FPaths::FileExists(InFile))
1603   Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1604   Вызывает SourceCodeAccessor.OpenFileAtLine(InFile, Line)
1606 Иначе
1608   Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(InFile)
```

<a id="sym-974855"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySourceFileToClipboard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1614 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySourceFileToClipboard(FString File,uint32 Line) const
```

AST · строки 1614–1617

```
1616 Вызывает FPlatformApplicationMisc::ClipboardCopy(*FString::Format(TEXT("{0} ({1})"), { *File, Line }))
```

<a id="sym-974856"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySelectedFilePathToClipboard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1621 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySelectedFilePathToClipboard() const
```

AST · строки 1621–1624

```
1623 Вызывает FPlatformApplicationMisc::ClipboardCopy(*GetSelectedCallstackFrameFileName().ToString())
```

<a id="sym-974857"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1628 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot() const
```

AST · строки 1628–1814

```
1631 Объявляет — FString DefaultFile = TEXT("Table");
1632 Если (Table.IsValid() && !Table->GetDisplayName().IsEmpty())
1634   Записывает в DefaultFile значение Table->GetDisplayName().ToString()
1635   Вызывает DefaultFile.RemoveSpacesInline()
1638 Объявляет — TArray<FString> SaveFilenames;
1639 Объявляет — bool bDialogResult = false;
1641 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
1643   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
1644   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportFileTitle", "Export Table").ToString(), DefaultPath, DefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv|Text Files (*.txt)|*.txt|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
1655 Если (!bDialogResult || SaveFilenames.Num() == 0)
1657   Завершает вызов без значения
1660 Объявляет — const FString& FilePath = SaveFilenames[0];
1663 Объявляет — TUniquePtr<IFileHandle> FileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*FilePath));
1664 Если (!FileHandle)
1666   Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Other"));
1667   Вызывает ReportMessageLog.Error(LOCTEXT("FailedToOpenFile", "Export failed. Failed to open file for write."))
1668   Вызывает ReportMessageLog.Notify()
1669   Завершает вызов без значения
1671 Объявляет — bool bIsCSV = FilePath.EndsWith(TEXT(".csv"));
1672 Объявляет — FUtf8FileWriter Writer(FileHandle.Get(), bIsCSV);
1674 Объявляет — auto WriteColumnHeader = [](FUtf8FileWriter& Writer, const FTableColumn& Column) { FString Value = Column.GetShortName().ToString(); Writer.AppendValue(Value); };
1680 Объявляет — auto WriteColumn = [](FUtf8FileWriter& Writer, const FTableColumn& Column, const FTableTreeNode& Node) { FString Value = Column.GetValue(Node)->AsString(); Writer.AppendValue(Value); };
1686 Объявляет — auto WriteCallstackColumn = [](FUtf8FileWriter& Writer, const FTableTreeNode& Node, bool bIsAllocCallstack) { if (!Node.Is<FMemAllocNode>()) { return; } const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>(); const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc(); if (Alloc) { const TraceServices::FCallstack* Callstack = bIsAllocCallstack ? Alloc->AllocCallstack : Alloc->FreeCallstack; if (!Callstack) { Writer.AppendValue(GetCallstackNotAvailableString().ToString()); return; } if (Callstack->Num() == 0) { if (Callstack->GetEmptyId() == 0) { Writer.AppendValue(GetNoCallstackString().ToString()); } else { Writer.AppendValue(GetEmptyCallstackString().ToString()); } return; } TStringBuilder<1024> StringBuilder; const uint32 NumCallstackFrames = Callstack->Num(); check(NumCallstackFrames <= 256); // see Callstack->Frame(uint8) for (uint32 Index = 0; Index < NumCallstackFrames; ++Index) { if (Index != 0) { StringBuilder.Append(TEXT("/")); } const TraceServices::FStackFrame* Frame = Callstack->Frame(static_cast<uint8>(Index)); check(Frame != nullptr); FormatStackFrame(*Frame, StringBuilder, EStackFrameFormatFlags::ModuleAndSymbol); } Writer.AppendValue(StringBuilder.ToView()); } };
1734 Объявляет — const FTableColumn& StartEventIndexColumn = *GetTable()->FindColumn(FMemAllocTableColumns::StartEventIndexColumnId);
1735 Объявляет — const FTableColumn& EndEventIndexColumn = *GetTable()->FindColumn(FMemAllocTableColumns::EndEventIndexColumnId);
1736 Объявляет — const FTableColumn& EventDistanceColumn = *GetTable()->FindColumn(FMemAllocTableColumns::EventDistanceColumnId);
1737 Объявляет — const FTableColumn& StartTimeColumn = *GetTable()->FindColumn(FMemAllocTableColumns::StartTimeColumnId);
1738 Объявляет — const FTableColumn& EndTimeColumn = *GetTable()->FindColumn(FMemAllocTableColumns::EndTimeColumnId);
1739 Объявляет — const FTableColumn& DurationColumn = *GetTable()->FindColumn(FMemAllocTableColumns::DurationColumnId);
1740 Объявляет — const FTableColumn& AddressColumn = *GetTable()->FindColumn(FMemAllocTableColumns::AddressColumnId);
1741 Объявляет — const FTableColumn& MemoryPageColumn = *GetTable()->FindColumn(FMemAllocTableColumns::MemoryPageColumnId);
1742 Объявляет — const FTableColumn& SizeColumn = *GetTable()->FindColumn(FMemAllocTableColumns::SizeColumnId);
1743 Объявляет — const FTableColumn& TagColumn = *GetTable()->FindColumn(FMemAllocTableColumns::TagColumnId);
1744 Объявляет — const FTableColumn& AssetColumn = *GetTable()->FindColumn(FMemAllocTableColumns::AssetColumnId);
1745 Объявляет — const FTableColumn& ClassNameColumn = *GetTable()->FindColumn(FMemAllocTableColumns::ClassNameColumnId);
1746 Объявляет — const FTableColumn& PackageColumn = *GetTable()->FindColumn(FMemAllocTableColumns::PackageColumnId);
1747 Объявляет — const FTableColumn& AllocThreadColumn = *GetTable()->FindColumn(FMemAllocTableColumns::AllocThreadColumnId);
1748 Объявляет — const FTableColumn& FreeThreadColumn = *GetTable()->FindColumn(FMemAllocTableColumns::FreeThreadColumnId);
1749 Объявляет — const FTableColumn& AllocFunctionColumn = *GetTable()->FindColumn(FMemAllocTableColumns::AllocFunctionColumnId);
1750 Объявляет — const FTableColumn& FreeFunctionColumn = *GetTable()->FindColumn(FMemAllocTableColumns::FreeFunctionColumnId);
1751 Объявляет — const FTableColumn& AllocSourceFileColumn = *GetTable()->FindColumn(FMemAllocTableColumns::AllocSourceFileColumnId);
1752 Объявляет — const FTableColumn& FreeSourceFileColumn = *GetTable()->FindColumn(FMemAllocTableColumns::FreeSourceFileColumnId);
1755 Объявляет — bool IsFirstRow = true;
1756 Перебор — for (const TSharedPtr<FTableTreeNode>& Node : *FilteredNodesPtr)
1759   Если (Node->IsGroup())
1759     Переходит к следующей итерации — continue;
1761   Если (IsFirstRow)
1763     Вызывает WriteColumnHeader(Writer, StartEventIndexColumn)
1763     Вызывает Writer.AppendSeparator()
1764     Вызывает WriteColumnHeader(Writer, EndEventIndexColumn)
1764     Вызывает Writer.AppendSeparator()
1765     Вызывает WriteColumnHeader(Writer, EventDistanceColumn)
1765     Вызывает Writer.AppendSeparator()
1766     Вызывает WriteColumnHeader(Writer, StartTimeColumn)
1766     Вызывает Writer.AppendSeparator()
1767     Вызывает WriteColumnHeader(Writer, EndTimeColumn)
1767     Вызывает Writer.AppendSeparator()
1768     Вызывает WriteColumnHeader(Writer, DurationColumn)
1768     Вызывает Writer.AppendSeparator()
1769     Вызывает WriteColumnHeader(Writer, AddressColumn)
1769     Вызывает Writer.AppendSeparator()
1770     Вызывает WriteColumnHeader(Writer, MemoryPageColumn)
1770     Вызывает Writer.AppendSeparator()
1771     Вызывает WriteColumnHeader(Writer, SizeColumn)
1771     Вызывает Writer.AppendSeparator()
1772     Вызывает WriteColumnHeader(Writer, TagColumn)
1772     Вызывает Writer.AppendSeparator()
1773     Вызывает WriteColumnHeader(Writer, AssetColumn)
1773     Вызывает Writer.AppendSeparator()
1774     Вызывает WriteColumnHeader(Writer, ClassNameColumn)
1774     Вызывает Writer.AppendSeparator()
1775     Вызывает WriteColumnHeader(Writer, PackageColumn)
1775     Вызывает Writer.AppendSeparator()
1776     Вызывает WriteColumnHeader(Writer, AllocThreadColumn)
1776     Вызывает Writer.AppendSeparator()
1777     Вызывает WriteColumnHeader(Writer, FreeThreadColumn)
1777     Вызывает Writer.AppendSeparator()
1778     Вызывает WriteColumnHeader(Writer, AllocFunctionColumn)
1778     Вызывает Writer.AppendSeparator()
1779     Вызывает WriteColumnHeader(Writer, FreeFunctionColumn)
1779     Вызывает Writer.AppendSeparator()
1780     Вызывает WriteColumnHeader(Writer, AllocSourceFileColumn)
1780     Вызывает Writer.AppendSeparator()
1781     Вызывает WriteColumnHeader(Writer, FreeSourceFileColumn)
1781     Вызывает Writer.AppendSeparator()
1782     Вызывает Writer.Append(UTF8TEXTVIEW("Alloc Callstack"))
1782     Вызывает Writer.AppendSeparator()
1783     Вызывает Writer.Append(UTF8TEXTVIEW("Free Callstack"))
1783     Вызывает Writer.AppendLineEnd()
1785     Записывает в IsFirstRow значение false
1789   Вызывает WriteColumn(Writer, StartEventIndexColumn, *Node)
1789   Вызывает Writer.AppendSeparator()
1790   Вызывает WriteColumn(Writer, EndEventIndexColumn, *Node)
1790   Вызывает Writer.AppendSeparator()
1791   Вызывает WriteColumn(Writer, EventDistanceColumn, *Node)
1791   Вызывает Writer.AppendSeparator()
1792   Вызывает WriteColumn(Writer, StartTimeColumn, *Node)
1792   Вызывает Writer.AppendSeparator()
1793   Вызывает WriteColumn(Writer, EndTimeColumn, *Node)
1793   Вызывает Writer.AppendSeparator()
1794   Вызывает WriteColumn(Writer, DurationColumn, *Node)
1794   Вызывает Writer.AppendSeparator()
1795   Вызывает WriteColumn(Writer, AddressColumn, *Node)
1795   Вызывает Writer.AppendSeparator()
1796   Вызывает WriteColumn(Writer, MemoryPageColumn, *Node)
1796   Вызывает Writer.AppendSeparator()
1797   Вызывает WriteColumn(Writer, SizeColumn, *Node)
1797   Вызывает Writer.AppendSeparator()
1798   Вызывает WriteColumn(Writer, TagColumn, *Node)
1798   Вызывает Writer.AppendSeparator()
1799   Вызывает WriteColumn(Writer, AssetColumn, *Node)
1799   Вызывает Writer.AppendSeparator()
1800   Вызывает WriteColumn(Writer, ClassNameColumn, *Node)
1800   Вызывает Writer.AppendSeparator()
1801   Вызывает WriteColumn(Writer, PackageColumn, *Node)
1801   Вызывает Writer.AppendSeparator()
1802   Вызывает WriteColumn(Writer, AllocThreadColumn, *Node)
1802   Вызывает Writer.AppendSeparator()
1803   Вызывает WriteColumn(Writer, FreeThreadColumn, *Node)
1803   Вызывает Writer.AppendSeparator()
1804   Вызывает WriteColumn(Writer, AllocFunctionColumn, *Node)
1804   Вызывает Writer.AppendSeparator()
1805   Вызывает WriteColumn(Writer, FreeFunctionColumn, *Node)
1805   Вызывает Writer.AppendSeparator()
1806   Вызывает WriteColumn(Writer, AllocSourceFileColumn, *Node)
1806   Вызывает Writer.AppendSeparator()
1807   Вызывает WriteColumn(Writer, FreeSourceFileColumn, *Node)
1807   Вызывает Writer.AppendSeparator()
1808   Вызывает WriteCallstackColumn(Writer, *Node, true)
1808   Вызывает Writer.AppendSeparator()
1809   Вызывает WriteCallstackColumn(Writer, *Node, false)
1809   Вызывает Writer.AppendLineEnd()
1812 Вызывает Writer.Flush()
1813 Вызывает FileHandle->Flush()
```

<a id="sym-974858"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550d02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1676 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550d02(FUtf8FileWriter& Writer, const FTableColumn& Column)
```

Лямбда AST · строки 1676–1679

```
1675 Захват лямбды — []
1677 Объявляет — FString Value = Column.GetShortName().ToString();
1678 Вызывает Writer.AppendValue(Value)
```

<a id="sym-974859"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550e02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1682 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550e02(FUtf8FileWriter& Writer, const FTableColumn& Column, const FTableTreeNode& Node)
```

Лямбда AST · строки 1682–1685

```
1681 Захват лямбды — []
1683 Объявляет — FString Value = Column.GetValue(Node)->AsString();
1684 Вызывает Writer.AppendValue(Value)
```

<a id="sym-974860"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550f02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1688 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot::__anonc62800550f02(FUtf8FileWriter& Writer, const FTableTreeNode& Node, bool bIsAllocCallstack)
```

Лямбда AST · строки 1688–1733

```
1687 Захват лямбды — []
1689 Если (!Node.Is<FMemAllocNode>())
1691   Завершает вызов без значения
1693 Объявляет — const FMemAllocNode& MemAllocNode = Node.As<FMemAllocNode>();
1694 Объявляет — const FMemoryAlloc* Alloc = MemAllocNode.GetMemAlloc();
1695 Если (Alloc)
1697   Объявляет — const TraceServices::FCallstack* Callstack = bIsAllocCallstack ? Alloc->AllocCallstack : Alloc->FreeCallstack;
1699   Если (!Callstack)
1701     Вызывает Writer.AppendValue(GetCallstackNotAvailableString().ToString())
1702     Завершает вызов без значения
1705   Если (Callstack->Num() == 0)
1707     Если (Callstack->GetEmptyId() == 0)
1709       Вызывает Writer.AppendValue(GetNoCallstackString().ToString())
1711     Иначе
1713       Вызывает Writer.AppendValue(GetEmptyCallstackString().ToString())
1715     Завершает вызов без значения
1718   Объявляет — TStringBuilder<1024> StringBuilder;
1719   Объявляет — const uint32 NumCallstackFrames = Callstack->Num();
1720   Вызывает check(NumCallstackFrames <= 256)
1721   Цикл — for (uint32 Index = 0; Index < NumCallstackFrames; ++Index)
1723     Если (Index != 0)
1725       Вызывает StringBuilder.Append(TEXT("/"))
1727     Объявляет — const TraceServices::FStackFrame* Frame = Callstack->Frame(static_cast<uint8>(Index));
1728     Вызывает check(Frame != nullptr)
1729     Вызывает FormatStackFrame(*Frame, StringBuilder, EStackFrameFormatFlags::ModuleAndSymbol)
1731   Вызывает Writer.AppendValue(StringBuilder.ToView())
```

<a id="sym-974861"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsExportMemorySnapshotAvailable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1818 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsExportMemorySnapshotAvailable() const
```

AST · строки 1818–1821

```
1820 Возвращает FilteredNodesPtr && !FilteredNodesPtr->IsEmpty()
```

<a id="sym-974862"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CanOpenCallstackFrameSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1825 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CanOpenCallstackFrameSourceFileInIDE() const
```

AST · строки 1825–1837

```
1827 Если (TreeView->GetNumItemsSelected() == 1)
1829   Объявляет — FTableTreeNodePtr TreeNode = TreeView->GetSelectedItems()[0];
1830   Если (TreeNode.IsValid() && TreeNode->Is<FCallstackFrameGroupNode>())
1832     Объявляет — const FCallstackFrameGroupNode& CallstackFrameNode = TreeNode->As<FCallstackFrameGroupNode>();
1833     Возвращает CallstackFrameNode.GetStackFrame() != nullptr
1836 Возвращает false
```

<a id="sym-974863"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenCallstackFrameSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1841 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenCallstackFrameSourceFileInIDE()
```

AST · строки 1841–1859

```
1843 Если (TreeView->GetNumItemsSelected() == 1)
1845   Объявляет — FTableTreeNodePtr TreeNode = TreeView->GetSelectedItems()[0];
1846   Если (TreeNode.IsValid() && TreeNode->Is<FCallstackFrameGroupNode>())
1848     Объявляет — const FCallstackFrameGroupNode& CallstackFrameNode = TreeNode->As<FCallstackFrameGroupNode>();
1849     Объявляет — const TraceServices::FStackFrame* Frame = CallstackFrameNode.GetStackFrame();
1850     Если (Frame && Frame->Symbol && Frame->Symbol->File)
1852       Объявляет — FString UsablePath;
1853       Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(Frame->Symbol->File, UsablePath);
1855       Вызывает OpenSourceFileInIDE(UsablePath, Frame->Symbol->Line)
```

<a id="sym-974864"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSelectedCallstackFrameFileName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.cpp, строка 1863 · function

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSelectedCallstackFrameFileName() const
```

AST · строки 1863–1886

```
1865 Если (TreeView->GetNumItemsSelected() == 1)
1867   Объявляет — FTableTreeNodePtr TreeNode = TreeView->GetSelectedItems()[0];
1868   Если (TreeNode.IsValid() && TreeNode->Is<FCallstackFrameGroupNode>())
1870     Объявляет — const FCallstackFrameGroupNode& CallstackFrameNode = TreeNode->As<FCallstackFrameGroupNode>();
1871     Объявляет — const TraceServices::FStackFrame* Frame = CallstackFrameNode.GetStackFrame();
1872     Если (Frame && Frame->Symbol && Frame->Symbol->File)
1874       Объявляет — FString UsablePath;
1875       Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(Frame->Symbol->File, UsablePath);
1876       Объявляет — FString SourceFileAndLine = FString::Printf(TEXT("%s(%d)"), *UsablePath, Frame->Symbol->Line);
1877       Возвращает FText::FromString(SourceFileAndLine)
1879     Иначе
1881       Возвращает LOCTEXT("NoSourceFile", "(source file not available)")
1885 Возвращает LOCTEXT("NoCallstackFrame", "(only for resolved callstack frames)")
```

<a id="sym-974865"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SMemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 35 · prototype

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SMemAllocTableTreeView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974799)

Комментарий исходника

```
Default constructor.
```

<a id="sym-974866"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::~SMemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 38 · prototype

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::~SMemAllocTableTreeView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974800)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-974867"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 40 · function

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SLATE_BEGIN_ARGS(SMemAllocTableTreeView)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-974868"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 41 · prototype

```
UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-974869"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 49 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-974870"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 50 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFooter()
```

Реализация для этой записи пока не установлена.

<a id="sym-974871"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 52 · function

```
TSharedPtr<FMemAllocTable> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetMemAllocTable()
```

AST · строки 52–55

```
54 Возвращает StaticCastSharedPtr<FMemAllocTable>(GetTable())
```

<a id="sym-974872"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetMemAllocTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 57 · function

```
TSharedPtr<const FMemAllocTable> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetMemAllocTable() const
```

AST · строки 57–60

```
59 Возвращает StaticCastSharedPtr<const FMemAllocTable>(GetTable())
```

<a id="sym-974873"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 62 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974807)

<a id="sym-974874"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 71 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0975.md#sym-974808)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-974875"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 77 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0975.md#sym-974809)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync even if the list did not changed since last sync.
```

<a id="sym-974876"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::HasHeapAllocs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 79 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::HasHeapAllocs() const
```

AST · строки 79–79

```
79 Возвращает bIncludeHeapAllocs
```

<a id="sym-974877"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::HasSwapAllocs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 80 · function

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::HasSwapAllocs() const
```

AST · строки 80–80

```
80 Возвращает bIncludeSwapAllocs
```

<a id="sym-974878"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SetQueryParams

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 91 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SetQueryParams(const FQueryParams & InQueryParams)
```

AST · строки 91–102

```
93 Записывает в Rule значение InQueryParams.Rule
94 Записывает в TimeMarkers[0] значение InQueryParams.TimeMarkers[0]
95 Записывает в TimeMarkers[1] значение InQueryParams.TimeMarkers[1]
96 Записывает в TimeMarkers[2] значение InQueryParams.TimeMarkers[2]
97 Записывает в TimeMarkers[3] значение InQueryParams.TimeMarkers[3]
98 Записывает в bIncludeHeapAllocs значение InQueryParams.bIncludeHeapAllocs
99 Записывает в bIncludeSwapAllocs значение InQueryParams.bIncludeSwapAllocs
100 Записывает в PackageFilter значение InQueryParams.PackageFilter
101 Вызывает OnQueryInvalidated()
```

<a id="sym-974879"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetTabIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 104 · function

```
int32 UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetTabIndex() const
```

AST · строки 104–104

```
104 Возвращает TabIndex
```

<a id="sym-974880"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SetTabIndex

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 105 · function

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::SetTabIndex(int32 InTabIndex)
```

Выполняет присваивание TabIndex из InTabIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в TabIndex значение InTabIndex
```

<a id="sym-974881"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 110 · prototype

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsRunning() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974817)

<a id="sym-974882"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 111 · prototype

```
double UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetAllOperationsDuration()
```

[Разбор связанной реализации](symbols-0975.md#sym-974818)

<a id="sym-974883"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 112 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974819)

<a id="sym-974884"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 117 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InternalCreateGroupings()
```

Реализация для этой записи пока не установлена.

<a id="sym-974885"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedMemAllocNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 119 · prototype

```
TSharedPtr<FMemAllocNode> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedMemAllocNode() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974842)

<a id="sym-974886"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedCallstackFrameGroupNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 120 · prototype

```
TSharedPtr<FCallstackFrameGroupNode> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSingleSelectedCallstackFrameGroupNode() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974843)

<a id="sym-974887"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CountSourceFiles

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 121 · prototype

```
uint32 UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CountSourceFiles(FMemAllocNode & MemAllocNode)
```

[Разбор связанной реализации](symbols-0975.md#sym-974849)

<a id="sym-974888"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 123 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0975.md#sym-974844)

<a id="sym-974889"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 125 · prototype

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenuItems(FMenuBuilder & MenuBuilder,const TraceServices::FCallstack & Callstack,ESourceSubMenuType SourceSubMenuType)
```

[Разбор связанной реализации](symbols-0975.md#sym-974850)

<a id="sym-974890"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 126 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::BuildOpenSourceSubMenu(FMenuBuilder & MenuBuilder,bool bIsAllocCallstack,ESourceSubMenuType SourceSubMenuType)
```

[Разбор связанной реализации](symbols-0975.md#sym-974852)

<a id="sym-974891"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CanOpenCallstackFrameSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 127 · prototype

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CanOpenCallstackFrameSourceFileInIDE() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974862)

<a id="sym-974892"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenCallstackFrameSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 128 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenCallstackFrameSourceFileInIDE()
```

[Разбор связанной реализации](symbols-0975.md#sym-974863)

<a id="sym-974893"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSelectedCallstackFrameFileName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 129 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSelectedCallstackFrameFileName() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974864)

<a id="sym-974894"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 130 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OpenSourceFileInIDE(FString File,uint32 Line) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974854)

<a id="sym-974895"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySourceFileToClipboard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 131 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySourceFileToClipboard(FString File,uint32 Line) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974855)

<a id="sym-974896"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySelectedFilePathToClipboard

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 132 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CopySelectedFilePathToClipboard() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974856)

<a id="sym-974897"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 134 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExportMemorySnapshot() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974857)

<a id="sym-974898"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsExportMemorySnapshotAvailable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 135 · prototype

```
bool UE::Insights::MemoryProfiler::SMemAllocTableTreeView::IsExportMemorySnapshotAvailable() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974861)

<a id="sym-974899"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 137 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0975.md#sym-974828)

<a id="sym-974900"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateFilterContext

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 139 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateFilterContext(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974829)

<a id="sym-974901"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 140 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitFilterConfigurator(FFilterConfigurator & InOutFilterConfigurator)
```

[Разбор связанной реализации](symbols-0975.md#sym-974830)

<a id="sym-974902"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 143 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::InitAvailableViewPresets()
```

[Разбор связанной реализации](symbols-0975.md#sym-974806)

<a id="sym-974903"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuAllocation

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 145 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuAllocation(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0975.md#sym-974845)

<a id="sym-974904"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 146 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuCallstackFrame(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0975.md#sym-974846)

<a id="sym-974905"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuExportSnapshot

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 147 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ExtendMenuExportSnapshot(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0975.md#sym-974848)

<a id="sym-974906"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OnQueryInvalidated

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 152 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::OnQueryInvalidated()
```

[Разбор связанной реализации](symbols-0975.md#sym-974811)

<a id="sym-974907"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::StartQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 153 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::StartQuery()
```

[Разбор связанной реализации](symbols-0975.md#sym-974813)

<a id="sym-974908"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 154 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQuery(TraceServices::IAllocationsProvider::EQueryStatus & OutStatus)
```

[Разбор связанной реализации](symbols-0975.md#sym-974814)

<a id="sym-974909"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CancelQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 155 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CancelQuery()
```

[Разбор связанной реализации](symbols-0975.md#sym-974816)

<a id="sym-974910"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ResetAndStartQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 156 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ResetAndStartQuery()
```

[Разбор связанной реализации](symbols-0975.md#sym-974812)

<a id="sym-974911"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQueryInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 161 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateQueryInfo()
```

[Разбор связанной реализации](symbols-0975.md#sym-974820)

<a id="sym-974912"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfo

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 162 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfo() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974821)

<a id="sym-974913"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfoTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 163 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetQueryInfoTooltip() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974822)

<a id="sym-974914"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterLeftText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 165 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterLeftText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974823)

<a id="sym-974915"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 167 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::UpdateSelectionStatsText()
```

[Разбор связанной реализации](symbols-0975.md#sym-974824)

<a id="sym-974916"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterCenterText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 168 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetFooterCenterText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974825)

<a id="sym-974917"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionStatus

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 170 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionStatus() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974826)

<a id="sym-974918"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionTooltip

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 171 · prototype

```
FText UE::Insights::MemoryProfiler::SMemAllocTableTreeView::GetSymbolResolutionTooltip() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974827)

<a id="sym-974919"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFunctionToggleButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 175 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemAllocTableTreeView::ConstructFunctionToggleButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-974920"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 176 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

Реализация для этой записи пока не установлена.

<a id="sym-974921"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_IsChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 177 · prototype

```
ECheckBoxState UE::Insights::MemoryProfiler::SMemAllocTableTreeView::CallstackGroupingByFunction_IsChecked() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974841)

<a id="sym-974922"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 179 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateLLMTagSuggestionList(const FString & Text,TArray<FString> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974835)

<a id="sym-974923"></a>

## UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemAllocTableTreeView.h, строка 180 · prototype

```
void UE::Insights::MemoryProfiler::SMemAllocTableTreeView::PopulateThreadSuggestionList(const FString & Text,TArray<FString> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974837)

<a id="sym-974924"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::SMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 35 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::SMemInvestigationView()
```

AST · строки 35–40

```
36 Инициализирует — : ProfilerWindowWeakPtr() , bIncludeHeapAllocs(false) , bIncludeSwapAllocs(false)
39 Пустое тело функции.
```

<a id="sym-974925"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::~SMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 44 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::~SMemInvestigationView()
```

AST · строки 44–53

```
47 Если (FInsightsManager::Get().IsValid())
49   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
52 Вызывает Session.Reset()
```

<a id="sym-974926"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemInvestigationView::Construct(const FArguments & InArgs,TSharedPtr<SMemoryProfilerWindow> InProfilerWindow)
```

AST · строки 58–78

```
60 Вызывает check(InProfilerWindow.IsValid())
61 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
63 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Padding(8.0f) [ ConstructInvestigationWidgetArea() ] ]
74 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &SMemInvestigationView::InsightsManager_OnSessionChanged)
77 Вызывает InsightsManager_OnSessionChanged()
```

<a id="sym-974927"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 84 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea()
```

AST · строки 84–256

```
86 Объявляет — TSharedRef<SWidget> Widget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("QueryRuleText", "Rule:")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(QueryRuleComboBox, SComboBox<TSharedPtr<FMemoryRuleSpec>>) .ToolTipText(this, &SMemInvestigationView::QueryRule_GetTooltipText) .OptionsSource(GetAvailableQueryRules()) .OnSelectionChanged(this, &SMemInvestigationView::QueryRule_OnSelectionChanged) .OnGenerateWidget(this, &SMemInvestigationView::QueryRule_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SMemInvestigationView::QueryRule_GetSelectedText) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ ConstructTimeMarkerWidget(0) ] + SVerticalBox::Slot() .AutoHeight() [ ConstructTimeMarkerWidget(1) ] + SVerticalBox::Slot() .AutoHeight() [ ConstructTimeMarkerWidget(2) ] + SVerticalBox::Slot() .AutoHeight() [ ConstructTimeMarkerWidget(3) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SMemInvestigationView::QueryRule_GetTooltipText) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bIncludeHeapAllocs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { bIncludeHeapAllocs = (InCheckBoxState == ECheckBoxState::Checked); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("IncludeHeapAllocsText", "Include Heap Allocs (Advanced)")) ] .ToolTipText(LOCTEXT("IncludeHeapAllocsToolTipText", "Include Heap Allocs (Advanced Feature)\n\nIf enabled, the table will also list the heap allocs (\"heap_XXXX\").\nThe heap allocs are memory blocks that can have child allocations.\n\nWarning:\tTotal aggregated sizes may be irrelevant when a heap is added with its child allocs.\n\t\t\t\t\tSome memory would be double counted.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bIncludeSwapAllocs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { bIncludeSwapAllocs = (InCheckBoxState == ECheckBoxState::Checked); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("IncludeSwapAllocsText", "Include Swap Entries")) ] .ToolTipText(LOCTEXT("IncludeSwapAllocsToolTipText", "Include swap entries.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("QueryTargetWindow", "Target Window:")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(QueryTargetComboBox, SComboBox<TSharedPtr<FQueryTargetWindowSpec>>) .ToolTipText(LOCTEXT("QueryTargetWindowTooltip", "Select an existing or new window where the query results will be displayed")) .OptionsSource(GetAvailableQueryTargets()) .OnSelectionChanged(this, &SMemInvestigationView::QueryTarget_OnSelectionChanged) .OnGenerateWidget(this, &SMemInvestigationView::QueryTarget_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SMemInvestigationView::QueryTarget_GetSelectedText) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("RunQueryBtnText", "Run Query")) .ToolTipText(LOCTEXT("RunQueryBtnToolTipText", "Run Memory Query.\nThe resulting list of allocations will be available in a tree view.")) .OnClicked(this, &SMemInvestigationView::RunQuery) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) .HAlign(HAlign_Fill) [ SAssignNew(SymbolPathsTextBlock, STextBlock) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)) .AutoWrapText(true) ] ;
248 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
249 Если (ProfilerWindow.IsValid())
251   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
252   Вызывает QueryRuleComboBox->SetSelectedItem(SharedState.GetCurrentMemoryRule())
255 Возвращает Widget
```

<a id="sym-974928"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 159 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60102()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Возвращает bIncludeHeapAllocs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-974929"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 163 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60202(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Записывает в bIncludeHeapAllocs значение (InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-974930"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 180 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60302()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает bIncludeSwapAllocs ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-974931"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 184 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea::__anon112e8af60402(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this]
185 Записывает в bIncludeSwapAllocs значение (InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-974932"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 262 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget(TSharedPtr<FMemoryRuleSpec> InRule)
```

AST · строки 262–289

```
264 Объявляет — const FText QueryRuleText = FText::Format(LOCTEXT("QueryRuleComboBox_TextFmt", "{0} ({1})"), InRule->GetVerboseName(), InRule->GetShortName());
266 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
268 Операция — Widget->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f, 2.0f, 2.0f) [ SNew(SImage) .Visibility_Lambda([Widget]() { return Widget->GetParentWidget()->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) .ToolTipText(InRule->GetDescription()) ]
280 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(QueryRuleText) .Margin(2.0f) ]
288 Возвращает Widget
```

<a id="sym-974933"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget::__anon112e8af60502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 275 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget::__anon112e8af60502()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [Widget]
275 Возвращает Widget->GetParentWidget()->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-974934"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 295 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget(uint32 TimeMarkerIndex)
```

AST · строки 295–359

```
297 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
298 Если (!ProfilerWindow.IsValid())
300   Возвращает SNew(SBox)
303 Объявляет — const uint32 NumTimeMarkers = ProfilerWindow->GetNumCustomTimeMarkers();
304 Если (TimeMarkerIndex >= NumTimeMarkers)
306   Возвращает SNew(SBox)
309 Операция — using FTimeMarker = TimingProfiler::FTimeMarker;
311 Объявляет — const TSharedRef<FTimeMarker>& TimeMarker = ProfilerWindow->GetCustomTimeMarker(TimeMarkerIndex);
312 Объявляет — TSharedPtr<FTimeMarker> PreviousTimeMarker;
313 Если (TimeMarkerIndex > 0)
315   Записывает в PreviousTimeMarker значение ProfilerWindow->GetCustomTimeMarker(TimeMarkerIndex - 1)
318 Объявляет — TSharedRef<SWidget> Widget = SNew(TimingProfiler::STimeMarkerEditBlock, TimeMarker) .Padding(FMargin(20.0f, 0.0f, 0.0f, 0.0f)) .Visibility_Lambda( [TimeMarkerIndex, ProfilerWindowWeak = ProfilerWindowWeakPtr]() { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { FMemorySharedState& SharedState = ProfilerWindow->GetSharedState(); TSharedPtr<FMemoryRuleSpec> Rule = SharedState.GetCurrentMemoryRule(); if (Rule && TimeMarkerIndex < Rule->GetNumTimeMarkers()) { return EVisibility::Visible; } } return EVisibility::Collapsed; }) .PreviousTimeMarker(PreviousTimeMarker) .OnGetTimingView_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) -> TSharedPtr<TimingProfiler::STimingView> { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { return ProfilerWindow->GetTimingView(); } return nullptr; }) .OnTimeMarkerChanged_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker); } }) ;
358 Возвращает Widget
```

<a id="sym-974935"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60602

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 323 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60602()
```

Лямбда AST · строки 323–335

```
322 Захват лямбды — [TimeMarkerIndex, ProfilerWindowWeak = ProfilerWindowWeakPtr]
324 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
325 Если (ProfilerWindow.IsValid())
327   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
328   Объявляет — TSharedPtr<FMemoryRuleSpec> Rule = SharedState.GetCurrentMemoryRule();
329   Если (Rule && TimeMarkerIndex < Rule->GetNumTimeMarkers())
331     Возвращает EVisibility::Visible
334 Возвращает EVisibility::Collapsed
```

<a id="sym-974936"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60702

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 339 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60702(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 339–346

```
338 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
340 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
341 Если (ProfilerWindow.IsValid())
343   Возвращает ProfilerWindow->GetTimingView()
345 Возвращает nullptr
```

<a id="sym-974937"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60802

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 349 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget::__anon112e8af60802(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 349–355

```
348 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
350 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
351 Если (ProfilerWindow.IsValid())
353   Вызывает ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker)
```

<a id="sym-974938"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 364 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemInvestigationView::InsightsManager_OnSessionChanged()
```

AST · строки 364–372

```
366 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
367 Если (NewSession != Session)
369   Записывает в Session значение NewSession
370   Вызывает Reset()
```

<a id="sym-974939"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 376 · function

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::Reset()
```

AST · строки 376–379

```
378 Вызывает SymbolPathsTextBlock->SetText(FText::GetEmpty())
```

<a id="sym-974940"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 383 · function

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateSymbolPathsText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает UpdateSymbolPathsText()
```

<a id="sym-974941"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryRules

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 392 · function

```
const TArray<TSharedPtr<FMemoryRuleSpec>> * UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryRules()
```

AST · строки 392–401

```
394 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
395 Если (ProfilerWindow.IsValid())
397   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
398   Возвращает &SharedState.GetMemoryRules()
400 Возвращает nullptr
```

<a id="sym-974942"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 405 · function

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnSelectionChanged(TSharedPtr<FMemoryRuleSpec> InRule,ESelectInfo::Type SelectInfo)
```

AST · строки 405–417

```
407 Если (SelectInfo != ESelectInfo::Direct)
409   Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
410   Если (ProfilerWindow.IsValid() && InRule)
412     Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
413     Вызывает SharedState.SetCurrentMemoryRule(InRule)
414     Вызывает ProfilerWindow->OnMemoryRuleChanged()
```

<a id="sym-974943"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 421 · function

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetSelectedText() const
```

AST · строки 421–434

```
423 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
424 Если (ProfilerWindow.IsValid())
426   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
427   Объявляет — TSharedPtr<FMemoryRuleSpec> Rule = SharedState.GetCurrentMemoryRule();
428   Если (Rule)
430     Возвращает FText::Format(LOCTEXT("QueryRuleComboBox_TextFmt", "{0} ({1})"), Rule->GetVerboseName(), Rule->GetShortName())
433 Возвращает FText::GetEmpty()
```

<a id="sym-974944"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 438 · function

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetTooltipText() const
```

AST · строки 438–451

```
440 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
441 Если (ProfilerWindow.IsValid())
443   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
444   Объявляет — TSharedPtr<FMemoryRuleSpec> Rule = SharedState.GetCurrentMemoryRule();
445   Если (Rule.IsValid())
447     Возвращает Rule->GetDescription()
450 Возвращает FText::GetEmpty()
```

<a id="sym-974945"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryTargets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 455 · function

```
const TArray<TSharedPtr<FQueryTargetWindowSpec>> * UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryTargets()
```

AST · строки 455–464

```
457 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
458 Если (ProfilerWindow.IsValid())
460   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
461   Возвращает &SharedState.GetQueryTargets()
463 Возвращает nullptr
```

<a id="sym-974946"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 468 · function

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnSelectionChanged(TSharedPtr<FQueryTargetWindowSpec> InTarget,ESelectInfo::Type SelectInfo)
```

AST · строки 468–483

```
470 Если (SelectInfo != ESelectInfo::Type::Direct)
472   Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
473   Если (ProfilerWindow.IsValid() && InTarget)
475     Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
476     Вызывает SharedState.SetCurrentQueryTarget(InTarget)
479 Иначе
481   Вызывает QueryTargetComboBox->SetSelectedItem(InTarget)
```

<a id="sym-974947"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::UpdateSymbolPathsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 487 · function

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::UpdateSymbolPathsText() const
```

AST · строки 487–496

```
489 Если (SymbolPathsTextBlock->GetText().IsEmpty() && Session)
491   Если (const TraceServices::IModuleProvider* ModuleProvider = ReadModuleProvider(*Session.Get()))
493     Вызывает SymbolPathsTextBlock->SetText(FSymbolSearchPathsHelper::GetLocalizedSymbolSearchPathsText(ModuleProvider))
```

<a id="sym-974948"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 500 · function

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnGenerateWidget(TSharedPtr<FQueryTargetWindowSpec> InTarget)
```

AST · строки 500–505

```
502 Возвращает SNew(STextBlock) .Text(InTarget->GetText()) .Margin(2.0f)
```

<a id="sym-974949"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 509 · function

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_GetSelectedText() const
```

AST · строки 509–522

```
511 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
512 Если (ProfilerWindow.IsValid())
514   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
515   Объявляет — TSharedPtr<FQueryTargetWindowSpec> Target = SharedState.GetCurrentQueryTarget();
516   Если (Target)
518     Возвращает Target->GetText()
521 Возвращает FText::GetEmpty()
```

<a id="sym-974950"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::RunQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 526 · function

```
FReply UE::Insights::MemoryProfiler::SMemInvestigationView::RunQuery()
```

AST · строки 526–588

```
528 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
529 Если (!ProfilerWindow.IsValid())
531   Вызывает UE_LOGF(LogMemoryProfiler, Error, "[MemQuery] Invalid Profiler Window!")
532   Возвращает FReply::Handled()
535 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
536 Объявляет — TSharedPtr<FMemoryRuleSpec> Rule = SharedState.GetCurrentMemoryRule();
537 Если (!Rule)
539   Вызывает UE_LOGF(LogMemoryProfiler, Error, "[MemQuery] Invalid Rule!")
540   Возвращает FReply::Handled()
543 Объявляет — const uint32 NumTimeMarkers = ProfilerWindow->GetNumCustomTimeMarkers();
544 Объявляет — const uint32 RuleNumTimeMarkers = Rule->GetNumTimeMarkers();
545 Если (RuleNumTimeMarkers > NumTimeMarkers)
547   Вызывает UE_LOGF(LogMemoryProfiler, Error, "[MemQuery] Only %d time markers available. Current rule (%ls) requires %u time markers!", NumTimeMarkers, *Rule->GetShortName().ToString(), RuleNumTimeMarkers)
549   Возвращает FReply::Handled()
552 Ветка препроцессора — #if !NO_LOGGING
553   Объявляет — TStringBuilder<1024> Builder;
554   Если (RuleNumTimeMarkers > 0)
556     Вызывает Builder.Append(TEXT(" ("))
557     Цикл — for (uint32 TimeMarkerIndex = 0; TimeMarkerIndex < RuleNumTimeMarkers; ++TimeMarkerIndex)
559       Если (TimeMarkerIndex != 0)
561         Вызывает Builder.Append(TEXT(", "))
563       Вызывает Builder.AppendChar((TCHAR)(TEXT('A') + TimeMarkerIndex))
564       Операция — using FTimeMarker = TimingProfiler::FTimeMarker;
565       Объявляет — const TSharedRef<FTimeMarker>& TimeMarker = ProfilerWindow->GetCustomTimeMarker(TimeMarkerIndex);
566       Вызывает Builder.Appendf(TEXT("=%.9f"), TimeMarker->GetTime())
568     Вызывает Builder.Append(TEXT(")"))
570   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemQuery] Run Query %ls%ls...", *Rule->GetShortName().ToString(), Builder.ToString())
573 Объявляет — TSharedPtr<SMemAllocTableTreeView> MemAllocTableTreeView = ProfilerWindow->ShowMemAllocTableTreeViewTab();
574 Если (MemAllocTableTreeView)
576   Объявляет — SMemAllocTableTreeView::FQueryParams QueryParams;
577   Записывает в QueryParams.Rule значение Rule
578   Записывает в QueryParams.TimeMarkers[0] значение (RuleNumTimeMarkers > 0) ? ProfilerWindow->GetCustomTimeMarker(0)->GetTime() : 0.0
579   Записывает в QueryParams.TimeMarkers[1] значение (RuleNumTimeMarkers > 1) ? ProfilerWindow->GetCustomTimeMarker(1)->GetTime() : 0.0
580   Записывает в QueryParams.TimeMarkers[2] значение (RuleNumTimeMarkers > 2) ? ProfilerWindow->GetCustomTimeMarker(2)->GetTime() : 0.0
581   Записывает в QueryParams.TimeMarkers[3] значение (RuleNumTimeMarkers > 3) ? ProfilerWindow->GetCustomTimeMarker(3)->GetTime() : 0.0
582   Записывает в QueryParams.bIncludeHeapAllocs значение bIncludeHeapAllocs
583   Записывает в QueryParams.bIncludeSwapAllocs значение bIncludeSwapAllocs
584   Вызывает MemAllocTableTreeView->SetQueryParams(QueryParams)
587 Возвращает FReply::Handled()
```

<a id="sym-974951"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::OnTimeMarkerLabelDoubleClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.cpp, строка 592 · function

```
FReply UE::Insights::MemoryProfiler::SMemInvestigationView::OnTimeMarkerLabelDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,uint32 TimeMarkerIndex)
```

AST · строки 592–611

```
594 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
595 Если (ProfilerWindow.IsValid())
597   Объявляет — const uint32 NumTimeMarkers = ProfilerWindow->GetNumCustomTimeMarkers();
598   Если (TimeMarkerIndex < NumTimeMarkers)
600     Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = ProfilerWindow->GetCustomTimeMarker(TimeMarkerIndex);
601     Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = ProfilerWindow->GetTimingView();
602     Если (TimingView.IsValid())
605       Объявляет — const double Time = (TimingView->GetViewport().GetStartTime() + TimingView->GetViewport().GetEndTime()) / 2.0;
606       Вызывает TimeMarker->SetTime(Time)
610 Возвращает FReply::Handled()
```

<a id="sym-974952"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::SMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 37 · prototype

```
UE::Insights::MemoryProfiler::SMemInvestigationView::SMemInvestigationView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974924)

Комментарий исходника

```
Default constructor.
```

<a id="sym-974953"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::~SMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 40 · prototype

```
UE::Insights::MemoryProfiler::SMemInvestigationView::~SMemInvestigationView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974925)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-974954"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 42 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::SLATE_BEGIN_ARGS(SMemInvestigationView)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-974955"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 43 · function

```
UE::Insights::MemoryProfiler::SMemInvestigationView::SLATE_END_ARGS()
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–52

```
51 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-974956"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 58 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::Construct(const FArguments & InArgs,TSharedPtr<SMemoryProfilerWindow> InProfilerWindow)
```

Комментарий исходника

```
Construct this widget
@param InArgs - The declaration data for this widget
```

<a id="sym-974957"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 60 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::Reset()
```

[Разбор связанной реализации](symbols-0975.md#sym-974939)

<a id="sym-974958"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 62 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnSelectionChanged(TSharedPtr<FQueryTargetWindowSpec> InRule,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0975.md#sym-974946)

<a id="sym-974959"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::UpdateSymbolPathsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 65 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::UpdateSymbolPathsText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974947)

<a id="sym-974960"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 66 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructInvestigationWidgetArea()
```

Реализация для этой записи пока не установлена.

<a id="sym-974961"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::ConstructTimeMarkerWidget(uint32 TimeMarkerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-974962"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 70 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::InsightsManager_OnSessionChanged()
```

Комментарий исходника

```
Called when the analysis session has changed.
```

<a id="sym-974963"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryTargets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 72 · prototype

```
const TArray<TSharedPtr<FQueryTargetWindowSpec>> * UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryTargets()
```

[Разбор связанной реализации](symbols-0975.md#sym-974945)

<a id="sym-974964"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 73 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_OnGenerateWidget(TSharedPtr<FQueryTargetWindowSpec> InRule)
```

[Разбор связанной реализации](symbols-0975.md#sym-974948)

<a id="sym-974965"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 74 · prototype

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryTarget_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974949)

<a id="sym-974966"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryRules

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 75 · prototype

```
const TArray<TSharedPtr<FMemoryRuleSpec>> * UE::Insights::MemoryProfiler::SMemInvestigationView::GetAvailableQueryRules()
```

[Разбор связанной реализации](symbols-0975.md#sym-974941)

<a id="sym-974967"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 76 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnSelectionChanged(TSharedPtr<FMemoryRuleSpec> InRule,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0975.md#sym-974942)

<a id="sym-974968"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 77 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_OnGenerateWidget(TSharedPtr<FMemoryRuleSpec> InRule)
```

Реализация для этой записи пока не установлена.

<a id="sym-974969"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 78 · prototype

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974943)

<a id="sym-974970"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetTooltipText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 79 · prototype

```
FText UE::Insights::MemoryProfiler::SMemInvestigationView::QueryRule_GetTooltipText() const
```

[Разбор связанной реализации](symbols-0975.md#sym-974944)

<a id="sym-974971"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::RunQuery

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 80 · prototype

```
FReply UE::Insights::MemoryProfiler::SMemInvestigationView::RunQuery()
```

[Разбор связанной реализации](symbols-0975.md#sym-974950)

<a id="sym-974972"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 89 · prototype

```
void UE::Insights::MemoryProfiler::SMemInvestigationView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0975.md#sym-974940)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-974973"></a>

## UE::Insights::MemoryProfiler::SMemInvestigationView::OnTimeMarkerLabelDoubleClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemInvestigationView.h, строка 91 · prototype

```
FReply UE::Insights::MemoryProfiler::SMemInvestigationView::OnTimeMarkerLabelDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,uint32 TimeMarkerIndex)
```

[Разбор связанной реализации](symbols-0975.md#sym-974951)

<a id="sym-974974"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 47 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::SMemTagTreeView()
```

Выполняет присваивание bRunInAsyncMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bRunInAsyncMode значение true
```

<a id="sym-974975"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::~SMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 54 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::~SMemTagTreeView()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-974976"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 60 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Construct(const FArguments & InArgs,TSharedPtr<SMemoryProfilerWindow> InProfilerWindow)
```

AST · строки 60–76

```
62 Вызывает check(InProfilerWindow.IsValid())
63 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
65 Объявляет — TSharedRef<FMemTagTable> TablePtr = MakeShared<FMemTagTable>();
66 Вызывает TablePtr->Reset()
67 Вызывает TablePtr->SetDisplayName(FText::FromString(TEXT("Memory Tags")))
69 Вызывает ConstructWidget(TablePtr)
72 Вызывает ApplyViewPreset(*(*GetAvailableViewPresets())[0])
74 Вызывает UpdateSelectionStatsText()
75 Вызывает InitBudgetOptions()
```

<a id="sym-974977"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 80 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

AST · строки 80–144

```
82 Объявляет — TSharedPtr<SWidget> TopSettingsWidget = ConstructTopSettings();
83 Если (TopSettingsWidget.IsValid())
85   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 4.0f, 4.0f, 2.0f) [ TopSettingsWidget.ToSharedRef() ]
93 Объявляет — TSharedPtr<SWidget> TagSetAndViewPresetWidget = ConstructTagSetAndViewPreset();
94 Если (TagSetAndViewPresetWidget.IsValid())
96   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ TagSetAndViewPresetWidget.ToSharedRef() ]
104 Объявляет — TSharedPtr<SWidget> TimeMarkersWidget = ConstructTimeMarkers();
105 Если (TimeMarkersWidget.IsValid())
107   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .Padding(4.0f, 1.0f, 2.0f, 1.0f) .Visibility_Lambda([this] { return bAreTimeMarkerSettingsVisible ? EVisibility::Visible : EVisibility::Collapsed; }) [ TimeMarkersWidget.ToSharedRef() ] ]
123 Объявляет — TSharedPtr<SWidget> FilterToolbarWidget = ConstructFilterToolbar();
124 Если (FilterToolbarWidget.IsValid())
126   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ FilterToolbarWidget.ToSharedRef() ]
134 Объявляет — TSharedPtr<SWidget> HierarchyBreadcrumbTrailWidget = ConstructHierarchyBreadcrumbTrail();
135 Если (HierarchyBreadcrumbTrailWidget.IsValid())
137   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, -2.0f) [ HierarchyBreadcrumbTrailWidget.ToSharedRef() ]
```

<a id="sym-974978"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea::__anon66f095de0102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 114 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea::__anon66f095de0102
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [this]
115 Возвращает bAreTimeMarkerSettingsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-974979"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooterArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 148 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooterArea(TSharedRef<SVerticalBox> InHostBox)
```

AST · строки 148–160

```
150 Объявляет — TSharedPtr<SWidget> FooterWidget = ConstructFooter();
151 Если (FooterWidget.IsValid())
153   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0f, 0.0f) [ FooterWidget.ToSharedRef() ]
```

<a id="sym-974980"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 165 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings()
```

AST · строки 165–202

```
167 Объявляет — TSharedRef<SHorizontalBox> TopLine = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ConstructBudgetSettings() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 3.0f, 4.0f, 3.0f)) .IsChecked_Lambda([this]() { return bAreTimeMarkerSettingsVisible ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { bAreTimeMarkerSettingsVisible = (InCheckBoxState == ECheckBoxState::Checked); }) .Content() [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.TimeMarkerSettings")) ] .ToolTipText(LOCTEXT("TimeMarkerSettingsVisibilityToolTip", "Toggle visibility for the advanced Time Marker settings.")) ];
201 Возвращает TopLine
```

<a id="sym-974981"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings::__anon66f095de0202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 186 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings::__anon66f095de0202()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает bAreTimeMarkerSettingsVisible ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-974982"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings::__anon66f095de0302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 190 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings::__anon66f095de0302(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Записывает в bAreTimeMarkerSettingsVisible значение (InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-974983"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTagSetAndViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 207 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTagSetAndViewPreset()
```

AST · строки 207–227

```
209 Вызывает UpdateAvailableTagSets()
211 Объявляет — TSharedPtr<SHorizontalBox> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ TagSetsSegmentedControl.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0);
224 Вызывает ConstructViewPreset(Widget)
226 Возвращает Widget
```

<a id="sym-974984"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 231 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets()
```

AST · строки 231–319

```
233 Объявляет — TSharedPtr<SHorizontalBox> ParentBox;
234 Если (TagSetsSegmentedControl.IsValid())
236   Записывает в ParentBox значение StaticCastSharedPtr<SHorizontalBox>(TagSetsSegmentedControl->GetParentWidget())
239 Записывает в TagSetsSegmentedControl значение SNew(SSegmentedControl<FMemoryTagSetId>) .SupportsMultiSelection(false) .OnValueChanged_Lambda([this](FMemoryTagSetId InValue) { TagSetFilter = InValue; OnNodeFilteringChanged(); bShouldUpdateStats = true; bShouldUpdateBudgets = true; }) .Value_Lambda([this] { return TagSetFilter; })
253 Перебор — for (TSharedPtr<FMemoryTagSetId> TagSetPtr : AvailableTagSets)
255   Объявляет — FMemoryTagSetId TagSet = *TagSetPtr;
257   Объявляет — const FSlateBrush* TagSetIcon = nullptr;
258   Объявляет — FText TagSetName;
259   Если (TagSet == SystemsTagSet)
261     Записывает в TagSetIcon значение FInsightsStyle::GetBrush("Icons.TagSet.Systems")
262     Записывает в TagSetName значение FText::FromString("Systems")
264   Иначе
264     Если (TagSet == AssetsTagSet)
266       Записывает в TagSetIcon значение FInsightsStyle::GetBrush("Icons.TagSet.Assets")
267       Записывает в TagSetName значение FText::FromString("Assets")
269     Иначе
269       Если (TagSet == AssetClassesTagSet)
271         Записывает в TagSetIcon значение FInsightsStyle::GetBrush("Icons.TagSet.AssetClasses")
272         Записывает в TagSetName значение FText::FromString("AssetClasses")
274       Иначе
276         Записывает в TagSetName значение FText::FromString("Unknown")
277         Записывает в TagSetIcon значение FInsightsStyle::GetBrush("Icons.TagSet.Systems")
280   Объявляет — FText TagSetToolTip;
281   Объявляет — const FText TagSetToolTipFmt = LOCTEXT("TagSetToolTipFmt", "'{0}' Tag Set\n\nThe tree view shows memory tags from the selected tag set.\n\nNote:\n\tTrace data is emitted by the Low-Level Memory Tracker system (LLM).\n\tSee documentation \n\tabout \"-llm -llmtagsets=assets,assetclasses\" command line parameters.");
282   Записывает в TagSetToolTip значение FText::Format(TagSetToolTipFmt, TagSetName)
284   Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(TagSetIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TagSetName) ];
310   Вызывает TagSetsSegmentedControl->AddSlot(TagSet) .ToolTip(TagSetToolTip) .AttachWidget(Widget)
315 Если (ParentBox.IsValid())
317   Вызывает ParentBox->GetSlot(0).AttachWidget(TagSetsSegmentedControl.ToSharedRef())
```

<a id="sym-974985"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets::__anon66f095de0402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 242 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets::__anon66f095de0402(FMemoryTagSetId InValue)
```

Лямбда AST · строки 242–247

```
241 Захват лямбды — [this]
243 Записывает в TagSetFilter значение InValue
244 Вызывает OnNodeFilteringChanged()
245 Записывает в bShouldUpdateStats значение true
246 Записывает в bShouldUpdateBudgets значение true
```

<a id="sym-974986"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets::__anon66f095de0502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 249 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets::__anon66f095de0502
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [this]
250 Возвращает TagSetFilter
```

<a id="sym-974987"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFilterToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 324 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFilterToolbar()
```

AST · строки 324–378

```
326 Объявляет — TSharedRef<SHorizontalBox> FilterLine = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ConstructSearchBox() ] + SHorizontalBox::Slot() .AutoWidth() .MinSize(10.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SMemTagTreeView::MakeTrackersMenu) .ToolTipText(LOCTEXT("TrackersMenuToolTip", "Filter the list of memory tags by LLM tracker.")) .ContentPadding(FMargin(0.0f, 1.0f)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.Filter.ToolBar")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("TrackersMenuText", "Trackers")) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ConstructFilterConfiguratorButton() ];
377 Возвращает FilterLine
```

<a id="sym-974988"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 384 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructToolbar()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 384–387

```
386 Возвращает nullptr
```

<a id="sym-974989"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 393 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkers()
```

AST · строки 393–424

```
395 Объявляет — TSharedPtr<SWidget> WidgetA = ConstructTimeMarkerA();
396 Объявляет — TSharedPtr<SWidget> WidgetB = ConstructTimeMarkerB();
398 Если (!WidgetA.IsValid() && !WidgetB.IsValid())
400   Возвращает nullptr
403 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
405 Если (WidgetA.IsValid())
407   Операция — VerticalBox->AddSlot() .AutoHeight() [ WidgetA.ToSharedRef() ]
414 Если (WidgetB.IsValid())
416   Операция — VerticalBox->AddSlot() .AutoHeight() [ WidgetB.ToSharedRef() ]
423 Возвращает VerticalBox
```

<a id="sym-974990"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 430 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA()
```

AST · строки 430–462

```
432 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
433 Если (!ProfilerWindow.IsValid() || ProfilerWindow->GetNumCustomTimeMarkers() < 2)
435   Возвращает nullptr
438 Операция — using FTimeMarker = TimingProfiler::FTimeMarker;
439 Объявляет — TSharedRef<FTimeMarker> TimeMarkerA = ProfilerWindow->GetCustomTimeMarker(0);
441 Возвращает SNew(TimingProfiler::STimeMarkerEditBlock, TimeMarkerA) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .OnGetTimingView_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) -> TSharedPtr<TimingProfiler::STimingView> { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { return ProfilerWindow->GetTimingView(); } return nullptr; }) .OnTimeMarkerChanged_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker); } })
```

<a id="sym-974991"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA::__anon66f095de0602

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 445 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA::__anon66f095de0602(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 445–452

```
444 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
446 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
447 Если (ProfilerWindow.IsValid())
449   Возвращает ProfilerWindow->GetTimingView()
451 Возвращает nullptr
```

<a id="sym-974992"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA::__anon66f095de0702

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 455 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA::__anon66f095de0702(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 455–461

```
454 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
456 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
457 Если (ProfilerWindow.IsValid())
459   Вызывает ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker)
```

<a id="sym-974993"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 468 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB()
```

AST · строки 468–502

```
470 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
471 Если (!ProfilerWindow.IsValid() || ProfilerWindow->GetNumCustomTimeMarkers() < 2)
473   Возвращает nullptr
476 Операция — using FTimeMarker = TimingProfiler::FTimeMarker;
477 Объявляет — TSharedRef<FTimeMarker> TimeMarkerA = ProfilerWindow->GetCustomTimeMarker(0);
478 Объявляет — TSharedRef<FTimeMarker> TimeMarkerB = ProfilerWindow->GetCustomTimeMarker(1);
480 Возвращает SNew(TimingProfiler::STimeMarkerEditBlock, TimeMarkerB) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .PreviousTimeMarker(TimeMarkerA) .OnGetTimingView_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) -> TSharedPtr<TimingProfiler::STimingView> { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { return ProfilerWindow->GetTimingView(); } return nullptr; }) .OnTimeMarkerChanged_Lambda( [ProfilerWindowWeak = ProfilerWindowWeakPtr](TSharedRef<FTimeMarker> TimeMarker) { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin(); if (ProfilerWindow.IsValid()) { ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker); } })
```

<a id="sym-974994"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB::__anon66f095de0802

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 485 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB::__anon66f095de0802(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 485–492

```
484 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
486 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
487 Если (ProfilerWindow.IsValid())
489   Возвращает ProfilerWindow->GetTimingView()
491 Возвращает nullptr
```

<a id="sym-974995"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB::__anon66f095de0902

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 495 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB::__anon66f095de0902(TSharedRef<FTimeMarker> TimeMarker)
```

Лямбда AST · строки 495–501

```
494 Захват лямбды — [ProfilerWindowWeak = ProfilerWindowWeakPtr]
496 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = ProfilerWindowWeak.Pin();
497 Если (ProfilerWindow.IsValid())
499   Вызывает ProfilerWindow->OnTimeMarkerChanged(Timing::ETimeChangedFlags::None, TimeMarker)
```

<a id="sym-974996"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::MakeTrackersMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 507 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::MakeTrackersMenu()
```

AST · строки 507–517

```
509 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
510 Вызывает MenuBuilder.SetSearchable(false)
512 Вызывает MenuBuilder.BeginSection("Trackers"/*, LOCTEXT("ContextMenu_Section_Trackers", "Trackers")*/)
513 Вызывает CreateTrackersMenuSection(MenuBuilder)
514 Вызывает MenuBuilder.EndSection()
516 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-974997"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateTrackersMenuSection

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 521 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateTrackersMenuSection(FMenuBuilder & MenuBuilder)
```

AST · строки 521–544

```
523 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
524 Если (ProfilerWindow.IsValid())
526   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
527   Объявляет — const TArray<TSharedPtr<FMemoryTracker>>& Trackers = SharedState.GetTrackers();
528   Перебор — for (const TSharedPtr<FMemoryTracker>& Tracker : Trackers)
530     Объявляет — const FMemoryTrackerId TrackerId = Tracker->GetId();
531     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Tracker->GetName()), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemTagTreeView::ToggleTracker, TrackerId), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMemTagTreeView::IsTrackerChecked, TrackerId)), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-974998"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ToggleTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 548 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ToggleTracker(FMemoryTrackerId InTrackerId)
```

AST · строки 548–552

```
550 Обновляет TrackersFilter операцией ^= с FMemoryTracker::AsFlag(InTrackerId)
551 Вызывает OnNodeFilteringChanged()
```

<a id="sym-974999"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsTrackerChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 556 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsTrackerChecked(FMemoryTrackerId InTrackerId) const
```

AST · строки 556–559

```
558 Возвращает (TrackersFilter & FMemoryTracker::AsFlag(InTrackerId)) != 0
```

<a id="sym-975000"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 563 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnSelectionChanged(TSharedPtr<FMemoryTagSetId> NewTagSet,ESelectInfo::Type SelectInfo)
```

AST · строки 563–572

```
565 Если (NewTagSet.IsValid())
567   Записывает в TagSetFilter значение *NewTagSet
568   Вызывает OnNodeFilteringChanged()
569   Записывает в bShouldUpdateStats значение true
570   Записывает в bShouldUpdateBudgets значение true
```


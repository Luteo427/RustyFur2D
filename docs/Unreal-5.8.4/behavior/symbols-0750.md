# Записи 749001–750000

[По модулям](README.md) · [Предыдущий том](symbols-0749.md) · [Следующий том](symbols-0751.md)

<a id="sym-749001"></a>

## SStateTreeViewRow::GetStateWarnings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1734 · function

```
bool SStateTreeViewRow::GetStateWarnings(FText * OutText) const
```

AST · строки 1734–1775

```
1736 Объявляет — bool bHasWarnings = false;
1738 Объявляет — const UStateTreeState* State = WeakState.Get();
1739 Если (!State)
1741   Возвращает bHasWarnings
1745 Если ((State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset) && State->Children.Num() > 0)
1749   Если (OutText)
1751     Записывает в *OutText значение LOCTEXT("LinkedStateChildWarning", "Linked State cannot have child states, because the state selection will enter to the linked state on activation.")
1753   Записывает в bHasWarnings значение true
1757 Если (State->Considerations.Num() != 0)
1759   Если (!State->Parent || (State->Parent->SelectionBehavior != EStateTreeStateSelectionBehavior::TrySelectChildrenWithHighestUtility && State->Parent->SelectionBehavior != EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandomWeightedByUtility))
1763     Если (OutText)
1765       Записывает в *OutText значение LOCTEXT("ChildStateUtilityConsiderationWarning", "State has Utility Considerations but they don't have effect." "The Utility Considerations are used only when parent State's Selection Behavior is:" "\"Try Select Children with Highest Utility\" or \"Try Select Children At Random Weighted By Utility.")
1770     Записывает в bHasWarnings значение true
1774 Возвращает bHasWarnings
```

<a id="sym-749002"></a>

## SStateTreeViewRow::GetLinkedStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1777 · function

```
FText SStateTreeViewRow::GetLinkedStateDesc() const
```

AST · строки 1777–1795

```
1779 Объявляет — const UStateTreeState* State = WeakState.Get();
1780 Если (!State)
1782   Возвращает FText::GetEmpty()
1785 Если (State->Type == EStateTreeStateType::Linked)
1787   Возвращает FText::FromName(State->LinkedSubtree.Name)
1789 Иначе
1789   Если (State->Type == EStateTreeStateType::LinkedAsset)
1791     Возвращает FText::FromString(GetNameSafe(State->LinkedAsset.Get()))
1794 Возвращает FText::GetEmpty()
```

<a id="sym-749003"></a>

## SStateTreeViewRow::GetWarningsVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1797 · function

```
EVisibility SStateTreeViewRow::GetWarningsVisibility() const
```

AST · строки 1797–1800

```
1799 Возвращает GetStateWarnings(nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-749004"></a>

## SStateTreeViewRow::GetWarningsTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1802 · function

```
FText SStateTreeViewRow::GetWarningsTooltipText() const
```

AST · строки 1802–1807

```
1804 Объявляет — FText Warnings = FText::GetEmpty();
1805 Вызывает GetStateWarnings(&Warnings)
1806 Возвращает Warnings
```

<a id="sym-749005"></a>

## SStateTreeViewRow::HasParentTransitionForTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1809 · function

```
bool SStateTreeViewRow::HasParentTransitionForTrigger(const UStateTreeState & State,const EStateTreeTransitionTrigger Trigger) const
```

AST · строки 1809–1820

```
1811 Объявляет — EStateTreeTransitionTrigger CombinedTrigger = EStateTreeTransitionTrigger::None;
1812 Цикл — for (const UStateTreeState* ParentState = State.Parent; ParentState != nullptr; ParentState = ParentState->Parent)
1814   Перебор — for (const FStateTreeTransition& Transition : ParentState->Transitions)
1816     Обновляет CombinedTrigger операцией |= с Transition.Trigger
1819 Возвращает EnumHasAllFlags(CombinedTrigger, Trigger)
```

<a id="sym-749006"></a>

## SStateTreeViewRow::GetLinkTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1822 · function

```
FText SStateTreeViewRow::GetLinkTooltip(const FStateTreeStateLink & Link,const FGuid NodeID) const
```

AST · строки 1822–1855

```
1824 Если (const UStateTreeState* State = WeakState.Get())
1826   Объявляет — const int32 TaskIndex = State->Tasks.IndexOfByPredicate([&NodeID](const FStateTreeEditorNode& Node) { return Node.ID == NodeID; });
1830   Если (TaskIndex != INDEX_NONE)
1832     Возвращает FText::Format(LOCTEXT("TaskTransitionDesc", "Task {0} transitions to {1}"), FText::FromName(State->Tasks[TaskIndex].GetName()), UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Link, EStateTreeNodeFormatting::Text, /*bShowStatePath*/true))
1837   Если (State->SingleTask.ID == NodeID)
1839     Возвращает FText::Format(LOCTEXT("TaskTransitionDesc", "Task {0} transitions to {1}"), FText::FromName(State->SingleTask.GetName()), UE::StateTree::Editor::GetStateLinkDesc(WeakEditorData.Get(), Link, EStateTreeNodeFormatting::Text, /*bShowStatePath*/true))
1844   Объявляет — const int32 TransitionIndex = State->Transitions.IndexOfByPredicate([&NodeID](const FStateTreeTransition& Transition) { return Transition.ID == NodeID; });
1848   Если (TransitionIndex != INDEX_NONE)
1850     Возвращает UE::StateTree::Editor::GetTransitionDesc(WeakEditorData.Get(), State->Transitions[TransitionIndex], EStateTreeNodeFormatting::Text, /*bShowStatePath*/true)
1854 Возвращает FText::GetEmpty()
```

<a id="sym-749007"></a>

## SStateTreeViewRow::GetLinkTooltip::__anonbb425b681502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1827 · function

```
SStateTreeViewRow::GetLinkTooltip::__anonbb425b681502(const FStateTreeEditorNode& Node)
```

Лямбда AST · строки 1827–1829

```
1826 Захват лямбды — [&NodeID]
1828 Возвращает Node.ID == NodeID
```

<a id="sym-749008"></a>

## SStateTreeViewRow::GetLinkTooltip::__anonbb425b681602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1845 · function

```
SStateTreeViewRow::GetLinkTooltip::__anonbb425b681602(const FStateTreeTransition& Transition)
```

Лямбда AST · строки 1845–1847

```
1844 Захват лямбды — [&NodeID]
1846 Возвращает Transition.ID == NodeID
```

<a id="sym-749009"></a>

## SStateTreeViewRow::IsLeafState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1857 · function

```
bool SStateTreeViewRow::IsLeafState() const
```

AST · строки 1857–1866

```
1859 Объявляет — const UStateTreeState* State = WeakState.Get();
1860 Возвращает State && State->Children.Num() == 0 && !IsRootState() && (State->Type == EStateTreeStateType::State || State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset)
```

<a id="sym-749010"></a>

## SStateTreeViewRow::GetTransitionsDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1868 · function

```
FText SStateTreeViewRow::GetTransitionsDesc(const EStateTreeTransitionTrigger Trigger,const FTransitionDescFilterOptions FilterOptions) const
```

AST · строки 1868–1953

```
1870 Объявляет — const UStateTreeState* State = WeakState.Get();
1871 Объявляет — const UStateTreeEditorData* EditorData = WeakEditorData.Get();
1872 Если (!State || !EditorData)
1874   Возвращает FText::GetEmpty()
1877 Объявляет — TArray<FText> DescItems;
1879 Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
1882   Если ((FilterOptions.Enabled == ETransitionDescRequirement::RequiredTrue && Transition.bTransitionEnabled == false) || (FilterOptions.Enabled == ETransitionDescRequirement::RequiredFalse && Transition.bTransitionEnabled))
1885     Переходит к следующей итерации — continue;
1888   Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
1890     Объявляет — const bool bHasBreakpoint = EditorData->HasBreakpoint(Transition.ID, EStateTreeBreakpointType::OnTransition);
1891     Если ((FilterOptions.WithBreakpoint == ETransitionDescRequirement::RequiredTrue && bHasBreakpoint == false) || (FilterOptions.WithBreakpoint == ETransitionDescRequirement::RequiredFalse && bHasBreakpoint))
1894       Переходит к следующей итерации — continue;
1898   Объявляет — const bool bMatch = FilterOptions.bUseMask ? EnumHasAnyFlags(Transition.Trigger, Trigger) : Transition.Trigger == Trigger;
1899   Если (bMatch)
1901     Вызывает DescItems.Add(UE::StateTree::Editor::GetStateLinkDesc(EditorData, Transition.State, EStateTreeNodeFormatting::RichText))
1906 Если (EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent| EStateTreeTransitionTrigger::OnDelegate))
1908   Объявляет — auto AddLinksFromStruct = [EditorData, &DescItems](FStateTreeDataView Struct) { if (!Struct.IsValid()) { return; } for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It) { const UScriptStruct* StructType = It.Key()->Struct; if (StructType == TBaseStructure<FStateTreeStateLink>::Get()) { const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value()); if (Link.LinkType != EStateTreeTransitionType::None) { DescItems.Add(UE::StateTree::Editor::GetStateLinkDesc(EditorData, Link, EStateTreeNodeFormatting::RichText)); } } } };
1928   Перебор — for (const FStateTreeEditorNode& Task : State->Tasks)
1930     Вызывает AddLinksFromStruct(FStateTreeDataView(Task.GetNode().GetScriptStruct(), const_cast<uint8*>(Task.GetNode().GetMemory())))
1931     Вызывает AddLinksFromStruct(Task.GetInstance())
1934   Вызывает AddLinksFromStruct(FStateTreeDataView(State->SingleTask.GetNode().GetScriptStruct(), const_cast<uint8*>(State->SingleTask.GetNode().GetMemory())))
1935   Вызывает AddLinksFromStruct(State->SingleTask.GetInstance())
1938 Если (IsLeafState() && DescItems.Num() == 0 && EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
1942   Если (HasParentTransitionForTrigger(*State, Trigger))
1944     Вызывает DescItems.Add(LOCTEXT("TransitionActionHandleInParentRich", "<i>Parent</>"))
1946   Иначе
1948     Вызывает DescItems.Add(LOCTEXT("TransitionActionRootRich", "<i>Root</>"))
1952 Возвращает FText::Join(FText::FromString(TEXT(", ")), DescItems)
```

<a id="sym-749011"></a>

## SStateTreeViewRow::GetTransitionsDesc::__anonbb425b681702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1909 · function

```
SStateTreeViewRow::GetTransitionsDesc::__anonbb425b681702(FStateTreeDataView Struct)
```

Лямбда AST · строки 1909–1926

```
1908 Захват лямбды — [EditorData, &DescItems]
1910 Если (!Struct.IsValid())
1912   Завершает вызов без значения
1914 Цикл — for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It)
1916   Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
1917   Если (StructType == TBaseStructure<FStateTreeStateLink>::Get())
1919     Объявляет — const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value());
1920     Если (Link.LinkType != EStateTreeTransitionType::None)
1922       Вызывает DescItems.Add(UE::StateTree::Editor::GetStateLinkDesc(EditorData, Link, EStateTreeNodeFormatting::RichText))
```

<a id="sym-749012"></a>

## SStateTreeViewRow::GetTransitionsIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 1955 · function

```
const FSlateBrush * SStateTreeViewRow::GetTransitionsIcon(const EStateTreeTransitionTrigger Trigger) const
```

AST · строки 1955–2059

```
1957 Объявляет — const UStateTreeState* State = WeakState.Get();
1958 Если (!State)
1960   Возвращает nullptr
1963 Если (EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent| EStateTreeTransitionTrigger::OnDelegate))
1965   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Goto")
1968 Операция — enum EIconType { IconNone = 0, IconGoto = 1 << 0, IconNext = 1 << 1, IconParent = 1 << 2, }
1975 Объявляет — uint8 IconType = IconNone;
1977 Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
1999   Объявляет — const bool bMatch = /*FilterOptions.bUseMask ? EnumHasAnyFlags(Transition.Trigger, Trigger) :*/ Transition.Trigger == Trigger;
2000   Если (bMatch)
2002     Выбор ветви — switch (Transition.State.LinkType)
2004       Ветка EStateTreeTransitionType::None
2005         Обновляет IconType операцией |= с IconGoto
2006         Выходит из ближайшего цикла или switch — break;
2007       Ветка EStateTreeTransitionType::Succeeded
2008         Обновляет IconType операцией |= с IconGoto
2009         Выходит из ближайшего цикла или switch — break;
2010       Ветка EStateTreeTransitionType::Failed
2011         Обновляет IconType операцией |= с IconGoto
2012         Выходит из ближайшего цикла или switch — break;
2013       Ветка EStateTreeTransitionType::NextState
2014       Ветка EStateTreeTransitionType::NextSelectableState
2015         Обновляет IconType операцией |= с IconNext
2016         Выходит из ближайшего цикла или switch — break;
2017       Ветка EStateTreeTransitionType::Parent
2018       Ветка EStateTreeTransitionType::NextParent
2019       Ветка EStateTreeTransitionType::NextSelectableParent
2020         Обновляет IconType операцией |= с IconParent
2021         Выходит из ближайшего цикла или switch — break;
2022       Ветка EStateTreeTransitionType::GotoState
2023         Обновляет IconType операцией |= с IconGoto
2024         Выходит из ближайшего цикла или switch — break;
2025       Ветка default
2026         Вызывает ensureMsgf(false, TEXT("Unhandled transition type."))
2027         Выходит из ближайшего цикла или switch — break;
2032 Если (FMath::CountBits64(static_cast<uint64>(IconType)) > 1)
2035   Записывает в IconType значение IconGoto
2038 Если (IsLeafState() && IconType == IconNone && EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
2043   Записывает в IconType значение IconParent
2046 Выбор ветви — switch (IconType)
2048   Ветка IconGoto
2049     Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Goto")
2050   Ветка IconNext
2051     Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Next")
2052   Ветка IconParent
2053     Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
2054   Ветка default
2055     Выходит из ближайшего цикла или switch — break;
2058 Возвращает nullptr
```

<a id="sym-749013"></a>

## SStateTreeViewRow::GetTransitionsVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2061 · function

```
EVisibility SStateTreeViewRow::GetTransitionsVisibility(const EStateTreeTransitionTrigger Trigger) const
```

AST · строки 2061–2160

```
2063 Объявляет — const UStateTreeState* State = WeakState.Get();
2064 Если (!State)
2066   Возвращает EVisibility::Collapsed
2070 Если (EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
2072   Объявляет — EStateTreeTransitionTrigger HandledTriggers = EStateTreeTransitionTrigger::None;
2073   Объявляет — bool bExactMatch = false;
2075   Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
2078     Если (Transition.bTransitionEnabled == false)
2080       Переходит к следующей итерации — continue;
2083     Обновляет HandledTriggers операцией |= с Transition.Trigger
2084     Обновляет bExactMatch операцией |= с (Transition.Trigger == Trigger)
2086     Если (bExactMatch)
2088       Выходит из ближайшего цикла или switch — break;
2093   Если (!bExactMatch && IsLeafState())
2096     Объявляет — const EStateTreeTransitionTrigger MissingTriggers = HandledTriggers ^ EStateTreeTransitionTrigger::OnStateCompleted;
2097     Возвращает MissingTriggers == Trigger ? EVisibility::Visible : EVisibility::Collapsed
2100   Возвращает bExactMatch ? EVisibility::Visible : EVisibility::Collapsed
2104 Если (EnumHasAnyFlags(Trigger, EStateTreeTransitionTrigger::OnTick | EStateTreeTransitionTrigger::OnEvent| EStateTreeTransitionTrigger::OnDelegate))
2106   Объявляет — auto HasAnyLinksInStruct = [](FStateTreeDataView Struct) -> bool { if (!Struct.IsValid()) { return false; } for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It) { const UScriptStruct* StructType = It.Key()->Struct; if (StructType == TBaseStructure<FStateTreeStateLink>::Get()) { const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value()); if (Link.LinkType != EStateTreeTransitionType::None) { return true; } } } return false; };
2127   Перебор — for (const FStateTreeEditorNode& Task : State->Tasks)
2129     Если (HasAnyLinksInStruct(Task.GetNode()) || HasAnyLinksInStruct(Task.GetInstance()) || HasAnyLinksInStruct(Task.GetExecutionRuntimeData()))
2133       Возвращает EVisibility::Visible
2137   Если (HasAnyLinksInStruct(State->SingleTask.GetNode()) || HasAnyLinksInStruct(State->SingleTask.GetInstance()) || HasAnyLinksInStruct(State->SingleTask.GetExecutionRuntimeData()))
2141     Возвращает EVisibility::Visible
2146 Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
2149   Если (Transition.bTransitionEnabled == false)
2151     Переходит к следующей итерации — continue;
2154   Если (EnumHasAnyFlags(Trigger, Transition.Trigger))
2156     Возвращает EVisibility::Visible
2159 Возвращает EVisibility::Collapsed
```

<a id="sym-749014"></a>

## SStateTreeViewRow::GetTransitionsVisibility::__anonbb425b681802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2107 · function

```
bool SStateTreeViewRow::GetTransitionsVisibility::__anonbb425b681802(FStateTreeDataView Struct)
```

Лямбда AST · строки 2107–2125

```
2106 Захват лямбды — []
2108 Если (!Struct.IsValid())
2110   Возвращает false
2112 Цикл — for (TPropertyValueIterator<FStructProperty> It(Struct.GetStruct(), Struct.GetMemory()); It; ++It)
2114   Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
2115   Если (StructType == TBaseStructure<FStateTreeStateLink>::Get())
2117     Объявляет — const FStateTreeStateLink& Link = *static_cast<const FStateTreeStateLink*>(It.Value());
2118     Если (Link.LinkType != EStateTreeTransitionType::None)
2120       Возвращает true
2124 Возвращает false
```

<a id="sym-749015"></a>

## SStateTreeViewRow::GetTransitionsBreakpointVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2162 · function

```
EVisibility SStateTreeViewRow::GetTransitionsBreakpointVisibility(const EStateTreeTransitionTrigger Trigger) const
```

AST · строки 2162–2184

```
2164 Если (const UStateTreeState* State = WeakState.Get())
2166   Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
2167     Если (const UStateTreeEditorData* EditorData = WeakEditorData.Get())
2169       Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
2171         Если (Transition.bTransitionEnabled && EnumHasAnyFlags(Trigger, Transition.Trigger))
2173           Если (EditorData->HasBreakpoint(Transition.ID, EStateTreeBreakpointType::OnTransition))
2175             Возвращает GetTransitionsVisibility(Trigger)
2183 Возвращает EVisibility::Collapsed
```

<a id="sym-749016"></a>

## SStateTreeViewRow::GetStateDescriptionVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2186 · function

```
EVisibility SStateTreeViewRow::GetStateDescriptionVisibility() const
```

AST · строки 2186–2193

```
2188 Если (const UStateTreeState* State = WeakState.Get())
2190   Возвращает State->Description.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
2192 Возвращает EVisibility::Collapsed
```

<a id="sym-749017"></a>

## SStateTreeViewRow::GetStateDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2195 · function

```
FText SStateTreeViewRow::GetStateDescription() const
```

AST · строки 2195–2202

```
2197 Если (const UStateTreeState* State = WeakState.Get())
2199   Возвращает FText::FromString(State->Description)
2201 Возвращает FText::GetEmpty()
```

<a id="sym-749018"></a>

## SStateTreeViewRow::GetTransitionDashVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2204 · function

```
EVisibility SStateTreeViewRow::GetTransitionDashVisibility() const
```

AST · строки 2204–2211

```
2206 Если (const UStateTreeState* State = WeakState.Get())
2208   Возвращает State->Transitions.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
2210 Возвращает EVisibility::Collapsed
```

<a id="sym-749019"></a>

## SStateTreeViewRow::IsRootState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2213 · function

```
bool SStateTreeViewRow::IsRootState() const
```

AST · строки 2213–2218

```
2216 Объявляет — const UStateTreeState* State = WeakState.Get();
2217 Возвращает State ? State->Parent == nullptr : false
```

<a id="sym-749020"></a>

## SStateTreeViewRow::IsStateSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2220 · function

```
bool SStateTreeViewRow::IsStateSelected() const
```

AST · строки 2220–2230

```
2222 Если (const UStateTreeState* State = WeakState.Get())
2224   Если (StateTreeViewModel)
2226     Возвращает StateTreeViewModel->IsSelected(State)
2229 Возвращает false
```

<a id="sym-749021"></a>

## SStateTreeViewRow::HandleVerifyNodeLabelTextChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2232 · function

```
bool SStateTreeViewRow::HandleVerifyNodeLabelTextChanged(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 2232–2249

```
2234 Если (StateTreeViewModel)
2236   Если (const UStateTreeState* State = WeakState.Get())
2238     Объявляет — const FString NewName = FText::TrimPrecedingAndTrailing(InText).ToString();
2239     Если (NewName.Len() >= NAME_SIZE)
2241       Записывает в OutErrorMessage значение LOCTEXT("VerifyNodeLabelFailed_MaxLength", "Max length exceeded")
2242       Возвращает false
2244     Возвращает NewName.Len() > 0
2247 Записывает в OutErrorMessage значение LOCTEXT("VerifyNodeLabelFailed", "Invalid State Tree")
2248 Возвращает false
```

<a id="sym-749022"></a>

## SStateTreeViewRow::HandleNodeLabelTextCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2251 · function

```
void SStateTreeViewRow::HandleNodeLabelTextCommitted(const FText & NewLabel,ETextCommit::Type CommitType) const
```

AST · строки 2251–2264

```
2253 Если (StateTreeViewModel)
2255   Если (UStateTreeState* State = WeakState.Get())
2257     Объявляет — const FString NewName = FText::TrimPrecedingAndTrailing(NewLabel).ToString();
2258     Если (NewName.Len() > 0 && NewName.Len() < NAME_SIZE)
2260       Вызывает StateTreeViewModel->RenameState(State, FName(NewName))
```

<a id="sym-749023"></a>

## SStateTreeViewRow::HandleDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2266 · function

```
FReply SStateTreeViewRow::HandleDragDetected(const FGeometry &,const FPointerEvent &) const
```

AST · строки 2266–2269

```
2268 Возвращает FReply::Handled().BeginDragDrop(FStateTreeSelectedDragDrop::New(StateTreeViewModel))
```

<a id="sym-749024"></a>

## SStateTreeViewRow::HandleDragLeave

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2271 · function

```
void SStateTreeViewRow::HandleDragLeave(const FDragDropEvent & DragDropEvent) const
```

AST · строки 2271–2278

```
2273 Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
2274 Если (DragDropOperation.IsValid())
2276   Вызывает DragDropOperation->SetCanDrop(false)
```

<a id="sym-749025"></a>

## SStateTreeViewRow::HandleCanAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2280 · function

```
TOptional<EItemDropZone> SStateTreeViewRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TWeakObjectPtr<UStateTreeState> TargetState) const
```

AST · строки 2280–2310

```
2282 Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
2283 Если (DragDropOperation.IsValid())
2285   Вызывает DragDropOperation->SetCanDrop(true)
2287   Если (DragDropOperation->IsDraggingNode())
2289     Объявляет — const bool bIsSameState = DragDropOperation->OriginState == TargetState;
2290     Вызывает DragDropOperation->SetCanDrop(!bIsSameState)
2291     Если (bIsSameState || DropZone != EItemDropZone::OntoItem)
2293       Возвращает TOptional<EItemDropZone>()
2296     Возвращает DropZone
2300   Если (StateTreeViewModel && StateTreeViewModel->IsChildOfSelection(TargetState.Get()))
2302     Вызывает DragDropOperation->SetCanDrop(false)
2303     Возвращает TOptional<EItemDropZone>()
2306   Возвращает DropZone
2309 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-749026"></a>

## SStateTreeViewRow::HandleAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2312 · function

```
FReply SStateTreeViewRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TWeakObjectPtr<UStateTreeState> TargetState) const
```

AST · строки 2312–2352

```
2314 Объявляет — const TSharedPtr<FStateTreeSelectedDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FStateTreeSelectedDragDrop>();
2315 Если (DragDropOperation.IsValid())
2317   Если (StateTreeViewModel)
2319     Если (DragDropOperation->IsDraggingNode())
2321       Если (DragDropOperation->bIsControlKeyDown)
2323         Вызывает StateTreeViewModel->CopyNode(DragDropOperation->OriginState.Get(), DragDropOperation->NodeID)
2324         Вызывает StateTreeViewModel->PasteNodesToStates(MakeConstArrayView({TargetState.Get()}))
2326       Иначе
2328         Вызывает StateTreeViewModel->MoveNode(DragDropOperation->OriginState, TargetState, DragDropOperation->NodeID)
2331     Иначе
2333       Если (DropZone == EItemDropZone::AboveItem)
2335         Вызывает StateTreeViewModel->MoveSelectedStatesBefore(TargetState.Get())
2337       Иначе
2337         Если (DropZone == EItemDropZone::BelowItem)
2339           Вызывает StateTreeViewModel->MoveSelectedStatesAfter(TargetState.Get())
2341         Иначе
2343           Вызывает StateTreeViewModel->MoveSelectedStatesInto(TargetState.Get())
2347     Возвращает FReply::Handled()
2351 Возвращает FReply::Unhandled()
```

<a id="sym-749027"></a>

## SStateTreeViewRow::HandleAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2354 · function

```
void SStateTreeViewRow::HandleAssetChanged()
```

AST · строки 2354–2358

```
2356 Вызывает MakeFlagsWidget()
2357 Вызывает MakeTransitionsWidget()
```

<a id="sym-749028"></a>

## SStateTreeViewRow::HandleStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.cpp, строка 2360 · function

```
void SStateTreeViewRow::HandleStatesChanged(const TSet<UStateTreeState * > & ChangedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2360–2373

```
2362 Если (const UStateTreeState* OwnerState = WeakState.Get())
2364   Если (ChangedStates.Contains(OwnerState))
2366     Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeStateLink, LinkType))
2369       Вызывает MakeTransitionsWidget()
```

<a id="sym-749029"></a>

## SStateTreeViewRow::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 26 · function

```
SStateTreeViewRow::SLATE_BEGIN_ARGS(SStateTreeViewRow)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-749030"></a>

## SStateTreeViewRow::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 29 · prototype

```
SStateTreeViewRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-749031"></a>

## SStateTreeViewRow::~SStateTreeViewRow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 32 · prototype

```
SStateTreeViewRow::~SStateTreeViewRow()
```

[Разбор связанной реализации](symbols-0749.md#sym-748947)

<a id="sym-749032"></a>

## SStateTreeViewRow::RequestRename

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 34 · prototype

```
void SStateTreeViewRow::RequestRename() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748972)

<a id="sym-749033"></a>

## SStateTreeViewRow::FTransitionDescFilterOptions::FTransitionDescFilterOptions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 51 · function

```
SStateTreeViewRow::FTransitionDescFilterOptions::FTransitionDescFilterOptions()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-749034"></a>

## SStateTreeViewRow::MakeTasksWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 57 · prototype

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTasksWidget(const TSharedPtr<SScrollBox> & ViewBox)
```

[Разбор связанной реализации](symbols-0749.md#sym-748948)

<a id="sym-749035"></a>

## SStateTreeViewRow::MakeConditionsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 58 · prototype

```
TSharedRef<SWidget> SStateTreeViewRow::MakeConditionsWidget(const TSharedPtr<SScrollBox> & ViewBox)
```

[Разбор связанной реализации](symbols-0749.md#sym-748953)

<a id="sym-749036"></a>

## SStateTreeViewRow::MakeTransitionsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 59 · prototype

```
void SStateTreeViewRow::MakeTransitionsWidget()
```

[Разбор связанной реализации](symbols-0749.md#sym-748960)

<a id="sym-749037"></a>

## SStateTreeViewRow::MakeTransitionWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 60 · prototype

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTransitionWidget(const EStateTreeTransitionTrigger Trigger,const FSlateBrush * Icon)
```

[Разбор связанной реализации](symbols-0749.md#sym-748961)

<a id="sym-749038"></a>

## SStateTreeViewRow::MakeTransitionWidgetInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 61 · prototype

```
TSharedRef<SWidget> SStateTreeViewRow::MakeTransitionWidgetInternal(const EStateTreeTransitionTrigger Trigger,const FTransitionDescFilterOptions FilterOptions={})
```

[Разбор связанной реализации](symbols-0749.md#sym-748963)

<a id="sym-749039"></a>

## SStateTreeViewRow::MakeFlagsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 62 · prototype

```
void SStateTreeViewRow::MakeFlagsWidget()
```

[Разбор связанной реализации](symbols-0749.md#sym-748971)

<a id="sym-749040"></a>

## SStateTreeViewRow::GetTitleColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 64 · prototype

```
FSlateColor SStateTreeViewRow::GetTitleColor(const float Alpha=1.0f,const float Lighten=0.0f) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748973)

<a id="sym-749041"></a>

## SStateTreeViewRow::GetActiveStateColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 65 · prototype

```
FSlateColor SStateTreeViewRow::GetActiveStateColor() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748974)

<a id="sym-749042"></a>

## SStateTreeViewRow::GetStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 66 · prototype

```
FText SStateTreeViewRow::GetStateDesc() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748977)

<a id="sym-749043"></a>

## SStateTreeViewRow::GetStateIDDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 67 · prototype

```
FText SStateTreeViewRow::GetStateIDDesc() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748978)

<a id="sym-749044"></a>

## SStateTreeViewRow::GetSubTreeMarkerColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 69 · prototype

```
FSlateColor SStateTreeViewRow::GetSubTreeMarkerColor() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748975)

<a id="sym-749045"></a>

## SStateTreeViewRow::GetSubTreeVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 70 · prototype

```
EVisibility SStateTreeViewRow::GetSubTreeVisibility() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748976)

<a id="sym-749046"></a>

## SStateTreeViewRow::GetConditionVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 72 · prototype

```
EVisibility SStateTreeViewRow::GetConditionVisibility() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748979)

<a id="sym-749047"></a>

## SStateTreeViewRow::GetStateBreakpointVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 73 · prototype

```
EVisibility SStateTreeViewRow::GetStateBreakpointVisibility() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748980)

<a id="sym-749048"></a>

## SStateTreeViewRow::GetStateBreakpointTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 74 · prototype

```
FText SStateTreeViewRow::GetStateBreakpointTooltipText() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748981)

<a id="sym-749049"></a>

## SStateTreeViewRow::GetSelectorIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 76 · prototype

```
const FSlateBrush * SStateTreeViewRow::GetSelectorIcon() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748982)

<a id="sym-749050"></a>

## SStateTreeViewRow::GetSelectorTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 77 · prototype

```
FText SStateTreeViewRow::GetSelectorTooltip() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748983)

<a id="sym-749051"></a>

## SStateTreeViewRow::GetStateTypeTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 78 · prototype

```
FText SStateTreeViewRow::GetStateTypeTooltip() const
```

[Разбор связанной реализации](symbols-0749.md#sym-748984)

<a id="sym-749052"></a>

## SStateTreeViewRow::GetTaskNodeByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 80 · prototype

```
const FStateTreeEditorNode * SStateTreeViewRow::GetTaskNodeByID(FGuid TaskID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748985)

<a id="sym-749053"></a>

## SStateTreeViewRow::GetTaskIconVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 81 · prototype

```
EVisibility SStateTreeViewRow::GetTaskIconVisibility(FGuid TaskID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748987)

<a id="sym-749054"></a>

## SStateTreeViewRow::GetTaskIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 82 · prototype

```
const FSlateBrush * SStateTreeViewRow::GetTaskIcon(FGuid TaskID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748988)

<a id="sym-749055"></a>

## SStateTreeViewRow::GetTaskIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 83 · prototype

```
FSlateColor SStateTreeViewRow::GetTaskIconColor(FGuid TaskID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748989)

<a id="sym-749056"></a>

## SStateTreeViewRow::GetTaskDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 84 · prototype

```
FText SStateTreeViewRow::GetTaskDesc(FGuid TaskID,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748990)

<a id="sym-749057"></a>

## SStateTreeViewRow::GetConditionNodeByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 86 · prototype

```
const FStateTreeEditorNode * SStateTreeViewRow::GetConditionNodeByID(FGuid ConditionID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748991)

<a id="sym-749058"></a>

## SStateTreeViewRow::GetConditionIconVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 87 · prototype

```
EVisibility SStateTreeViewRow::GetConditionIconVisibility(FGuid ConditionID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748993)

<a id="sym-749059"></a>

## SStateTreeViewRow::GetConditionIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 88 · prototype

```
const FSlateBrush * SStateTreeViewRow::GetConditionIcon(FGuid ConditionID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748994)

<a id="sym-749060"></a>

## SStateTreeViewRow::GetConditionIconColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 89 · prototype

```
FSlateColor SStateTreeViewRow::GetConditionIconColor(FGuid ConditionID) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748995)

<a id="sym-749061"></a>

## SStateTreeViewRow::GetConditionDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 90 · prototype

```
FText SStateTreeViewRow::GetConditionDesc(FGuid ConditionID,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748996)

<a id="sym-749062"></a>

## SStateTreeViewRow::GetOperandText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 92 · prototype

```
FText SStateTreeViewRow::GetOperandText(const int32 ConditionIndex) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748997)

<a id="sym-749063"></a>

## SStateTreeViewRow::GetOpenParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 93 · prototype

```
FText SStateTreeViewRow::GetOpenParens(const int32 ConditionIndex) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748998)

<a id="sym-749064"></a>

## SStateTreeViewRow::GetCloseParens

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 94 · prototype

```
FText SStateTreeViewRow::GetCloseParens(const int32 ConditionIndex) const
```

[Разбор связанной реализации](symbols-0749.md#sym-748999)

<a id="sym-749065"></a>

## SStateTreeViewRow::GetLinkedStateVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 96 · prototype

```
EVisibility SStateTreeViewRow::GetLinkedStateVisibility() const
```

[Разбор связанной реализации](symbols-0749.md#sym-749000)

<a id="sym-749066"></a>

## SStateTreeViewRow::GetLinkedStateDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 97 · prototype

```
FText SStateTreeViewRow::GetLinkedStateDesc() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749002)

<a id="sym-749067"></a>

## SStateTreeViewRow::GetStateWarnings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 99 · prototype

```
bool SStateTreeViewRow::GetStateWarnings(FText * OutText) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749001)

<a id="sym-749068"></a>

## SStateTreeViewRow::GetWarningsVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 100 · prototype

```
EVisibility SStateTreeViewRow::GetWarningsVisibility() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749003)

<a id="sym-749069"></a>

## SStateTreeViewRow::GetWarningsTooltipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 101 · prototype

```
FText SStateTreeViewRow::GetWarningsTooltipText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749004)

<a id="sym-749070"></a>

## SStateTreeViewRow::GetStateDescriptionVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 103 · prototype

```
EVisibility SStateTreeViewRow::GetStateDescriptionVisibility() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749016)

<a id="sym-749071"></a>

## SStateTreeViewRow::GetStateDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 104 · prototype

```
FText SStateTreeViewRow::GetStateDescription() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749017)

<a id="sym-749072"></a>

## SStateTreeViewRow::GetTransitionDashVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 106 · prototype

```
EVisibility SStateTreeViewRow::GetTransitionDashVisibility() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749018)

<a id="sym-749073"></a>

## SStateTreeViewRow::GetLinkTooltip

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 108 · prototype

```
FText SStateTreeViewRow::GetLinkTooltip(const FStateTreeStateLink & Link,const FGuid NodeID) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749006)

<a id="sym-749074"></a>

## SStateTreeViewRow::GetTransitionsDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 109 · prototype

```
FText SStateTreeViewRow::GetTransitionsDesc(const EStateTreeTransitionTrigger Trigger,const FTransitionDescFilterOptions FilterOptions={}) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749010)

<a id="sym-749075"></a>

## SStateTreeViewRow::GetTransitionsIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 110 · prototype

```
const FSlateBrush * SStateTreeViewRow::GetTransitionsIcon(const EStateTreeTransitionTrigger Trigger) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749012)

<a id="sym-749076"></a>

## SStateTreeViewRow::GetTransitionsVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 111 · prototype

```
EVisibility SStateTreeViewRow::GetTransitionsVisibility(const EStateTreeTransitionTrigger Trigger) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749013)

<a id="sym-749077"></a>

## SStateTreeViewRow::GetTransitionsBreakpointVisibility

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 112 · prototype

```
EVisibility SStateTreeViewRow::GetTransitionsBreakpointVisibility(const EStateTreeTransitionTrigger Trigger) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749015)

<a id="sym-749078"></a>

## SStateTreeViewRow::HasParentTransitionForTrigger

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 114 · prototype

```
bool SStateTreeViewRow::HasParentTransitionForTrigger(const UStateTreeState & State,const EStateTreeTransitionTrigger Trigger) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749005)

<a id="sym-749079"></a>

## SStateTreeViewRow::IsRootState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 116 · prototype

```
bool SStateTreeViewRow::IsRootState() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749019)

<a id="sym-749080"></a>

## SStateTreeViewRow::IsLeafState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 117 · prototype

```
bool SStateTreeViewRow::IsLeafState() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749009)

<a id="sym-749081"></a>

## SStateTreeViewRow::IsStateSelected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 118 · prototype

```
bool SStateTreeViewRow::IsStateSelected() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749020)

<a id="sym-749082"></a>

## SStateTreeViewRow::HandleVerifyNodeLabelTextChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 120 · prototype

```
bool SStateTreeViewRow::HandleVerifyNodeLabelTextChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749021)

<a id="sym-749083"></a>

## SStateTreeViewRow::HandleNodeLabelTextCommitted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 121 · prototype

```
void SStateTreeViewRow::HandleNodeLabelTextCommitted(const FText & NewLabel,ETextCommit::Type CommitType) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749022)

<a id="sym-749084"></a>

## SStateTreeViewRow::HandleDragDetected

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 123 · prototype

```
FReply SStateTreeViewRow::HandleDragDetected(const FGeometry &,const FPointerEvent &) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749023)

<a id="sym-749085"></a>

## SStateTreeViewRow::HandleDragLeave

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 124 · prototype

```
void SStateTreeViewRow::HandleDragLeave(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749024)

<a id="sym-749086"></a>

## SStateTreeViewRow::HandleCanAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 125 · prototype

```
TOptional<EItemDropZone> SStateTreeViewRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TWeakObjectPtr<UStateTreeState> TargetState) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749025)

<a id="sym-749087"></a>

## SStateTreeViewRow::HandleAcceptDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 126 · prototype

```
FReply SStateTreeViewRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TWeakObjectPtr<UStateTreeState> TargetState) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749026)

<a id="sym-749088"></a>

## SStateTreeViewRow::HandleAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 128 · prototype

```
void SStateTreeViewRow::HandleAssetChanged()
```

[Разбор связанной реализации](symbols-0750.md#sym-749027)

<a id="sym-749089"></a>

## SStateTreeViewRow::HandleStatesChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/SStateTreeViewRow.h, строка 129 · prototype

```
void SStateTreeViewRow::HandleStatesChanged(const TSet<UStateTreeState * > & ChangedStates,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749028)

<a id="sym-749090"></a>

## FStandaloneStateTreeEditorHost::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 7 · function

```
void FStandaloneStateTreeEditorHost::Init(const TWeakPtr<FStateTreeEditor> & InWeakStateTreeEditor)
```

AST · строки 7–11

```
9 Записывает в WeakStateTreeEditor значение InWeakStateTreeEditor
10 Записывает в TabHost значение MakeShared<UE::StateTreeEditor::FWorkspaceTabHost>()
```

<a id="sym-749091"></a>

## FStandaloneStateTreeEditorHost::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 13 · function

```
UStateTree * FStandaloneStateTreeEditorHost::GetStateTree() const
```

AST · строки 13–20

```
15 Если (TSharedPtr<FStateTreeEditor> SharedEditor = WeakStateTreeEditor.Pin())
17   Возвращает SharedEditor->StateTree
19 Возвращает nullptr
```

<a id="sym-749092"></a>

## FStandaloneStateTreeEditorHost::GetCompilerLogName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 22 · function

```
FName FStandaloneStateTreeEditorHost::GetCompilerLogName() const
```

AST · строки 22–25

```
24 Возвращает FStateTreeEditor::CompilerLogListingName
```

<a id="sym-749093"></a>

## FStandaloneStateTreeEditorHost::GetCompilerTabName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 27 · function

```
FName FStandaloneStateTreeEditorHost::GetCompilerTabName() const
```

AST · строки 27–30

```
29 Возвращает FStateTreeEditor::CompilerResultsTabId
```

<a id="sym-749094"></a>

## FStandaloneStateTreeEditorHost::ShouldShowCompileButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 32 · function

```
bool FStandaloneStateTreeEditorHost::ShouldShowCompileButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-749095"></a>

## FStandaloneStateTreeEditorHost::CanToolkitSpawnWorkspaceTab

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 37 · function

```
bool FStandaloneStateTreeEditorHost::CanToolkitSpawnWorkspaceTab() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-749096"></a>

## FStandaloneStateTreeEditorHost::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 42 · function

```
FSimpleMulticastDelegate & FStandaloneStateTreeEditorHost::OnStateTreeChanged()
```

Границы Ctags · строки 42–45

```
44 Возвращает OnStateTreeChangedDelegate
```

<a id="sym-749097"></a>

## FStandaloneStateTreeEditorHost::GetAssetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 47 · function

```
TSharedPtr<IDetailsView> FStandaloneStateTreeEditorHost::GetAssetDetailsView()
```

AST · строки 47–55

```
49 Если (TSharedPtr<FStateTreeEditor> SharedEditor = WeakStateTreeEditor.Pin())
51   Возвращает SharedEditor->AssetDetailsView
54 Возвращает nullptr
```

<a id="sym-749098"></a>

## FStandaloneStateTreeEditorHost::GetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 57 · function

```
TSharedPtr<IDetailsView> FStandaloneStateTreeEditorHost::GetDetailsView()
```

AST · строки 57–65

```
59 Если (TSharedPtr<FStateTreeEditor> SharedEditor = WeakStateTreeEditor.Pin())
61   Возвращает SharedEditor->SelectionDetailsView
64 Возвращает nullptr
```

<a id="sym-749099"></a>

## FStandaloneStateTreeEditorHost::GetTabHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.cpp, строка 67 · function

```
TSharedPtr<UE::StateTreeEditor::FWorkspaceTabHost> FStandaloneStateTreeEditorHost::GetTabHost() const
```

AST · строки 67–70

```
69 Возвращает TabHost
```

<a id="sym-749100"></a>

## FStandaloneStateTreeEditorHost::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 12 · prototype

```
void FStandaloneStateTreeEditorHost::Init(const TWeakPtr<FStateTreeEditor> & InWeakStateTreeEditor)
```

[Разбор связанной реализации](symbols-0750.md#sym-749090)

<a id="sym-749101"></a>

## FStandaloneStateTreeEditorHost::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 15 · prototype

```
UStateTree * FStandaloneStateTreeEditorHost::GetStateTree() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749091)

Комментарий исходника

```
~ IStateTreeEditorHost overrides
```

<a id="sym-749102"></a>

## FStandaloneStateTreeEditorHost::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 16 · prototype

```
FSimpleMulticastDelegate & FStandaloneStateTreeEditorHost::OnStateTreeChanged()
```

[Разбор связанной реализации](symbols-0750.md#sym-749096)

<a id="sym-749103"></a>

## FStandaloneStateTreeEditorHost::GetAssetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 17 · prototype

```
TSharedPtr<IDetailsView> FStandaloneStateTreeEditorHost::GetAssetDetailsView()
```

[Разбор связанной реализации](symbols-0750.md#sym-749097)

<a id="sym-749104"></a>

## FStandaloneStateTreeEditorHost::GetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 18 · prototype

```
TSharedPtr<IDetailsView> FStandaloneStateTreeEditorHost::GetDetailsView()
```

[Разбор связанной реализации](symbols-0750.md#sym-749098)

<a id="sym-749105"></a>

## FStandaloneStateTreeEditorHost::GetTabHost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 19 · prototype

```
TSharedPtr<UE::StateTreeEditor::FWorkspaceTabHost> FStandaloneStateTreeEditorHost::GetTabHost() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749099)

<a id="sym-749106"></a>

## FStandaloneStateTreeEditorHost::ShouldShowCompileButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 20 · prototype

```
bool FStandaloneStateTreeEditorHost::ShouldShowCompileButton() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749094)

<a id="sym-749107"></a>

## FStandaloneStateTreeEditorHost::CanToolkitSpawnWorkspaceTab

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 21 · prototype

```
bool FStandaloneStateTreeEditorHost::CanToolkitSpawnWorkspaceTab() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749095)

<a id="sym-749108"></a>

## FStandaloneStateTreeEditorHost::GetCompilerLogName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 22 · prototype

```
FName FStandaloneStateTreeEditorHost::GetCompilerLogName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749092)

<a id="sym-749109"></a>

## FStandaloneStateTreeEditorHost::GetCompilerTabName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StandaloneStateTreeEditorHost.h, строка 23 · prototype

```
FName FStandaloneStateTreeEditorHost::GetCompilerTabName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749093)

<a id="sym-749110"></a>

## UE::StateTree::Editor::StateCentricView::Private::SOverlayExtensionBox::OnPaint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 51 · function

```
int32 UE::StateTree::Editor::StateCentricView::Private::SOverlayExtensionBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 51–55

```
53 Объявляет — int32 OffsetLayerId = LayerId + Offset;
54 Возвращает SOverlay::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, OffsetLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-749111"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 65 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct(const FArguments & InArgs)
```

AST · строки 65–82

```
67 Записывает в Config значение InArgs._Config
69 Если (Config.InitialLOD == EExtendableNodeLOD::Default)
72   Записывает в Config.InitialLOD значение CurrentLOD
74 Иначе
76   Записывает в CurrentLOD значение Config.InitialLOD
79 Вызывает Construct_GatherExtensionsFromExternalSubsystems()
80 Вызывает Construct_InitializeNodePersistentPreLOD()
81 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749112"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 84 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension(TSharedRef<SWidget> ExtensionWidget,const FExtensionAddNodeParams & ExtensionParams)
```

AST · строки 84–600

```
86 Объявляет — const FExtensionAddLayoutInfo& LayoutInfo = ExtensionParams.LayoutInfo;
88 Операция — enum class EMainNodeExtensionDirection { After, // Bottom, Right, & Foreground, add after main node in the layout Before, // Top, Left, & Background, add before main node in the layout }
95 Объявляет — auto AddCardinalExtension = [&](const EOrientation InOrientation, const EMainNodeExtensionDirection InAddDirection) { // We know we want to insert, but not where yet. Forward declare so we can keep insert logic consolidated. TSharedPtr<SStackBox> LayoutToInsert = nullptr; int8* MainNodeInsertIndex = nullptr; auto WrapCurrentLayout = [&]() { if (InOrientation == Orient_Horizontal) { SAssignNew(CurrentLayoutBox, StateCentricView::Private::SHorizontalExtensionBox) .Orientation(InOrientation); } else { SAssignNew(CurrentLayoutBox, StateCentricView::Private::SVerticalExtensionBox) .Orientation(InOrientation); } if (!InnerLayoutBox) { TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef()); // @TODO: Remove. We don't support cardinal layouts after adding a splitter.
				// Plan is to add splitter support as a feature toggle to base layout. See: 48250292.
				if (CurrentSplitterBox)
				{
					MainNodeWidget = CurrentSplitterBox.ToSharedRef();
				}

				CurrentLayoutBox->AddSlot()
				.Expose(MainNodeLayoutSlot)
				.SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam)
				.MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize)
				.MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize)
				.Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding)
				.HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) }))
				.VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) }))
				[
					MainNodeWidget
				];
			}
			else
			{
				CurrentLayoutBox->AddSlot()
				.SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam)
				.MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize)
				.MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize)
				.Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding)
				.HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) }))
				.VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) }))
				[
					InnerLayoutBox.ToSharedRef()
				];
			}
			MainNodeCurrentLayoutIndex = 0;

			// Replace the actual widget shown by this composite widget.
			if (EntireNodeOverlaySlot)
			{
				(*EntireNodeOverlaySlot)
				[
					CurrentLayoutBox.ToSharedRef()
				];
			}
			else
			{
				ChildSlot
				[
					CurrentLayoutBox.ToSharedRef()
				];
			}

			// Technically not a part of wrapping, but if we just created a layout we'll always insert to it. So assign here. LayoutToInsert = CurrentLayoutBox; MainNodeInsertIndex = &MainNodeCurrentLayoutIndex; }; if (!CurrentLayoutBox) { WrapCurrentLayout(); } else if (CurrentLayoutBox->GetOrientation() != InOrientation) { if (ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Default || ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Wrap) { InnerLayoutBox = CurrentLayoutBox; MainNodeInnerLayoutIndex = MainNodeCurrentLayoutIndex; WrapCurrentLayout(); } else if (ensure(ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::UseInnerLayout)) { if (!InnerLayoutBox) { if (InOrientation == Orient_Horizontal) { SAssignNew(InnerLayoutBox, StateCentricView::Private::SHorizontalExtensionBox) .Orientation(InOrientation); } else { SAssignNew(InnerLayoutBox, StateCentricView::Private::SVerticalExtensionBox) .Orientation(InOrientation); } TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef()); (*MainNodeLayoutSlot) [ InnerLayoutBox.ToSharedRef() ]; InnerLayoutBox->AddSlot() .Expose(MainNodeLayoutSlot) .SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam) .MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize) .MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize) .Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) })) .VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) })) [ MainNodeWidget ]; } LayoutToInsert = InnerLayoutBox; MainNodeInsertIndex = &MainNodeInnerLayoutIndex; } } else { LayoutToInsert = CurrentLayoutBox; MainNodeInsertIndex = &MainNodeCurrentLayoutIndex; } int8 InsertIndex = INDEX_NONE; if (InAddDirection == EMainNodeExtensionDirection::After) { InsertIndex = ExtensionParams.AddIndex == INDEX_NONE ? IntCastChecked<int8>(LayoutToInsert->NumSlots()) : *MainNodeInsertIndex + ExtensionParams.AddIndex + 1; } else if (ensure(InAddDirection == EMainNodeExtensionDirection::Before)) { InsertIndex = ExtensionParams.AddIndex == INDEX_NONE ? 0 : *MainNodeInsertIndex - ExtensionParams.AddIndex; (*MainNodeInsertIndex)++; } LayoutToInsert->InsertSlot(InsertIndex) .SizeParam(LayoutInfo.SizeParam) .MinSize(LayoutInfo.MinSize) .MaxSize(LayoutInfo.MaxSize) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]; };
265 Объявляет — auto AddOverlayExtension = [&](const EMainNodeExtensionDirection InAddDirection) { // This is possible to support but not important at the moment checkf(ExtensionParams.AddIndex == INDEX_NONE, TEXT("Unimplemented. SExtendableNode does not currently support specified overlay indexes: %s"), *GetNodeName().ToString()); // We know we want to insert, but not where yet. Forward declare so we can keep insert logic consolidated. TSharedPtr<SOverlay> OverlayToInsert = nullptr; int8* OverlayToInsertLowestZOrder = nullptr; if (ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Default || ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::OverlayMainNode) { if (!MainNodeOverlay) { TSharedPtr<StateCentricView::Private::SOverlayExtensionBox> OverlayExtensionBox = SNew(StateCentricView::Private::SOverlayExtensionBox); OverlayExtensionBox->Offset = MainNodeLayoutInfo.OverlayOffset; MainNodeOverlay = OverlayExtensionBox; MainNodeOverlay->AddSlot() .Padding(MainNodeLayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(MainNodeLayoutInfo.VAlign.Get(VAlign_Fill)) [ MainNodeBox.ToSharedRef() ]; // Update correct slot. Starting with main node which // will be inside any overlays / layout widgets // @TODO: Remove. Splitter aspect should be a feature toggle on layout. Not a dedicated incompitable layout. See: 48250292. if (MainNodeSplitterSlot) { (*MainNodeSplitterSlot) [ MainNodeOverlay.ToSharedRef() ]; } else if (MainNodeLayoutSlot) { (*MainNodeLayoutSlot) [ MainNodeOverlay.ToSharedRef() ]; } else if (EntireNodeOverlaySlot) { (*EntireNodeOverlaySlot) [ MainNodeOverlay.ToSharedRef() ]; } else { ChildSlot [ MainNodeOverlay.ToSharedRef() ]; } // Default to -1 so when we decrement it's -2, which overlay supports for inserting behind.
				MainNodeLowestZOrder = INDEX_NONE;
			}

			OverlayToInsert = MainNodeOverlay;
			OverlayToInsertLowestZOrder = &MainNodeLowestZOrder;
		}
		else if (ensure(ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::OverlayEntireNode))
		{
			// We don't support entire node overlays after adding a splitter. // Plan is to add splitter support as a feature toggle to base layout. See: 48250292. if (!ensure(!CurrentSplitterBox)) { return; } if (!EntireNodeOverlay) { TSharedPtr<StateCentricView::Private::SOverlayExtensionBox> OverlayExtensionBox = SNew(StateCentricView::Private::SOverlayExtensionBox); OverlayExtensionBox->Offset = MainNodeLayoutInfo.OverlayOffset; EntireNodeOverlay = OverlayExtensionBox; TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef()); EntireNodeOverlay->AddSlot() .Padding(MainNodeLayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(MainNodeLayoutInfo.VAlign.Get(VAlign_Fill)) .Expose(EntireNodeOverlaySlot) [ CurrentLayoutBox ? CurrentLayoutBox.ToSharedRef() : MainNodeWidget ]; ChildSlot [ EntireNodeOverlay.ToSharedRef() ]; // Default to -1 so when we decrement it's -2, which overlay supports for inserting behind. EntireNodeLowestZOrder = INDEX_NONE; } OverlayToInsert = EntireNodeOverlay; OverlayToInsertLowestZOrder = &EntireNodeLowestZOrder; } if (InAddDirection == EMainNodeExtensionDirection::After) { // Just add at end and let overlay automatically increment Z order based on last child OverlayToInsert->AddSlot() .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]; } else if (ensure(InAddDirection == EMainNodeExtensionDirection::Before)) { // @TODO: Logic for inserts, currently not supported by this API. Possibly should belong in SOverlay //TPanelChildren<SOverlay::FOverlaySlot>* OverlayChildren = static_cast<TPanelChildren<SOverlay::FOverlaySlot>*>(Overlay->GetChildren()); //for (int32 ChildIdx = 0; ChildIdx < OverlayChildren->Num(); ++ChildIdx) //{ // SOverlay::FOverlaySlot& OverlaySlot = (*OverlayChildren)[ChildIdx]; // OverlaySlot.SetZOrder(OverlaySlot.GetZOrder() + 1); //} // Use hack of inserting at -2 or lower to insert before widgets at Z Order 0. if (OverlayToInsertLowestZOrder) { (*OverlayToInsertLowestZOrder)--; OverlayToInsert->AddSlot(*OverlayToInsertLowestZOrder) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]; } } };
412 Объявляет — auto AddSplitExtension = [&](const EOrientation InOrientation, const EMainNodeExtensionDirection InAddDirection) { if (!CurrentSplitterBox) { if (InOrientation == Orient_Horizontal) { SAssignNew(CurrentSplitterBox, StateCentricView::Private::SHorizontalExtensionSplitter) .PhysicalSplitterHandleSize(0.0f) .Orientation(InOrientation); } else { SAssignNew(CurrentSplitterBox, StateCentricView::Private::SVerticalExtensionSplitter) .PhysicalSplitterHandleSize(0.0f) .Orientation(InOrientation); } CurrentSplitterBox->AddSlot() .Expose(MainNodeSplitterSlot) .SizeRule(MainNodeLayoutInfo.SplitterSizeRule) .Value(MainNodeLayoutInfo.SplitterValue) .OnSlotResized(MainNodeLayoutInfo.SplitterOnSlotResized.Get({})) [ MainNodeBox.ToSharedRef() ]; // We don't support arbitrary nesting order with current splitter impl
			if (ensure(!MainNodeOverlay)
				&& ensure(!MainNodeLayoutSlot)
				&& ensure(!EntireNodeOverlaySlot))
			{
				ChildSlot
				[
					CurrentSplitterBox.ToSharedRef()
				];
			}
		}

		// We don't support nesting or ordered insert for splitters since splitter container support is temp if (ensure(InOrientation == CurrentSplitterBox->GetOrientation()) && ensure(ExtensionParams.AddIndex == INDEX_NONE)) { int8 InsertIndex = INDEX_NONE; if (InAddDirection == EMainNodeExtensionDirection::After) { InsertIndex = IntCastChecked<int8>(CurrentSplitterBox->NumSlots()); } else if (ensure(InAddDirection == EMainNodeExtensionDirection::Before)) { InsertIndex = 0; } CurrentSplitterBox->AddSlot(InsertIndex) .SizeRule(LayoutInfo.SplitterSizeRule) .Value(LayoutInfo.SplitterValue) .OnSlotResized(LayoutInfo.SplitterOnSlotResized.Get({})) [ ExtensionWidget ]; } };
475 Выбор ветви — switch (ExtensionParams.Location)
477   Ветка EExtensionLocation::Bottom
479     Вызывает AddCardinalExtension(EOrientation::Orient_Vertical, EMainNodeExtensionDirection::After)
480     Выходит из ближайшего цикла или switch — break;
482   Ветка EExtensionLocation::Left
484     Вызывает AddCardinalExtension(EOrientation::Orient_Horizontal, EMainNodeExtensionDirection::Before)
485     Выходит из ближайшего цикла или switch — break;
487   Ветка EExtensionLocation::Right
489     Вызывает AddCardinalExtension(EOrientation::Orient_Horizontal, EMainNodeExtensionDirection::After)
490     Выходит из ближайшего цикла или switch — break;
492   Ветка EExtensionLocation::Top
494     Вызывает AddCardinalExtension(EOrientation::Orient_Vertical, EMainNodeExtensionDirection::Before)
495     Выходит из ближайшего цикла или switch — break;
497   Ветка EExtensionLocation::SubHeader
499     Если (!SubHeaderBox)
501       Вызывает SAssignNew(SubHeaderBox, SStackBox) .Orientation(EOrientation::Orient_Vertical)
504       Объявляет — int8 AfterHeaderIndex = NodeHeaderWidget ? 1 : 0;
506       Операция — MainNodeBox->InsertSlot(AfterHeaderIndex) .AutoSize() [ SubHeaderBox.ToSharedRef() ]
513     Объявляет — int8 InsertIndex = ExtensionParams.AddIndex == INDEX_NONE ? IntCastChecked<int8>(SubHeaderBox->NumSlots()) : ExtensionParams.AddIndex;
517     Операция — SubHeaderBox->InsertSlot(InsertIndex) .SizeParam(LayoutInfo.SizeParam) .MinSize(LayoutInfo.MinSize) .MaxSize(LayoutInfo.MaxSize) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]
528     Выходит из ближайшего цикла или switch — break;
530   Ветка EExtensionLocation::Footnote
532     Если (!FootnoteBox)
534       Вызывает SAssignNew(FootnoteBox, SStackBox) .Orientation(EOrientation::Orient_Vertical)
538       Операция — MainNodeBox->AddSlot() .AutoSize() [ FootnoteBox.ToSharedRef() ]
545     Объявляет — int8 InsertIndex = ExtensionParams.AddIndex == INDEX_NONE ? IntCastChecked<int8>(FootnoteBox->NumSlots()) : ExtensionParams.AddIndex;
549     Операция — FootnoteBox->InsertSlot(InsertIndex) .SizeParam(LayoutInfo.SizeParam) .MinSize(LayoutInfo.MinSize) .MaxSize(LayoutInfo.MaxSize) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]
560     Выходит из ближайшего цикла или switch — break;
562   Ветка EExtensionLocation::Foreground
564     Вызывает AddOverlayExtension(EMainNodeExtensionDirection::After)
565     Выходит из ближайшего цикла или switch — break;
567   Ветка EExtensionLocation::Background
569     Вызывает AddOverlayExtension(EMainNodeExtensionDirection::Before)
570     Выходит из ближайшего цикла или switch — break;
572   Ветка EExtensionLocation::SplitBottom
574     Вызывает AddSplitExtension(EOrientation::Orient_Vertical, EMainNodeExtensionDirection::After)
575     Выходит из ближайшего цикла или switch — break;
577   Ветка EExtensionLocation::SplitLeft
579     Вызывает AddSplitExtension(EOrientation::Orient_Horizontal, EMainNodeExtensionDirection::Before)
580     Выходит из ближайшего цикла или switch — break;
582   Ветка EExtensionLocation::SplitRight
584     Вызывает AddSplitExtension(EOrientation::Orient_Horizontal, EMainNodeExtensionDirection::After)
585     Выходит из ближайшего цикла или switch — break;
587   Ветка EExtensionLocation::SplitTop
589     Вызывает AddSplitExtension(EOrientation::Orient_Vertical, EMainNodeExtensionDirection::Before)
590     Выходит из ближайшего цикла или switch — break;
592   Ветка default
593     Вызывает ensureMsgf(false, TEXT("Invalid extension location: %s - %u"), *GetNodeName().ToString(), EnumToUnderlyingType(ExtensionParams.Location))
594     Выходит из ближайшего цикла или switch — break;
597 Ветка препроцессора — #if UE_EXTENDABLE_NODE_DEBUG
598   Вызывает AddedExtensions.Add({ ExtensionParams, ExtensionWidget })
```

<a id="sym-749113"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 96 · function

```
UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860102(const EOrientation InOrientation, const EMainNodeExtensionDirection InAddDirection)
```

Лямбда AST · строки 96–262

```
95 Захват лямбды — [&]
98 Объявляет — TSharedPtr<SStackBox> LayoutToInsert = nullptr;
99 Объявляет — int8* MainNodeInsertIndex = nullptr;
101 Объявляет — auto WrapCurrentLayout = [&]() { if (InOrientation == Orient_Horizontal) { SAssignNew(CurrentLayoutBox, StateCentricView::Private::SHorizontalExtensionBox) .Orientation(InOrientation); } else { SAssignNew(CurrentLayoutBox, StateCentricView::Private::SVerticalExtensionBox) .Orientation(InOrientation); } if (!InnerLayoutBox) { TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef()); // @TODO: Remove. We don't support cardinal layouts after adding a splitter.
				// Plan is to add splitter support as a feature toggle to base layout. See: 48250292.
				if (CurrentSplitterBox)
				{
					MainNodeWidget = CurrentSplitterBox.ToSharedRef();
				}

				CurrentLayoutBox->AddSlot()
				.Expose(MainNodeLayoutSlot)
				.SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam)
				.MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize)
				.MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize)
				.Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding)
				.HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) }))
				.VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) }))
				[
					MainNodeWidget
				];
			}
			else
			{
				CurrentLayoutBox->AddSlot()
				.SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam)
				.MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize)
				.MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize)
				.Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding)
				.HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) }))
				.VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) }))
				[
					InnerLayoutBox.ToSharedRef()
				];
			}
			MainNodeCurrentLayoutIndex = 0;

			// Replace the actual widget shown by this composite widget.
			if (EntireNodeOverlaySlot)
			{
				(*EntireNodeOverlaySlot)
				[
					CurrentLayoutBox.ToSharedRef()
				];
			}
			else
			{
				ChildSlot
				[
					CurrentLayoutBox.ToSharedRef()
				];
			}

			// Technically not a part of wrapping, but if we just created a layout we'll always insert to it. So assign here. LayoutToInsert = CurrentLayoutBox; MainNodeInsertIndex = &MainNodeCurrentLayoutIndex; };
175 Если (!CurrentLayoutBox)
177   Вызывает WrapCurrentLayout()
179 Иначе
179   Если (CurrentLayoutBox->GetOrientation() != InOrientation)
181     Если (ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Default || ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Wrap)
184       Записывает в InnerLayoutBox значение CurrentLayoutBox
185       Записывает в MainNodeInnerLayoutIndex значение MainNodeCurrentLayoutIndex
187       Вызывает WrapCurrentLayout()
189     Иначе
189       Если (ensure(ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::UseInnerLayout))
191         Если (!InnerLayoutBox)
193           Если (InOrientation == Orient_Horizontal)
195             Вызывает SAssignNew(InnerLayoutBox, StateCentricView::Private::SHorizontalExtensionBox) .Orientation(InOrientation)
198           Иначе
200             Вызывает SAssignNew(InnerLayoutBox, StateCentricView::Private::SVerticalExtensionBox) .Orientation(InOrientation)
204           Объявляет — TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef());
208           Операция — (*MainNodeLayoutSlot) [ InnerLayoutBox.ToSharedRef() ]
213           Операция — InnerLayoutBox->AddSlot() .Expose(MainNodeLayoutSlot) .SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam) .MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize) .MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize) .Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) })) .VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) })) [ MainNodeWidget ]
226         Записывает в LayoutToInsert значение InnerLayoutBox
227         Записывает в MainNodeInsertIndex значение &MainNodeInnerLayoutIndex
230   Иначе
232     Записывает в LayoutToInsert значение CurrentLayoutBox
233     Записывает в MainNodeInsertIndex значение &MainNodeCurrentLayoutIndex
236 Объявляет — int8 InsertIndex = INDEX_NONE;
237 Если (InAddDirection == EMainNodeExtensionDirection::After)
239   Записывает в InsertIndex значение ExtensionParams.AddIndex == INDEX_NONE ? IntCastChecked<int8>(LayoutToInsert->NumSlots()) : *MainNodeInsertIndex + ExtensionParams.AddIndex + 1
243 Иначе
243   Если (ensure(InAddDirection == EMainNodeExtensionDirection::Before))
245     Записывает в InsertIndex значение ExtensionParams.AddIndex == INDEX_NONE ? 0 : *MainNodeInsertIndex - ExtensionParams.AddIndex
249     Операция — (*MainNodeInsertIndex)++
252 Операция — LayoutToInsert->InsertSlot(InsertIndex) .SizeParam(LayoutInfo.SizeParam) .MinSize(LayoutInfo.MinSize) .MaxSize(LayoutInfo.MaxSize) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]
```

<a id="sym-749114"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860102::__anon9d35b4860202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 102 · function

```
UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860102::__anon9d35b4860202()
```

Лямбда AST · строки 102–173

```
101 Захват лямбды — [&]
103 Если (InOrientation == Orient_Horizontal)
105   Вызывает SAssignNew(CurrentLayoutBox, StateCentricView::Private::SHorizontalExtensionBox) .Orientation(InOrientation)
108 Иначе
110   Вызывает SAssignNew(CurrentLayoutBox, StateCentricView::Private::SVerticalExtensionBox) .Orientation(InOrientation)
114 Если (!InnerLayoutBox)
116   Объявляет — TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef());
122   Если (CurrentSplitterBox)
124     Записывает в MainNodeWidget значение CurrentSplitterBox.ToSharedRef()
127   Операция — CurrentLayoutBox->AddSlot() .Expose(MainNodeLayoutSlot) .SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam) .MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize) .MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize) .Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) })) .VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) })) [ MainNodeWidget ]
139 Иначе
141   Операция — CurrentLayoutBox->AddSlot() .SizeParam(MainNodeLayoutInfo.SizeParam ? MainNodeLayoutInfo.SizeParam : LayoutInfo.SizeParam) .MinSize(MainNodeLayoutInfo.MinSize.IsSet() ? MainNodeLayoutInfo.MinSize : LayoutInfo.MinSize) .MaxSize(MainNodeLayoutInfo.MaxSize.IsSet() ? MainNodeLayoutInfo.MaxSize : LayoutInfo.MaxSize) .Padding(MainNodeLayoutInfo.Padding.IsSet() ? MainNodeLayoutInfo.Padding : LayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get({ LayoutInfo.HAlign.Get(HAlign_Fill) })) .VAlign(MainNodeLayoutInfo.VAlign.Get({ LayoutInfo.VAlign.Get(VAlign_Fill) })) [ InnerLayoutBox.ToSharedRef() ]
152 Записывает в MainNodeCurrentLayoutIndex значение 0
155 Если (EntireNodeOverlaySlot)
157   Операция — (*EntireNodeOverlaySlot) [ CurrentLayoutBox.ToSharedRef() ]
162 Иначе
164   Операция — ChildSlot [ CurrentLayoutBox.ToSharedRef() ]
171 Записывает в LayoutToInsert значение CurrentLayoutBox
172 Записывает в MainNodeInsertIndex значение &MainNodeCurrentLayoutIndex
```

<a id="sym-749115"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 266 · function

```
UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860302(const EMainNodeExtensionDirection InAddDirection)
```

Лямбда AST · строки 266–408

```
265 Захват лямбды — [&]
268 Вызывает checkf(ExtensionParams.AddIndex == INDEX_NONE, TEXT("Unimplemented. SExtendableNode does not currently support specified overlay indexes: %s"), *GetNodeName().ToString())
271 Объявляет — TSharedPtr<SOverlay> OverlayToInsert = nullptr;
272 Объявляет — int8* OverlayToInsertLowestZOrder = nullptr;
274 Если (ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::Default || ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::OverlayMainNode)
277   Если (!MainNodeOverlay)
279     Объявляет — TSharedPtr<StateCentricView::Private::SOverlayExtensionBox> OverlayExtensionBox = SNew(StateCentricView::Private::SOverlayExtensionBox);
280     Записывает в OverlayExtensionBox->Offset значение MainNodeLayoutInfo.OverlayOffset
281     Записывает в MainNodeOverlay значение OverlayExtensionBox
283     Операция — MainNodeOverlay->AddSlot() .Padding(MainNodeLayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(MainNodeLayoutInfo.VAlign.Get(VAlign_Fill)) [ MainNodeBox.ToSharedRef() ]
295     Если (MainNodeSplitterSlot)
297       Операция — (*MainNodeSplitterSlot) [ MainNodeOverlay.ToSharedRef() ]
303     Иначе
303       Если (MainNodeLayoutSlot)
305         Операция — (*MainNodeLayoutSlot) [ MainNodeOverlay.ToSharedRef() ]
310       Иначе
310         Если (EntireNodeOverlaySlot)
312           Операция — (*EntireNodeOverlaySlot) [ MainNodeOverlay.ToSharedRef() ]
317         Иначе
319           Операция — ChildSlot [ MainNodeOverlay.ToSharedRef() ]
326     Записывает в MainNodeLowestZOrder значение INDEX_NONE
329   Записывает в OverlayToInsert значение MainNodeOverlay
330   Записывает в OverlayToInsertLowestZOrder значение &MainNodeLowestZOrder
332 Иначе
332   Если (ensure(ExtensionParams.AddLocationBehavior == EExtensionAddLocationBehavior::OverlayEntireNode))
336     Если (!ensure(!CurrentSplitterBox))
338       Завершает вызов без значения
341     Если (!EntireNodeOverlay)
343       Объявляет — TSharedPtr<StateCentricView::Private::SOverlayExtensionBox> OverlayExtensionBox = SNew(StateCentricView::Private::SOverlayExtensionBox);
344       Записывает в OverlayExtensionBox->Offset значение MainNodeLayoutInfo.OverlayOffset
345       Записывает в EntireNodeOverlay значение OverlayExtensionBox
347       Объявляет — TSharedRef<SWidget> MainNodeWidget = MainNodeOverlay ? StaticCastSharedRef<SWidget>(MainNodeOverlay.ToSharedRef()) : StaticCastSharedRef<SWidget>(MainNodeBox.ToSharedRef());
351       Операция — EntireNodeOverlay->AddSlot() .Padding(MainNodeLayoutInfo.Padding) .HAlign(MainNodeLayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(MainNodeLayoutInfo.VAlign.Get(VAlign_Fill)) .Expose(EntireNodeOverlaySlot) [ CurrentLayoutBox ? CurrentLayoutBox.ToSharedRef() : MainNodeWidget ]
360       Операция — ChildSlot [ EntireNodeOverlay.ToSharedRef() ]
366       Записывает в EntireNodeLowestZOrder значение INDEX_NONE
369     Записывает в OverlayToInsert значение EntireNodeOverlay
370     Записывает в OverlayToInsertLowestZOrder значение &EntireNodeLowestZOrder
373 Если (InAddDirection == EMainNodeExtensionDirection::After)
376   Операция — OverlayToInsert->AddSlot() .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]
384 Иначе
384   Если (ensure(InAddDirection == EMainNodeExtensionDirection::Before))
395     Если (OverlayToInsertLowestZOrder)
397       Операция — (*OverlayToInsertLowestZOrder)--
398       Операция — OverlayToInsert->AddSlot(*OverlayToInsertLowestZOrder) .Padding(LayoutInfo.Padding) .HAlign(LayoutInfo.HAlign.Get(HAlign_Fill)) .VAlign(LayoutInfo.VAlign.Get(VAlign_Fill)) [ ExtensionWidget ]
```

<a id="sym-749116"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 413 · function

```
UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension::__anon9d35b4860402(const EOrientation InOrientation, const EMainNodeExtensionDirection InAddDirection)
```

Лямбда AST · строки 413–473

```
412 Захват лямбды — [&]
414 Если (!CurrentSplitterBox)
416   Если (InOrientation == Orient_Horizontal)
418     Вызывает SAssignNew(CurrentSplitterBox, StateCentricView::Private::SHorizontalExtensionSplitter) .PhysicalSplitterHandleSize(0.0f) .Orientation(InOrientation)
422   Иначе
424     Вызывает SAssignNew(CurrentSplitterBox, StateCentricView::Private::SVerticalExtensionSplitter) .PhysicalSplitterHandleSize(0.0f) .Orientation(InOrientation)
429   Операция — CurrentSplitterBox->AddSlot() .Expose(MainNodeSplitterSlot) .SizeRule(MainNodeLayoutInfo.SplitterSizeRule) .Value(MainNodeLayoutInfo.SplitterValue) .OnSlotResized(MainNodeLayoutInfo.SplitterOnSlotResized.Get({})) [ MainNodeBox.ToSharedRef() ]
439   Если (ensure(!MainNodeOverlay) && ensure(!MainNodeLayoutSlot) && ensure(!EntireNodeOverlaySlot))
443     Операция — ChildSlot [ CurrentSplitterBox.ToSharedRef() ]
451 Если (ensure(InOrientation == CurrentSplitterBox->GetOrientation()) && ensure(ExtensionParams.AddIndex == INDEX_NONE))
454   Объявляет — int8 InsertIndex = INDEX_NONE;
455   Если (InAddDirection == EMainNodeExtensionDirection::After)
457     Записывает в InsertIndex значение IntCastChecked<int8>(CurrentSplitterBox->NumSlots())
459   Иначе
459     Если (ensure(InAddDirection == EMainNodeExtensionDirection::Before))
461       Записывает в InsertIndex значение 0
464   Операция — CurrentSplitterBox->AddSlot(InsertIndex) .SizeRule(LayoutInfo.SplitterSizeRule) .Value(LayoutInfo.SplitterValue) .OnSlotResized(LayoutInfo.SplitterOnSlotResized.Get({})) [ ExtensionWidget ]
```

<a id="sym-749117"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 602 · function

```
FScopedExtensionAddNodeParams UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension(TSharedRef<SWidget> ExtensionWidget)
```

AST · строки 602–605

```
604 Возвращает FScopedExtensionAddNodeParams(StaticCastSharedRef<SExtendableNode>(AsShared()), ExtensionWidget)
```

<a id="sym-749118"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::SetMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 607 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::SetMainNodeLayoutInfo(const FExtensionAddLayoutInfo & InLayoutInfo)
```

Выполняет присваивание MainNodeLayoutInfo из InLayoutInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 607–610

```
609 Записывает в MainNodeLayoutInfo значение InLayoutInfo
```

<a id="sym-749119"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::SetScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 612 · function

```
FScopedMainNodeLayoutInfo UE::StateTree::Editor::StateCentricView::SExtendableNode::SetScopedMainNodeLayoutInfo()
```

AST · строки 612–615

```
614 Возвращает FScopedMainNodeLayoutInfo(StaticCastSharedRef<SExtendableNode>(AsShared()))
```

<a id="sym-749120"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::RegenerateWidgetForLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 617 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::RegenerateWidgetForLOD(const EExtendableNodeLOD InLOD)
```

AST · строки 617–626

```
619 Записывает в CurrentLOD значение InLOD
621 Вызывает ResetCachedNodeAndLayout()
623 Вызывает Construct_GenerateMainNode(CurrentLOD)
624 Вызывает Construct_GenerateBuiltInExtensions(CurrentLOD)
625 Вызывает Construct_GenerateExternalExtensions(CurrentLOD)
```

<a id="sym-749121"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::GetCurrentLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 628 · function

```
EExtendableNodeLOD UE::StateTree::Editor::StateCentricView::SExtendableNode::GetCurrentLOD() const
```

AST · строки 628–631

```
630 Возвращает CurrentLOD
```

<a id="sym-749122"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 633 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems()
```

AST · строки 633–636

```
634 Пустое тело функции.
```

<a id="sym-749123"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 638 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 638–641

```
639 Пустое тело функции.
```

<a id="sym-749124"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateMainNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 643 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateMainNode(const EExtendableNodeLOD InLOD)
```

AST · строки 643–677

```
645 Объявляет — TSharedRef<SWidget> Header = Construct_GenerateNodeHeader(InLOD);
646 Объявляет — TSharedRef<SWidget> Body = Construct_GenerateNodeBody(InLOD);
648 Вызывает SAssignNew(MainNodeBox, StateCentricView::Private::SMainNodeStackBox) .Orientation(EOrientation::Orient_Vertical)
651 Если (Header != SNullWidget::NullWidget)
653   Записывает в NodeHeaderWidget значение Header
654   Операция — MainNodeBox->AddSlot() .Padding(NodeHeaderPadding) .SizeParam(NodeHeaderSizeParam.Get(FAuto())) [ NodeHeaderWidget.ToSharedRef() ]
662 Если (Body != SNullWidget::NullWidget)
664   Записывает в NodeBodyWidget значение Body
665   Операция — MainNodeBox->AddSlot() .Padding(NodeBodyPadding) .SizeParam(NodeBodySizeParam.Get(FAuto())) [ NodeBodyWidget.ToSharedRef() ]
673 Операция — ChildSlot [ MainNodeBox.ToSharedRef() ]
```

<a id="sym-749125"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 679 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 679–682

```
680 Пустое тело функции.
```

<a id="sym-749126"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateExternalExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 684 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateExternalExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 684–690

```
686 Перебор — for (FAddExtensionDelegate& ExternalExtension : Config.ExternalExtensions)
688   Вызывает ExternalExtension.ExecuteIfBound(StaticCastSharedRef<SExtendableNode>(AsShared()), InLOD)
```

<a id="sym-749127"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 692 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 692–695

```
694 Возвращает SNullWidget::NullWidget
```

<a id="sym-749128"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 697 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 697–700

```
699 Возвращает SNullWidget::NullWidget
```

<a id="sym-749129"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::ResetCachedNodeAndLayout

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.cpp, строка 702 · function

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::ResetCachedNodeAndLayout()
```

AST · строки 702–729

```
704 Записывает в NodeHeaderWidget значение nullptr
705 Записывает в NodeBodyWidget значение nullptr
706 Записывает в MainNodeBox значение nullptr
707 Записывает в SubHeaderBox значение nullptr
708 Записывает в FootnoteBox значение nullptr
710 Записывает в MainNodeLayoutInfo значение {}
712 Записывает в CurrentLayoutBox значение nullptr
713 Записывает в CurrentSplitterBox значение nullptr
714 Записывает в InnerLayoutBox значение nullptr
715 Записывает в EntireNodeOverlay значение nullptr
716 Записывает в MainNodeOverlay значение nullptr
717 Записывает в MainNodeLayoutSlot значение nullptr
718 Записывает в MainNodeSplitterSlot значение nullptr
719 Записывает в EntireNodeOverlaySlot значение nullptr
721 Записывает в MainNodeCurrentLayoutIndex значение INDEX_NONE
722 Записывает в MainNodeInnerLayoutIndex значение INDEX_NONE
723 Записывает в EntireNodeLowestZOrder значение INDEX_NONE
724 Записывает в MainNodeLowestZOrder значение INDEX_NONE
726 Ветка препроцессора — #if UE_EXTENDABLE_NODE_DEBUG
727   Вызывает AddedExtensions.Reset()
```

<a id="sym-749130"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 170 · function

```
UE::StateTree::Editor::StateCentricView::SExtendableNode::SLATE_BEGIN_ARGS(SExtendableNode)
```

AST · строки 170–173

```
171 Инициализирует — : _Config(FExtendableNodeConfig())
172 Пустое тело функции.
```

<a id="sym-749131"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 186 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0750.md#sym-749111)

<a id="sym-749132"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 189 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension(TSharedRef<SWidget> ExtensionWidget,const FExtensionAddNodeParams & ExtensionParams)
```

[Разбор связанной реализации](symbols-0750.md#sym-749112)

Комментарий исходника

```
Adds the given extension widget, constructing layout widgets as needed to support location
```

<a id="sym-749133"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 192 · prototype

```
FScopedExtensionAddNodeParams UE::StateTree::Editor::StateCentricView::SExtendableNode::AddExtension(TSharedRef<SWidget> ExtensionWidget)
```

[Разбор связанной реализации](symbols-0750.md#sym-749117)

Комментарий исходника

```
Add extension, supports argument chaining syntax to build params. Includes slate-style methods like AutoSize / FillSize / etc.
```

<a id="sym-749134"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::SetMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 199 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::SetMainNodeLayoutInfo(const FExtensionAddLayoutInfo & InLayoutInfo)
```

[Разбор связанной реализации](symbols-0750.md#sym-749118)

Комментарий исходника

```
Adding Layout incompatible extensions requires 2 slots. Main Node & Extension. This can be used to layout the main node slot. 
If not set for cardinal extensions will re-use the extension layout for the main node. Ex: Fill next to fill, desired size next to desired size.
@TODO: Get rid of this reuse behavior. Or make it an option that is disabled by default / can be disabled. The automatic change something else is confusing.
```

<a id="sym-749135"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::SetScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 202 · prototype

```
FScopedMainNodeLayoutInfo UE::StateTree::Editor::StateCentricView::SExtendableNode::SetScopedMainNodeLayoutInfo()
```

[Разбор связанной реализации](symbols-0750.md#sym-749119)

Комментарий исходника

```
Same as above, but resets the value once return value goes out of scope
```

<a id="sym-749136"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::RegenerateWidgetForLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 205 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::RegenerateWidgetForLOD(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749120)

Комментарий исходника

```
Regenerates this widget for the given LOD, also updates current LOD.
```

<a id="sym-749137"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::GetCurrentLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 208 · prototype

```
EExtendableNodeLOD UE::StateTree::Editor::StateCentricView::SExtendableNode::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749121)

Комментарий исходника

```
Get current LOD of this widget
```

<a id="sym-749138"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 214 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SExtendableNode::GetNodeName() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-749139"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 219 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems()
```

[Разбор связанной реализации](symbols-0750.md#sym-749122)

Комментарий исходника

```
One time gather of subsystem externally registered extensions for this node, cached into node config.
```

<a id="sym-749140"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 222 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749123)

Комментарий исходника

```
One time init for anything persistent for the node across LODs, pre LOD generation.
```

<a id="sym-749141"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateMainNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 228 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateMainNode(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749124)

Комментарий исходника

```
Generation widget header & body based on LOD. Also initally populates ChildSlot
Should not consider extensions as those are transient between LODs & will be re-added if needed.
```

<a id="sym-749142"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 231 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749125)

Комментарий исходника

```
Generation of built in extensions based on LOD.
```

<a id="sym-749143"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateExternalExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 234 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateExternalExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749126)

Комментарий исходника

```
Generation of external extensions based on LOD.
```

<a id="sym-749144"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 237 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749127)

Комментарий исходника

```
Builds header for this node based on LOD
```

<a id="sym-749145"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 240 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SExtendableNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749128)

Комментарий исходника

```
Builds body for this node based on LOD
```

<a id="sym-749146"></a>

## UE::StateTree::Editor::StateCentricView::SExtendableNode::ResetCachedNodeAndLayout

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 243 · prototype

```
void UE::StateTree::Editor::StateCentricView::SExtendableNode::ResetCachedNodeAndLayout()
```

[Разбор связанной реализации](symbols-0750.md#sym-749129)

Комментарий исходника

```
Resets values stored during node construction, used to ensure a blank state when LOD changes
```

<a id="sym-749147"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 333 · function

```
UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams(TSharedRef<SExtendableNode> InAddNode,TSharedPtr<SWidget> InExtensionWidget)
```

AST · строки 333–337

```
334 Инициализирует — : AddNode(InAddNode) , ExtensionWidget(InExtensionWidget)
336 Пустое тело функции.
```

<a id="sym-749148"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 339 · prototype

```
UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams()
```

Явное объявление · строки 339–339

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749149"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 340 · prototype

```
UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams(const FScopedExtensionAddNodeParams &)
```

Явное объявление · строки 340–340

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749150"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 341 · prototype

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::operator =(const FScopedExtensionAddNodeParams &)
```

Явное объявление · строки 341–341

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-749151"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 342 · prototype

```
UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::FScopedExtensionAddNodeParams(FScopedExtensionAddNodeParams &&)
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-749152"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 343 · prototype

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::operator =(FScopedExtensionAddNodeParams &&)
```

Явное объявление · строки 343–343

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-749153"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::~FScopedExtensionAddNodeParams

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 345 · function

```
UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::~FScopedExtensionAddNodeParams()
```

AST · строки 345–351

```
347 Если (ensure(AddNode))
349   Вызывает AddNode->AddExtension(ExtensionWidget.ToSharedRef(), *this)
```

<a id="sym-749154"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetLocation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 355 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetLocation(const EExtensionLocation InLocation)
```

Границы Ctags · строки 355–359

```
357 Записывает в Location значение InLocation
358 Возвращает *this
```

<a id="sym-749155"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAddLocationBehavior

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 361 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAddLocationBehavior(const EExtensionAddLocationBehavior InAddLocationBehavior)
```

Границы Ctags · строки 361–365

```
363 Записывает в AddLocationBehavior значение InAddLocationBehavior
364 Возвращает *this
```

<a id="sym-749156"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAddIndex

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 367 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAddIndex(const int8 InAddIndex)
```

Границы Ctags · строки 367–371

```
369 Записывает в AddIndex значение InAddIndex
370 Возвращает *this
```

<a id="sym-749157"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAutoSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 373 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetAutoSize()
```

Границы Ctags · строки 373–377

```
375 Записывает в LayoutInfo.SizeParam значение FAuto()
376 Возвращает *this
```

<a id="sym-749158"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetFillSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 379 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetFillSize(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 379–383

```
381 Записывает в LayoutInfo.SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
382 Возвращает *this
```

<a id="sym-749159"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetFillContentSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 385 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetFillContentSize(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 385–389

```
387 Записывает в LayoutInfo.SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
388 Возвращает *this
```

<a id="sym-749160"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetMinSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 391 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetMinSize(TAttribute<float> InMinSize)
```

Границы Ctags · строки 391–395

```
393 Записывает в LayoutInfo.MinSize значение MoveTemp(InMinSize)
394 Возвращает *this
```

<a id="sym-749161"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetMaxSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 397 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetMaxSize(TAttribute<float> InMaxSize)
```

Границы Ctags · строки 397–401

```
399 Записывает в LayoutInfo.MaxSize значение MoveTemp(InMaxSize)
400 Возвращает *this
```

<a id="sym-749162"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 403 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetPadding(TAttribute<FMargin> InPadding)
```

Границы Ctags · строки 403–407

```
405 Записывает в LayoutInfo.Padding значение MoveTemp(InPadding)
406 Возвращает *this
```

<a id="sym-749163"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetHAlign

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 409 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetHAlign(TOptional<EHorizontalAlignment> InHAlign)
```

Границы Ctags · строки 409–413

```
411 Записывает в LayoutInfo.HAlign значение MoveTemp(InHAlign)
412 Возвращает *this
```

<a id="sym-749164"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetVAlign

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 415 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetVAlign(TOptional<EVerticalAlignment> InVAlign)
```

Границы Ctags · строки 415–419

```
417 Записывает в LayoutInfo.VAlign значение MoveTemp(InVAlign)
418 Возвращает *this
```

<a id="sym-749165"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 421 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterSizeRule(TAttribute<SSplitter::ESizeRule> InSplitterSizeRule)
```

Границы Ctags · строки 421–425

```
423 Записывает в LayoutInfo.SplitterSizeRule значение MoveTemp(InSplitterSizeRule)
424 Возвращает *this
```

<a id="sym-749166"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 427 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterValue(TAttribute<float> InSplitterValue)
```

Границы Ctags · строки 427–431

```
429 Записывает в LayoutInfo.SplitterValue значение MoveTemp(InSplitterValue)
430 Возвращает *this
```

<a id="sym-749167"></a>

## UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterOnSlotResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 433 · function

```
FScopedExtensionAddNodeParams & UE::StateTree::Editor::StateCentricView::FScopedExtensionAddNodeParams::SetSplitterOnSlotResized(TOptional<SSplitter::FOnSlotResized> InSplitterOnSlotResized)
```

Границы Ctags · строки 433–437

```
435 Записывает в LayoutInfo.SplitterOnSlotResized значение MoveTemp(InSplitterOnSlotResized)
436 Возвращает *this
```

<a id="sym-749168"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 453 · function

```
UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo(TSharedRef<SExtendableNode> InAddNode)
```

AST · строки 453–458

```
454 Инициализирует — : AddNode(InAddNode) , bCanRestore(false)
457 Записывает в PrevAddSizeInfo значение AddNode->MainNodeLayoutInfo
```

<a id="sym-749169"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 462 · prototype

```
UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo()
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749170"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 463 · function

```
UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo(const FScopedMainNodeLayoutInfo & Other)
```

AST · строки 463–466

```
465 Записывает в *this значение Other
```

<a id="sym-749171"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 468 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::operator =(const FScopedMainNodeLayoutInfo & Other)
```

Границы Ctags · строки 468–476

```
471 Записывает в bCanRestore значение true
472 Записывает в AddNode значение Other.AddNode
473 Записывает в PrevAddSizeInfo значение Other.PrevAddSizeInfo
475 Возвращает *this
```

<a id="sym-749172"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 478 · prototype

```
UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::FScopedMainNodeLayoutInfo(FScopedMainNodeLayoutInfo && Other)
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-749173"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 479 · prototype

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::operator =(FScopedMainNodeLayoutInfo && Other)
```

Явное объявление · строки 479–479

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-749174"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::~FScopedMainNodeLayoutInfo

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 481 · function

```
UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::~FScopedMainNodeLayoutInfo()
```

AST · строки 481–487

```
483 Если (ensure(AddNode) && bCanRestore)
485   Записывает в AddNode->MainNodeLayoutInfo значение PrevAddSizeInfo
```

<a id="sym-749175"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetAutoSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 491 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetAutoSize()
```

Границы Ctags · строки 491–495

```
493 Записывает в AddNode->MainNodeLayoutInfo.SizeParam значение FAuto()
494 Возвращает *this
```

<a id="sym-749176"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetFillSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 497 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetFillSize(TAttribute<float> InStretchCoefficient)
```

Границы Ctags · строки 497–501

```
499 Записывает в AddNode->MainNodeLayoutInfo.SizeParam значение FStretch(MoveTemp(InStretchCoefficient))
500 Возвращает *this
```

<a id="sym-749177"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetFillContentSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 503 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetFillContentSize(TAttribute<float> InStretchCoefficient,TAttribute<float> InShrinkStretchCoefficient=TAttribute<float> ())
```

Границы Ctags · строки 503–507

```
505 Записывает в AddNode->MainNodeLayoutInfo.SizeParam значение FStretchContent(MoveTemp(InStretchCoefficient), MoveTemp(InShrinkStretchCoefficient))
506 Возвращает *this
```

<a id="sym-749178"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetMinSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 509 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetMinSize(TAttribute<float> InMinSize)
```

Границы Ctags · строки 509–513

```
511 Записывает в AddNode->MainNodeLayoutInfo.MinSize значение MoveTemp(InMinSize)
512 Возвращает *this
```

<a id="sym-749179"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetMaxSize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 515 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetMaxSize(TAttribute<float> InMaxSize)
```

Границы Ctags · строки 515–519

```
517 Записывает в AddNode->MainNodeLayoutInfo.MaxSize значение MoveTemp(InMaxSize)
518 Возвращает *this
```

<a id="sym-749180"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 521 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetPadding(TAttribute<FMargin> InPadding)
```

Границы Ctags · строки 521–525

```
523 Записывает в AddNode->MainNodeLayoutInfo.Padding значение MoveTemp(InPadding)
524 Возвращает *this
```

<a id="sym-749181"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetHAlign

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 527 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetHAlign(TOptional<EHorizontalAlignment> InHAlign)
```

Границы Ctags · строки 527–531

```
529 Записывает в AddNode->MainNodeLayoutInfo.HAlign значение MoveTemp(InHAlign)
530 Возвращает *this
```

<a id="sym-749182"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetVAlign

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 533 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetVAlign(TOptional<EVerticalAlignment> InVAlign)
```

Границы Ctags · строки 533–537

```
535 Записывает в AddNode->MainNodeLayoutInfo.VAlign значение MoveTemp(InVAlign)
536 Возвращает *this
```

<a id="sym-749183"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetOverlayOffset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 539 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetOverlayOffset(int32 InOverlayOffset)
```

Границы Ctags · строки 539–543

```
541 Записывает в AddNode->MainNodeLayoutInfo.OverlayOffset значение InOverlayOffset
542 Возвращает *this
```

<a id="sym-749184"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 545 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterSizeRule(TAttribute<SSplitter::ESizeRule> InSplitterSizeRule)
```

Границы Ctags · строки 545–549

```
547 Записывает в AddNode->MainNodeLayoutInfo.SplitterSizeRule значение MoveTemp(InSplitterSizeRule)
548 Возвращает *this
```

<a id="sym-749185"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 551 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterValue(TAttribute<float> InSplitterValue)
```

Границы Ctags · строки 551–555

```
553 Записывает в AddNode->MainNodeLayoutInfo.SplitterValue значение MoveTemp(InSplitterValue)
554 Возвращает *this
```

<a id="sym-749186"></a>

## UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterOnSlotResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/Layout/SExtendableNode.h, строка 557 · function

```
FScopedMainNodeLayoutInfo & UE::StateTree::Editor::StateCentricView::FScopedMainNodeLayoutInfo::SetSplitterOnSlotResized(TOptional<SSplitter::FOnSlotResized> InSplitterOnSlotResized)
```

Границы Ctags · строки 557–561

```
559 Записывает в AddNode->MainNodeLayoutInfo.SplitterOnSlotResized значение MoveTemp(InSplitterOnSlotResized)
560 Возвращает *this
```

<a id="sym-749187"></a>

## UStateCentricViewPerUserSettings::UStateCentricViewPerUserSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.cpp, строка 9 · function

```
UStateCentricViewPerUserSettings::UStateCentricViewPerUserSettings()
```

AST · строки 9–19

```
11 Объявляет — FStateCentricViewPerUserSetting DefaultPerUserSettings;
12 Записывает в DefaultPerUserSettings.ParentHireachyLOD значение EExtendableNodeLOD::Minimal
13 Записывает в DefaultPerUserSettings.InTransitionViewLOD значение EExtendableNodeLOD::Minimal
14 Записывает в DefaultPerUserSettings.OutTransitionLOD значение EExtendableNodeLOD::Full
16 Записывает в DefaultPerUserSettings.NumParentsShown значение 2
17 Записывает в DefaultPerUserSettings.bHideParentTransitions значение false
18 Вызывает PerSchemaSettings.Emplace(UStateTreeSchema::StaticClass(), DefaultPerUserSettings)
```

<a id="sym-749188"></a>

## UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.cpp, строка 21 · function

```
const FStateCentricViewPerUserSetting & UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(const FStateTreeViewModel * ViewModel)
```

Границы Ctags · строки 21–36

```
23 Если (ViewModel)
25   Если (const UStateTree* StateTree = ViewModel->GetStateTree())
27     Если (const UStateTreeSchema* Schema = StateTree->GetSchema())
29       Объявляет — const TSubclassOf<UStateTreeSchema> SchemaClass = Schema->GetClass();
30       Возвращает UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(SchemaClass)
35 Возвращает UStateCentricViewPerUserSettings::Get().PerSchemaSettings[UStateTreeSchema::StaticClass()]
```

<a id="sym-749189"></a>

## UStateCentricViewPerUserSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.cpp, строка 40 · function

```
FText UStateCentricViewPerUserSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateCentricViewPerUserSettingsName", "State Centric View Per User". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает NSLOCTEXT("StateTreeEditor", "StateCentricViewPerUserSettingsName", "State Centric View Per User")
```

<a id="sym-749190"></a>

## UStateCentricViewPerUserSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.cpp, строка 45 · function

```
FText UStateCentricViewPerUserSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateCentricViewPerUserSettingsDescription", "Experimental. Configure per user options for state centric view.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает NSLOCTEXT("StateTreeEditor", "StateCentricViewPerUserSettingsDescription", "Experimental. Configure per user options for state centric view.")
```

<a id="sym-749191"></a>

## UStateCentricViewPerUserSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.cpp, строка 52 · function

```
FName UStateCentricViewPerUserSettings::GetCategoryName() const
```

AST · строки 52–56

```
55 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-749192"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnStateCentricViewLOD_Changed,TOptional<EExtendableNodeLOD>)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateCentricViewLOD_Changed,TOptional<EExtendableNodeLOD>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-749193"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnStateCentricViewIntValue_Changed,TOptional<uint32>)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateCentricViewIntValue_Changed,TOptional<uint32>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-749194"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnStateCentricViewBoolValue_Changed,TOptional<bool>)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateCentricViewBoolValue_Changed,TOptional<bool>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-749195"></a>

## FStateCentricViewPerUserSetting::GetParentHireachyLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 56 · function

```
UE_API TOptional<EExtendableNodeLOD> FStateCentricViewPerUserSetting::GetParentHireachyLOD() const
```

AST · строки 56–59

```
58 Возвращает ParentHireachyLOD
```

<a id="sym-749196"></a>

## FStateCentricViewPerUserSetting::GetInTransitionLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 61 · function

```
UE_API TOptional<EExtendableNodeLOD> FStateCentricViewPerUserSetting::GetInTransitionLOD() const
```

AST · строки 61–64

```
63 Возвращает InTransitionViewLOD
```

<a id="sym-749197"></a>

## FStateCentricViewPerUserSetting::GetOutTransitionLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 66 · function

```
UE_API TOptional<EExtendableNodeLOD> FStateCentricViewPerUserSetting::GetOutTransitionLOD() const
```

AST · строки 66–69

```
68 Возвращает OutTransitionLOD
```

<a id="sym-749198"></a>

## FStateCentricViewPerUserSetting::GetNumParentsShown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 71 · function

```
UE_API TOptional<uint32> FStateCentricViewPerUserSetting::GetNumParentsShown() const
```

AST · строки 71–74

```
73 Возвращает NumParentsShown
```

<a id="sym-749199"></a>

## FStateCentricViewPerUserSetting::GetHideParentTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 76 · function

```
UE_API TOptional<bool> FStateCentricViewPerUserSetting::GetHideParentTransitions() const
```

AST · строки 76–79

```
78 Возвращает bHideParentTransitions
```

<a id="sym-749200"></a>

## FStateCentricViewPerUserSetting::SetParentHireachyLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 81 · function

```
UE_API void FStateCentricViewPerUserSetting::SetParentHireachyLOD(TOptional<EExtendableNodeLOD> InLOD)
```

AST · строки 81–90

```
83 Вызывает ensure(!InLOD || InLOD.GetValue() == EExtendableNodeLOD::Collapsed || InLOD.GetValue() == EExtendableNodeLOD::Minimal || InLOD.GetValue() == EExtendableNodeLOD::Full)
88 Записывает в ParentHireachyLOD значение InLOD
89 Вызывает OnParentHireachyLOD_Changed.Broadcast(ParentHireachyLOD)
```

<a id="sym-749201"></a>

## FStateCentricViewPerUserSetting::SetInTransitionLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 92 · function

```
UE_API void FStateCentricViewPerUserSetting::SetInTransitionLOD(TOptional<EExtendableNodeLOD> InLOD)
```

AST · строки 92–101

```
94 Вызывает ensure(!InLOD || InLOD.GetValue() == EExtendableNodeLOD::Hidden || InLOD.GetValue() == EExtendableNodeLOD::Minimal || InLOD.GetValue() == EExtendableNodeLOD::Full)
99 Записывает в InTransitionViewLOD значение InLOD
100 Вызывает OnInTransitionViewLOD_Changed.Broadcast(InTransitionViewLOD)
```

<a id="sym-749202"></a>

## FStateCentricViewPerUserSetting::SetOutTransitionLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 103 · function

```
UE_API void FStateCentricViewPerUserSetting::SetOutTransitionLOD(TOptional<EExtendableNodeLOD> InLOD)
```

AST · строки 103–112

```
105 Вызывает ensure(!InLOD || InLOD.GetValue() == EExtendableNodeLOD::Hidden || InLOD.GetValue() == EExtendableNodeLOD::Minimal || InLOD.GetValue() == EExtendableNodeLOD::Full)
110 Записывает в OutTransitionLOD значение InLOD
111 Вызывает OnOutTransitionViewLOD_Changed.Broadcast(OutTransitionLOD)
```

<a id="sym-749203"></a>

## FStateCentricViewPerUserSetting::SetNumParentsShown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 114 · function

```
UE_API void FStateCentricViewPerUserSetting::SetNumParentsShown(TOptional<uint32> InNumParentShown)
```

AST · строки 114–121

```
116 Если (NumParentsShown != InNumParentShown)
118   Записывает в NumParentsShown значение InNumParentShown
119   Вызывает OnNumParentsShownChanged.Broadcast(NumParentsShown)
```

<a id="sym-749204"></a>

## FStateCentricViewPerUserSetting::SetHideParentTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 123 · function

```
UE_API void FStateCentricViewPerUserSetting::SetHideParentTransitions(TOptional<bool> bInHideParentTransitions)
```

AST · строки 123–130

```
125 Если (bHideParentTransitions != bInHideParentTransitions)
127   Записывает в bHideParentTransitions значение bInHideParentTransitions
128   Вызывает OnHideParentTransitionsChanged.Broadcast(bHideParentTransitions)
```

<a id="sym-749205"></a>

## UStateCentricViewPerUserSettings::UStateCentricViewPerUserSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 162 · prototype

```
UStateCentricViewPerUserSettings::UStateCentricViewPerUserSettings()
```

[Разбор связанной реализации](symbols-0750.md#sym-749187)

<a id="sym-749206"></a>

## UStateCentricViewPerUserSettings::Get

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 164 · function

```
UE_API const UStateCentricViewPerUserSettings & UStateCentricViewPerUserSettings::Get()
```

Границы Ctags · строки 164–167

```
166 Возвращает *GetDefault<UStateCentricViewPerUserSettings>()
```

<a id="sym-749207"></a>

## UStateCentricViewPerUserSettings::GetMutable

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 169 · function

```
UE_API UStateCentricViewPerUserSettings & UStateCentricViewPerUserSettings::GetMutable()
```

Границы Ctags · строки 169–172

```
171 Возвращает *GetMutableDefault<UStateCentricViewPerUserSettings>()
```

<a id="sym-749208"></a>

## UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 174 · prototype

```
UE_API const FStateCentricViewPerUserSetting & UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(const FStateTreeViewModel * ViewModel)
```

[Разбор связанной реализации](symbols-0750.md#sym-749188)

<a id="sym-749209"></a>

## UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 176 · function

```
UE_API const FStateCentricViewPerUserSetting & UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(const TSubclassOf<UStateTreeSchema> InSchema)
```

Границы Ctags · строки 176–184

```
178 Если (const FStateCentricViewPerUserSetting* SchemaSettings = UStateCentricViewPerUserSettings::Get().PerSchemaSettings.Find(TSoftClassPtr<UStateTreeSchema>(InSchema)))
180   Возвращает *SchemaSettings
183 Возвращает UStateCentricViewPerUserSettings::Get().PerSchemaSettings[UStateTreeSchema::StaticClass()]
```

<a id="sym-749210"></a>

## UStateCentricViewPerUserSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 196 · prototype

```
UE_API FText UStateCentricViewPerUserSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749189)

Комментарий исходника

```
~ Begin UDeveloperSettings Interface
```

<a id="sym-749211"></a>

## UStateCentricViewPerUserSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 197 · prototype

```
UE_API FText UStateCentricViewPerUserSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749190)

<a id="sym-749212"></a>

## UStateCentricViewPerUserSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewPerUserSettings.h, строка 202 · prototype

```
UE_API FName UStateCentricViewPerUserSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749191)

Комментарий исходника

```
~ Begin UDeveloperSettings Interface
```

<a id="sym-749213"></a>

## UStateCentricViewSettings::UStateCentricViewSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 16 · function

```
UStateCentricViewSettings::UStateCentricViewSettings()
```

AST · строки 16–19

```
18 Вызывает PerSchemaSettings.Emplace(UStateTreeSchema::StaticClass(), FStateCentricViewPerSchemaSetting())
```

<a id="sym-749214"></a>

## UStateCentricViewSettings::IsStateCentricViewEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 21 · function

```
bool UStateCentricViewSettings::IsStateCentricViewEnabled()
```

AST · строки 21–24

```
23 Возвращает bEnableStateCentricView
```

<a id="sym-749215"></a>

## UStateCentricViewSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 26 · function

```
const FStateCentricViewPerSchemaSetting & UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(const FStateTreeViewModel * ViewModel)
```

Границы Ctags · строки 26–41

```
28 Если (ViewModel)
30   Если (const UStateTree* StateTree = ViewModel->GetStateTree())
32     Если (const UStateTreeSchema* Schema = StateTree->GetSchema())
34       Объявляет — const TSubclassOf<UStateTreeSchema> SchemaClass = Schema->GetClass();
35       Возвращает UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(SchemaClass)
40 Возвращает UStateCentricViewSettings::Get().PerSchemaSettings[UStateTreeSchema::StaticClass()]
```

<a id="sym-749216"></a>

## UStateCentricViewSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 45 · function

```
FText UStateCentricViewSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateCentricViewSettingsName", "State Centric View". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает NSLOCTEXT("StateTreeEditor", "StateCentricViewSettingsName", "State Centric View")
```

<a id="sym-749217"></a>

## UStateCentricViewSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 50 · function

```
FText UStateCentricViewSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "StateCentricViewSettingsDescription", "Experimental. Configure options for state centric view.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает NSLOCTEXT("StateTreeEditor", "StateCentricViewSettingsDescription", "Experimental. Configure options for state centric view.")
```

<a id="sym-749218"></a>

## UStateCentricViewSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.cpp, строка 57 · function

```
FName UStateCentricViewSettings::GetCategoryName() const
```

AST · строки 57–61

```
60 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-749219"></a>

## UStateCentricViewSettings::UStateCentricViewSettings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 90 · prototype

```
UStateCentricViewSettings::UStateCentricViewSettings()
```

[Разбор связанной реализации](symbols-0750.md#sym-749213)

<a id="sym-749220"></a>

## UStateCentricViewSettings::Get

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 92 · function

```
UE_API const UStateCentricViewSettings & UStateCentricViewSettings::Get()
```

Границы Ctags · строки 92–95

```
94 Возвращает *GetDefault<UStateCentricViewSettings>()
```

<a id="sym-749221"></a>

## UStateCentricViewSettings::GetMutable

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 97 · function

```
UE_API UStateCentricViewSettings & UStateCentricViewSettings::GetMutable()
```

Границы Ctags · строки 97–100

```
99 Возвращает *GetMutableDefault<UStateCentricViewSettings>()
```

<a id="sym-749222"></a>

## UStateCentricViewSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 102 · prototype

```
UE_API const FStateCentricViewPerSchemaSetting & UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(const FStateTreeViewModel * ViewModel)
```

[Разбор связанной реализации](symbols-0750.md#sym-749215)

<a id="sym-749223"></a>

## UStateCentricViewSettings::GetSchemaSettingsDefaultFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 104 · function

```
UE_API const FStateCentricViewPerSchemaSetting & UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(const TSubclassOf<UStateTreeSchema> InSchema)
```

Границы Ctags · строки 104–112

```
106 Если (const FStateCentricViewPerSchemaSetting* SchemaSettings = UStateCentricViewSettings::Get().PerSchemaSettings.Find(TSoftClassPtr<UStateTreeSchema>(InSchema)))
108   Возвращает *SchemaSettings
111 Возвращает UStateCentricViewSettings::Get().PerSchemaSettings[UStateTreeSchema::StaticClass()]
```

<a id="sym-749224"></a>

## UStateCentricViewSettings::IsStateCentricViewEnabled

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 124 · prototype

```
UE_API bool UStateCentricViewSettings::IsStateCentricViewEnabled()
```

[Разбор связанной реализации](symbols-0750.md#sym-749214)

Комментарий исходника

```
Static version of state centric enabled check, exists to hide based on edit condition
```

<a id="sym-749225"></a>

## UStateCentricViewSettings::GetSectionText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 130 · prototype

```
UE_API FText UStateCentricViewSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749216)

Комментарий исходника

```
~ Begin UDeveloperSettings Interface
```

<a id="sym-749226"></a>

## UStateCentricViewSettings::GetSectionDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 131 · prototype

```
UE_API FText UStateCentricViewSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749217)

<a id="sym-749227"></a>

## UStateCentricViewSettings::GetCategoryName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/StateCentricViewSettings.h, строка 136 · prototype

```
UE_API FName UStateCentricViewSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749218)

Комментарий исходника

```
~ Begin UDeveloperSettings Interface
```

<a id="sym-749228"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.cpp, строка 31 · function

```
void UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 31–157

```
36 Если (ViewState.IsValid())
39   Если (const UStateTreeState* FakeTranstionInfoState = GetFakeTranstionInfoState())
41     Записывает в StateBrush значение FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(ViewModel.ToSharedRef(), FakeTranstionInfoState)
43     Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetPadding(FMargin(0.0));
46     Объявляет — TSharedRef<SWidget> FakeTranstionInfoStateTopExtension = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(StateBrush->GetSlateBrush()) ] + SOverlay::Slot() [ FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), FakeTranstionInfoState) ] + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(FakeTranstionInfoState)) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(FakeTranstionInfoState->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).bWordWrapTransitionStates) ] ];
83     Вызывает AddExtension(FakeTranstionInfoStateTopExtension) .SetLocation(EExtensionLocation::Top) .SetAutoSize() .SetPadding(FMargin(0.0, 0.0, 0.0, 4.0))
90   Объявляет — const float TransitionNodeBridgeWidth = UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).TransitionNodeBridgeWidth;
91   Объявляет — const float TransitionNodeBridgeHalfWidth = TransitionNodeBridgeWidth / 2.0f;
93   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetFillSize(1.0f) .SetPadding(FMargin(0.0));
97   Объявляет — TSharedRef<SWidget> TransitionArrowExtension = SNew(SButton) .NormalPaddingOverride(FMargin(2.0, 4.0)) .PressedPaddingOverride(FMargin(2.0, 4.0)) .ContentPadding(FMargin(TransitionNodeBridgeHalfWidth - 6.0f, 0.0f, TransitionNodeBridgeHalfWidth - 6.0f, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .DesiredSizeOverride(FVector2D(10, 24)) .ColorAndOpacity(FStyleColors::Foreground) ] + SHorizontalBox::Slot() .Padding(FMargin(-8.0, 0.0, 0.0, 0.0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .DesiredSizeOverride(FVector2D(10, 24)) .ColorAndOpacity(FStyleColors::Foreground) ] ];
121   Объявляет — EExtensionLocation TransitionArrowLocation = GetTransitionDirection() == EStateTransitionDirection::In ? EExtensionLocation::Right : EExtensionLocation::Left;
125   Объявляет — FMargin TransitionArrowPadding = GetTransitionDirection() == EStateTransitionDirection::In ? FMargin(6.0, 0.0, -6.0, 0.0) : FMargin(-6.0, 0.0, 6.0, 0.0);
129   Вызывает AddExtension(TransitionArrowExtension) .SetLocation(TransitionArrowLocation) .SetVAlign(VAlign_Center) .SetAutoSize() .SetPadding(TransitionArrowPadding)
138   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetPadding(FMargin(4.0));
141   Объявляет — FMargin TransitionArrowPadding = GetTransitionDirection() == EStateTransitionDirection::In ? FMargin(0.0, 0.0, 4.0 + TransitionNodeBridgeWidth, 0.0) : FMargin(4.0 + TransitionNodeBridgeWidth, 0.0, 0.0, 0.0);
145   Объявляет — const FSlateBrush* SubNodeBackgroundBrush = FStateCentricViewUtils::GetSubNodeBackground();
147   Объявляет — TSharedPtr<SWidget> SubNodeBackground = SNew(SBorder) .BorderImage(SubNodeBackgroundBrush) .Visibility(EVisibility::HitTestInvisible);
151   Вызывает AddExtension(SubNodeBackground.ToSharedRef()) .SetLocation(EExtensionLocation::Background) .SetAddLocationBehavior(EExtensionAddLocationBehavior::OverlayEntireNode) .SetPadding(TransitionArrowPadding)
```

<a id="sym-749229"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.cpp, строка 159 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 159–198

```
161 Записывает в NodeBodyPadding значение FMargin(0.0, 0.0, 0.0, 0.0)
163 Если (ViewState.IsValid())
165   Записывает в NodeBodyPadding значение FMargin(0.0, 2.0, 0.0, 0.0)
167   Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(GetFakeTranstionInfoBrush()) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetFakeTranstionInfoText()) .ToolTipText(GetFakeTranstionInfoToolTipText()) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::Visible) .AutoWrapText(true) ] ]
197 Возвращает SNullWidget::NullWidget
```

<a id="sym-749230"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.cpp, строка 200 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 200–203

```
202 Возвращает SNullWidget::NullWidget
```

<a id="sym-749231"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetTransitionDirection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 30 · prototype

```
EStateTransitionDirection UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetTransitionDirection() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-749232"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 33 · prototype

```
const UStateTreeState * UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoState() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-749233"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoBrush

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 36 · prototype

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoBrush() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-749234"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 39 · prototype

```
FText UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoText() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-749235"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoToolTipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 42 · function

```
FText UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::GetFakeTranstionInfoToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FText::GetEmpty()
```

<a id="sym-749236"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 50 · prototype

```
void UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749228)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749237"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749229)

<a id="sym-749238"></a>

## UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SFakeTransitionInfoNode.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SFakeTransitionInfoNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749230)

<a id="sym-749239"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 28 · function

```
FName UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetNodeName() const
```

AST · строки 28–31

```
30 Возвращает NodeID
```

<a id="sym-749240"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetTransitionDirection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 33 · function

```
EStateTransitionDirection UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetTransitionDirection() const
```

AST · строки 33–36

```
35 Возвращает EStateTransitionDirection::Out
```

<a id="sym-749241"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 38 · function

```
const UStateTreeState * UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState() const
```

AST · строки 38–53

```
40 Объявляет — const UStateTreeState* RootState = nullptr;
41 Если (ViewState.IsValid())
43   Объявляет — auto SetRootState = [&RootState](UStateTreeState& ParentState) { RootState = &ParentState; return EStateTreeVisitor::Continue; };
49   Вызывает ViewModel->ForEachParent(ViewState.Get(), SetRootState)
52 Возвращает RootState
```

<a id="sym-749242"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState::__anon24d6c9310102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 44 · function

```
UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState::__anon24d6c9310102(UStateTreeState& ParentState)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [&RootState]
45 Записывает в RootState значение &ParentState
46 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749243"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoBrush

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 55 · function

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoBrush() const
```

AST · строки 55–58

```
57 Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
```

<a id="sym-749244"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 60 · function

```
FText UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoText() const
```

Возвращает результат LOCTEXT с аргументами "ImplicitRootTransitionNodeHeader", "Implict Transition To Root". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("ImplicitRootTransitionNodeHeader", "Implict Transition To Root")
```

<a id="sym-749245"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoToolTipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.cpp, строка 65 · function

```
FText UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ImplicitRootTransitionNodeToolTip" , "When no transitions exist. StateTree will automatically add an internal OnComplete transition to 'Root' to avoid getting stuck.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–69

```
67 Возвращает LOCTEXT("ImplicitRootTransitionNodeToolTip" , "When no transitions exist. StateTree will automatically add an internal OnComplete transition to 'Root' to avoid getting stuck.")
```

<a id="sym-749246"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 26 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749239)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749247"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetTransitionDirection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 32 · prototype

```
EStateTransitionDirection UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetTransitionDirection() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749240)

Комментарий исходника

```
~ Begin SFakeTransitionInfoNode Interface
```

<a id="sym-749248"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 33 · prototype

```
const UStateTreeState * UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoState() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749241)

<a id="sym-749249"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoBrush

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 34 · prototype

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoBrush() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749243)

<a id="sym-749250"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 35 · prototype

```
FText UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749244)

<a id="sym-749251"></a>

## UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoToolTipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SImplicitRootTransitionNode.h, строка 36 · prototype

```
FText UE::StateTree::Editor::StateCentricView::SImplicitRootTransitionNode::GetFakeTranstionInfoToolTipText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749245)

<a id="sym-749252"></a>

## UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::SLATE_BEGIN_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 38 · function

```
UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::SLATE_BEGIN_ARGS(STransitionBodyMouseCapture)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-749253"></a>

## UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::SLATE_DEFAULT_SLOT

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 39 · function

```
UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 39–50

```
45 Записывает в OnRightMouseButtonDownHandler значение InArgs._OnRightMouseButtonDown
46 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-749254"></a>

## UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::OnMouseButtonDown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 52 · function

```
FReply UE::StateTree::Editor::StateCentricView::STransitionBodyMouseCapture::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 52–61

```
54 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnRightMouseButtonDownHandler.IsBound() && IsDirectlyHovered())
58   Возвращает OnRightMouseButtonDownHandler.Execute(MyGeometry, MouseEvent)
60 Возвращает FReply::Unhandled()
```

<a id="sym-749255"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::~SMainStateTransitionExtensionNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 71 · function

```
UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::~SMainStateTransitionExtensionNode()
```

AST · строки 71–88

```
73 Если (ViewModel)
75   Если (UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData()))
77     Если (UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetExtension<UStateCentricViewEditorDataExtension>())
79       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.RemoveAll(this)
80       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.RemoveAll(this)
84   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().RemoveAll(this)
85   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().RemoveAll(this)
86   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().RemoveAll(this)
```

<a id="sym-749256"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 90 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 90–123

```
92 Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
93 Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
96 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.RemoveAll(this)
97 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.RemoveAll(this)
98 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().RemoveAll(this)
99 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().RemoveAll(this)
100 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().RemoveAll(this)
102 Объявляет — TOptional<EExtendableNodeLOD> TransitionViewUserSetLOD;
103 Если (TransitionDirection == EStateTransitionDirection::In)
105   Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.AddSP(this, &SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged)
106   Записывает в TransitionViewUserSetLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD()
108 Иначе
108   Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
110     Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.AddSP(this, &SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged)
111     Записывает в TransitionViewUserSetLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD()
115 Если (TransitionViewUserSetLOD)
117   Записывает в CurrentLOD значение TransitionViewUserSetLOD.GetValue()
120 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().AddSP(this, &SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
121 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().AddSP(this, &SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
122 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().AddSP(this, &SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
```

<a id="sym-749257"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 125 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 125–166

```
128 Если (InLOD != EExtendableNodeLOD::Hidden && InLOD != EExtendableNodeLOD::Collapsed)
130   Записывает в StateOutlineBrush значение FStateCentricViewUtils::MakeStateOutline(ViewModel.ToSharedRef(), ViewState.Get())
132   Объявляет — TSharedPtr<SWidget> StateColorOutline = SNew(SBorder) .BorderImage(StateOutlineBrush->GetSlateBrush()) .Visibility(EVisibility::HitTestInvisible);
136   Вызывает AddExtension(StateColorOutline.ToSharedRef()) .SetLocation(EExtensionLocation::Foreground) .SetPadding(FMargin(0.0, 0.0, 0.0, 0.0))
142 Если (InLOD == EExtendableNodeLOD::Hidden)
144   Записывает в StateBackgroundBrush значение FStateCentricViewUtils::MakeStateCollapsedBackground(ViewModel.ToSharedRef(), ViewState.Get())
146   Объявляет — TSharedPtr<SWidget> StateColorBackground = SNew(SBorder) .BorderImage(StateBackgroundBrush->GetSlateBrush()) .Visibility(EVisibility::HitTestInvisible);
150   Объявляет — double PaddingBackgroundSize = 16.0;
152   Объявляет — FMargin StateBackgroundPadding;
153   Если (TransitionDirection == EStateTransitionDirection::In)
155     Записывает в StateBackgroundPadding значение FMargin(-2.0 + PaddingBackgroundSize, 4.0, 2.0, 4.0)
157   Иначе
157     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
159       Записывает в StateBackgroundPadding значение FMargin(2.0, 4.0, -2.0 + PaddingBackgroundSize, 4.0)
162   Вызывает AddExtension(StateColorBackground.ToSharedRef()) .SetLocation(EExtensionLocation::Background) .SetPadding(StateBackgroundPadding)
```

<a id="sym-749258"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 168 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 168–304

```
170 Если (ViewState.IsValid())
172   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
173   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
175   Вызывает UpdateHideButtonAttributes()
177   Если (TransitionDirection == EStateTransitionDirection::In)
179     Записывает в StateCentricEditorData->InTransitionSplitterSizeRule значение StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD() == EExtendableNodeLOD::Hidden ? SSplitter::ESizeRule::SizeToContent : SSplitter::ESizeRule::FractionOfParent
183   Иначе
183     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
185       Записывает в StateCentricEditorData->OutTransitionSplitterSizeRule значение StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD() == EExtendableNodeLOD::Hidden ? SSplitter::ESizeRule::SizeToContent : SSplitter::ESizeRule::FractionOfParent
190   Операция — SAssignNew(HideButton, SButton) .OnClicked(this, &SMainStateTransitionExtensionNode::HandleOnCollapseClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("NoBorder")) .ContentPadding(FMargin()) [ SNew(SImage) .Image(&FAppStyle::Get().GetWidgetStyle<FExpandableAreaStyle>("ExpandableArea").CollapsedImage) .RenderTransform(this, &SMainStateTransitionExtensionNode::GetHideButtonRenderTransform) .ColorAndOpacity(this, &SMainStateTransitionExtensionNode::GetHideButtonColor) ]
202   Если (InLOD == EExtendableNodeLOD::Hidden)
204     Возвращает SNew(SOverlay) + SOverlay::Slot() [ // Setting background brush 32 px as it must be able to contain the child button + padding // Otherwise splitter layout calculation will be uneven. We rely on fixed 32px size to be in sync with parents when hidden. SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .ColorAndOpacity(FStyleColors::Transparent) .DesiredSizeOverride(FVector2D(32.0f, 28.0f)) ] + SOverlay::Slot() .HAlign(HideButtonAlignment) .VAlign(VAlign_Center) .Padding(MakeAttributeSP(this, &SMainStateTransitionExtensionNode::GetHideButtonPadding)) [ HideButton.ToSharedRef() ]
223   Объявляет — TArray<FStateTreeTransition*> StateTransitions;
224   Объявляет — EHorizontalAlignment HeaderAlignment = HAlign_Left;
225   Объявляет — FMargin HeaderPadding;
226   Объявляет — FText HeaderText;
227   Если (TransitionDirection == EStateTransitionDirection::In)
229     Записывает в StateTransitions значение ViewModel->GetStateInTransitions(ViewState.Get())
230     Записывает в HeaderAlignment значение HAlign_Left
231     Записывает в HeaderPadding значение FMargin(12.0, 0.0, 2.0, 0.0)
232     Записывает в HeaderText значение LOCTEXT("TransitionHeaderIn", "IN ({0})")
234   Иначе
234     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
236       Записывает в StateTransitions значение ViewModel->GetStateOutTransitions(ViewState.Get())
237       Записывает в HeaderAlignment значение HAlign_Right
238       Записывает в HeaderPadding значение FMargin(2.0, 0.0, 12.0, 0.0)
239       Записывает в HeaderText значение LOCTEXT("TransitionHeaderOut", "OUT ({0})")
242   Записывает в HeaderText значение FText::Format(HeaderText, StateTransitions.Num())
244   Записывает в StateHeaderBackgroundBrush значение FStateCentricViewUtils::MakeStateHeaderBackground(ViewModel.ToSharedRef(), ViewState.Get(), FVector2f(32.0f, 28.0f))
246   Объявляет — TSharedPtr<SHorizontalBox> HeaderContentsBox;
248   Объявляет — TSharedRef<SOverlay> HeaderWidget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(StateHeaderBackgroundBrush->GetSlateBrush()) ] + SOverlay::Slot() [ SAssignNew(HeaderContentsBox, SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HeaderAlignment) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(HeaderPadding) [ SNew(STextBlock) .Text(HeaderText) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) ] ];
272   Если (InLOD == EExtendableNodeLOD::Full)
274     Операция — HeaderContentsBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(-8.0, 0.0, 8.0, 0.0)) [ SAssignNew(AddTransitionButton, SButton) .OnClicked(this, &SMainStateTransitionExtensionNode::HandleOnAddTransitionClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("NoBorder")) .ContentPadding(FMargin()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(this, &SMainStateTransitionExtensionNode::GetAddTransitionColor) ] ]
292   Операция — HeaderWidget->AddSlot() .HAlign(HideButtonAlignment) .VAlign(VAlign_Center) .Padding(MakeAttributeSP(this, &SMainStateTransitionExtensionNode::GetHideButtonPadding)) [ HideButton.ToSharedRef() ]
300   Возвращает HeaderWidget
303 Возвращает SNullWidget::NullWidget
```

<a id="sym-749259"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 306 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 306–340

```
308 Если (ViewState.IsValid())
310   Объявляет — TSubclassOf<UStateTreeSchema> SchemaClass = nullptr;
312   Если (const UStateTreeSchema* Schema = ViewModel->GetStateTreeSchema())
314     Записывает в SchemaClass значение Schema->GetClass()
317   Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(SchemaClass).bJustifyCentralViewTransitions)
319     Записывает в NodeBodySizeParam значение FStretchContent(1.0f)
322   Объявляет — TSharedRef<SWidget> TransitionsView = FStateCentricViewUtils::GenerateTransitionsViewWidget(InLOD, ViewModel.ToSharedRef(), ViewState.Get(), TransitionDirection);
327   Если (InLOD == EExtendableNodeLOD::Full)
329     Возвращает SNew(STransitionBodyMouseCapture) .OnRightMouseButtonDown(this, &SMainStateTransitionExtensionNode::HandleTransitionAreaRightClick) [ TransitionsView ]
336   Возвращает TransitionsView
339 Возвращает SNullWidget::NullWidget
```

<a id="sym-749260"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnCollapseClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 342 · function

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnCollapseClicked()
```

AST · строки 342–378

```
344 Если (ViewState.IsValid())
346   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
347   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
349   Если (TransitionDirection == EStateTransitionDirection::In)
351     Объявляет — bool bHidden = StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD().Get(EExtendableNodeLOD::Default) == EExtendableNodeLOD::Hidden;
353     Если (bHidden)
355       Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetInTransitionLOD({})
357     Иначе
359       Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetInTransitionLOD(EExtendableNodeLOD::Hidden)
362   Иначе
362     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
364       Объявляет — bool bHidden = StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD().Get(EExtendableNodeLOD::Default) == EExtendableNodeLOD::Hidden;
366       Если (bHidden)
368         Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetOutTransitionLOD({})
370       Иначе
372         Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetOutTransitionLOD(EExtendableNodeLOD::Hidden)
377 Возвращает FReply::Handled()
```

<a id="sym-749261"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnAddTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 380 · function

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnAddTransitionClicked()
```

AST · строки 380–388

```
382 Если (ViewState.IsValid())
384   Объявляет — FStateTreeTransition DefaultTransition = {};
385   Вызывает ViewModel->AddTransition(ViewState.Get(), DefaultTransition.Trigger, EStateTreeTransitionType::None)
387 Возвращает FReply::Handled()
```

<a id="sym-749262"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleTransitionAreaRightClick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 390 · function

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleTransitionAreaRightClick(const FGeometry &,const FPointerEvent & MouseEvent)
```

AST · строки 390–418

```
393 Если (!ViewState.IsValid())
395   Возвращает FReply::Unhandled()
398 Объявляет — FMenuBuilder MenuBuilder(/*bCloseAfterSelection=*/ true, /*InCommandList=*/ nullptr);
399 Вызывает MenuBuilder.AddWidget( SNew(SBox) .MinDesiredWidth(300.f) .MaxDesiredHeight(400.f) [ BuildTransitionStatePicker() ], FText::GetEmpty(), /*bNoIndent=*/ true)
409 Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() ? *MouseEvent.GetEventPath() : FWidgetPath();
410 Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
417 Возвращает FReply::Handled()
```

<a id="sym-749263"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::BuildTransitionStatePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 420 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::BuildTransitionStatePicker()
```

AST · строки 420–425

```
422 Возвращает SNew(UE::StateTree::Editor::SAddTransitionMenu) .OwnerState(ViewState.Get()) .ViewModel(ViewModel)
```

<a id="sym-749264"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 427 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged(TOptional<EExtendableNodeLOD> InLOD)
```

AST · строки 427–456

```
429 Вызывает UpdateHideButtonAttributes()
431 Если (ViewState.IsValid())
433   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
434   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
436   Объявляет — TOptional<EExtendableNodeLOD> TransitionViewLOD;
437   Если (TransitionDirection == EStateTransitionDirection::In)
439     Записывает в TransitionViewLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD()
441   Иначе
441     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
443       Записывает в TransitionViewLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD()
446   Если (TransitionViewLOD)
448     Вызывает RegenerateWidgetForLOD(TransitionViewLOD.GetValue())
450   Иначе
453     Вызывает RegenerateWidgetForLOD(Config.InitialLOD)
```

<a id="sym-749265"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 458 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged(const UStateTreeState *,const TSet<FGuid> &)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749266"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetAddTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 463 · function

```
FSlateColor UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetAddTransitionColor() const
```

AST · строки 463–466

```
465 Возвращает AddTransitionButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-749267"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 468 · function

```
FSlateColor UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonColor() const
```

AST · строки 468–471

```
470 Возвращает HideButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-749268"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::UpdateHideButtonAttributes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 473 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::UpdateHideButtonAttributes()
```

AST · строки 473–504

```
475 Если (ViewState.IsValid())
477   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
478   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
480   Объявляет — double IconWidth = 16.0;
481   Если (TransitionDirection == EStateTransitionDirection::In)
483     Объявляет — bool bHidden = StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD().Get(EExtendableNodeLOD::Default) == EExtendableNodeLOD::Hidden;
484     Записывает в HideButtonAlignment значение HAlign_Right
485     Записывает в HideButtonPadding значение bHidden ? FMargin(0.0, 0.0, 2.0 - IconWidth, 0.0) : FMargin(0.0, 0.0, 2.0, 0.0)
488     Записывает в HideButtonRenderTransform значение bHidden ? FSlateRenderTransform(FScale2D(-1, 1)) : FSlateRenderTransform()
492   Иначе
492     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
494       Объявляет — bool bHidden = StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD().Get(EExtendableNodeLOD::Default) == EExtendableNodeLOD::Hidden;
495       Записывает в HideButtonAlignment значение HAlign_Left
496       Записывает в HideButtonPadding значение bHidden ? FMargin(2.0, 0.0, 0.0, 0.0) : FMargin(2.0 + IconWidth, 0.0, 0.0, 0.0)
499       Записывает в HideButtonRenderTransform значение bHidden ? FSlateRenderTransform() : FSlateRenderTransform(FScale2D(-1, 1))
```

<a id="sym-749269"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonRenderTransform

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 506 · function

```
TOptional<FSlateRenderTransform> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonRenderTransform() const
```

AST · строки 506–509

```
508 Возвращает HideButtonRenderTransform
```

<a id="sym-749270"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 511 · function

```
FMargin UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonPadding() const
```

AST · строки 511–514

```
513 Возвращает HideButtonPadding
```

<a id="sym-749271"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonAlignment

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 516 · function

```
EHorizontalAlignment UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonAlignment() const
```

AST · строки 516–519

```
518 Возвращает HideButtonAlignment
```

<a id="sym-749272"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 527 · function

```
FName UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::GetNodeName() const
```

AST · строки 527–530

```
529 Возвращает NodeID
```

<a id="sym-749273"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 532 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 532–536

```
534 Записывает в TransitionDirection значение EStateTransitionDirection::In
535 Вызывает SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749274"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 544 · function

```
FName UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::GetNodeName() const
```

AST · строки 544–547

```
546 Возвращает NodeID
```

<a id="sym-749275"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.cpp, строка 549 · function

```
void UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 549–553

```
551 Записывает в TransitionDirection значение EStateTransitionDirection::Out
552 Вызывает SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749276"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 30 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749256)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749277"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 31 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749257)

<a id="sym-749278"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749258)

<a id="sym-749279"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749259)

<a id="sym-749280"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnCollapseClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 44 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnCollapseClicked()
```

[Разбор связанной реализации](symbols-0750.md#sym-749260)

Комментарий исходника

```
Callback for collapse button
```

<a id="sym-749281"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnAddTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 47 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnAddTransitionClicked()
```

[Разбор связанной реализации](symbols-0750.md#sym-749261)

Комментарий исходника

```
Callback for top right button
```

<a id="sym-749282"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleTransitionAreaRightClick

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 50 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleTransitionAreaRightClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0750.md#sym-749262)

Комментарий исходника

```
Callback for right-click anywhere in the body - opens an 'Add Transition' context menu.
```

<a id="sym-749283"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::BuildTransitionStatePicker

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::BuildTransitionStatePicker()
```

[Разбор связанной реализации](symbols-0750.md#sym-749263)

Комментарий исходника

```
Builds the state-picker widget embedded in the 'Add Transition' context menu.
```

<a id="sym-749284"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 56 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged(TOptional<EExtendableNodeLOD> InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749264)

Комментарий исходника

```
Callback for when LOD settings change
```

<a id="sym-749285"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 59 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::HandleOnTransitionsNumChanged(const UStateTreeState *,const TSet<FGuid> &)
```

[Разбор связанной реализации](symbols-0750.md#sym-749265)

Комментарий исходника

```
Callback for transtions added / removed
```

<a id="sym-749286"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetAddTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 62 · prototype

```
FSlateColor UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetAddTransitionColor() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749266)

Комментарий исходника

```
Minor UI / UX callbacks
```

<a id="sym-749287"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 63 · prototype

```
FSlateColor UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonColor() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749267)

<a id="sym-749288"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::UpdateHideButtonAttributes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 65 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::UpdateHideButtonAttributes()
```

[Разбор связанной реализации](symbols-0750.md#sym-749268)

<a id="sym-749289"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonPadding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 66 · prototype

```
FMargin UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonPadding() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749270)

<a id="sym-749290"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonAlignment

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 67 · prototype

```
EHorizontalAlignment UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonAlignment() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749271)

<a id="sym-749291"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonRenderTransform

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 68 · prototype

```
TOptional<FSlateRenderTransform> UE::StateTree::Editor::StateCentricView::SMainStateTransitionExtensionNode::GetHideButtonRenderTransform() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749269)

<a id="sym-749292"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 98 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749272)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749293"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 104 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749273)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749294"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 123 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749274)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749295"></a>

## UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SMainStateTransitionExtensionNode.h, строка 129 · prototype

```
void UE::StateTree::Editor::StateCentricView::SMainStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749275)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749296"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 28 · function

```
FName UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetNodeName() const
```

AST · строки 28–31

```
30 Возвращает NodeID
```

<a id="sym-749297"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetTransitionDirection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 33 · function

```
EStateTransitionDirection UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetTransitionDirection() const
```

AST · строки 33–36

```
35 Возвращает EStateTransitionDirection::In
```

<a id="sym-749298"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 38 · function

```
const UStateTreeState * UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoState() const
```

AST · строки 38–46

```
40 Если (ViewState.IsValid())
42   Возвращает ViewState->Parent
45 Возвращает nullptr
```

<a id="sym-749299"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoBrush

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 48 · function

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoBrush() const
```

AST · строки 48–51

```
50 Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TrySelectChildrenInOrder")
```

<a id="sym-749300"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 53 · function

```
FText UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoText() const
```

AST · строки 53–65

```
55 Если (ViewState.IsValid())
58   Если (const UStateTreeState* ParentState = ViewState->Parent)
60     Возвращает StaticEnum<EStateTreeStateSelectionBehavior>()->GetDisplayNameTextByValue((int64)ParentState->SelectionBehavior)
64 Возвращает FText::GetEmpty()
```

<a id="sym-749301"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoToolTipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.cpp, строка 67 · function

```
FText UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ParentSelectionNodeToolTip" , "Parent Selection Mode. This state be entered via parent section.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–71

```
69 Возвращает LOCTEXT("ParentSelectionNodeToolTip" , "Parent Selection Mode. This state be entered via parent section.")
```

<a id="sym-749302"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 26 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749296)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749303"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetTransitionDirection

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 32 · prototype

```
EStateTransitionDirection UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetTransitionDirection() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749297)

Комментарий исходника

```
~ Begin SFakeTransitionInfoNode Interface
```

<a id="sym-749304"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 33 · prototype

```
const UStateTreeState * UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoState() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749298)

<a id="sym-749305"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoBrush

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 34 · prototype

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoBrush() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749299)

<a id="sym-749306"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 35 · prototype

```
FText UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749300)

<a id="sym-749307"></a>

## UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoToolTipText

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentSelectionNode.h, строка 36 · prototype

```
FText UE::StateTree::Editor::StateCentricView::SParentSelectionNode::GetFakeTranstionInfoToolTipText() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749301)

<a id="sym-749308"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 31 · function

```
FName UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetNodeName() const
```

AST · строки 31–34

```
33 Возвращает NodeID
```

<a id="sym-749309"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 36 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST с фрагментами · строки 36–172

```
38 Вызывает ChildStateBrushes.Reset()
40 Если (ViewState.IsValid())
43   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
44   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
48   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized));
53   Объявляет — EExtendableNodeLOD TransitionsInLOD = InLOD == EExtendableNodeLOD::Collapsed ? EExtendableNodeLOD::Collapsed : EExtendableNodeLOD::Minimal;
54   Объявляет — TSharedRef<SWidget> InTransitionLeftExtension = SNew(SParentStateInTransitionExtensionNode, ViewModel.ToSharedRef(), ViewState.Get()) .Config({ .InitialLOD = TransitionsInLOD });
57   Вызывает AddExtension(InTransitionLeftExtension) .SetLocation(EExtensionLocation::SplitLeft) .SetSplitterSizeRule(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule)) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized))
64   Вызывает AddExtension( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))) .SetLocation(EExtensionLocation::SplitLeft) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized))
76   Объявляет — EExtendableNodeLOD TransitionsOutLOD = InLOD;
77   Объявляет — TSharedRef<SWidget> OutTransitionRightExtension = SNew(SParentStateOutTransitionExtensionNode, ViewModel.ToSharedRef(), ViewState.Get()) .Config({ .InitialLOD = TransitionsOutLOD });
80   Вызывает AddExtension(OutTransitionRightExtension) .SetLocation(EExtensionLocation::SplitRight) .SetSplitterSizeRule(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule)) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized))
87   Вызывает AddExtension( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))) .SetLocation(EExtensionLocation::SplitRight) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized))
97   Фрагмент с неоднозначным синтаксисом — FStateCentricViewUtils::AddChildStateFootnoteExtensions(InLOD, this, OUT ChildStateBrushes)
97   Операция — ;
100   Если (InLOD == EExtendableNodeLOD::Full)
102     Записывает в StateFootnoteBackgroundBrush значение FStateCentricViewUtils::MakeStateFootnoteBackground(ViewModel.ToSharedRef(), ViewState.Get())
104     Вызывает AddExtension( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))) .SetLocation(EExtensionLocation::Footnote) .SetPadding(FMargin(0, 0, 0, 0))
115   Объявляет — int32 ParentDepth = 0;
116   Объявляет — TArray<UStateTreeState*> CentralStateParents = ViewModel->GetStateParents(ViewModel->GetViewState());
117   Перебор — for (UStateTreeState* Parent : CentralStateParents)
119     Операция — ParentDepth++
120     Если (Parent->ID == ViewState->ID)
122       Выходит из ближайшего цикла или switch — break;
126   Объявляет — int32 OverlayOffset = (CentralStateParents.Num() - ParentDepth) * 5000;
128   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetOverlayOffset(OverlayOffset);
131   Если (InLOD == EExtendableNodeLOD::Full)
133     Записывает в StateOutlineBrush значение FStateCentricViewUtils::MakeStateOutlineMuted(ViewModel.ToSharedRef(), ViewState.Get())
135   Иначе
135     Если (InLOD == EExtendableNodeLOD::Minimal)
137       Записывает в StateOutlineBrush значение FStateCentricViewUtils::MakeStateHalfTopOutlineMuted(ViewModel.ToSharedRef(), ViewState.Get())
139     Иначе
139       Если (ensure(InLOD == EExtendableNodeLOD::Collapsed))
141         Записывает в StateOutlineBrush значение FStateCentricViewUtils::MakeStateHalfTopOutlineCollapsed(ViewModel.ToSharedRef(), ViewState.Get())
144   Объявляет — TSharedPtr<SWidget> StateColorOutline = SNew(SBorder) .BorderImage(StateOutlineBrush->GetSlateBrush()) .Visibility(EVisibility::HitTestInvisible);
148   Если (InLOD == EExtendableNodeLOD::Full)
150     Вызывает AddExtension(StateColorOutline.ToSharedRef()) .SetLocation(EExtensionLocation::Foreground)
153   Иначе
153     Если (ensure(InLOD == EExtendableNodeLOD::Collapsed || InLOD == EExtendableNodeLOD::Minimal))
156       Объявляет — EExtendableNodeLOD TransitionsInLOD = InLOD == EExtendableNodeLOD::Collapsed ? EExtendableNodeLOD::Collapsed : EExtendableNodeLOD::Minimal;
157       Объявляет — EExtendableNodeLOD TransitionsOutLOD = InLOD;
159       Объявляет — TArray<FStateTreeTransition*> TransitionsIn = ViewModel->GetStateInTransitions(ViewState.Get());
160       Объявляет — TArray<FStateTreeTransition*> TransitionsOut = ViewModel->GetStateOutTransitions(ViewState.Get());
162       Объявляет — int32 TransitionsInSizeEstimate = TransitionsInLOD == EExtendableNodeLOD::Collapsed ? -100 : TransitionsIn.Num() * -150;
163       Объявляет — int32 TransitionsOutSizeEstimate = TransitionsOutLOD == EExtendableNodeLOD::Collapsed ? -100 : TransitionsOut.Num() * -150;
165       Вызывает AddExtension(StateColorOutline.ToSharedRef()) .SetLocation(EExtensionLocation::Foreground) .SetPadding(FMargin(0.0, 0.0, 0.0, -200.0 + FMath::Min(TransitionsInSizeEstimate, TransitionsOutSizeEstimate)))
```

<a id="sym-749310"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 174 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 174–256

```
176 Если (ViewState.IsValid())
180   Записывает в StateHeaderBackgroundBrush значение FStateCentricViewUtils::MakeStateHeaderBackground(ViewModel.ToSharedRef(), ViewState.Get())
182   Объявляет — const FSlateBrush* ExpandButtonBrush = nullptr;
183   Если (InLOD == EExtendableNodeLOD::Collapsed)
185     Записывает в ExpandButtonBrush значение &FAppStyle::Get().GetWidgetStyle<FExpandableAreaStyle>("ExpandableArea").CollapsedImage
186     Записывает в StateHeaderBackgroundBrush значение FStateCentricViewUtils::MakeStateHeaderBackgroundCollapsed(ViewModel.ToSharedRef(), ViewState.Get())
188   Иначе
188     Если (InLOD == EExtendableNodeLOD::Minimal)
190       Записывает в ExpandButtonBrush значение &FAppStyle::Get().GetWidgetStyle<FExpandableAreaStyle>("ExpandableArea").ExpandedImage
192     Иначе
194       Вызывает ensure(InLOD == EExtendableNodeLOD::Full)
195       Записывает в ExpandButtonBrush значение FAppStyle::Get().GetBrush("Icons.Details")
198   Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(StateHeaderBackgroundBrush->GetSlateBrush()) ] + SOverlay::Slot() .Padding(FMargin(8.0, 2.0, 32.0, 2.0)) [ FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), ViewState.Get()) ] + SOverlay::Slot() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(ViewState.Get())) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(ViewState->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.CentricView.StateTitle.Regular")) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(FMargin(0.0, 0.0, 10.0, 0.0)) [ SAssignNew(ChangeLOD_Button, SButton) .OnClicked(this, &SParentStateExtensionNode::HandleOnChangeLOD_Clicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("NoBorder")) .DesiredSizeScale(FVector2D(1.2f, 1.2f)) .ContentPadding(FMargin()) [ SNew(SImage) .Image(ExpandButtonBrush) .ColorAndOpacity(this, &SParentStateExtensionNode::GetExpandButtonColor) ] ] ]
255 Возвращает SNullWidget::NullWidget
```

<a id="sym-749311"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 258 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 258–309

```
260 Если (ViewState.IsValid())
262   Если (InLOD == EExtendableNodeLOD::Full || InLOD == EExtendableNodeLOD::Minimal)
264     Записывает в NodeBodyPadding значение FMargin(3.0, 0.0, 3.0, 0.0)
266     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
267     Объявляет — FDetailsViewArgs DetailsViewArgs;
268     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
269     Записывает в DetailsViewArgs.InitialCategories значение InLOD == EExtendableNodeLOD::Full ? TSet<FName>{ "Tasks", "Enter Conditions" } : TSet<FName>{ "Enter Conditions" }
272     Записывает в DetailsViewArgs.bShowScrollBar значение false
273     Записывает в DetailsViewArgs.bShowOptions значение false
274     Записывает в DetailsViewArgs.bAllowSearch значение false
275     Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda([ViewModel = ViewModel](const TSharedRef<IPropertyHandle>& InPropertyHandle) { // Hide properties other than enter conditions in the enter condition area if (InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bHasRequiredEventToEnter) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter)) { return true; } return false; })
287     Записывает в DetailsViewArgs.ViewIdentifier значение FName(ViewState->Name.ToString() + "_SParentStateExtensionNode")
288     Записывает в DetailsViewArgs.ExpansionPersistenceMethod значение FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier
290     Объявляет — TSharedRef<IDetailsView> StateDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
291     Вызывает StateDetailsView->SetExtensionHandler(MakeShared<FStateTreeBindingExtension>())
292     Вызывает StateDetailsView->SetChildrenCustomizationHandler(MakeShared<FStateTreeBindingsChildrenCustomization>())
293     Вызывает StateDetailsView->SetObject(ViewState.Get())
295     Возвращает StateDetailsView
297   Иначе
300     Записывает в NodeBodyPadding значение FMargin(0.0, 0.0, 0.0, -8.0)
302     Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.AccentBlack")) .DesiredSizeOverride(FVector2D(32.0, 12.0))
308 Возвращает SNullWidget::NullWidget
```

<a id="sym-749312"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody::__anond6057bef0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 276 · function

```
UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody::__anond6057bef0102(const TSharedRef<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 276–286

```
275 Захват лямбды — [ViewModel = ViewModel]
278 Если (InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bHasRequiredEventToEnter) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter))
282   Возвращает true
285 Возвращает false
```

<a id="sym-749313"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::HandleOnChangeLOD_Clicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 311 · function

```
FReply UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::HandleOnChangeLOD_Clicked()
```

AST · строки 311–341

```
313 Если (ViewState.IsValid())
316   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
317   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
319   Если (CurrentLOD == EExtendableNodeLOD::Collapsed)
321     Записывает в CurrentLOD значение EExtendableNodeLOD::Minimal
323   Иначе
323     Если (CurrentLOD == EExtendableNodeLOD::Minimal)
325       Записывает в CurrentLOD значение EExtendableNodeLOD::Full
327     Иначе
327       Если (ensure(CurrentLOD == EExtendableNodeLOD::Full))
329         Записывает в CurrentLOD значение EExtendableNodeLOD::Collapsed
332   Если (StateCentricEditorData->bShouldStoreParentExpansion)
334     Записывает в StateCentricEditorData->LastUserSetParentStateLOD.FindOrAdd(ViewState->ID) значение CurrentLOD
337   Вызывает RegenerateWidgetForLOD(CurrentLOD)
340 Возвращает FReply::Handled()
```

<a id="sym-749314"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetExpandButtonColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.cpp, строка 343 · function

```
FSlateColor UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetExpandButtonColor() const
```

AST · строки 343–346

```
345 Возвращает ChangeLOD_Button->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-749315"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 30 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749308)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749316"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 36 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749309)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749317"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749310)

<a id="sym-749318"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749311)

<a id="sym-749319"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::HandleOnChangeLOD_Clicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 44 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::HandleOnChangeLOD_Clicked()
```

[Разбор связанной реализации](symbols-0750.md#sym-749313)

Комментарий исходника

```
Callback for top right button
```

<a id="sym-749320"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetExpandButtonColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateExtensionNode.h, строка 47 · prototype

```
FSlateColor UE::StateTree::Editor::StateCentricView::SParentStateExtensionNode::GetExpandButtonColor() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749314)

Комментарий исходника

```
Minor UI / UX callbacks
```

<a id="sym-749321"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::~SParentStateTransitionExtensionNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 27 · function

```
UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::~SParentStateTransitionExtensionNode()
```

AST · строки 27–44

```
29 Если (ViewModel)
31   Если (UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData()))
33     Если (UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetExtension<UStateCentricViewEditorDataExtension>())
35       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.RemoveAll(this)
36       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.RemoveAll(this)
40   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().RemoveAll(this)
41   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().RemoveAll(this)
42   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().RemoveAll(this)
```

<a id="sym-749322"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 46 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 46–79

```
48 Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
49 Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
52 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.RemoveAll(this)
53 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.RemoveAll(this)
54 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().RemoveAll(this)
55 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().RemoveAll(this)
56 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().RemoveAll(this)
58 Объявляет — TOptional<EExtendableNodeLOD> TransitionViewUserSetLOD;
59 Если (TransitionDirection == EStateTransitionDirection::In)
61   Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnInTransitionViewLOD_Changed.AddSP(this, &SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged)
62   Записывает в TransitionViewUserSetLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD()
64 Иначе
64   Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
66     Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnOutTransitionViewLOD_Changed.AddSP(this, &SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged)
67     Записывает в TransitionViewUserSetLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD()
71 Если (TransitionViewUserSetLOD)
73   Записывает в CurrentLOD значение TransitionViewUserSetLOD.GetValue()
76 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsAdded().AddSP(this, &SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
77 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsRemoved().AddSP(this, &SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
78 Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionsMoved().AddSP(this, &SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged)
```

<a id="sym-749323"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 81 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 81–96

```
84 Если (InLOD != EExtendableNodeLOD::Hidden && InLOD != EExtendableNodeLOD::Collapsed)
86   Записывает в StateOutlineBrush значение FStateCentricViewUtils::MakeStateOutlineMuted(ViewModel.ToSharedRef(), ViewState.Get())
88   Объявляет — TSharedPtr<SWidget> StateColorOutline = SNew(SBorder) .BorderImage(StateOutlineBrush->GetSlateBrush()) .Visibility(EVisibility::HitTestInvisible);
92   Вызывает AddExtension(StateColorOutline.ToSharedRef()) .SetLocation(EExtensionLocation::Foreground) .SetPadding(FMargin(0.0, 0.0, 0.0, 0.0))
```

<a id="sym-749324"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 98 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 98–189

```
102 Если (ViewState.IsValid())
104   Если (InLOD == EExtendableNodeLOD::Hidden)
106     Возвращает SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))
111   Объявляет — TArray<FStateTreeTransition*> StateTransitions;
112   Объявляет — EHorizontalAlignment HeaderAlignment = HAlign_Left;
113   Объявляет — FMargin HeaderPadding;
114   Объявляет — FText HeaderText;
115   Если (TransitionDirection == EStateTransitionDirection::In)
117     Записывает в StateTransitions значение ViewModel->GetStateInTransitions(ViewState.Get())
118     Записывает в HeaderAlignment значение HAlign_Left
119     Записывает в HeaderPadding значение FMargin(12.0, 0.0, 2.0, 0.0)
120     Записывает в HeaderText значение LOCTEXT("TransitionHeaderIn", "IN ({0})")
122   Иначе
122     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
124       Записывает в StateTransitions значение ViewModel->GetStateOutTransitions(ViewState.Get())
125       Записывает в HeaderAlignment значение HAlign_Right
126       Записывает в HeaderPadding значение FMargin(2.0, 0.0, 12.0, 0.0)
127       Записывает в HeaderText значение LOCTEXT("TransitionHeaderOut", "OUT ({0})")
130   Записывает в HeaderText значение FText::Format(HeaderText, StateTransitions.Num())
132   Записывает в StateHeaderBackgroundMutedBrush значение FStateCentricViewUtils::MakeStateHeaderBackgroundMuted(ViewModel.ToSharedRef(), ViewState.Get())
135   Если (InLOD == EExtendableNodeLOD::Collapsed)
137     Записывает в StateHeaderBackgroundMutedBrush значение FStateCentricViewUtils::MakeStateBackgroundCollapsedOutlined(ViewModel.ToSharedRef(), ViewState.Get())
140   Объявляет — TSharedPtr<SHorizontalBox> HeaderContentsBox;
142   Объявляет — TSharedRef<SWidget> HeaderWidget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(StateHeaderBackgroundMutedBrush->GetSlateBrush()) ] + SOverlay::Slot() [ SAssignNew(HeaderContentsBox, SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HeaderAlignment) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(HeaderPadding) [ SNew(STextBlock) .Text(HeaderText) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) ] ];
165   Если (InLOD == EExtendableNodeLOD::Full)
167     Операция — HeaderContentsBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(-8.0, 0.0, 8.0, 0.0)) [ SAssignNew(AddTransitionButton, SButton) .OnClicked(this, &SParentStateTransitionExtensionNode::HandleOnAddTransitionClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("NoBorder")) .ContentPadding(FMargin()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(this, &SParentStateTransitionExtensionNode::GetAddTransitionColor) ] ]
185   Возвращает HeaderWidget
188 Возвращает SNullWidget::NullWidget
```

<a id="sym-749325"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 191 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 191–199

```
193 Если (ViewState.IsValid())
195   Возвращает FStateCentricViewUtils::GenerateTransitionsViewWidget(InLOD, ViewModel.ToSharedRef(), ViewState.Get(), TransitionDirection)
198 Возвращает SNullWidget::NullWidget
```

<a id="sym-749326"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnAddTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 201 · function

```
FReply UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnAddTransitionClicked()
```

AST · строки 201–209

```
203 Если (ViewState.IsValid())
205   Объявляет — FStateTreeTransition DefaultTransition = {};
206   Вызывает ViewModel->AddTransition(ViewState.Get(), DefaultTransition.Trigger, EStateTreeTransitionType::None)
208 Возвращает FReply::Handled()
```

<a id="sym-749327"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 211 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged(TOptional<EExtendableNodeLOD> InLOD)
```

AST · строки 211–237

```
213 Если (ViewState.IsValid())
215   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
216   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
218   Объявляет — TOptional<EExtendableNodeLOD> TransitionViewLOD;
219   Если (TransitionDirection == EStateTransitionDirection::In)
221     Записывает в TransitionViewLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetInTransitionLOD()
223   Иначе
223     Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
225       Записывает в TransitionViewLOD значение StateCentricEditorData->PerStateTreeUserSettings.GetOutTransitionLOD()
228   Если (TransitionViewLOD)
230     Вызывает RegenerateWidgetForLOD(TransitionViewLOD.GetValue())
232   Иначе
234     Вызывает RegenerateWidgetForLOD(Config.InitialLOD)
```

<a id="sym-749328"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 239 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged(const UStateTreeState *,const TSet<FGuid> &)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749329"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::GetAddTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 244 · function

```
FSlateColor UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::GetAddTransitionColor() const
```

AST · строки 244–247

```
246 Возвращает AddTransitionButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-749330"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 255 · function

```
FName UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::GetNodeName() const
```

AST · строки 255–258

```
257 Возвращает NodeID
```

<a id="sym-749331"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 260 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 260–264

```
262 Записывает в TransitionDirection значение EStateTransitionDirection::In
263 Вызывает SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749332"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 272 · function

```
FName UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::GetNodeName() const
```

AST · строки 272–275

```
274 Возвращает NodeID
```

<a id="sym-749333"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.cpp, строка 277 · function

```
void UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 277–281

```
279 Записывает в TransitionDirection значение EStateTransitionDirection::Out
280 Вызывает SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749334"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 31 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749322)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749335"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 32 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749323)

<a id="sym-749336"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749324)

<a id="sym-749337"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749325)

<a id="sym-749338"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnAddTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 45 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnAddTransitionClicked()
```

[Разбор связанной реализации](symbols-0750.md#sym-749326)

Комментарий исходника

```
Callback for top right button
```

<a id="sym-749339"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 48 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionViewLOD_SettingsChanged(TOptional<EExtendableNodeLOD> InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749327)

Комментарий исходника

```
Callback for when LOD settings change
```

<a id="sym-749340"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 51 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::HandleOnTransitionsNumChanged(const UStateTreeState *,const TSet<FGuid> &)
```

[Разбор связанной реализации](symbols-0750.md#sym-749328)

Комментарий исходника

```
Callback for transtions added / removed
```

<a id="sym-749341"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::GetAddTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 54 · prototype

```
FSlateColor UE::StateTree::Editor::StateCentricView::SParentStateTransitionExtensionNode::GetAddTransitionColor() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749329)

Комментарий исходника

```
Minor UI / UX callbacks
```

<a id="sym-749342"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 78 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749330)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749343"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 84 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateInTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749331)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749344"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 103 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749332)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749345"></a>

## UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SParentStateTransitionExtensionNode.h, строка 109 · prototype

```
void UE::StateTree::Editor::StateCentricView::SParentStateOutTransitionExtensionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749333)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749346"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 28 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct(const FArguments & InArgs,TSharedRef<FStateTreeViewModel> InViewModel)
```

AST · строки 28–171

```
30 Записывает в ViewModel значение InViewModel
32 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
34 Записывает в CachedNumParentsShown значение FStateCentricViewUtils::GetNumParentsToShow(ViewModel.ToSharedRef())
36 Объявляет — TWeakPtr<FStateTreeViewModel> WeakViewModel = ViewModel;
38 Объявляет — auto HandleOnCollapseParentsClicked = [WeakViewModel]() { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData()); UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>(); StateCentricEditorData->LastUserSetParentStateLOD.Reset(); StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Collapsed); } };
50 Объявляет — auto HandleOnPreviewParentsClicked = [WeakViewModel]() { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData()); UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>(); StateCentricEditorData->LastUserSetParentStateLOD.Reset(); StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Minimal); } };
62 Объявляет — auto HandleOnExpandParentsClicked = [WeakViewModel]() { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData()); UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>(); StateCentricEditorData->LastUserSetParentStateLOD.Reset(); StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Full); } };
74 Объявляет — auto HandleOnHideParentTransitionsClicked = [WeakViewModel]() { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData()); UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>(); StateCentricEditorData->PerStateTreeUserSettings.SetHideParentTransitions(!StateCentricEditorData->PerStateTreeUserSettings.GetHideParentTransitions().Get(false)); } };
85 Объявляет — auto HandleOnClearPerStateExpansions = [WeakViewModel]() { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData()); UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>(); StateCentricEditorData->LastUserSetParentStateLOD.Reset(); StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(StateCentricEditorData->PerStateTreeUserSettings.GetParentHireachyLOD()); } };
99 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda(HandleOnCollapseParentsClicked)), NAME_None, LOCTEXT("CollapseParents", "Collapse Parents"), LOCTEXT("CollapseParentsTip", "Clears all saves per-state expansions, then collapses parents."), FSlateIcon())
106 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda(HandleOnPreviewParentsClicked)), NAME_None, LOCTEXT("PreviewParents", "Preview Parents"), LOCTEXT("PreviewParentsTip", "Clears all per-state expansions, then previews parents."), FSlateIcon())
113 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda(HandleOnExpandParentsClicked)), NAME_None, LOCTEXT("ExpandParents", "Expand Parents"), LOCTEXT("ExpandParentsTip", "Clears all per-state expansions, then expands parents."), FSlateIcon())
120 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda(HandleOnHideParentTransitionsClicked)), NAME_None, LOCTEXT("HideParentTransitions", "Hide Parent Transitions"), LOCTEXT("HideParentTransitionsTip", "Hides parents from transitions."), FSlateIcon())
127 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda(HandleOnClearPerStateExpansions)), NAME_None, LOCTEXT("ClearExpansions", "Clear Per-State Expansions"), LOCTEXT("ClearExpansionsTip", "Clears all per-state expansions."), FSlateIcon())
134 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(12.f, -2.0f, 4.f, -2.0f) [ SNew(STextBlock) .Text(LOCTEXT("NumParentsShown", "Num Parents Shown: ")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(100.f) .MaxDesiredWidth(250.f) [ SNew(SSpinBox<uint32>) .Value(this, &SStateCentricToolbar::HandleNumParentsSliderValue) .MinValue(0) .MaxValue(10) .Delta(1) .OnValueChanged(this, &SStateCentricToolbar::HandleNumParentsSliderChanged) ] ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(5.f, -2.0f, 5.f, -2.0f) [ ToolbarBuilder.MakeWidget() ] ] ]
```

<a id="sym-749347"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 39 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0102()
```

Лямбда AST · строки 39–48

```
38 Захват лямбды — [WeakViewModel]
40 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
42   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData());
43   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
45   Вызывает StateCentricEditorData->LastUserSetParentStateLOD.Reset()
46   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Collapsed)
```

<a id="sym-749348"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 51 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0202()
```

Лямбда AST · строки 51–60

```
50 Захват лямбды — [WeakViewModel]
52 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
54   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData());
55   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
57   Вызывает StateCentricEditorData->LastUserSetParentStateLOD.Reset()
58   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Minimal)
```

<a id="sym-749349"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 63 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0302()
```

Лямбда AST · строки 63–72

```
62 Захват лямбды — [WeakViewModel]
64 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
66   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData());
67   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
69   Вызывает StateCentricEditorData->LastUserSetParentStateLOD.Reset()
70   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(EExtendableNodeLOD::Full)
```

<a id="sym-749350"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 75 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0402()
```

Лямбда AST · строки 75–83

```
74 Захват лямбды — [WeakViewModel]
76 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
78   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData());
79   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
81   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetHideParentTransitions(!StateCentricEditorData->PerStateTreeUserSettings.GetHideParentTransitions().Get(false))
```

<a id="sym-749351"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 86 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::Construct::__anon43f1cf5d0502()
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — [WeakViewModel]
87 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
89   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModelPinned->GetStateTreeEditorData());
90   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
92   Вызывает StateCentricEditorData->LastUserSetParentStateLOD.Reset()
93   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetParentHireachyLOD(StateCentricEditorData->PerStateTreeUserSettings.GetParentHireachyLOD())
```

<a id="sym-749352"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 173 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderChanged(uint32 NewValue)
```

AST · строки 173–183

```
175 Если (ViewModel)
177   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
178   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
180   Вызывает StateCentricEditorData->PerStateTreeUserSettings.SetNumParentsShown(NewValue)
181   Записывает в CachedNumParentsShown значение NewValue
```

<a id="sym-749353"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.cpp, строка 185 · function

```
uint32 UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderValue() const
```

AST · строки 185–188

```
187 Возвращает CachedNumParentsShown
```

<a id="sym-749354"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::SLATE_USER_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.h, строка 25 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::SLATE_USER_ARGS(SStateCentricToolbar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-749355"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::SLATE_END_ARGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.h, строка 26 · prototype

```
UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-749356"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.h, строка 40 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderChanged(uint32 NewValue)
```

[Разбор связанной реализации](symbols-0750.md#sym-749352)

<a id="sym-749357"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricToolbar.h, строка 41 · prototype

```
uint32 UE::StateTree::Editor::StateCentricView::SStateCentricToolbar::HandleNumParentsSliderValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749353)

<a id="sym-749358"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::~SStateCentricViewMainStateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 32 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::~SStateCentricViewMainStateNode()
```

AST · строки 32–51

```
34 Если (ViewModel)
36   Вызывает ViewModel->GetOnSelectionChanged().RemoveAll(this)
37   Вызывает ViewModel->GetOnStateAdded().RemoveAll(this)
38   Вызывает ViewModel->GetOnStatesRemoved().RemoveAll(this)
39   Вызывает ViewModel->GetOnStatesMoved().RemoveAll(this)
41   Если (UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData()))
43     Если (UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetExtension<UStateCentricViewEditorDataExtension>())
45       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnNumParentsShownChanged.RemoveAll(this)
46       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnParentHireachyLOD_Changed.RemoveAll(this)
```

<a id="sym-749359"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 53 · function

```
FName UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::GetNodeName() const
```

AST · строки 53–56

```
55 Возвращает NodeID
```

<a id="sym-749360"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 58 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 58–81

```
60 Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
61 Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
65 Вызывает ViewModel->GetOnSelectionChanged().RemoveAll(this)
66 Вызывает ViewModel->GetOnStateAdded().RemoveAll(this)
67 Вызывает ViewModel->GetOnStatesRemoved().RemoveAll(this)
68 Вызывает ViewModel->GetOnStatesMoved().RemoveAll(this)
70 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnNumParentsShownChanged.RemoveAll(this)
71 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnParentHireachyLOD_Changed.RemoveAll(this)
74 Вызывает ViewModel->GetOnSelectionChanged().AddSP(this, &SStateCentricViewMainStateNode::HandleOnSelectionChanged)
75 Вызывает ViewModel->GetOnStateAdded().AddSP(this, &SStateCentricViewMainStateNode::HandleOnStateAdded)
76 Вызывает ViewModel->GetOnStatesRemoved().AddSP(this, &SStateCentricViewMainStateNode::HandleOnStateRemoved)
77 Вызывает ViewModel->GetOnStatesMoved().AddSP(this, &SStateCentricViewMainStateNode::HandleOnStateMoved)
79 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnNumParentsShownChanged.AddSP(this, &SStateCentricViewMainStateNode::HandleOnNumParentsShownChanged)
80 Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnParentHireachyLOD_Changed.AddSP(this, &SStateCentricViewMainStateNode::HandleOnParentHireachyLOD_Changed)
```

<a id="sym-749361"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 83 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST с фрагментами · строки 83–197

```
86 Вызывает ensure(InLOD == EExtendableNodeLOD::Unused)
88 Вызывает ChildStateBrushes.Reset()
90 Если (ViewState.IsValid())
93   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
94   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
98   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized));
103   Объявляет — TSharedRef<SWidget> InTransitionLeftExtension = SNew(SMainStateInTransitionExtensionNode, ViewModel.ToSharedRef(), ViewState.Get()) .Config({ .InitialLOD = EExtendableNodeLOD::Minimal });
106   Вызывает AddExtension(InTransitionLeftExtension) .SetLocation(EExtensionLocation::SplitLeft) .SetSplitterSizeRule(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule)) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized))
113   Вызывает AddExtension( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))) .SetLocation(EExtensionLocation::SplitLeft) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized))
125   Объявляет — TSharedRef<SWidget> OutTransitionRightExtension = SNew(SMainStateOutTransitionExtensionNode, ViewModel.ToSharedRef(), ViewState.Get()) .Config({ .InitialLOD = EExtendableNodeLOD::Full });
128   Вызывает AddExtension(OutTransitionRightExtension) .SetLocation(EExtensionLocation::SplitRight) .SetSplitterSizeRule(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule)) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized))
135   Вызывает AddExtension( SNew(SImage) .Image(FAppStyle::Get().GetBrush("Brushes.Recessed")) .DesiredSizeOverride(FVector2D(32.0, 8.0))) .SetLocation(EExtensionLocation::SplitRight) .SetSplitterValue(MakeAttributeUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue)) .SetSplitterOnSlotResized(SSplitter::FOnSlotResized::CreateUObject(StateCentricEditorData, &UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized))
146   Объявляет — uint32 NumParentStateShown = 0;
147   Объявляет — uint32 NumParentsToShow = FStateCentricViewUtils::GetNumParentsToShow(ViewModel.ToSharedRef());
149   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetHAlign(HAlign_Fill) .SetFillContentSize(1.0f, 0.0f);
153   Объявляет — TArray<UStateTreeState*> ParentStates = ViewModel->GetStateParents(ViewState.Get());
155   Перебор — for (UStateTreeState* ParentState : ParentStates)
157     Если (NumParentsToShow == NumParentStateShown)
159       Выходит из ближайшего цикла или switch — break;
162     Объявляет — TOptional<EExtendableNodeLOD> DesiredParentLOD = FStateCentricViewUtils::GetDesiredParentLOD(ViewModel.ToSharedRef(), ParentState);
164     Объявляет — TSharedRef<SWidget> ParentStateTopExtension = SNew(SParentStateExtensionNode, ViewModel.ToSharedRef(), ParentState) .Config({ .InitialLOD = DesiredParentLOD.Get(EExtendableNodeLOD::Minimal) });
167     Вызывает AddExtension(ParentStateTopExtension) .SetLocation(EExtensionLocation::Top) .SetAutoSize() .SetPadding(FMargin(0.0, 0.0, 0.0, 2.0))
172     Операция — NumParentStateShown++
177   Вложенное определение — FStateCentricViewUtils::AddChildStateFootnoteExtensions(EExtendableNodeLOD::Full, this, OUT ChildStateBrushes);
```

<a id="sym-749362"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 199 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 199–265

```
201 Если (ViewState.IsValid())
203   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
204   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
206   Записывает в StateHeaderBackgroundBrush значение FStateCentricViewUtils::MakeStateHeaderBackground(ViewModel.ToSharedRef(), ViewState.Get(), FVector2f(32.0f, 28.0f))
209   Объявляет — TWeakObjectPtr<UStateCentricViewEditorDataExtension> WeakStateCentricEditorData = StateCentricEditorData;
210   Объявляет — auto ResetLayout = [WeakStateCentricEditorData](const FGeometry&, const FPointerEvent& ) { if (UStateCentricViewEditorDataExtension* StateCentricEditorDataPinned = WeakStateCentricEditorData.Get()) { StateCentricEditorDataPinned->ResetSplitters(); } return FReply::Handled(); };
221   Объявляет — TSharedRef<SButton> ResetLayoutButton = FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), ViewState.Get());
222   Вызывает ResetLayoutButton->SetOnMouseDoubleClick(FPointerEventHandler::CreateLambda(ResetLayout))
224   Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(StateHeaderBackgroundBrush->GetSlateBrush()) ] + SOverlay::Slot() .Padding(FMargin(8.0, 2.0, 8.0, 2.0)) [ ResetLayoutButton ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(-16.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(ViewState.Get())) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(ViewState->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.CentricView.StateTitle.Bold")) .Visibility(EVisibility::HitTestInvisible) ] ]
264 Возвращает SNullWidget::NullWidget
```

<a id="sym-749363"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader::__anon551704110102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 211 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader::__anon551704110102(const FGeometry&, const FPointerEvent& )
```

Лямбда AST · строки 211–218

```
210 Захват лямбды — [WeakStateCentricEditorData]
212 Если (UStateCentricViewEditorDataExtension* StateCentricEditorDataPinned = WeakStateCentricEditorData.Get())
214   Вызывает StateCentricEditorDataPinned->ResetSplitters()
217 Возвращает FReply::Handled()
```

<a id="sym-749364"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 267 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST · строки 267–304

```
269 Если (ViewState.IsValid())
271   Записывает в NodeBodyPadding значение FMargin(3.0, 0.0, 3.0, 0.0)
273   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
274   Объявляет — FDetailsViewArgs DetailsViewArgs;
275   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
276   Записывает в DetailsViewArgs.InitialCategories значение TSet<FName>{ "Tasks", "Enter Conditions" }
277   Записывает в DetailsViewArgs.bShowScrollBar значение false
278   Записывает в DetailsViewArgs.bShowOptions значение false
279   Записывает в DetailsViewArgs.bAllowSearch значение false
280   Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda([ViewModel = ViewModel](const TSharedRef<IPropertyHandle>& InPropertyHandle) { // Hide properties other than enter conditions in the enter condition area if (InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bHasRequiredEventToEnter) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter)) { return true; } return false; })
292   Записывает в DetailsViewArgs.ViewIdentifier значение FName(ViewState->Name.ToString() + "_SStateCentricViewMainStateNode")
293   Записывает в DetailsViewArgs.ExpansionPersistenceMethod значение FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier
295   Объявляет — TSharedRef<IDetailsView> StateDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
296   Вызывает StateDetailsView->SetExtensionHandler(MakeShared<FStateTreeBindingExtension>())
297   Вызывает StateDetailsView->SetChildrenCustomizationHandler(MakeShared<FStateTreeBindingsChildrenCustomization>())
298   Вызывает StateDetailsView->SetObject(ViewState.Get())
300   Возвращает StateDetailsView
303 Возвращает SNullWidget::NullWidget
```

<a id="sym-749365"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody::__anon551704110202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 281 · function

```
UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody::__anon551704110202(const TSharedRef<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 281–291

```
280 Захват лямбды — [ViewModel = ViewModel]
283 Если (InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bCheckPrerequisitesWhenActivatingChildDirectly) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, bHasRequiredEventToEnter) || InPropertyHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter))
287   Возвращает true
290 Возвращает false
```

<a id="sym-749366"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 306 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

AST · строки 306–314

```
308 Объявляет — UStateTreeState* LastSelectedState = ViewModel->GetLastSelectedState();
309 Если (ViewState != LastSelectedState)
311   Записывает в ViewState значение LastSelectedState
312   Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749367"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnParentHireachyLOD_Changed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 316 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnParentHireachyLOD_Changed(TOptional<EExtendableNodeLOD> InLOD)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749368"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnNumParentsShownChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 321 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnNumParentsShownChanged(TOptional<uint32> InNumParentShown)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749369"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 326 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateAdded(UStateTreeState *,UStateTreeState *)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749370"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 331 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateRemoved(const TSet<UStateTreeState * > &)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749371"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.cpp, строка 336 · function

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateMoved(const TSet<UStateTreeState * > &,const TSet<UStateTreeState * > &)
```

Передаёт управление RegenerateWidgetForLOD с аргументами CurrentLOD. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает RegenerateWidgetForLOD(CurrentLOD)
```

<a id="sym-749372"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 29 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749359)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749373"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 35 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749360)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749374"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 36 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749361)

<a id="sym-749375"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749362)

<a id="sym-749376"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 38 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749364)

<a id="sym-749377"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 44 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & SelectedStates)
```

[Разбор связанной реализации](symbols-0750.md#sym-749366)

Комментарий исходника

```
Callback whenever selected state changes.
```

<a id="sym-749378"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnParentHireachyLOD_Changed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 47 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnParentHireachyLOD_Changed(TOptional<EExtendableNodeLOD> InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749367)

Комментарий исходника

```
Callback whenever parent state exapnsion changes
```

<a id="sym-749379"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnNumParentsShownChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 50 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnNumParentsShownChanged(TOptional<uint32> InNumParentShown)
```

[Разбор связанной реализации](symbols-0750.md#sym-749368)

Комментарий исходника

```
Callback whenever num parents shown changes
```

<a id="sym-749380"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 53 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateAdded(UStateTreeState *,UStateTreeState *)
```

[Разбор связанной реализации](symbols-0750.md#sym-749369)

Комментарий исходника

```
Callback whenever states added
```

<a id="sym-749381"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateRemoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 56 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateRemoved(const TSet<UStateTreeState * > &)
```

[Разбор связанной реализации](symbols-0750.md#sym-749370)

Комментарий исходника

```
Callback whenever states removed
```

<a id="sym-749382"></a>

## UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateMoved

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateCentricViewMainStateNode.h, строка 59 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateCentricViewMainStateNode::HandleOnStateMoved(const TSet<UStateTreeState * > &,const TSet<UStateTreeState * > &)
```

[Разбор связанной реализации](symbols-0750.md#sym-749371)

Комментарий исходника

```
Callback whenever states moved
```

<a id="sym-749383"></a>

## UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateTreeExtendableNode.cpp, строка 10 · function

```
void UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct(const SExtendableNode::FArguments & InArgs,TSharedRef<FStateTreeViewModel> InViewModel,TNotNull<UStateTreeState * > InViewState)
```

AST · строки 10–18

```
14 Записывает в ViewModel значение InViewModel
15 Записывает в ViewState значение InViewState
17 Вызывает SExtendableNode::Construct(InArgs)
```

<a id="sym-749384"></a>

## UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct_GatherExtensionsFromExternalSubsystems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateTreeExtendableNode.cpp, строка 20 · function

```
void UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct_GatherExtensionsFromExternalSubsystems()
```

Передаёт управление SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–31

```
30 Вызывает SExtendableNode::Construct_GatherExtensionsFromExternalSubsystems()
```

<a id="sym-749385"></a>

## UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateTreeExtendableNode.h, строка 73 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct(const SExtendableNode::FArguments & InArgs,TSharedRef<FStateTreeViewModel> InViewModel,TNotNull<UStateTreeState * > InViewState)
```

[Разбор связанной реализации](symbols-0750.md#sym-749383)

Комментарий исходника

```
@param InViewModel	ViewModel for the StateTree
@param InViewState	State this node should try to provide a view for.
```

<a id="sym-749386"></a>

## UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct_GatherExtensionsFromExternalSubsystems

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/SStateTreeExtendableNode.h, строка 80 · prototype

```
void UE::StateTree::Editor::StateCentricView::SStateTreeExtendableNode::Construct_GatherExtensionsFromExternalSubsystems()
```

[Разбор связанной реализации](symbols-0750.md#sym-749384)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749387"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::~STransitionNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 38 · function

```
UE::StateTree::Editor::StateCentricView::STransitionNode::~STransitionNode()
```

AST · строки 38–52

```
40 Если (ViewModel)
42   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionModified().RemoveAll(this)
44   Если (UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData()))
46     Если (UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetExtension<UStateCentricViewEditorDataExtension>())
48       Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnHideParentTransitionsChanged.RemoveAll(this)
```

<a id="sym-749388"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 54 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct(const SExtendableNode::FArguments & InArgs,TSharedRef<FStateTreeViewModel> InViewModel,TNotNull<UStateTreeState * > InViewState,TNotNull<FStateTreeTransition * > InTransition)
```

AST · строки 54–62

```
59 Записывает в TransitionID значение InTransition->ID
61 Вызывает SStateTreeExtendableNode::Construct(InArgs, InViewModel, InViewState)
```

<a id="sym-749389"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 65 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 65–83

```
67 Если (ViewState.IsValid())
69   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
70   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
74   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionModified().RemoveAll(this)
76   Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnHideParentTransitionsChanged.RemoveAll(this)
79   Вызывает ViewModel->GetTransitionViewModel().GetOnTransitionModified().AddSP(this, &STransitionNode::HandleOnTransitionModified)
81   Вызывает StateCentricEditorData->PerStateTreeUserSettings.OnHideParentTransitionsChanged.AddSP(this, &STransitionNode::HandleOnHideParentTransitionsChanged)
```

<a id="sym-749390"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 85 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

AST · строки 85–268

```
90 Объявляет — FStateTreeTransition* Transition = ViewModel->GetMutableTransitionByID(TransitionID);
91 Если (Transition && ViewState.IsValid())
93   Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
94   Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
97   Объявляет — const UStateTreeState* ParentState = TransitionDirection == EStateTransitionDirection::In ? ViewModel->GetSourceParentStateFromTransition(Transition) : ViewModel->GetTargetParentStateFromTransition(Transition);
101   Если (ParentState && !StateCentricEditorData->PerStateTreeUserSettings.GetHideParentTransitions().Get(false))
103     Записывает в TransitionParentStateBrush значение FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(ViewModel.ToSharedRef(), ParentState)
105     Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetPadding(FMargin(0.0));
109     Объявляет — TSharedRef<SWidget> ParentStateNameTopExtension = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(TransitionParentStateBrush->GetSlateBrush()) ] + SOverlay::Slot() [ FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), ParentState) ] + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(ParentState)) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(ParentState->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).bWordWrapTransitionStates) ] ];
146     Вызывает AddExtension(ParentStateNameTopExtension) .SetLocation(EExtensionLocation::Top) .SetAutoSize() .SetPadding(FMargin(0.0, 0.0, 0.0, 4.0))
153   Если (InLOD == EExtendableNodeLOD::Full)
155     Если (const UStateTreeState* State = TransitionDirection == EStateTransitionDirection::In ? ViewModel->GetSourceStateFromTransition(Transition) : ViewModel->GetTargetStateFromTransition(Transition))
159       Записывает в TransitionStateBackgroundBrush значение FStateCentricViewUtils::MakeStateSubnodeBackground(ViewModel.ToSharedRef(), State)
161       Объявляет — TSharedPtr<SVerticalBox> EnterConditionsBox;
163       Объявляет — TSharedRef<SWidget> EnterConditionsExtension = SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(TransitionStateBackgroundBrush->GetSlateBrush()) ] + SOverlay::Slot() [ SAssignNew(EnterConditionsBox, SVerticalBox) ];
174       Перебор — for (const FStateTreeEditorNode& EnterCondition : State->EnterConditions)
176         Объявляет — FText EnterConditionDesc = ViewModel->GetNodeDescription(EnterCondition, EStateTreeNodeFormatting::Text);
178         Операция — EnterConditionsBox->AddSlot() .Padding(FMargin(8.0, 2.0, 8.0, 2.0)) .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(EnterConditionDesc) ]
188       Если (State->EnterConditions.Num() > 0)
190         Объявляет — SVerticalBox::FSlot& FirstSlot = EnterConditionsBox->GetSlot(0);
191         Вызывает FirstSlot.SetPadding(FirstSlot.GetPadding() + FMargin(0.0, 12.0, 0.0, 0.0))
193         Вызывает AddExtension(EnterConditionsExtension) .SetLocation(EExtensionLocation::SubHeader) .SetPadding(FMargin(0.0, -10.0, 0.0, 0.0))
201   Объявляет — const float TransitionNodeBridgeWidth = UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).TransitionNodeBridgeWidth;
202   Объявляет — const float TransitionNodeBridgeHalfWidth = TransitionNodeBridgeWidth / 2.0f;
204   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetFillSize(1.0f) .SetPadding(FMargin(0.0));
208   Объявляет — TSharedRef<SWidget> TransitionArrowExtension = SNew(SButton) .NormalPaddingOverride(FMargin(2.0, 4.0)) .PressedPaddingOverride(FMargin(2.0, 4.0)) .ContentPadding(FMargin(TransitionNodeBridgeHalfWidth - 6.0f, 0.0f, TransitionNodeBridgeHalfWidth - 6.0f, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .DesiredSizeOverride(FVector2D(10, 24)) .ColorAndOpacity(FStyleColors::Foreground) ] + SHorizontalBox::Slot() .Padding(FMargin(-8.0, 0.0, 0.0, 0.0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .DesiredSizeOverride(FVector2D(10, 24)) .ColorAndOpacity(FStyleColors::Foreground) ] ];
232   Объявляет — EExtensionLocation TransitionArrowLocation = TransitionDirection == EStateTransitionDirection::In ? EExtensionLocation::Right : EExtensionLocation::Left;
236   Объявляет — FMargin TransitionArrowPadding = TransitionDirection == EStateTransitionDirection::In ? FMargin(6.0, 0.0, -6.0, 0.0) : FMargin(-6.0, 0.0, 6.0, 0.0);
240   Вызывает AddExtension(TransitionArrowExtension) .SetLocation(TransitionArrowLocation) .SetVAlign(VAlign_Center) .SetAutoSize() .SetPadding(TransitionArrowPadding)
249   Объявляет — FScopedMainNodeLayoutInfo ScopedMainLayoutInfo = SetScopedMainNodeLayoutInfo() .SetPadding(FMargin(4.0));
252   Объявляет — FMargin TransitionArrowPadding = TransitionDirection == EStateTransitionDirection::In ? FMargin(0.0, 0.0, 4.0 + TransitionNodeBridgeWidth, 0.0) : FMargin(4.0 + TransitionNodeBridgeWidth, 0.0, 0.0, 0.0);
256   Объявляет — const FSlateBrush* SubNodeBackgroundBrush = FStateCentricViewUtils::GetSubNodeBackground();
258   Объявляет — TSharedPtr<SWidget> SubNodeBackground = SNew(SBorder) .BorderImage(SubNodeBackgroundBrush) .Visibility(EVisibility::HitTestInvisible);
262   Вызывает AddExtension(SubNodeBackground.ToSharedRef()) .SetLocation(EExtensionLocation::Background) .SetAddLocationBehavior(EExtensionAddLocationBehavior::OverlayEntireNode) .SetPadding(TransitionArrowPadding)
```

<a id="sym-749391"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 270 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

AST · строки 270–388

```
272 Записывает в NodeBodyPadding значение FMargin(0.0, 0.0, 0.0, 0.0)
274 Объявляет — FStateTreeTransition* Transition = ViewModel->GetMutableTransitionByID(TransitionID);
275 Если (Transition && ViewState.IsValid())
277   Записывает в NodeBodyPadding значение FMargin(0.0, 2.0, 0.0, 0.0)
279   Если (const UStateTreeState* State = TransitionDirection == EStateTransitionDirection::In ? ViewModel->GetSourceStateFromTransition(Transition) : ViewModel->GetTargetStateFromTransition(Transition))
283     Записывает в TransitionStateBrush значение FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(ViewModel.ToSharedRef(), State)
286     Объявляет — TSharedPtr<SHorizontalBox> NodeHeaderMainHorizontalBox = nullptr;
288     Объявляет — TSharedPtr<SOverlay> NodeHeaderOverlay = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(TransitionStateBrush->GetSlateBrush()) ] + SOverlay::Slot() [ // Draw twice to force our background on top of subheader SNew(SImage) .Image(TransitionStateBrush->GetSlateBrush()) ] + SOverlay::Slot() .Padding(FMargin(0.0, 0.0, InLOD == EExtendableNodeLOD::Full ? 26.0 : 0, 0.0)) [ FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), State) ] + SOverlay::Slot() [ SAssignNew(NodeHeaderMainHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(State)) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(State->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).bWordWrapTransitionStates) ] ];
332     Если (InLOD == EExtendableNodeLOD::Full)
334       Операция — NodeHeaderMainHorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0, 0.0, 6.0, 0.0)) [ SAssignNew(DeleteTransitionButton, SButton) .OnClicked(this, &STransitionNode::HandleOnDeleteTransitionClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("NoBorder")) .ContentPadding(FMargin()) .ToolTipText(LOCTEXT("TransitionNodeDelete", "Delete this Transition")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .ColorAndOpacity(this, &STransitionNode::GetDeleteTransitionColor) ] ]
352     Возвращает NodeHeaderOverlay.ToSharedRef()
354   Иначе
357     Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.None")) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TransitionNodeMissingState", "Invalid State")) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).bWordWrapTransitionStates) ] ]
387 Возвращает SNullWidget::NullWidget
```

<a id="sym-749392"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 390 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

AST с фрагментами · строки 390–472

```
392 Если (InLOD == EExtendableNodeLOD::Full)
394   Объявляет — FStateTreeTransition* Transition = ViewModel->GetMutableTransitionByID(TransitionID);
395   Если (UStateTreeState* StateOwningTransition = TransitionDirection == EStateTransitionDirection::In ? const_cast<UStateTreeState*>(ViewModel->GetSourceStateFromTransition(Transition)) : ViewState.Get())
404     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
405     Объявляет — FDetailsViewArgs DetailsViewArgs;
406     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
407     Записывает в DetailsViewArgs.InitialCategories значение TSet<FName>{ "Transitions" }
408     Записывает в DetailsViewArgs.bShowScrollBar значение false
409     Записывает в DetailsViewArgs.bShowOptions значение false
410     Записывает в DetailsViewArgs.bAllowSearch значение false
411     Записывает в DetailsViewArgs.bShowObjectLabel значение false
412     Записывает в DetailsViewArgs.bShowHeaders значение false
413     Вызывает DetailsViewArgs.ShouldForceHideProperty.BindLambda([ViewModel = ViewModel, TransitionID = TransitionID, StateOwningTransition = StateOwningTransition](const TSharedRef<IPropertyHandle>& InPropertyHandle) { const FStructProperty* TransitionPropertyStruct = nullptr; if (const FStructProperty* PropertyStruct = CastField<FStructProperty>(InPropertyHandle->GetProperty())) { if (PropertyStruct->Struct == FStateTreeTransition::StaticStruct()) { TransitionPropertyStruct = PropertyStruct; } } TSharedPtr<IPropertyHandle> TransitionPropertyHandle = TransitionPropertyStruct ? InPropertyHandle : InPropertyHandle->GetParentHandle(); // Search parents for transition property while (TransitionPropertyHandle && !TransitionPropertyStruct) { if (const FProperty* ParentProperty = TransitionPropertyHandle->GetProperty()) { if (const FStructProperty* ParentPropertyStruct = CastField<FStructProperty>(ParentProperty)) { if (ParentPropertyStruct->Struct == FStateTreeTransition::StaticStruct()) { TransitionPropertyStruct = ParentPropertyStruct; } } } if (!TransitionPropertyStruct) { TransitionPropertyHandle = TransitionPropertyHandle->GetParentHandle(); } } if (TransitionPropertyStruct && TransitionPropertyHandle) { FStateTreeTransition TransitionValue; FString TransitionPropertyPath(TransitionPropertyHandle->GetPropertyPath()); if (PropertyPathHelpers::GetPropertyValue(StateOwningTransition, TransitionPropertyPath, OUT TransitionValue)) { return TransitionValue.ID != TransitionID; } } return true; })
459     Записывает в DetailsViewArgs.ViewIdentifier значение FName(StateOwningTransition->Name.ToString() + "_Transition_" + TransitionID.ToString() + "_STransitionNode")
460     Записывает в DetailsViewArgs.ExpansionPersistenceMethod значение FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier
462     Объявляет — TSharedRef<IDetailsView> StateDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
463     Вызывает StateDetailsView->SetExtensionHandler(MakeShared<FStateTreeBindingExtension>())
464     Вызывает StateDetailsView->SetChildrenCustomizationHandler(MakeShared<FStateTreeBindingsChildrenCustomization>())
465     Вызывает StateDetailsView->SetObject(StateOwningTransition)
467     Возвращает StateDetailsView
471 Возвращает SNullWidget::NullWidget
```

<a id="sym-749393"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody::__anon6b5625d20102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 414 · function

```
UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody::__anon6b5625d20102(const TSharedRef<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST с фрагментами · строки 414–458

```
413 Захват лямбды — [ViewModel = ViewModel, TransitionID = TransitionID, StateOwningTransition = StateOwningTransition]
415 Объявляет — const FStructProperty* TransitionPropertyStruct = nullptr;
417 Если (const FStructProperty* PropertyStruct = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
419   Если (PropertyStruct->Struct == FStateTreeTransition::StaticStruct())
421     Записывает в TransitionPropertyStruct значение PropertyStruct
425 Объявляет — TSharedPtr<IPropertyHandle> TransitionPropertyHandle = TransitionPropertyStruct ? InPropertyHandle : InPropertyHandle->GetParentHandle();
428 Цикл с условием — while (TransitionPropertyHandle && !TransitionPropertyStruct)
430   Если (const FProperty* ParentProperty = TransitionPropertyHandle->GetProperty())
432     Если (const FStructProperty* ParentPropertyStruct = CastField<FStructProperty>(ParentProperty))
434       Если (ParentPropertyStruct->Struct == FStateTreeTransition::StaticStruct())
436         Записывает в TransitionPropertyStruct значение ParentPropertyStruct
441   Если (!TransitionPropertyStruct)
443     Записывает в TransitionPropertyHandle значение TransitionPropertyHandle->GetParentHandle()
447 Если (TransitionPropertyStruct && TransitionPropertyHandle)
449   Объявляет — FStateTreeTransition TransitionValue;
450   Объявляет — FString TransitionPropertyPath(TransitionPropertyHandle->GetPropertyPath());
451   Если (PropertyPathHelpers::GetPropertyValue(StateOwningTransition, TransitionPropertyPath, OUT TransitionValue))
453     Возвращает TransitionValue.ID != TransitionID
457 Возвращает true
```

<a id="sym-749394"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 474 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed()
```

AST · строки 474–491

```
476 Объявляет — TWeakPtr<STransitionNode> ThisWeak = StaticCastSharedRef<STransitionNode>(AsShared());
477 Объявляет — auto RefreshTransitionNode = [ThisWeak](float) { if (TSharedPtr<STransitionNode> ThisPinned = ThisWeak.Pin()) { ThisPinned->RegenerateWidgetForLOD(ThisPinned->CurrentLOD); } // Run just once return false; };
490 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda(RefreshTransitionNode))
```

<a id="sym-749395"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed::__anon6b5625d20202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 478 · function

```
UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed::__anon6b5625d20202(float)
```

Лямбда AST · строки 478–486

```
477 Захват лямбды — [ThisWeak]
479 Если (TSharedPtr<STransitionNode> ThisPinned = ThisWeak.Pin())
481   Вызывает ThisPinned->RegenerateWidgetForLOD(ThisPinned->CurrentLOD)
485 Возвращает false
```

<a id="sym-749396"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnTransitionModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 493 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnTransitionModified(const UStateTreeState * OwningState,const FGuid & InTransitionID)
```

AST · строки 493–499

```
495 Если (TransitionID == InTransitionID)
497   Вызывает RefreshNodeDelayed()
```

<a id="sym-749397"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnHideParentTransitionsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 501 · function

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnHideParentTransitionsChanged(TOptional<bool>)
```

Передаёт управление RefreshNodeDelayed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает RefreshNodeDelayed()
```

<a id="sym-749398"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnDeleteTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 506 · function

```
FReply UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnDeleteTransitionClicked()
```

AST · строки 506–518

```
508 Объявляет — FStateTreeTransition* Transition = ViewModel->GetMutableTransitionByID(TransitionID);
509 Если (Transition && ViewState.IsValid())
511   Если (const UStateTreeState* State = ViewModel->GetSourceStateFromTransition(Transition))
513     Вызывает ViewModel->RemoveTransition(const_cast<UStateTreeState*>(State), TransitionID)
517 Возвращает FReply::Handled()
```

<a id="sym-749399"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::GetDeleteTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 520 · function

```
FSlateColor UE::StateTree::Editor::StateCentricView::STransitionNode::GetDeleteTransitionColor() const
```

AST · строки 520–523

```
522 Возвращает DeleteTransitionButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-749400"></a>

## UE::StateTree::Editor::StateCentricView::SInTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 531 · function

```
FName UE::StateTree::Editor::StateCentricView::SInTransitionNode::GetNodeName() const
```

AST · строки 531–534

```
533 Возвращает NodeID
```

<a id="sym-749401"></a>

## UE::StateTree::Editor::StateCentricView::SInTransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 536 · function

```
void UE::StateTree::Editor::StateCentricView::SInTransitionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 536–540

```
538 Записывает в TransitionDirection значение EStateTransitionDirection::In
539 Вызывает STransitionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749402"></a>

## UE::StateTree::Editor::StateCentricView::SOutTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 548 · function

```
FName UE::StateTree::Editor::StateCentricView::SOutTransitionNode::GetNodeName() const
```

AST · строки 548–551

```
550 Возвращает NodeID
```

<a id="sym-749403"></a>

## UE::StateTree::Editor::StateCentricView::SOutTransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.cpp, строка 553 · function

```
void UE::StateTree::Editor::StateCentricView::SOutTransitionNode::Construct_InitializeNodePersistentPreLOD()
```

AST · строки 553–557

```
555 Записывает в TransitionDirection значение EStateTransitionDirection::Out
556 Вызывает STransitionNode::Construct_InitializeNodePersistentPreLOD()
```

<a id="sym-749404"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 34 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct(const SExtendableNode::FArguments & InArgs,TSharedRef<FStateTreeViewModel> InViewModel,TNotNull<UStateTreeState * > InViewState,TNotNull<FStateTreeTransition * > InTransition)
```

[Разбор связанной реализации](symbols-0750.md#sym-749388)

<a id="sym-749405"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 42 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749389)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749406"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateBuiltInExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 43 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateBuiltInExtensions(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749390)

<a id="sym-749407"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeHeader

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeHeader(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749391)

<a id="sym-749408"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::STransitionNode::Construct_GenerateNodeBody(const EExtendableNodeLOD InLOD)
```

[Разбор связанной реализации](symbols-0750.md#sym-749392)

<a id="sym-749409"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 51 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::RefreshNodeDelayed()
```

[Разбор связанной реализации](symbols-0750.md#sym-749394)

Комментарий исходника

```
Method to refresh this node delayed
```

<a id="sym-749410"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnTransitionModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 54 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnTransitionModified(const UStateTreeState * OwningState,const FGuid & InTransitionID)
```

[Разбор связанной реализации](symbols-0750.md#sym-749396)

Комментарий исходника

```
Callback for transtion modified
```

<a id="sym-749411"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnHideParentTransitionsChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 57 · prototype

```
void UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnHideParentTransitionsChanged(TOptional<bool>)
```

[Разбор связанной реализации](symbols-0750.md#sym-749397)

Комментарий исходника

```
Callback for hide parents modified
```

<a id="sym-749412"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnDeleteTransitionClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 60 · prototype

```
FReply UE::StateTree::Editor::StateCentricView::STransitionNode::HandleOnDeleteTransitionClicked()
```

[Разбор связанной реализации](symbols-0750.md#sym-749398)

Комментарий исходника

```
Callback for delete transition button
```

<a id="sym-749413"></a>

## UE::StateTree::Editor::StateCentricView::STransitionNode::GetDeleteTransitionColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 63 · prototype

```
FSlateColor UE::StateTree::Editor::StateCentricView::STransitionNode::GetDeleteTransitionColor() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749399)

Комментарий исходника

```
Minor UI / UX callbacks
```

<a id="sym-749414"></a>

## UE::StateTree::Editor::StateCentricView::SInTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 100 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SInTransitionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749400)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749415"></a>

## UE::StateTree::Editor::StateCentricView::SInTransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 106 · prototype

```
void UE::StateTree::Editor::StateCentricView::SInTransitionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749401)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749416"></a>

## UE::StateTree::Editor::StateCentricView::SOutTransitionNode::GetNodeName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 125 · prototype

```
FName UE::StateTree::Editor::StateCentricView::SOutTransitionNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749402)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749417"></a>

## UE::StateTree::Editor::StateCentricView::SOutTransitionNode::Construct_InitializeNodePersistentPreLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/STransitionNode.h, строка 131 · prototype

```
void UE::StateTree::Editor::StateCentricView::SOutTransitionNode::Construct_InitializeNodePersistentPreLOD()
```

[Разбор связанной реализации](symbols-0750.md#sym-749403)

Комментарий исходника

```
~ Begin SExtendableNode Interface
```

<a id="sym-749418"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateTransitionsViewWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateTransitionsViewWidget(const EExtendableNodeLOD LOD,TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<UStateTreeState * > ViewState,const EStateTransitionDirection TransitionDirection)
```

AST · строки 41–182

```
46 Объявляет — UStateTreeState* CentralState = ViewModel->GetViewState();
48 Если (LOD == EExtendableNodeLOD::Hidden || LOD == EExtendableNodeLOD::Collapsed)
50   Возвращает SNullWidget::NullWidget
52 Иначе
52   Если (ensure(LOD == EExtendableNodeLOD::Minimal || LOD == EExtendableNodeLOD::Full))
54     Объявляет — TArray<FStateTreeTransition*> Transitions;
55     Если (TransitionDirection == EStateTransitionDirection::In)
57       Записывает в Transitions значение ViewModel->GetStateInTransitions(ViewState)
59     Иначе
59       Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
61         Записывает в Transitions значение ViewModel->GetStateOutTransitions(ViewState)
64     Объявляет — TSharedRef<SVerticalBox> TransitionListBody = SNew(SVerticalBox);
66     Если (ViewState == CentralState && TransitionDirection == EStateTransitionDirection::In)
68       Если (const UStateTreeState* ParentState = ViewState->Parent)
70         Если (ParentState->SelectionBehavior != EStateTreeStateSelectionBehavior::None && ParentState->SelectionBehavior != EStateTreeStateSelectionBehavior::TryEnterState && ParentState->SelectionBehavior != EStateTreeStateSelectionBehavior::TryFollowTransitions)
74           Объявляет — TSharedPtr<SWidget> ParentSelectionWidget = SNew(SParentSelectionNode, ViewModel, ViewState) .Clipping(EWidgetClipping::OnDemand) .Config({ .InitialLOD = LOD });
78           Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bJustifyCentralViewTransitions)
80             Операция — TransitionListBody->AddSlot() .FillContentHeight(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ ParentSelectionWidget.ToSharedRef() ]
88           Иначе
90             Операция — TransitionListBody->AddSlot() .AutoHeight() .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ ParentSelectionWidget.ToSharedRef() ]
101     Если (ViewState == CentralState && TransitionDirection == EStateTransitionDirection::Out)
103       Если (ViewState->Children.IsEmpty() && ViewState->Transitions.IsEmpty())
105         Объявляет — TSharedPtr<SWidget> ImplicitRootTransitionWidget = SNew(SImplicitRootTransitionNode, ViewModel, ViewState) .Clipping(EWidgetClipping::OnDemand) .Config({ .InitialLOD = LOD });
109         Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bJustifyCentralViewTransitions)
111           Операция — TransitionListBody->AddSlot() .FillContentHeight(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ ImplicitRootTransitionWidget.ToSharedRef() ]
119         Иначе
121           Операция — TransitionListBody->AddSlot() .AutoHeight() .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ ImplicitRootTransitionWidget.ToSharedRef() ]
131     Перебор — for (FStateTreeTransition* Transition : Transitions)
133       Объявляет — TSharedPtr<SWidget> TransitionNodeWidget;
134       Если (TransitionDirection == EStateTransitionDirection::In)
136         Записывает в TransitionNodeWidget значение SNew(SInTransitionNode, ViewModel, ViewState, Transition) .Clipping(EWidgetClipping::OnDemand) .Config({ .InitialLOD = LOD })
140       Иначе
140         Если (ensure(TransitionDirection == EStateTransitionDirection::Out))
142           Записывает в TransitionNodeWidget значение SNew(SOutTransitionNode, ViewModel, ViewState, Transition) .Clipping(EWidgetClipping::OnDemand) .Config({ .InitialLOD = LOD })
148       Если (ViewState == CentralState && UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bJustifyCentralViewTransitions)
150         Операция — TransitionListBody->AddSlot() .FillContentHeight(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ TransitionNodeWidget.ToSharedRef() ]
158       Иначе
160         Операция — TransitionListBody->AddSlot() .AutoHeight() .Padding(FMargin(8.0, 6.0, 8.0, 6.0)) [ TransitionNodeWidget.ToSharedRef() ]
169     Если (Transitions.Num() > 0)
171       Объявляет — SVerticalBox::FSlot& FirstSlot = TransitionListBody->GetSlot(0);
172       Объявляет — SVerticalBox::FSlot& LastSlot = TransitionListBody->GetSlot(TransitionListBody->NumSlots() - 1);
174       Вызывает FirstSlot.SetPadding(FirstSlot.GetPadding() + FMargin(0.0, 6.0, 0.0, 0.0))
175       Вызывает LastSlot.SetPadding(LastSlot.GetPadding() + FMargin(0.0, 0.0, 0.0, 6.0))
178     Возвращает TransitionListBody
181 Возвращает SNullWidget::NullWidget
```

<a id="sym-749419"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 184 · function

```
TSharedRef<SButton> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton(const EExtendableNodeLOD LOD,TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > ViewState)
```

AST · строки 184–203

```
186 Объявляет — TWeakPtr<FStateTreeViewModel> WeakViewModel = ViewModel;
187 Объявляет — auto SelectStateCallback = [WeakViewModel, ViewState](const FGeometry&, const FPointerEvent& ) { if (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin()) { ViewModelPinned->SetSelection(const_cast<UStateTreeState*>(NotNullGet(ViewState))); } return FReply::Handled(); };
197 Объявляет — TSharedRef<SButton> Result = SNew(SButton) .ButtonStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FButtonStyle>("StateTree.CentricView.HoverHighlight"));
200 Вызывает Result->SetOnMouseDoubleClick(FPointerEventHandler::CreateLambda(SelectStateCallback))
202 Возвращает Result
```

<a id="sym-749420"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton::__anonb67344630102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 188 · function

```
UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton::__anonb67344630102(const FGeometry&, const FPointerEvent& )
```

Лямбда AST · строки 188–195

```
187 Захват лямбды — [WeakViewModel, ViewState]
189 Если (TSharedPtr<FStateTreeViewModel> ViewModelPinned = WeakViewModel.Pin())
191   Вызывает ViewModelPinned->SetSelection(const_cast<UStateTreeState*>(NotNullGet(ViewState)))
194 Возвращает FReply::Handled()
```

<a id="sym-749421"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::AddChildStateFootnoteExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 205 · function

```
void UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::AddChildStateFootnoteExtensions(const EExtendableNodeLOD InLOD,TNotNull<SStateTreeExtendableNode * > InSourceNode,TArray<TSharedPtr<FDeferredCleanupSlateBrush>> & OutChildStateBrushes)
```

AST · строки 205–324

```
209 Объявляет — TSharedPtr<FStateTreeViewModel> ViewModel = InSourceNode->ViewModel;
210 Объявляет — TWeakObjectPtr<UStateTreeState> ViewState = InSourceNode->ViewState;
212 Вызывает OutChildStateBrushes.Reset()
214 Если (InLOD == EExtendableNodeLOD::Full)
218   Объявляет — TArray<UStateTreeState*> ChildStates = ViewModel->GetStateChildren(ViewState.Get());
220   Если (ChildStates.IsEmpty())
222     Завершает вызов без значения
225   Объявляет — TSharedRef<SWidget> ChildStateAreaHeader = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.0, 5.0, 0.0, 5.0)) [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelEditor.Tabs.Outliner")) .ColorAndOpacity(FStyleColors::Foreground) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.0, 0.0, 0.0, 0.0)) [ SNew(STextBlock) .Text(LOCTEXT("StateCentricChildHeader", "Children")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .ColorAndOpacity(FStyleColors::Foreground) ];
250   Объявляет — TSharedRef<SVerticalBox> ChildStateAreaBody = SNew(SVerticalBox);
252   Перебор — for (UStateTreeState* ChildState : ChildStates)
254     Объявляет — TSharedPtr<FDeferredCleanupSlateBrush> ChildStateBrush = FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(ViewModel.ToSharedRef(), ChildState);
256     Объявляет — TSharedRef<SWidget> ChildStateBottomExtension = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(ChildStateBrush->GetSlateBrush()) ] + SOverlay::Slot() [ FStateCentricViewUtils::GenerateGotoStateButton(InLOD, ViewModel.ToSharedRef(), ChildState) ] + SOverlay::Slot() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(12.0, 0.0, 2.0, 0.0)) .AutoWidth() [ SNew(SImage) .Image(ViewModel->GetSelectorIcon(ChildState)) .ColorAndOpacity(FStyleColors::Foreground) .Visibility(EVisibility::HitTestInvisible) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(ChildState->Name)) .TextStyle(&FStateTreeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("Normal.Normal")) .ColorAndOpacity(FStyleColors::White) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(ViewModel.Get()).bWordWrapChildStates) ] ];
294     Вызывает OutChildStateBrushes.Add(ChildStateBrush)
296     Операция — ChildStateAreaBody->AddSlot() .Padding(FMargin(16.0, 8.0, 16.0, 0.0)) .AutoHeight() [ ChildStateBottomExtension ]
305   Объявляет — TSharedRef<SExpandableArea> ChildStateArea = SNew(SExpandableArea) .Clipping(EWidgetClipping::OnDemand) .InitiallyCollapsed(false) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderContent() [ ChildStateAreaHeader ] .BodyContent() [ ChildStateAreaBody ];
319   Вызывает InSourceNode->AddExtension(ChildStateArea) .SetLocation(EExtensionLocation::Footnote) .SetPadding(FMargin(0.0, 0.0, 0.0, 4.0)) .SetAutoSize()
```

<a id="sym-749422"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetDesiredParentLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 326 · function

```
TOptional<EExtendableNodeLOD> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetDesiredParentLOD(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<UStateTreeState * > ParentState)
```

AST · строки 326–340

```
328 Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
329 Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
331 Объявляет — TOptional<EExtendableNodeLOD> PerUserSettingsParentLOD = UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).GetParentHireachyLOD();
332 Объявляет — TOptional<EExtendableNodeLOD> PerStateTreeParentLOD = StateCentricEditorData->PerStateTreeUserSettings.GetParentHireachyLOD();
334 Если (EExtendableNodeLOD* LastUserSetParentLOD = StateCentricEditorData->LastUserSetParentStateLOD.Find(ParentState->ID))
336   Возвращает *LastUserSetParentLOD
339 Возвращает PerStateTreeParentLOD ? PerStateTreeParentLOD : PerUserSettingsParentLOD
```

<a id="sym-749423"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetNumParentsToShow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 342 · function

```
uint32 UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetNumParentsToShow(TSharedRef<FStateTreeViewModel> ViewModel)
```

AST · строки 342–354

```
344 Объявляет — UStateTreeEditorData* EditorData = const_cast<UStateTreeEditorData*>(ViewModel->GetStateTreeEditorData());
345 Объявляет — UStateCentricViewEditorDataExtension* StateCentricEditorData = EditorData->GetOrCreateExtension<UStateCentricViewEditorDataExtension>();
347 Объявляет — uint32 GlobalNumParentsToShow = UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).MaxNumParentsToShow;
348 Объявляет — TOptional<uint32> UserNumParentsToShow = UStateCentricViewPerUserSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).GetNumParentsShown();
350 Объявляет — uint32 SettingsNumParentsToShow = UserNumParentsToShow.Get(GlobalNumParentsToShow);
351 Объявляет — TOptional<uint32> PerStateTreeNumParentsToShow = StateCentricEditorData->PerStateTreeUserSettings.GetNumParentsShown();
353 Возвращает PerStateTreeNumParentsToShow.Get(SettingsNumParentsToShow)
```

<a id="sym-749424"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutline

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 356 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutline(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 356–373

```
358 Объявляет — const FSlateBrush* BaseBrush = FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.HalfTopOutline");
360 Объявляет — FSlateBrush Result = *BaseBrush;
363 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Bright).CopyWithNewOpacity(0.0f)
364 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Bright)
366 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
368   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedHighlightColor(State, EStateTreeViewModelColorAdjustment::Bright).CopyWithNewOpacity(0.0f)
369   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State, EStateTreeViewModelColorAdjustment::Bright)
372 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749425"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 375 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 375–397

```
377 Объявляет — const FSlateBrush* BaseBrush = FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.HalfTopOutline");
379 Объявляет — FSlateBrush Result = *BaseBrush;
382 Записывает в Result.TintColor значение ViewModel->GetStateColor(State).CopyWithNewOpacity(0.0f)
383 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State)
385 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
387   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedHighlightColor(State).CopyWithNewOpacity(0.0f)
388   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
390   Если (bEnableDepthBasedOutline)
392     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
396 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749426"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineCollapsed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 399 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineCollapsed(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 399–421

```
401 Объявляет — const FSlateBrush* BaseBrush = FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.HalfTopOutline");
403 Объявляет — FSlateBrush Result = *BaseBrush;
406 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark).CopyWithNewOpacity(0.0f)
407 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
409 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
411   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedHighlightColor(State, EStateTreeViewModelColorAdjustment::Dark).CopyWithNewOpacity(0.0f)
412   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
414   Если (bEnableDepthBasedOutline)
416     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
420 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749427"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutline

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 423 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutline(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 423–447

```
425 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Outline") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Outline");
429 Объявляет — FSlateBrush Result = *BaseBrush;
432 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Bright).CopyWithNewOpacity(0.0f)
433 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Bright)
435 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
437   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedHighlightColor(State, EStateTreeViewModelColorAdjustment::Bright).CopyWithNewOpacity(0.0f)
438   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
440   Если (bEnableDepthBasedOutline)
442     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
446 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749428"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutlineMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 449 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutlineMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 449–473

```
451 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Outline") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Outline");
455 Объявляет — FSlateBrush Result = *BaseBrush;
458 Записывает в Result.TintColor значение ViewModel->GetStateColor(State).CopyWithNewOpacity(0.0f)
459 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State)
461 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
463   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedHighlightColor(State).CopyWithNewOpacity(0.0f)
464   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
466   Если (bEnableDepthBasedOutline)
468     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
472 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749429"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 475 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State,TOptional<FVector2f> ImageSize)
```

AST · строки 475–500

```
477 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Header.Background") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Header.Background");
481 Объявляет — FSlateBrush Result = *BaseBrush;
483 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
484 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
485 Записывает в Result.ImageSize значение ImageSize.Get(Result.ImageSize)
487 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
489   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
490   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
492   Если (bDisableDarkenHeader)
494     Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State)
495     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State)
499 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749430"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 502 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 502–526

```
504 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Header.Background") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Header.Background.Muted");
508 Объявляет — FSlateBrush Result = *BaseBrush;
510 Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
511 Записывает в Result.OutlineSettings.Color значение State->Children.IsEmpty() ? ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
513 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
515   Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
516   Записывает в Result.OutlineSettings.Color значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
518   Если (bDisableDarkenHeader)
520     Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State) : Result.TintColor
521     Записывает в Result.OutlineSettings.Color значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State) : Result.TintColor
525 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749431"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundCollapsed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 528 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundCollapsed(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 528–552

```
530 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Header.Background") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Header.Background.Muted");
534 Объявляет — FSlateBrush Result = *BaseBrush;
536 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Darker)
537 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Darker)
539 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
541   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
542   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
544   Если (bDisableDarkenHeader)
546     Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State)
547     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State)
551 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749432"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundMutedOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 554 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundMutedOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 554–577

```
556 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Background.Outlined") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Background.Muted.Outlined");
560 Объявляет — FSlateBrush Result = *BaseBrush;
562 Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
563 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Bright)
565 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
567   Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
568   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State, EStateTreeViewModelColorAdjustment::Bright)
570   Если (bDisableDarkenHeader)
572     Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State) : Result.TintColor
576 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749433"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundCollapsedOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 579 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundCollapsedOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 579–607

```
581 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Background.Outlined") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Background.Muted.Outlined");
585 Объявляет — FSlateBrush Result = *BaseBrush;
587 Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
588 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
590 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
592   Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark) : Result.TintColor
593   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
595   Если (bEnableDepthBasedOutline)
597     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
600   Если (bDisableDarkenHeader)
602     Записывает в Result.TintColor значение State->Children.IsEmpty() ? ViewModel->GetHierarchyBasedBackgroundColor(State) : Result.TintColor
606 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749434"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateFootnoteBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 609 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateFootnoteBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 609–618

```
611 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Footnote.Background") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Footnote.Background");
615 Объявляет — FSlateBrush Result = *BaseBrush;
617 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749435"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 620 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 620–648

```
622 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Subnode.Background.Outlined") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Subnode.Background.Outlined");
626 Объявляет — FSlateBrush Result = *BaseBrush;
628 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
629 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State)
631 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
633   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
634   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedHighlightColor(State)
636   Если (bEnableDepthBasedOutline)
638     Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Bright)
641   Если (bDisableDarkenHeader)
643     Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State)
647 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749436"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 650 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 650–673

```
652 Объявляет — const FSlateBrush* BaseBrush = State->Children.IsEmpty() ? FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Leaf.Subnode.Background") : FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Subnode.Background");
656 Объявляет — FSlateBrush Result = *BaseBrush;
658 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
659 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
661 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
663   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
664   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
666   Если (bDisableDarkenHeader)
668     Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State)
672 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749437"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateCollapsedBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 675 · function

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateCollapsedBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

AST · строки 675–696

```
677 Объявляет — const FSlateBrush* BaseBrush = FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.Parent.Subnode.Background");
679 Объявляет — FSlateBrush Result = *BaseBrush;
681 Записывает в Result.TintColor значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
682 Записывает в Result.OutlineSettings.Color значение ViewModel->GetStateColor(State, EStateTreeViewModelColorAdjustment::Dark)
684 Если (UStateCentricViewSettings::GetSchemaSettingsDefaultFallback(&ViewModel.Get()).bEnableHierarchyDrivenColors)
686   Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
687   Записывает в Result.OutlineSettings.Color значение ViewModel->GetHierarchyBasedBackgroundColor(State, EStateTreeViewModelColorAdjustment::Dark)
689   Если (bDisableDarkenHeader)
691     Записывает в Result.TintColor значение ViewModel->GetHierarchyBasedBackgroundColor(State)
695 Возвращает FDeferredCleanupSlateBrush::CreateBrush(Result)
```

<a id="sym-749438"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 698 · function

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeBackground()
```

AST · строки 698–701

```
700 Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.SubNode.Background")
```

<a id="sym-749439"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeFootnoteBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.cpp, строка 703 · function

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeFootnoteBackground()
```

AST · строки 703–706

```
705 Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTree.CentricView.SubNode.Footnote.Background")
```

<a id="sym-749440"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateTransitionsViewWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateTransitionsViewWidget(const EExtendableNodeLOD LOD,TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<UStateTreeState * > ViewState,const EStateTransitionDirection TransitionDirection)
```

[Разбор связанной реализации](symbols-0750.md#sym-749418)

Комментарий исходника

```
Build a view of transitions for given LOD / state / direction
```

<a id="sym-749441"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 38 · prototype

```
TSharedRef<SButton> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GenerateGotoStateButton(const EExtendableNodeLOD LOD,TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > ViewState)
```

[Разбор связанной реализации](symbols-0750.md#sym-749419)

Комментарий исходника

```
Build a transparent button that jumps to given state
```

<a id="sym-749442"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::AddChildStateFootnoteExtensions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 43 · prototype

```
void UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::AddChildStateFootnoteExtensions(const EExtendableNodeLOD InLOD,TNotNull<SStateTreeExtendableNode * > InSourceNode,TArray<TSharedPtr<FDeferredCleanupSlateBrush>> & OutSlateBrushResouces)
```

[Разбор связанной реализации](symbols-0750.md#sym-749421)

Комментарий исходника

```
Adds list of child state extensions at footnote for Full LOD
```

<a id="sym-749443"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetDesiredParentLOD

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 48 · prototype

```
TOptional<EExtendableNodeLOD> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetDesiredParentLOD(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<UStateTreeState * > ParentState)
```

[Разбор связанной реализации](symbols-0750.md#sym-749422)

Комментарий исходника

```
Gets desired parent LOD based on various settings
```

<a id="sym-749444"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetNumParentsToShow

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 51 · prototype

```
uint32 UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetNumParentsToShow(TSharedRef<FStateTreeViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0750.md#sym-749423)

Комментарий исходника

```
Gets number of parents to show
```

<a id="sym-749445"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutline

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 54 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutline(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749424)

Комментарий исходника

```
Helpers to get brushes based on if state is parent / leaf w/ appropriate colors
```

<a id="sym-749446"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 55 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749425)

Комментарий исходника

```
Helpers to get brushes based on if state is parent / leaf w/ appropriate colors
```

<a id="sym-749447"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineCollapsed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 56 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHalfTopOutlineCollapsed(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749426)

Комментарий исходника

```
Helpers to get brushes based on if state is parent / leaf w/ appropriate colors
```

<a id="sym-749448"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutline

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 57 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutline(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749427)

Комментарий исходника

```
Helpers to get brushes based on if state is parent / leaf w/ appropriate colors
```

<a id="sym-749449"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutlineMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 58 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateOutlineMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749428)

Комментарий исходника

```
Helpers to get brushes based on if state is parent / leaf w/ appropriate colors
```

<a id="sym-749450"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 60 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State,TOptional<FVector2f> ImageSize={})
```

[Разбор связанной реализации](symbols-0750.md#sym-749429)

<a id="sym-749451"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundMuted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 61 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundMuted(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749430)

<a id="sym-749452"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundCollapsed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 62 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateHeaderBackgroundCollapsed(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749431)

<a id="sym-749453"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundMutedOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 64 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundMutedOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749432)

<a id="sym-749454"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundCollapsedOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 65 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateBackgroundCollapsedOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749433)

<a id="sym-749455"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateFootnoteBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 67 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateFootnoteBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749434)

<a id="sym-749456"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 69 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackgroundOutlined(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749435)

<a id="sym-749457"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 70 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateSubnodeBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749436)

<a id="sym-749458"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateCollapsedBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 71 · prototype

```
TSharedPtr<FDeferredCleanupSlateBrush> UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::MakeStateCollapsedBackground(TSharedRef<FStateTreeViewModel> ViewModel,TNotNull<const UStateTreeState * > State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749437)

<a id="sym-749459"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 74 · prototype

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeBackground()
```

[Разбор связанной реализации](symbols-0750.md#sym-749438)

Комментарий исходника

```
Helpers to get standard state centric brushes
```

<a id="sym-749460"></a>

## UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeFootnoteBackground

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/View/StateCentricViewUtils.h, строка 75 · prototype

```
const FSlateBrush * UE::StateTree::Editor::StateCentricView::FStateCentricViewUtils::GetSubNodeFootnoteBackground()
```

[Разбор связанной реализации](symbols-0750.md#sym-749439)

<a id="sym-749461"></a>

## UStateCentricViewEditorDataExtension::UStateCentricViewEditorDataExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 7 · function

```
UStateCentricViewEditorDataExtension::UStateCentricViewEditorDataExtension()
```

AST · строки 7–11

```
9 Записывает в InTransitionSplitterSizeRule значение SSplitter::ESizeRule::FractionOfParent
10 Записывает в OutTransitionSplitterSizeRule значение SSplitter::ESizeRule::FractionOfParent
```

<a id="sym-749462"></a>

## UStateCentricViewEditorDataExtension::ResetSplitters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 13 · function

```
void UStateCentricViewEditorDataExtension::ResetSplitters()
```

AST · строки 13–20

```
15 Записывает в LeftSpacerSplitterValue значение 0.025f
16 Записывает в InTransitionSplitterValue значение 0.1875f
17 Записывает в MainNodeSplitterValue значение 0.375f
18 Записывает в OutTransitionSplitterValue значение 0.4375f
19 Записывает в RightSpacerSplitterValue значение 0.025f
```

<a id="sym-749463"></a>

## UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 22 · function

```
float UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue() const
```

AST · строки 22–25

```
24 Возвращает LeftSpacerSplitterValue
```

<a id="sym-749464"></a>

## UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 27 · function

```
float UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue() const
```

AST · строки 27–30

```
29 Возвращает InTransitionSplitterValue
```

<a id="sym-749465"></a>

## UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 32 · function

```
float UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue() const
```

AST · строки 32–35

```
34 Возвращает MainNodeSplitterValue
```

<a id="sym-749466"></a>

## UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 37 · function

```
float UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue() const
```

AST · строки 37–40

```
39 Возвращает OutTransitionSplitterValue
```

<a id="sym-749467"></a>

## UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 42 · function

```
float UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue() const
```

AST · строки 42–45

```
44 Возвращает RightSpacerSplitterValue
```

<a id="sym-749468"></a>

## UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 47 · function

```
SSplitter::ESizeRule UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule() const
```

AST · строки 47–50

```
49 Возвращает InTransitionSplitterSizeRule
```

<a id="sym-749469"></a>

## UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 52 · function

```
SSplitter::ESizeRule UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule() const
```

AST · строки 52–55

```
54 Возвращает OutTransitionSplitterSizeRule
```

<a id="sym-749470"></a>

## UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 57 · function

```
void UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized(float InSize)
```

Выполняет присваивание LeftSpacerSplitterValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в LeftSpacerSplitterValue значение InSize
```

<a id="sym-749471"></a>

## UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 62 · function

```
void UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized(float InSize)
```

Выполняет присваивание InTransitionSplitterValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в InTransitionSplitterValue значение InSize
```

<a id="sym-749472"></a>

## UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 67 · function

```
void UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized(float InSize)
```

Выполняет присваивание MainNodeSplitterValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в MainNodeSplitterValue значение InSize
```

<a id="sym-749473"></a>

## UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 72 · function

```
void UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized(float InSize)
```

Выполняет присваивание OutTransitionSplitterValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в OutTransitionSplitterValue значение InSize
```

<a id="sym-749474"></a>

## UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.cpp, строка 77 · function

```
void UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized(float InSize)
```

Выполняет присваивание RightSpacerSplitterValue из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в RightSpacerSplitterValue значение InSize
```

<a id="sym-749475"></a>

## UStateCentricViewEditorDataExtension::UStateCentricViewEditorDataExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 27 · prototype

```
UStateCentricViewEditorDataExtension::UStateCentricViewEditorDataExtension()
```

[Разбор связанной реализации](symbols-0750.md#sym-749461)

<a id="sym-749476"></a>

## UStateCentricViewEditorDataExtension::ResetSplitters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 60 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::ResetSplitters()
```

[Разбор связанной реализации](symbols-0750.md#sym-749462)

<a id="sym-749477"></a>

## UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 62 · prototype

```
UE_API float UStateCentricViewEditorDataExtension::HandleGetLeftSpacerSplitterValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749463)

<a id="sym-749478"></a>

## UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 63 · prototype

```
UE_API float UStateCentricViewEditorDataExtension::HandleGetInTransitionSplitterValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749464)

<a id="sym-749479"></a>

## UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 64 · prototype

```
UE_API float UStateCentricViewEditorDataExtension::HandleGetMainNodeSplitterValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749465)

<a id="sym-749480"></a>

## UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 65 · prototype

```
UE_API float UStateCentricViewEditorDataExtension::HandleGetOutTransitionSplitterValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749466)

<a id="sym-749481"></a>

## UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 66 · prototype

```
UE_API float UStateCentricViewEditorDataExtension::HandleGetRightSpacerSplitterValue() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749467)

<a id="sym-749482"></a>

## UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 68 · prototype

```
SSplitter::ESizeRule UStateCentricViewEditorDataExtension::GetInTransitionSplitterSizeRule() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749468)

<a id="sym-749483"></a>

## UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 69 · prototype

```
SSplitter::ESizeRule UStateCentricViewEditorDataExtension::GetOutTransitionSplitterSizeRule() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749469)

<a id="sym-749484"></a>

## UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 71 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::HandleOnLeftSpacerSplitterResized(float InSize)
```

[Разбор связанной реализации](symbols-0750.md#sym-749470)

<a id="sym-749485"></a>

## UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 72 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::HandleOnInTransitionSplitterResized(float InSize)
```

[Разбор связанной реализации](symbols-0750.md#sym-749471)

<a id="sym-749486"></a>

## UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 73 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::HandleOnMainNodeSplitterResized(float InSize)
```

[Разбор связанной реализации](symbols-0750.md#sym-749472)

<a id="sym-749487"></a>

## UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 74 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::HandleOnOutTransitionSplitterResized(float InSize)
```

[Разбор связанной реализации](symbols-0750.md#sym-749473)

<a id="sym-749488"></a>

## UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 75 · prototype

```
UE_API void UStateCentricViewEditorDataExtension::HandleOnRightSpacerSplitterResized(float InSize)
```

[Разбор связанной реализации](symbols-0750.md#sym-749474)

<a id="sym-749489"></a>

## UStateCentricViewEditorDataExtension::GetStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateCentricView/ViewModel/StateCentricViewEditorDataExtension.h, строка 79 · function

```
UStateTreeEditorData * UStateCentricViewEditorDataExtension::GetStateTreeEditorData() const
```

Возвращает результат GetOuterUStateTreeEditorData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает GetOuterUStateTreeEditorData()
```

<a id="sym-749490"></a>

## UE::StateTree::FCompileNodeContext::FCompileNodeContext

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 31 · function

```
UE::StateTree::FCompileNodeContext::FCompileNodeContext(const FStateTreeDataView & InDataView,const FStateTreeBindableStructDesc & InDesc,const IStateTreeBindingLookup & InBindingLookup)
```

AST · строки 31–36

```
32 Инициализирует — : InstanceDataView(InDataView), Desc(InDesc), BindingLookup(InBindingLookup)
35 Пустое тело функции.
```

<a id="sym-749491"></a>

## UE::StateTree::FCompileNodeContext::AddValidationError

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 38 · function

```
void UE::StateTree::FCompileNodeContext::AddValidationError(const FText & Message)
```

Передаёт управление ValidationErrors.Add с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ValidationErrors.Add(Message)
```

<a id="sym-749492"></a>

## UE::StateTree::FCompileNodeContext::GetInstanceDataView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 43 · function

```
FStateTreeDataView UE::StateTree::FCompileNodeContext::GetInstanceDataView() const
```

AST · строки 43–46

```
45 Возвращает InstanceDataView
```

<a id="sym-749493"></a>

## UE::StateTree::FCompileNodeContext::HasBindingForProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 48 · function

```
bool UE::StateTree::FCompileNodeContext::HasBindingForProperty(const FName PropertyName) const
```

AST · строки 48–53

```
50 Объявляет — const FPropertyBindingPath& PropertyPath = FPropertyBindingPath(Desc.ID, PropertyName);
52 Возвращает BindingLookup.GetPropertyBindingSource(PropertyPath) != nullptr
```

<a id="sym-749494"></a>

## UE::StateTree::Compiler::FCheckOutersArchive::FCheckOutersArchive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 121 · function

```
UE::StateTree::Compiler::FCheckOutersArchive::FCheckOutersArchive(TNotNull<const UStateTree * > InStateTree,TNotNull<const UStateTreeEditorData * > InEditorData,FStateTreeCompilerLog & InLog)
```

AST · строки 121–128

```
122 Инициализирует — : StateTree(InStateTree) , EditorData(InEditorData) , Log(InLog)
126 Вызывает Super::SetIsSaving(true)
127 Вызывает Super::SetIsPersistent(true)
```

<a id="sym-749495"></a>

## UE::StateTree::Compiler::FCheckOutersArchive::ShouldSkipProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 130 · function

```
bool UE::StateTree::Compiler::FCheckOutersArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 130–141

```
133 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
135   Если (ObjectProperty->PropertyClass == UStateTreeEditorData::StaticClass())
137     Возвращает true
140 Возвращает false
```

<a id="sym-749496"></a>

## UE::StateTree::Compiler::FCheckOutersArchive::operator <<

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 143 · function

```
FArchive & UE::StateTree::Compiler::FCheckOutersArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 143–166

```
145 Если (Object)
147   Если (const FProperty* Property = GetSerializedProperty())
149     Если (Property->HasAnyPropertyFlags(CPF_InstancedReference))
151       Если (!Object->IsInOuter(StateTree))
153         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Compiled StateTree contains instanced object %s (%s), which does not belong to the StateTree. This is due to error in the State Tree node implementation."), *GetFullNameSafe(Object), *GetFullNameSafe(Object->GetClass()))
157       Если (Object->IsInOuter(EditorData))
159         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Compiled StateTree contains instanced object %s (%s), which still belongs to the Editor data. This is due to error in the State Tree node implementation."), *GetFullNameSafe(Object), *GetFullNameSafe(Object->GetClass()))
165 Возвращает *this
```

<a id="sym-749497"></a>

## UE::StateTree::Compiler::ScanProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 175 · function

```
void UE::StateTree::Compiler::ScanProperties(FStateTreeDataView Data,TFunctionRef<EPropertyVisitorResult (const FProperty * InProperty,const void * InAddress)> InFunc)
```

AST · строки 175–219

```
177 Объявляет — TSet<const UObject*> Visited;
178 Объявляет — auto ScanPropertiesRecursive = [&Visited, InFunc](auto&& Self, FStateTreeDataView CurrentData) { if (!CurrentData.IsValid()) { return; } for (TPropertyValueIterator<FProperty> It(CurrentData.GetStruct(), CurrentData.GetMemory()); It; ++It) { const FProperty* Property = It->Key; const void* Address = It->Value; if (!Address) { continue; } if (InFunc(Property, Address) == EPropertyVisitorResult::Break) { break; } if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property)) { if (const UObject* Object = ObjectProperty->GetObjectPropertyValue(Address)) { // Recurse into instanced object if (Property->HasAnyPropertyFlags(CPF_InstancedReference)) { if (!Visited.Contains(Object)) { Visited.Add(Object); Self(Self, FStateTreeDataView(const_cast<UObject*>(Object))); } } } } } };
218 Вызывает ScanPropertiesRecursive(ScanPropertiesRecursive, Data)
```

<a id="sym-749498"></a>

## UE::StateTree::Compiler::ScanProperties::__anonb2ef577d0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 179 · function

```
UE::StateTree::Compiler::ScanProperties::__anonb2ef577d0102(auto&& Self, FStateTreeDataView CurrentData)
```

Лямбда AST · строки 179–216

```
178 Захват лямбды — [&Visited, InFunc]
180 Если (!CurrentData.IsValid())
182   Завершает вызов без значения
185 Цикл — for (TPropertyValueIterator<FProperty> It(CurrentData.GetStruct(), CurrentData.GetMemory()); It; ++It)
187   Объявляет — const FProperty* Property = It->Key;
188   Объявляет — const void* Address = It->Value;
190   Если (!Address)
192     Переходит к следующей итерации — continue;
195   Если (InFunc(Property, Address) == EPropertyVisitorResult::Break)
197     Выходит из ближайшего цикла или switch — break;
200   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
202     Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(Address))
205       Если (Property->HasAnyPropertyFlags(CPF_InstancedReference))
207         Если (!Visited.Contains(Object))
209           Вызывает Visited.Add(Object)
210           Вызывает Self(Self, FStateTreeDataView(const_cast<UObject*>(Object)))
```

<a id="sym-749499"></a>

## UE::StateTree::Compiler::ScanLevelActorReferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 222 · function

```
void UE::StateTree::Compiler::ScanLevelActorReferences(FStateTreeDataView Data,TArray<const AActor * > & OutActors)
```

AST · строки 222–242

```
224 Вызывает ScanProperties(Data, [&OutActors](const FProperty* InProperty, const void* InAddress) { if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty)) { if (const UObject* Object = ObjectProperty->GetObjectPropertyValue(InAddress)) { if (const AActor* Actor = Cast<AActor>(Object)) { if (const ULevel* Level = Actor->GetLevel()) { OutActors.Add(Actor); } } } } return EPropertyVisitorResult::Continue; })
```

<a id="sym-749500"></a>

## UE::StateTree::Compiler::ScanLevelActorReferences::__anonb2ef577d0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 225 · function

```
UE::StateTree::Compiler::ScanLevelActorReferences::__anonb2ef577d0202(const FProperty* InProperty, const void* InAddress)
```

Лямбда AST · строки 225–241

```
224 Захват лямбды — [&OutActors]
226 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InProperty))
228   Если (const UObject* Object = ObjectProperty->GetObjectPropertyValue(InAddress))
230     Если (const AActor* Actor = Cast<AActor>(Object))
232       Если (const ULevel* Level = Actor->GetLevel())
234         Вызывает OutActors.Add(Actor)
240 Возвращает EPropertyVisitorResult::Continue
```

<a id="sym-749501"></a>

## UE::StateTree::Compiler::ValidateNoLevelActorReferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 244 · function

```
bool UE::StateTree::Compiler::ValidateNoLevelActorReferences(FStateTreeCompilerLog & Log,const FStateTreeBindableStructDesc & NodeDesc,const FStateTreeDataView NodeView,const FStateTreeDataView InstanceView)
```

AST · строки 244–267

```
246 Объявляет — TArray<const AActor*> LevelActors;
247 Вызывает ScanLevelActorReferences(NodeView, LevelActors)
248 Вызывает ScanLevelActorReferences(InstanceView, LevelActors)
249 Если (!LevelActors.IsEmpty())
251   Объявляет — TStringBuilder<256> AllActorsString;
252   Перебор — for (const AActor* Actor : LevelActors)
254     Если (AllActorsString.Len() > 0)
256       Обновляет AllActorsString операцией += с TEXT(", ")
258     Обновляет AllActorsString операцией += с *GetNameSafe(Actor)
260   Вызывает Log.Reportf(EMessageSeverity::Error, NodeDesc, TEXT("Level Actor references were found: %s. Direct Actor references are not allowed."), *AllActorsString)
263   Возвращает false
266 Возвращает true
```

<a id="sym-749502"></a>

## UE::StateTree::Compiler::StructHasAnyStructProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 270 · function

```
bool UE::StateTree::Compiler::StructHasAnyStructProperties(FConstStructView StructView)
```

AST · строки 270–289

```
272 Объявляет — bool bResult = false;
273 Вызывает ScanProperties(FStateTreeDataView(StructView.GetScriptStruct(), const_cast<uint8*>(StructView.GetMemory())), [&bResult](const FProperty* InProperty, const void* InAddress) { if (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty)) { if ((... || StructProperty->Struct->IsChildOf<T>())) { bResult = true; return EPropertyVisitorResult::Break; } } return EPropertyVisitorResult::Continue; })
288 Возвращает bResult
```

<a id="sym-749503"></a>

## UE::StateTree::Compiler::StructHasAnyStructProperties::__anonb2ef577d0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 275 · function

```
UE::StateTree::Compiler::StructHasAnyStructProperties::__anonb2ef577d0302(const FProperty* InProperty, const void* InAddress)
```

Лямбда AST · строки 275–286

```
274 Захват лямбды — [&bResult]
276 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
278   Если ((... || StructProperty->Struct->IsChildOf<T>()))
280     Записывает в bResult значение true
281     Возвращает EPropertyVisitorResult::Break
285 Возвращает EPropertyVisitorResult::Continue
```

<a id="sym-749504"></a>

## UE::StateTree::Compiler::IsPropertyChildOfAnyStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 292 · function

```
bool UE::StateTree::Compiler::IsPropertyChildOfAnyStruct(const FStateTreeBindableStructDesc & Struct,const FPropertyBindingPath & Path)
```

AST · строки 292–309

```
294 Объявляет — TArray<FPropertyBindingPathIndirection> Indirection;
295 Объявляет — const bool bResolved = Path.ResolveIndirections(Struct.Struct, Indirection);
297 Если (bResolved && Indirection.Num() > 0)
299   Объявляет — const FProperty* Property = Indirection.Last().GetProperty();
300   Вызывает check(Property)
302   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
304     Возвращает StructProperty->Struct && (... || StructProperty->Struct->IsChildOf<T>())
308 Возвращает false
```

<a id="sym-749505"></a>

## UE::StateTree::Compiler::IsNodeStructEligibleForBinding

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 311 · function

```
bool UE::StateTree::Compiler::IsNodeStructEligibleForBinding(FConstStructView NodeView)
```

AST · строки 311–316

```
313 Вызывает check(NodeView.GetScriptStruct() && NodeView.GetScriptStruct()->IsChildOf<FStateTreeNodeBase>())
315 Возвращает StructHasAnyStructProperties<FStateTreePropertyRef, FStateTreeDelegateDispatcher, FStateTreeDelegateListener>(NodeView)
```

<a id="sym-749506"></a>

## UE::StateTree::Compiler::FValidationResult::Log

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 318 · function

```
void UE::StateTree::Compiler::FValidationResult::Log(FStateTreeCompilerLog & Log,const TCHAR * ContextText,const FStateTreeBindableStructDesc & ContextStruct) const
```

AST · строки 318–321

```
320 Вызывает Log.Reportf(EMessageSeverity::Error, ContextStruct, TEXT("The StateTree is too complex. Compact index %s out of range %d/%d."), ContextText, Value, MaxValue)
```

<a id="sym-749507"></a>

## UE::StateTree::Compiler::GetBaseStructFromMetaData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 323 · function

```
const UScriptStruct * UE::StateTree::Compiler::GetBaseStructFromMetaData(const FProperty * Property,FString & OutBaseStructName)
```

AST · строки 323–340

```
325 Объявляет — static const FName NAME_BaseStruct = "BaseStruct";
327 Объявляет — const UScriptStruct* Result = nullptr;
328 Записывает в OutBaseStructName значение Property->GetMetaData(NAME_BaseStruct)
330 Если (!OutBaseStructName.IsEmpty())
332   Записывает в Result значение UClass::TryFindTypeSlow<UScriptStruct>(OutBaseStructName)
333   Если (!Result)
335     Записывает в Result значение LoadObject<UScriptStruct>(nullptr, *OutBaseStructName)
339 Возвращает Result
```

<a id="sym-749508"></a>

## UE::StateTree::Compiler::DuplicateInstanceObject

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 342 · function

```
UObject * UE::StateTree::Compiler::DuplicateInstanceObject(FStateTreeCompilerLog & Log,const FStateTreeBindableStructDesc & NodeDesc,FGuid NodeID,TNotNull<const UObject * > InstanceObject,TNotNull<UObject * > Owner)
```

AST · строки 342–361

```
344 Если (InstanceObject->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
346   Объявляет — const UStateTree* OuterStateTree = Owner->GetTypedOuter<UStateTree>();
347   Вызывает Log.Reportf(EMessageSeverity::Warning, NodeDesc, TEXT("Duplicating '%s' with an old class '%s' Please resave State Tree asset '%s'."), *InstanceObject->GetName(), *InstanceObject->GetClass()->GetName(), *GetFullNameSafe(OuterStateTree))
355 Объявляет — FName NewObjectName = InstanceObject->GetClass()->GetFName();
356 Цикл с условием — while (StaticFindObjectFastInternal(nullptr, Owner, NewObjectName, EFindObjectFlags::ExactClass) != nullptr)
358   Вызывает NewObjectName.SetNumber(NewObjectName.GetNumber() + 1)
360 Возвращает ::DuplicateObject(&(*InstanceObject), &(*Owner), NewObjectName)
```

<a id="sym-749509"></a>

## UE::StateTree::Compiler::MakeCompletionTasksMask

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 372 · function

```
FCompletionTasksMaskResult UE::StateTree::Compiler::MakeCompletionTasksMask(int32 FullStartBitIndex,TConstArrayView<FStateTreeEditorNode> AllTasks,TConstArrayView<int32> ValidTasks)
```

AST · строки 372–432

```
374 Объявляет — FStateTreeTasksCompletionStatus::FMaskType Mask = 0;
375 Объявляет — int32 NumberOfBitsNeeded = 0;
376 Объявляет — const int32 NumberOfTasks = ValidTasks.Num();
378 Объявляет — TBitArray<> ConsideredForCompletion;
379 Объявляет — bool bHasTaskConsideredForCompletion = false;
380 Цикл — for (int32 Index = 0; Index < NumberOfTasks; ++Index)
382   Объявляет — const int32 TaskIndex = ValidTasks[Index];
383   Объявляет — const bool bIsTaskConsideredForCompletion = UE::StateTreeEditor::EditorNodeUtils::IsTaskEnabled(AllTasks[TaskIndex]) && UE::StateTreeEditor::EditorNodeUtils::IsTaskConsideredForCompletion(AllTasks[TaskIndex]);
386   Вызывает ConsideredForCompletion.Add(bIsTaskConsideredForCompletion)
387   Обновляет bHasTaskConsideredForCompletion операцией |= с bIsTaskConsideredForCompletion
390 Записывает в NumberOfBitsNeeded значение NumberOfTasks
396 Если (!bHasTaskConsideredForCompletion)
398   Обновляет Mask операцией |= с 1
399   Операция — ++NumberOfBitsNeeded
402 Цикл — for (int32 Index = NumberOfTasks - 1; Index >= 0; --Index)
404   Обновляет Mask операцией <<= с 1
405   Если (ConsideredForCompletion[Index])
407     Обновляет Mask операцией |= с 1
411 Объявляет — constexpr int32 NumberOfBitsPerMask = sizeof(FStateTreeTasksCompletionStatus::FMaskType) * 8;
414 Объявляет — const int32 CurrentEndBitIndex = FullStartBitIndex + NumberOfBitsNeeded;
415 Объявляет — const int32 NewMaskBufferIndex = (CurrentEndBitIndex - 1) / NumberOfBitsPerMask;
416 Если (NewMaskBufferIndex != FullStartBitIndex / NumberOfBitsPerMask)
419   Объявляет — const int32 NewMaskFirstTaskBitOffset = 0;
420   Объявляет — const int32 NewMaskEndTaskBitOffset = (NewMaskBufferIndex * NumberOfBitsPerMask) + NumberOfBitsNeeded;
421   Возвращает { .Mask = Mask, .MaskBufferIndex = NewMaskBufferIndex, .MaskFirstTaskBitOffset = NewMaskFirstTaskBitOffset, .FullMaskEndTaskBitOffset = NewMaskEndTaskBitOffset }
423 Иначе
425   Объявляет — const int32 NewMaskFirstTaskBitOffset = FullStartBitIndex % NumberOfBitsPerMask;
426   Объявляет — const int32 NewMaskEndTaskBitOffset = CurrentEndBitIndex;
428   Обновляет Mask операцией <<= с NewMaskFirstTaskBitOffset
430   Возвращает { .Mask = Mask, .MaskBufferIndex = NewMaskBufferIndex, .MaskFirstTaskBitOffset = NewMaskFirstTaskBitOffset, .FullMaskEndTaskBitOffset = NewMaskEndTaskBitOffset }
```

<a id="sym-749510"></a>

## FStateTreeCompiler::AppendToStateTreeClassSchema

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 436 · function

```
void FStateTreeCompiler::AppendToStateTreeClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 436–451

```
438 Вызывает Context.Update(&UE::StateTree::Compiler::ClassSchemaVersion, sizeof(UE::StateTree::Compiler::ClassSchemaVersion))
440 Объявляет — auto UpdateContext = [&Context](const FStringView Name) { const IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(Name.GetData()); ensure(Variable != nullptr); const bool Value = Variable == nullptr || !Variable->GetBool(); Context.Update(&Value, sizeof(bool)); };
447 Вызывает UpdateContext(TEXT("StateTree.Compiler.EnableParameterDelegateDispatcherBinding"))
448 Вызывает UpdateContext(TEXT("StateTree.Compiler.EnablePropertyFunctionWithEvaluationScopeInstanceData"))
449 Вызывает UpdateContext(TEXT("StateTree.Compiler.EnableConditionWithEvaluationScopeInstanceData"))
450 Вызывает UpdateContext(TEXT("StateTree.Compiler.EnableUtilityConsiderationWithEvaluationScopeInstanceData"))
```

<a id="sym-749511"></a>

## FStateTreeCompiler::AppendToStateTreeClassSchema::__anonb2ef577d0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 441 · function

```
FStateTreeCompiler::AppendToStateTreeClassSchema::__anonb2ef577d0402(const FStringView Name)
```

Лямбда AST · строки 441–446

```
440 Захват лямбды — [&Context]
442 Объявляет — const IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(Name.GetData());
443 Вызывает ensure(Variable != nullptr)
444 Объявляет — const bool Value = Variable == nullptr || !Variable->GetBool();
445 Вызывает Context.Update(&Value, sizeof(bool))
```

<a id="sym-749512"></a>

## FStateTreeCompiler::FailCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 454 · function

```
bool FStateTreeCompiler::FailCompilation(UStateTree::ECompileStatus Status) const
```

AST · строки 454–464

```
456 Вызывает StateTree->ResetCompiled()
457 Записывает в StateTree->CompileStatus значение Status
461 Записывает в StateTree->EditorDataDirtyStatus значение UStateTree::EDirtyStatus::None
462 Записывает в StateTree->LastCompiledEditorDataHash значение 0
463 Возвращает false
```

<a id="sym-749513"></a>

## FStateTreeCompiler::PreCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 466 · function

```
bool FStateTreeCompiler::PreCompile(TNotNull<UStateTree * > InStateTree)
```

AST · строки 466–504

```
468 Если (bCompiled)
470   Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Internal error. The compiler has already been executed. Create a new compiler instance."))
471   Возвращает false
473 Записывает в bCompiled значение true
475 Записывает в StateTree значение InStateTree
476 Записывает в EditorData значение Cast<UStateTreeEditorData>(StateTree->EditorData)
477 Если (!EditorData)
479   Возвращает false
483 Вызывает StateTree->ResetCompiled()
485 Если (!EditorData->Schema)
487   Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Missing Schema. Please set valid schema in the State Tree Asset settings."))
488   Возвращает false
491 Если (!BindingsCompiler.Init(StateTree->PropertyBindings, Log))
493   Возвращает false
496 Вызывает EditorData->GetAllStructValues(IDToStructValue)
497 Перебор — for (const FPropertyBindingBinding& Binding : EditorData->EditorBindings.GetBindings())
499   Вызывает BindingsByTargetStructID.Add(Binding.GetTargetPath().GetStructID(), &Binding)
501 Записывает в EditorBindingsNum значение EditorData->EditorBindings.GetBindings().Num()
503 Возвращает true
```

<a id="sym-749514"></a>

## FStateTreeCompiler::CompilePublic

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 506 · function

```
bool FStateTreeCompiler::CompilePublic(TNotNull<UStateTree * > InStateTree)
```

AST с фрагментами · строки 506–524

```
508 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStateTreeCompiler::CompilePublic)
509 Если (!PreCompile(InStateTree))
511   Возвращает FailCompilation(UStateTree::ECompileStatus::Public)
514 Если (!CreateParameters())
516   Возвращает FailCompilation(UStateTree::ECompileStatus::Public)
520 Записывает в StateTree->CompileStatus значение UStateTree::ECompileStatus::Internal
521 Записывает в StateTree->EditorDataDirtyStatus значение UStateTree::EDirtyStatus::Internal
523 Возвращает true
```

<a id="sym-749515"></a>

## FStateTreeCompiler::CompileInternalImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 526 · function

```
bool FStateTreeCompiler::CompileInternalImpl()
```

AST с фрагментами · строки 526–678

```
528 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStateTreeCompiler::CompileInternal)
530 Вызывает check(StateTree)
531 Вызывает check(EditorData)
534 Записывает в StateTree->Schema значение DuplicateObject(EditorData->Schema, StateTree)
536 Объявляет — int32 ContextDataIndex = 0;
539 Если (ensure(StateTree->Schema))
541   Записывает в StateTree->ContextDataDescs значение StateTree->Schema->GetContextDataDescs()
542   Перебор — for (FStateTreeExternalDataDesc& Desc : StateTree->ContextDataDescs)
544     Если (Desc.Struct)
546       Объявляет — const FStateTreeBindableStructDesc ExtDataDesc = { UE::StateTree::Editor::GlobalStateName, Desc.Name, Desc.Struct, FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, ContextDataIndex++), EStateTreeBindableStructSource::Context, Desc.ID };
554       Вызывает BindingsCompiler.AddSourceStruct(ExtDataDesc)
555       Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(ContextDataIndex); Validation.DidFail())
557         Вызывает Validation.Log(Log, TEXT("ExternalStructIndex"), ExtDataDesc)
558         Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
560       Записывает в Desc.Handle.DataHandle значение ExtDataDesc.DataHandle
565 Если (const UE::StateTree::Compiler::FValidationResult Validation = UE::StateTree::Compiler::IsValidIndex16(ContextDataIndex); Validation.DidFail())
567   Вызывает Validation.Log(Log, TEXT("NumContextData"))
568   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
570 Записывает в StateTree->NumContextData значение static_cast<uint16>(ContextDataIndex)
572 Вызывает GatherBindingSources()
574 Если (!CreateStates())
576   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
580 Вызывает check(InstanceStructs.Num() == 0)
582 Если (!CreateEvaluators())
584   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
587 Если (!CreateGlobalTasks())
589   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
592 Объявляет — const int32 NumGlobalInstanceData = InstanceStructs.Num();
593 Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(NumGlobalInstanceData); Validation.DidFail())
595   Вызывает Validation.Log(Log, TEXT("NumGlobalInstanceData"))
596   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
598 Записывает в StateTree->NumGlobalInstanceData значение uint16(NumGlobalInstanceData)
600 Если (!CreateStateTasksAndParameters())
602   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
605 Если (!CreateStateTransitions())
607   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
610 Если (!CreateStateConsiderations())
612   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
615 Записывает в StateTree->Nodes значение Nodes
616 Вызывает StateTree->DefaultInstanceData.Init(*StateTree, InstanceStructs, FStateTreeInstanceData::FAddArgs{ .bDuplicateWrappedObject = false })
617 Вызывает StateTree->SharedInstanceData.Init(*StateTree, SharedInstanceStructs, FStateTreeInstanceData::FAddArgs{ .bDuplicateWrappedObject = false })
618 Вызывает StateTree->DefaultEvaluationScopeInstanceData.Init(StateTree, EvaluationScopeStructs, UE::StateTree::InstanceData::FInstanceContainer::FAddArgs{ .bDuplicateWrappedObject = false })
619 Вызывает StateTree->DefaultExecutionRuntimeData.Init(StateTree, ExecutionRuntimeStructs, UE::StateTree::InstanceData::FInstanceContainer::FAddArgs{ .bDuplicateWrappedObject = false })
621 Если (!CreateTaskCompletionDispatchers())
623   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
627 Записывает в EditorData->CompiledDispatchers значение BindingsCompiler.GetCompiledDelegateDispatchers()
629 Вызывает BindingsCompiler.Finalize()
632 Записывает в StateTree->CompileStatus значение UStateTree::ECompileStatus::Link
633 Записывает в StateTree->EditorDataDirtyStatus значение UStateTree::EDirtyStatus::Link
635 Если (!StateTree->Link())
637   Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Unexpected failure to link the StateTree asset. See log for more info."))
638   Возвращает FailCompilation(UStateTree::ECompileStatus::Link)
642 Вызывает StateTree->IDToNodeMappings.Reserve(IDToNode.Num())
643 Перебор — for (const TPair<FGuid, int32>& ToNode : IDToNode)
645   Вызывает StateTree->IDToNodeMappings.Emplace(ToNode.Key, FStateTreeIndex16(ToNode.Value))
649 Вызывает StateTree->IDToStateMappings.Reserve(IDToState.Num())
650 Перебор — for (const TPair<FGuid, int32>& ToState : IDToState)
652   Вызывает StateTree->IDToStateMappings.Emplace(ToState.Key, FStateTreeStateHandle(ToState.Value))
656 Вызывает StateTree->IDToTransitionMappings.Reserve(IDToTransition.Num())
657 Перебор — for (const TPair<FGuid, int32>& ToTransition : IDToTransition)
659   Вызывает StateTree->IDToTransitionMappings.Emplace(ToTransition.Key, FStateTreeIndex16(ToTransition.Value))
662 Если (!NotifyInternalPost())
664   Возвращает FailCompilation(UStateTree::ECompileStatus::Internal)
667 Если (UE::StateTree::Compiler::bEnableCheckOutersOnCompilationSucceeded)
669   Вызывает CheckCompiledStateTreeOuters(StateTree, Log)
672 Если (UE::StateTree::Compiler::bLogResultOnCompilationCompleted)
674   Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls", *StateTree->DebugInternalLayoutAsString())
677 Возвращает true
```

<a id="sym-749516"></a>

## FStateTreeCompiler::CompileInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 680 · function

```
bool FStateTreeCompiler::CompileInternal(TNotNull<UStateTree * > InStateTree)
```

AST · строки 680–688

```
683 Если (!CompilePublic(InStateTree))
685   Возвращает FailCompilation(UStateTree::ECompileStatus::Public)
687 Возвращает CompileInternalImpl()
```

<a id="sym-749517"></a>

## FStateTreeCompiler::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 690 · function

```
bool FStateTreeCompiler::Compile(TNotNull<UStateTree * > InStateTree)
```

Возвращает результат CompileInternal с аргументами InStateTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает CompileInternal(InStateTree)
```

<a id="sym-749518"></a>

## FStateTreeCompiler::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 695 · function

```
bool FStateTreeCompiler::Compile(UStateTree & InStateTree)
```

Возвращает результат Compile с аргументами &InStateTree. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает Compile(&InStateTree)
```

<a id="sym-749519"></a>

## FStateTreeCompiler::CheckCompiledStateTreeOuters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 700 · function

```
void FStateTreeCompiler::CheckCompiledStateTreeOuters(TNotNull<const UStateTree * > InStateTree,FStateTreeCompilerLog & InLog)
```

AST · строки 700–712

```
702 Объявляет — const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(InStateTree->EditorData);
703 Если (!EditorData)
705   Завершает вызов без значения
710 Объявляет — UE::StateTree::Compiler::FCheckOutersArchive CheckOuters(InStateTree, EditorData, InLog);
711 Вызывает const_cast<UStateTree*>(static_cast<const UStateTree*>(InStateTree))->Serialize(CheckOuters)
```

<a id="sym-749520"></a>

## FStateTreeCompiler::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 714 · function

```
FStateTreeStateHandle FStateTreeCompiler::GetStateHandle(const FGuid & StateID) const
```

AST · строки 714–723

```
716 Объявляет — const int32* Idx = IDToState.Find(StateID);
717 Если (Idx == nullptr)
719   Возвращает FStateTreeStateHandle::Invalid
722 Возвращает FStateTreeStateHandle(uint16(*Idx))
```

<a id="sym-749521"></a>

## FStateTreeCompiler::GetState

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 725 · function

```
UStateTreeState * FStateTreeCompiler::GetState(const FGuid & StateID) const
```

AST · строки 725–734

```
727 Объявляет — const int32* Idx = IDToState.Find(StateID);
728 Если (Idx == nullptr)
730   Возвращает nullptr
733 Возвращает SourceStates[*Idx]
```

<a id="sym-749522"></a>

## FStateTreeCompiler::GatherBindingSources

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 736 · function

```
void FStateTreeCompiler::GatherBindingSources()
```

AST · строки 736–750

```
738 Вызывает check(EditorData)
741 Перебор — for (const FPropertyBindingBinding& BindingIt : EditorData->EditorBindings.GetBindings())
743   Объявляет — const FStateTreePropertyPathBinding& Binding = static_cast<const FStateTreePropertyPathBinding&>(BindingIt);
744   Объявляет — const FGuid SourceStructID = Binding.GetSourcePath().GetStructID();
745   Если (Binding.IsTaskCompletionBinding())
747     Вызывает TaskCompletionDispatcherIDs.Add(SourceStructID)
```

<a id="sym-749523"></a>

## FStateTreeCompiler::CreateParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 752 · function

```
bool FStateTreeCompiler::CreateParameters()
```

AST · строки 752–810

```
755 Записывает в StateTree->ParameterDataType значение EditorData->Schema->GetGlobalParameterDataType()
757 Если (StateTree->ParameterDataType == EStateTreeParameterDataType::GlobalParameterData)
759   Записывает в StateTree->Parameters значение EditorData->GetRootParametersPropertyBag()
761 Иначе
763   Вызывает ensure(StateTree->ParameterDataType == EStateTreeParameterDataType::ExternalGlobalParameterData)
764   Записывает в StateTree->Parameters значение EditorData->GetRootParametersPropertyBag()
768 Объявляет — const EStateTreeDataSourceType GlobalParameterDataType = UE::StateTree::CastToDataSourceType(StateTree->ParameterDataType);
769 Объявляет — const FStateTreeBindableStructDesc ParametersDesc = { UE::StateTree::Editor::GlobalStateName, TEXT("Parameters"), StateTree->Parameters.GetPropertyBagStruct(), FStateTreeDataHandle(GlobalParameterDataType), EStateTreeBindableStructSource::Parameter, EditorData->GetRootParametersGuid() };
777 Вызывает BindingsCompiler.AddSourceStruct(ParametersDesc)
779 Объявляет — const FStateTreeDataView PropertyBagView(EditorData->GetRootParametersPropertyBag().GetPropertyBagStruct(), (uint8*)EditorData->GetRootParametersPropertyBag().GetValue().GetMemory());
780 Если (!UE::StateTree::Compiler::ValidateNoLevelActorReferences(Log, ParametersDesc, FStateTreeDataView(), PropertyBagView))
782   Возвращает false
786 Если (UE::StateTree::Compiler::CVarLogEnableParameterDelegateDispatcherBinding->GetBool())
788   Объявляет — FValidatedPathBindings Bindings;
789   Объявляет — FStateTreeDataView SourceValue(StateTree->Parameters.GetMutableValue());
790   Если (!GetAndValidateBindings(ParametersDesc, SourceValue, Bindings))
792     Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to create bindings for global parameters."))
793     Возвращает false
796   Если (Bindings.CopyBindings.Num() != 0 || Bindings.DelegateListeners.Num() != 0 || Bindings.ReferenceBindings.Num() != 0)
798     Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("The global parameters should not target have binding."))
799     Возвращает false
802   Если (!BindingsCompiler.CompileDelegateDispatchers(ParametersDesc, EditorData->CompiledDispatchers, Bindings.DelegateDispatchers, SourceValue))
804     Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to create delegate dispatcher bindings."))
805     Возвращает false
809 Возвращает true
```

<a id="sym-749524"></a>

## FStateTreeCompiler::CreateStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 812 · function

```
bool FStateTreeCompiler::CreateStates()
```

AST · строки 812–851

```
814 Вызывает check(EditorData)
817 Перебор — for (UStateTreeState* SubTree : EditorData->SubTrees)
819   Если (SubTree != nullptr && SubTree->Type != EStateTreeStateType::Subtree)
822     Если (!CreateStateRecursive(*SubTree, FStateTreeStateHandle::Invalid))
824       Возвращает false
830 Перебор — for (UStateTreeState* SubTree : EditorData->SubTrees)
832   Объявляет — TArray<UStateTreeState*> Stack;
833   Вызывает Stack.Push(SubTree)
834   Цикл с условием — while (!Stack.IsEmpty())
836     Если (UStateTreeState* State = Stack.Pop())
838       Если (State->Type == EStateTreeStateType::Subtree)
840         Если (!CreateStateRecursive(*State, FStateTreeStateHandle::Invalid))
842           Возвращает false
845       Вызывает Stack.Append(State->Children)
850 Возвращает true
```

<a id="sym-749525"></a>

## FStateTreeCompiler::CreateStateRecursive

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 853 · function

```
bool FStateTreeCompiler::CreateStateRecursive(UStateTreeState & State,const FStateTreeStateHandle Parent)
```

AST · строки 853–986

```
855 Вызывает check(StateTree)
856 Вызывает check(StateTree->Schema)
858 Объявляет — FStateTreeCompilerLogStateScope LogStateScope(&State, Log);
860 Если ((State.Type == EStateTreeStateType::LinkedAsset || State.Type == EStateTreeStateType::Linked) && State.Children.Num() > 0)
864   Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("Linked State cannot have child states, because the state selection will enter to the linked state on activation."))
868 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(StateTree->States.Num()); Validation.DidFail())
870   Вызывает Validation.Log(Log, TEXT("States"))
871   Возвращает false
873 Объявляет — const int32 StateIdx = StateTree->States.AddDefaulted();
874 Объявляет — const FStateTreeStateHandle StateHandle = FStateTreeStateHandle(StateIdx);
875 Объявляет — FCompactStateTreeState& CompactState = StateTree->States[StateIdx];
876 Записывает в CompactState.Name значение State.Name
877 Записывает в CompactState.Tag значение State.Tag
878 Записывает в CompactState.Parent значение Parent
879 Записывает в CompactState.bEnabled значение State.bEnabled
880 Записывает в CompactState.bCheckPrerequisitesWhenActivatingChildDirectly значение State.bCheckPrerequisitesWhenActivatingChildDirectly
881 Записывает в CompactState.Weight значение State.Weight
883 Записывает в CompactState.bHasCustomTickRate значение State.bHasCustomTickRate && StateTree->Schema->IsScheduledTickAllowed()
884 Записывает в CompactState.CustomTickRate значение FMath::Max(State.CustomTickRate, 0.0f)
885 Записывает в CompactState.bCopyParameterBindingsOnTick значение State.bCopyParameterBindingsOnTick
886 Если (CompactState.bHasCustomTickRate && State.CustomTickRate < 0.0f)
888   Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("The custom tick rate has to be greater than or equal to 0."))
891 Записывает в CompactState.Type значение State.Type
892 Записывает в CompactState.SelectionBehavior значение State.SelectionBehavior
895 Если (!Parent.IsValid())
897   Объявляет — const int32 NewFrameIndex = StateTree->Frames.Num();
898   Объявляет — FCompactStateTreeFrame& CompactFrame = StateTree->Frames.AddDefaulted_GetRef();
899   Записывает в CompactFrame.RootState значение FStateTreeStateHandle((uint16)StateIdx)
900   Записывает в CompactFrame.NumberOfTasksStatusMasks значение 0
902   Вызывает StateHandleToFrameIndex.Add(StateHandle, NewFrameIndex)
904 Иначе
906   Объявляет — const int32* ParentFrameIndexPtr = StateHandleToFrameIndex.Find(Parent);
907   Если (ensure(ParentFrameIndexPtr != nullptr))
909     Объявляет — const int32 ParentFrameIndex = *ParentFrameIndexPtr;
910     Вызывает StateHandleToFrameIndex.Add(StateHandle, ParentFrameIndex)
914 Если (!StateTree->Schema->IsStateTypeAllowed(CompactState.Type))
916   Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("The State '%s' has a restricted type for the schema."), *CompactState.Name.ToString())
919   Возвращает false
922 Объявляет — const bool bHasPredefinedSelectionBehavior = (CompactState.Type == EStateTreeStateType::Linked || CompactState.Type == EStateTreeStateType::LinkedAsset);
923 Если (bHasPredefinedSelectionBehavior)
925   Записывает в CompactState.SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
927 Иначе
927   Если (!StateTree->Schema->IsStateSelectionAllowed(CompactState.SelectionBehavior))
929     Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("The State '%s' has a restricted selection behavior for the schema."), *CompactState.Name.ToString())
932     Возвращает false
935 Если (State.Type == EStateTreeStateType::LinkedAsset && State.Tag.IsValid())
937   Объявляет — const EStateTreeVisitor VisitResult = EditorData->VisitStateBindings(&State, [](TNotNull<const UStateTreeState*> State, const FStateTreePropertyPathBinding& Binding, const FStateTreeBindableStructDesc& BindingTargetNodeDesc, const FStateTreeDataView BindingTargetNodeValue) { if (Binding.GetSourcePath().GetStructID() == State->Parameters.ID || Binding.GetTargetPath().GetStructID() == State->Parameters.ID) { return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; });
947   Если (VisitResult == EStateTreeVisitor::Break)
949     Записывает в CompactState.bCanOverrideLinkedAssetAtRuntime значение false
953 Вызывает SourceStates.Add(&State)
954 Вызывает StatePaths.Add(State.GetPath())
955 Вызывает IDToState.Add(State.ID, StateIdx)
958 Объявляет — const int32 ChildrenBegin = StateTree->States.Num();
959 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(ChildrenBegin); Validation.DidFail())
961   Вызывает Validation.Log(Log, TEXT("ChildrenBegin"))
962   Возвращает false
964 Записывает в CompactState.ChildrenBegin значение uint16(ChildrenBegin)
966 Перебор — for (UStateTreeState* Child : State.Children)
968   Если (Child != nullptr && Child->Type != EStateTreeStateType::Subtree)
970     Если (!CreateStateRecursive(*Child, StateHandle))
972       Возвращает false
977 Объявляет — const int32 ChildrenEnd = StateTree->States.Num();
978 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(ChildrenEnd); Validation.DidFail())
980   Вызывает Validation.Log(Log, TEXT("ChildrenEnd"))
981   Возвращает false
983 Записывает в StateTree->States[StateIdx].ChildrenEnd значение uint16(ChildrenEnd)
985 Возвращает true
```

<a id="sym-749526"></a>

## FStateTreeCompiler::CreateStateRecursive::__anonb2ef577d0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 938 · function

```
FStateTreeCompiler::CreateStateRecursive::__anonb2ef577d0502(TNotNull<const UStateTreeState*> State, const FStateTreePropertyPathBinding& Binding, const FStateTreeBindableStructDesc& BindingTargetNodeDesc, const FStateTreeDataView BindingTargetNodeValue)
```

Лямбда AST · строки 938–945

```
937 Захват лямбды — []
939 Если (Binding.GetSourcePath().GetStructID() == State->Parameters.ID || Binding.GetTargetPath().GetStructID() == State->Parameters.ID)
941   Возвращает EStateTreeVisitor::Break
944 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749527"></a>

## FStateTreeCompiler::CreateConditions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 988 · function

```
bool FStateTreeCompiler::CreateConditions(UStateTreeState & State,const FString & StatePath,TConstArrayView<FStateTreeEditorNode> Conditions)
```

AST · строки 988–1013

```
990 Объявляет — bool bSucceeded = true;
992 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
994   Объявляет — const bool bIsFirst = Index == 0;
995   Объявляет — const FStateTreeEditorNode& CondNode = Conditions[Index];
997   Объявляет — const EStateTreeExpressionOperand Operand = bIsFirst ? EStateTreeExpressionOperand::Copy : CondNode.ExpressionOperand;
999   Объявляет — const int32 CurrIndent = bIsFirst ? 0 : FMath::Clamp((int32)CondNode.ExpressionIndent, 0, UE::StateTree::MaxExpressionIndent);
1001   Объявляет — const int32 NextIndent = Conditions.IsValidIndex(Index + 1) ? FMath::Clamp((int32)Conditions[Index + 1].ExpressionIndent, 0, UE::StateTree::MaxExpressionIndent) : 0;
1003   Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
1005   Если (!CreateCondition(State, StatePath, CondNode, Operand, (int8)DeltaIndent))
1007     Записывает в bSucceeded значение false
1008     Переходит к следующей итерации — continue;
1012 Возвращает bSucceeded
```

<a id="sym-749528"></a>

## FStateTreeCompiler::CreateEvaluators

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1015 · function

```
bool FStateTreeCompiler::CreateEvaluators()
```

AST · строки 1015–1050

```
1017 Вызывает check(EditorData)
1018 Вызывает check(StateTree)
1020 Объявляет — bool bSucceeded = true;
1022 Объявляет — const int32 EvaluatorsBegin = Nodes.Num();
1023 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(EvaluatorsBegin); Validation.DidFail())
1025   Вызывает Validation.Log(Log, TEXT("EvaluatorsBegin"))
1026   Возвращает false
1028 Записывает в StateTree->EvaluatorsBegin значение uint16(EvaluatorsBegin)
1030 Перебор — for (FStateTreeEditorNode& EvalNode : EditorData->Evaluators)
1032   Объявляет — const int32 GlobalInstanceIndex = InstanceStructs.Num();
1033   Объявляет — const FStateTreeDataHandle EvalDataHandle(EStateTreeDataSourceType::GlobalInstanceData, GlobalInstanceIndex);
1034   Если (!CreateEvaluator(EvalNode, EvalDataHandle))
1036     Записывает в bSucceeded значение false
1037     Переходит к следующей итерации — continue;
1041 Объявляет — const int32 EvaluatorsNum = Nodes.Num() - EvaluatorsBegin;
1042 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(EvaluatorsNum); Validation.DidFail())
1044   Вызывает Validation.Log(Log, TEXT("EvaluatorsNum"))
1045   Возвращает false
1047 Записывает в StateTree->EvaluatorsNum значение uint16(EvaluatorsNum)
1049 Возвращает bSucceeded && CreateBindingsForNodes(EditorData->Evaluators, FStateTreeIndex16(EvaluatorsBegin), InstanceStructs)
```

<a id="sym-749529"></a>

## FStateTreeCompiler::CreateGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1052 · function

```
bool FStateTreeCompiler::CreateGlobalTasks()
```

AST · строки 1052–1118

```
1054 Вызывает check(EditorData)
1055 Вызывает check(StateTree)
1057 Объявляет — bool bSucceeded = true;
1059 Объявляет — const int32 GlobalTasksBegin = Nodes.Num();
1060 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(GlobalTasksBegin); Validation.DidFail())
1062   Вызывает Validation.Log(Log, TEXT("GlobalTasksBegin"))
1063   Возвращает false
1065 Записывает в StateTree->GlobalTasksBegin значение uint16(GlobalTasksBegin)
1066 Записывает в StateTree->CompletionGlobalTasksMask значение 0
1068 Объявляет — TArray<int32, TInlineAllocator<32>> ValidTaskNodeIndex;
1069 Цикл — for (int32 TaskIndex = 0; TaskIndex < EditorData->GlobalTasks.Num(); ++TaskIndex)
1071   Объявляет — FStateTreeEditorNode& TaskNode = EditorData->GlobalTasks[TaskIndex];
1073   Если (!TaskNode.GetNode().IsValid())
1075     Переходит к следующей итерации — continue;
1078   Объявляет — const int32 GlobalInstanceIndex = InstanceStructs.Num();
1079   Объявляет — const FStateTreeDataHandle TaskDataHandle(EStateTreeDataSourceType::GlobalInstanceData, GlobalInstanceIndex);
1080   Если (!CreateTask(nullptr, TaskNode, TaskDataHandle))
1082     Записывает в bSucceeded значение false
1083     Переходит к следующей итерации — continue;
1086   Вызывает ValidTaskNodeIndex.Add(TaskIndex)
1089 Если (ValidTaskNodeIndex.Num() > FStateTreeTasksCompletionStatus::MaxNumberOfTasksPerGroup)
1091   Вызывает Log.Reportf(EMessageSeverity::Error, FStateTreeBindableStructDesc(), TEXT("Exceeds the maximum number of global tasks (%d)"), FStateTreeTasksCompletionStatus::MaxNumberOfTasksPerGroup)
1093   Возвращает false
1096 Объявляет — constexpr int32 CompletionGlobalTaskStartBitIndex = 0;
1097 Объявляет — const UE::StateTree::Compiler::FCompletionTasksMaskResult MaskResult = UE::StateTree::Compiler::MakeCompletionTasksMask(CompletionGlobalTaskStartBitIndex, EditorData->GlobalTasks, ValidTaskNodeIndex);
1098 Записывает в StateTree->CompletionGlobalTasksMask значение MaskResult.Mask
1099 Записывает в GlobalTaskEndBit значение MaskResult.FullMaskEndTaskBitOffset
1100 Записывает в StateTree->CompletionGlobalTasksControl значение StateTree->Schema->AllowTasksCompletion() ? EditorData->GlobalTasksCompletion : EStateTreeTaskCompletionType::Any
1102 Если (MaskResult.MaskFirstTaskBitOffset != 0)
1104   Вызывает ensureMsgf(false, TEXT("Invalid bit offset %d. The Global task should start at 0."), MaskResult.MaskFirstTaskBitOffset)
1105   Вызывает Log.Reportf(EMessageSeverity::Error, FStateTreeBindableStructDesc(), TEXT("Internal Error. Global task bit offset starts at 0."))
1106   Возвращает false
1109 Объявляет — const int32 GlobalTasksNum = Nodes.Num() - GlobalTasksBegin;
1110 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(GlobalTasksNum); Validation.DidFail())
1112   Вызывает Validation.Log(Log, TEXT("GlobalTasksNum"))
1113   Возвращает false
1115 Записывает в StateTree->GlobalTasksNum значение uint16(GlobalTasksNum)
1117 Возвращает bSucceeded && CreateBindingsForNodes(EditorData->GlobalTasks, FStateTreeIndex16(GlobalTasksBegin), InstanceStructs)
```

<a id="sym-749530"></a>

## FStateTreeCompiler::CreateStateTasksAndParameters

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1120 · function

```
bool FStateTreeCompiler::CreateStateTasksAndParameters()
```

AST · строки 1120–1420

```
1122 Вызывает check(StateTree)
1124 Объявляет — bool bSucceeded = true;
1127 Операция — struct FTaskAndParametersCompactState { int32 FirstInstanceDataIndex = 0; int32 NextBitIndexForCompletionMask = 0; bool bProcessed = false; }
1133 Объявляет — TArray<FTaskAndParametersCompactState> StateInfos;
1134 Вызывает StateInfos.SetNum(StateTree->States.Num())
1136 Цикл — for (int32 StateIndex = 0; StateIndex < StateTree->States.Num(); ++StateIndex)
1138   Объявляет — FCompactStateTreeState& CompactState = StateTree->States[StateIndex];
1139   Объявляет — const FStateTreeStateHandle CompactStateHandle(StateIndex);
1140   Объявляет — UStateTreeState* State = SourceStates[StateIndex];
1141   Объявляет — const FString& StatePath = GetStatePath(StateIndex);
1142   Вызывает check(State != nullptr)
1145   Если (CompactState.Parent.IsValid())
1147     Объявляет — const FCompactStateTreeState& ParentCompactState = StateTree->States[CompactState.Parent.Index];
1149     Вызывает check(StateInfos[StateIndex].bProcessed == false)
1150     Вызывает check(!bSucceeded || StateInfos[CompactState.Parent.Index].bProcessed == true)
1152     Объявляет — const int32 InstanceDataBegin = StateInfos[CompactState.Parent.Index].FirstInstanceDataIndex + (int32)ParentCompactState.InstanceDataNum;
1153     Записывает в StateInfos[StateIndex].FirstInstanceDataIndex значение InstanceDataBegin
1155     Записывает в CompactState.Depth значение ParentCompactState.Depth + 1
1158   Объявляет — int32 InstanceDataIndex = StateInfos[StateIndex].FirstInstanceDataIndex;
1160   Объявляет — FStateTreeCompilerLogStateScope LogStateScope(State, Log);
1165   Объявляет — FInstancedStruct& Instance = InstanceStructs.AddDefaulted_GetRef();
1166   Вызывает Instance.InitializeAs<FCompactStateTreeParameters>(State->Parameters.Parameters)
1167   Объявляет — FCompactStateTreeParameters& CompactStateTreeParameters = Instance.GetMutable<FCompactStateTreeParameters>();
1169   Объявляет — const int32 InstanceIndex = InstanceStructs.Num() - 1;
1170   Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(InstanceIndex); Validation.DidFail())
1172     Вызывает Validation.Log(Log, TEXT("InstanceIndex"))
1173     Возвращает false
1175   Записывает в CompactState.ParameterTemplateIndex значение FStateTreeIndex16(InstanceIndex)
1177   Если (State->Type == EStateTreeStateType::Subtree)
1179     Записывает в CompactState.ParameterDataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::SubtreeParameterData, InstanceDataIndex++, CompactStateHandle)
1181   Иначе
1183     Записывает в CompactState.ParameterDataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::StateParameterData, InstanceDataIndex++, CompactStateHandle)
1189   Объявляет — FStateTreeBindableStructDesc LinkedParamsDesc = { StatePath, FName("Parameters"), State->Parameters.Parameters.GetPropertyBagStruct(), CompactState.ParameterDataHandle, EStateTreeBindableStructSource::StateParameter, State->Parameters.ID };
1198   Если (!UE::StateTree::Compiler::ValidateNoLevelActorReferences(Log, LinkedParamsDesc, FStateTreeDataView(), FStateTreeDataView(CompactStateTreeParameters.GetMutableValue())))
1200     Записывает в bSucceeded значение false
1201     Переходит к следующей итерации — continue;
1205   Вызывает BindingsCompiler.AddSourceStruct(LinkedParamsDesc)
1207   Если (State->bHasRequiredEventToEnter)
1209     Записывает в CompactState.EventDataIndex значение FStateTreeIndex16(InstanceDataIndex++)
1210     Записывает в CompactState.RequiredEventToEnter.Tag значение State->RequiredEventToEnter.Tag
1211     Записывает в CompactState.RequiredEventToEnter.PayloadStruct значение State->RequiredEventToEnter.PayloadStruct
1212     Записывает в CompactState.bConsumeEventOnSelect значение State->RequiredEventToEnter.bConsumeEventOnSelect
1214     Объявляет — const FString StatePathWithConditions = StatePath + TEXT("/EnterConditions");
1216     Объявляет — FStateTreeBindableStructDesc Desc;
1217     Операция — Desc.StatePath = StatePathWithConditions, Desc.Struct = FStateTreeEvent::StaticStruct()
1219     Записывает в Desc.Name значение FName("Enter Event")
1220     Записывает в Desc.ID значение State->GetEventID()
1221     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::StateEvent
1222     Записывает в Desc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::StateEvent, CompactState.EventDataIndex.Get(), CompactStateHandle)
1224     Вызывает BindingsCompiler.AddSourceStruct(Desc)
1226     Если (!CompactState.RequiredEventToEnter.IsValid())
1228       Вызывает Log.Reportf(EMessageSeverity::Error, Desc, TEXT("Event is marked as required, but isn't set up."))
1230       Записывает в bSucceeded значение false
1231       Переходит к следующей итерации — continue;
1235   Если (CompactState.Depth >= FStateTreeActiveStates::MaxStates)
1237     Вызывает Log.Reportf(EMessageSeverity::Error, LinkedParamsDesc, TEXT("Exceeds the maximum depth of execution (%u)"), FStateTreeActiveStates::MaxStates)
1239     Записывает в bSucceeded значение false
1240     Переходит к следующей итерации — continue;
1244   Если (State->Type != EStateTreeStateType::Subtree)
1246     Объявляет — FStateTreeIndex16 PropertyFunctionsBegin(Nodes.Num());
1247     Если (!CreatePropertyFunctionsForStruct(LinkedParamsDesc.ID))
1249       Записывает в bSucceeded значение false
1250       Переходит к следующей итерации — continue;
1253     Объявляет — FStateTreeIndex16 PropertyFunctionsEnd(Nodes.Num());
1255     Если (PropertyFunctionsBegin == PropertyFunctionsEnd)
1257       Записывает в PropertyFunctionsBegin значение FStateTreeIndex16::Invalid
1258       Записывает в PropertyFunctionsEnd значение FStateTreeIndex16::Invalid
1262     Объявляет — constexpr FStateTreeIndex16* OutputBindingsBatch = nullptr;
1263     Если (!CreateBindingsForStruct(LinkedParamsDesc, FStateTreeDataView(CompactStateTreeParameters.GetMutableValue()), PropertyFunctionsBegin, PropertyFunctionsEnd, CompactState.ParameterBindingsBatch, OutputBindingsBatch))
1265       Записывает в bSucceeded значение false
1266       Переходит к следующей итерации — continue;
1271   Объявляет — const int32 TasksBegin = Nodes.Num();
1272   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(TasksBegin); Validation.DidFail())
1274     Вызывает Validation.Log(Log, TEXT("TasksBegin"))
1275     Возвращает false
1277   Записывает в CompactState.TasksBegin значение uint16(TasksBegin)
1279   Объявляет — TArrayView<FStateTreeEditorNode> Tasks;
1280   Если (State->Tasks.Num())
1282     Записывает в Tasks значение State->Tasks
1284   Иначе
1284     Если (State->SingleTask.GetNode().IsValid())
1286       Записывает в Tasks значение TArrayView<FStateTreeEditorNode>(&State->SingleTask, 1)
1289   Объявляет — bool bCreateTaskSucceeded = true;
1290   Объявляет — int32 EnabledTasksNum = 0;
1291   Объявляет — TArray<int32, TInlineAllocator<32>> ValidTaskNodeIndex;
1292   Цикл — for (int32 TaskIndex = 0; TaskIndex < Tasks.Num(); ++TaskIndex)
1294     Объявляет — FStateTreeEditorNode& TaskNode = Tasks[TaskIndex];
1296     Если (!TaskNode.GetNode().IsValid())
1298       Переходит к следующей итерации — continue;
1301     Объявляет — FStateTreeTaskBase& Task = TaskNode.GetNode().Get<FStateTreeTaskBase>();
1302     Если (Task.bTaskEnabled)
1304       Обновляет EnabledTasksNum операцией += с 1
1307     Объявляет — const FStateTreeDataHandle TaskDataHandle(EStateTreeDataSourceType::ActiveInstanceData, InstanceDataIndex++, CompactStateHandle);
1308     Если (!CreateTask(State, TaskNode, TaskDataHandle))
1310       Записывает в bSucceeded значение false
1311       Записывает в bCreateTaskSucceeded значение false
1312       Переходит к следующей итерации — continue;
1315     Вызывает ValidTaskNodeIndex.Add(TaskIndex)
1318   Если (!bCreateTaskSucceeded)
1320     Переходит к следующей итерации — continue;
1323   Объявляет — const int32 TasksNum = Nodes.Num() - TasksBegin;
1324   Вызывает check(ValidTaskNodeIndex.Num() == TasksNum)
1325   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(TasksNum); Validation.DidFail())
1327     Вызывает Validation.Log(Log, TEXT("TasksNum"))
1328     Возвращает false
1332   Если (TasksNum > FStateTreeTasksCompletionStatus::MaxNumberOfTasksPerGroup)
1334     Вызывает Log.Reportf(EMessageSeverity::Error, LinkedParamsDesc, TEXT("Exceeds the maximum number of tasks (%d)"), FStateTreeTasksCompletionStatus::MaxNumberOfTasksPerGroup)
1336     Записывает в bSucceeded значение false
1337     Переходит к следующей итерации — continue;
1340   Объявляет — const int32 InstanceDataNum = InstanceDataIndex - StateInfos[StateIndex].FirstInstanceDataIndex;
1341   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(InstanceDataNum); Validation.DidFail())
1343     Вызывает Validation.Log(Log, TEXT("InstanceDataNum"))
1344     Возвращает false
1347   Записывает в CompactState.TasksNum значение uint8(TasksNum)
1348   Записывает в CompactState.EnabledTasksNum значение uint8(EnabledTasksNum)
1349   Записывает в CompactState.InstanceDataNum значение uint8(InstanceDataNum)
1353   Объявляет — int32 StartBitIndex = 0;
1354   Если (CompactState.Parent.IsValid())
1356     Записывает в StartBitIndex значение StateInfos[CompactState.Parent.Index].NextBitIndexForCompletionMask
1358   Иначе
1362     Записывает в StartBitIndex значение GlobalTaskEndBit
1365   Объявляет — UE::StateTree::Compiler::FCompletionTasksMaskResult MaskResult = UE::StateTree::Compiler::MakeCompletionTasksMask(StartBitIndex, Tasks, ValidTaskNodeIndex);
1367   Объявляет — const int32 CompletionTasksMaskBufferIndex = MaskResult.MaskBufferIndex;
1368   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(CompletionTasksMaskBufferIndex); Validation.DidFail())
1370     Вызывает Validation.Log(Log, TEXT("CompletionTasksMaskBufferIndex"))
1371     Записывает в bSucceeded значение false
1372     Переходит к следующей итерации — continue;
1374   Объявляет — const int32 CompletionTasksMaskBitsOffset = MaskResult.MaskFirstTaskBitOffset;
1375   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(CompletionTasksMaskBitsOffset); Validation.DidFail())
1377     Вызывает Validation.Log(Log, TEXT("CompletionTasksMaskBitsOffset"))
1378     Записывает в bSucceeded значение false
1379     Переходит к следующей итерации — continue;
1382   Записывает в CompactState.CompletionTasksMask значение MaskResult.Mask
1383   Записывает в CompactState.CompletionTasksControl значение StateTree->Schema->AllowTasksCompletion() ? State->TasksCompletion : EStateTreeTaskCompletionType::Any
1384   Записывает в CompactState.CompletionTasksMaskBufferIndex значение static_cast<uint8>(CompletionTasksMaskBufferIndex)
1385   Записывает в CompactState.CompletionTasksMaskBitsOffset значение static_cast<uint8>(CompletionTasksMaskBitsOffset)
1386   Записывает в StateInfos[StateIndex].NextBitIndexForCompletionMask значение MaskResult.FullMaskEndTaskBitOffset
1390   Объявляет — const int32* FrameIndexPtr = StateHandleToFrameIndex.Find(CompactStateHandle);
1391   Если (FrameIndexPtr == nullptr)
1393     Вызывает Log.Reportf(EMessageSeverity::Error, LinkedParamsDesc, TEXT("The parent frame can't be found"))
1394     Записывает в bSucceeded значение false
1395     Переходит к следующей итерации — continue;
1398   Если (!StateTree->Frames.IsValidIndex(*FrameIndexPtr))
1400     Вызывает Log.Reportf(EMessageSeverity::Error, LinkedParamsDesc, TEXT("The parent frame is invalid"))
1401     Записывает в bSucceeded значение false
1402     Переходит к следующей итерации — continue;
1405   Объявляет — FCompactStateTreeFrame& Frame = StateTree->Frames[*FrameIndexPtr];
1406   Записывает в Frame.NumberOfTasksStatusMasks значение FMath::Max(Frame.NumberOfTasksStatusMasks, static_cast<uint8>(CompactState.CompletionTasksMaskBufferIndex+1))
1410   Если (!CreateBindingsForNodes(Tasks, FStateTreeIndex16(TasksBegin), InstanceStructs))
1412     Записывает в bSucceeded значение false
1413     Переходит к следующей итерации — continue;
1416   Записывает в StateInfos[StateIndex].bProcessed значение true
1419 Возвращает bSucceeded
```

<a id="sym-749531"></a>

## FStateTreeCompiler::CreateStateEnterConditions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1422 · function

```
bool FStateTreeCompiler::CreateStateEnterConditions(int32 StateIndex)
```

AST · строки 1422–1476

```
1424 Объявляет — FCompactStateTreeState& CompactState = StateTree->States[StateIndex];
1425 Объявляет — UStateTreeState* SourceState = SourceStates[StateIndex];
1426 Вызывает check(SourceState != nullptr)
1428 Объявляет — const FString& StatePath = GetStatePath(StateIndex);
1431 Объявляет — const int32 EnterConditionsBegin = Nodes.Num();
1432 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(EnterConditionsBegin); Validation.DidFail())
1434   Вызывает Validation.Log(Log, TEXT("EnterConditionsBegin"))
1435   Возвращает false
1437 Записывает в CompactState.EnterConditionsBegin значение uint16(EnterConditionsBegin)
1439 Объявляет — const FString StatePathWithConditions = StatePath + TEXT("/EnterConditions");
1440 Если (!CreateConditions(*SourceState, StatePathWithConditions, SourceState->EnterConditions))
1442   Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to create state enter condition."))
1444   Возвращает false
1447 Объявляет — const int32 EnterConditionsNum = Nodes.Num() - EnterConditionsBegin;
1448 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(EnterConditionsNum); Validation.DidFail())
1450   Вызывает Validation.Log(Log, TEXT("EnterConditionsNum"))
1451   Возвращает false
1453 Записывает в CompactState.EnterConditionsNum значение uint8(EnterConditionsNum)
1455 Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnableConditionWithEvaluationScopeInstanceData;
1456 Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
1457 Если (!CreateBindingsForNodes(SourceState->EnterConditions, FStateTreeIndex16(EnterConditionsBegin), InstancedStructContainer))
1459   Возвращает false
1463 Цикл — for (int32 ConditionIndex = EnterConditionsBegin; ConditionIndex < EnterConditionsBegin + EnterConditionsNum; ConditionIndex++)
1465   Если (const FStateTreeConditionBase* Cond = Nodes[ConditionIndex].GetPtr<const FStateTreeConditionBase>())
1467     Если (Cond->bHasShouldCallStateChangeEvents)
1469       Записывает в CompactState.bHasStateChangeConditions значение true
1470       Выходит из ближайшего цикла или switch — break;
1475 Возвращает true
```

<a id="sym-749532"></a>

## FStateTreeCompiler::CreateStateTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1478 · function

```
bool FStateTreeCompiler::CreateStateTransitions()
```

AST · строки 1478–1797

```
1480 Вызывает check(StateTree)
1482 Объявляет — bool bSucceeded = true;
1484 Цикл — for (int32 StateIndex = 0; StateIndex < StateTree->States.Num(); ++StateIndex)
1486   Объявляет — FCompactStateTreeState& CompactState = StateTree->States[StateIndex];
1487   Объявляет — UStateTreeState* SourceState = SourceStates[StateIndex];
1488   Вызывает check(SourceState != nullptr)
1490   Объявляет — FStateTreeCompilerLogStateScope LogStateScope(SourceState, Log);
1492   Если (!CreateStateEnterConditions(StateIndex))
1494     Записывает в bSucceeded значение false
1495     Переходит к следующей итерации — continue;
1498   Объявляет — const FString& StatePath = GetStatePath(StateIndex);
1501   Если (SourceState->Type == EStateTreeStateType::Linked)
1504     Объявляет — const UStateTreeState* LinkedParentState = nullptr;
1505     Цикл — for (const UStateTreeState* State = SourceState; State != nullptr; State = State->Parent)
1507       Если (State->ID == SourceState->LinkedSubtree.ID)
1509         Записывает в LinkedParentState значение State
1510         Выходит из ближайшего цикла или switch — break;
1514     Если (LinkedParentState != nullptr)
1516       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("State is linked to it's parent subtree '%s', which will create infinite loop."), *LinkedParentState->Name.ToString())
1519       Записывает в bSucceeded значение false
1520       Переходит к следующей итерации — continue;
1524     Объявляет — const UStateTreeState* TargetState = GetState(SourceState->LinkedSubtree.ID);
1525     Если (TargetState == nullptr)
1527       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve linked subtree '%s'."), *SourceState->LinkedSubtree.Name.ToString())
1530       Записывает в bSucceeded значение false
1531       Переходит к следующей итерации — continue;
1534     Если (TargetState->Type != EStateTreeStateType::Subtree)
1536       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("State '%s' is linked to subtree '%s', which is not a subtree."), *SourceState->Name.ToString(), *TargetState->Name.ToString())
1539       Записывает в bSucceeded значение false
1540       Переходит к следующей итерации — continue;
1543     Записывает в CompactState.LinkedState значение GetStateHandle(SourceState->LinkedSubtree.ID)
1545     Если (!CompactState.LinkedState.IsValid())
1547       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve linked subtree '%s'."), *SourceState->LinkedSubtree.Name.ToString())
1550       Записывает в bSucceeded значение false
1551       Переходит к следующей итерации — continue;
1554   Иначе
1554     Если (SourceState->Type == EStateTreeStateType::LinkedAsset)
1557       Если (SourceState->LinkedAsset == StateTree)
1559         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("It is not allowed to link to the same tree, as it might create infinite loop."))
1561         Записывает в bSucceeded значение false
1562         Переходит к следующей итерации — continue;
1565       Если (SourceState->LinkedAsset)
1568         Объявляет — const UStateTreeSchema* LinkedAssetSchema = SourceState->LinkedAsset->GetSchema();
1570         Если (!LinkedAssetSchema)
1572           Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Linked State Tree asset must have valid schema."))
1574           Записывает в bSucceeded значение false
1575           Переходит к следующей итерации — continue;
1578         Вызывает check(StateTree->Schema)
1579         Если (LinkedAssetSchema->GetClass() != StateTree->Schema->GetClass())
1581           Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Linked State Tree asset '%s' must have same schema class as this asset. Linked asset has '%s', expected '%s'."), *GetFullNameSafe(SourceState->LinkedAsset), *LinkedAssetSchema->GetClass()->GetDisplayNameText().ToString(), *StateTree->Schema->GetClass()->GetDisplayNameText().ToString() )
1587           Записывает в bSucceeded значение false
1588           Переходит к следующей итерации — continue;
1592       Записывает в CompactState.LinkedAsset значение SourceState->LinkedAsset
1596   Объявляет — const int32 TransitionsBegin = StateTree->Transitions.Num();
1597   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(TransitionsBegin); Validation.DidFail())
1599     Вызывает Validation.Log(Log, TEXT("TransitionsBegin"))
1600     Возвращает false
1602   Записывает в CompactState.TransitionsBegin значение uint16(TransitionsBegin)
1604   Объявляет — bool bTransitionSucceeded = true;
1605   Перебор — for (FStateTreeTransition& Transition : SourceState->Transitions)
1607     Объявляет — const int32 TransitionIndex = StateTree->Transitions.Num();
1608     Вызывает IDToTransition.Add(Transition.ID, TransitionIndex)
1610     Объявляет — FCompactStateTransition& CompactTransition = StateTree->Transitions.AddDefaulted_GetRef();
1611     Записывает в CompactTransition.Trigger значение Transition.Trigger
1612     Записывает в CompactTransition.Priority значение Transition.Priority
1614     Если (Transition.Trigger == EStateTreeTransitionTrigger::OnDelegate)
1616       Объявляет — FPropertyBindingPath DelegateBindingPath(Transition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener));
1618       Объявляет — const FStateTreePropertyPathBinding* Binding = static_cast<const FStateTreePropertyPathBinding*>(EditorData->EditorBindings.FindBinding(DelegateBindingPath));
1620       Если (Binding == nullptr)
1622         Записывает в bTransitionSucceeded значение false
1623         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("On Delegate Transition to '%s' requires to be bound to some delegate dispatcher."), *Transition.State.Name.ToString())
1626         Переходит к следующей итерации — continue;
1629       Записывает в CompactTransition.RequiredDelegateDispatcher значение BindingsCompiler.GetDispatcherFromBinding(*Binding)
1630       Если (!CompactTransition.RequiredDelegateDispatcher.IsValid())
1632         Записывает в bTransitionSucceeded значение false
1633         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("On Delegate Transition to '%s' is bound to unknown delegate dispatcher"), *Transition.State.Name.ToString())
1636         Переходит к следующей итерации — continue;
1640     Записывает в CompactTransition.ChangeTypeTargetStateRule значение Transition.ReactivateTargetState
1641     Записывает в CompactTransition.bTransitionEnabled значение Transition.bTransitionEnabled
1643     Если (Transition.bDelayTransition)
1645       Вызывает CompactTransition.Delay.Set(Transition.DelayDuration, Transition.DelayRandomVariance)
1648     Если (CompactState.SelectionBehavior == EStateTreeStateSelectionBehavior::TryFollowTransitions && Transition.bDelayTransition)
1651       Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("Transition to '%s' with delay will be ignored during state selection."), *Transition.State.Name.ToString())
1656     Если (EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
1659       Записывает в CompactTransition.Priority значение EStateTreeTransitionPriority::None
1662       Вызывает CompactTransition.Delay.Reset()
1665       Если (Transition.State.LinkType == EStateTreeTransitionType::None)
1667         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("State completion transition to '%s' must have transition to valid state, 'None' not accepted."), *Transition.State.Name.ToString())
1670         Записывает в bTransitionSucceeded значение false
1671         Переходит к следующей итерации — continue;
1675     Записывает в CompactTransition.State значение FStateTreeStateHandle::Invalid
1676     Если (!ResolveTransitionStateAndFallback(SourceState, Transition.State, CompactTransition.State, CompactTransition.Fallback))
1678       Записывает в bTransitionSucceeded значение false
1679       Переходит к следующей итерации — continue;
1682     Если (CompactTransition.State.IsValid() && !CompactTransition.State.IsCompletionState())
1685       Объявляет — FCompactStateTreeState& TransitionTargetState = StateTree->States[CompactTransition.State.Index];
1686       Если (TransitionTargetState.Type == EStateTreeStateType::Subtree)
1688         Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("Transitioning directly to a Subtree State '%s' is not recommended, as it may have unexpected results. Subtree States should be used with Linked States instead."), *TransitionTargetState.Name.ToString())
1694     Объявляет — const FString StatePathWithTransition = StatePath + FString::Printf(TEXT("/Transition[%d]"), TransitionIndex - TransitionsBegin);
1696     Если (Transition.Trigger == EStateTreeTransitionTrigger::OnEvent)
1698       Записывает в CompactTransition.RequiredEvent.Tag значение Transition.RequiredEvent.Tag
1699       Записывает в CompactTransition.RequiredEvent.PayloadStruct значение Transition.RequiredEvent.PayloadStruct
1700       Записывает в CompactTransition.bConsumeEventOnSelect значение Transition.RequiredEvent.bConsumeEventOnSelect
1702       Объявляет — FStateTreeBindableStructDesc Desc;
1703       Записывает в Desc.StatePath значение StatePathWithTransition
1704       Записывает в Desc.Struct значение FStateTreeEvent::StaticStruct()
1705       Записывает в Desc.Name значение FName(TEXT("Transition Event"))
1706       Записывает в Desc.ID значение Transition.GetEventID()
1707       Записывает в Desc.DataSource значение EStateTreeBindableStructSource::TransitionEvent
1708       Записывает в Desc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::TransitionEvent, TransitionIndex)
1710       Если (!Transition.RequiredEvent.IsValid())
1712         Вызывает Log.Reportf(EMessageSeverity::Error, Desc, TEXT("On Event Transition requires at least tag or payload to be set up."))
1714         Записывает в bTransitionSucceeded значение false
1715         Переходит к следующей итерации — continue;
1718       Если (CompactTransition.State.IsValid() && !CompactTransition.State.IsCompletionState())
1721         Объявляет — FCompactStateTreeState& TransitionTargetState = StateTree->States[CompactTransition.State.Index];
1722         Если (TransitionTargetState.RequiredEventToEnter.IsValid() && !TransitionTargetState.RequiredEventToEnter.IsSubsetOfAnotherDesc(CompactTransition.RequiredEvent))
1724           Вызывает Log.Reportf(EMessageSeverity::Error, Desc, TEXT("On Event transition to '%s' will never succeed as transition and state required events are incompatible."), *TransitionTargetState.Name.ToString())
1727           Записывает в bTransitionSucceeded значение false
1728           Переходит к следующей итерации — continue;
1732       Вызывает BindingsCompiler.AddSourceStruct(Desc)
1735     Если (CompactTransition.bTransitionEnabled)
1737       Обновляет CompactState.bHasTickTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnTick)
1738       Обновляет CompactState.bHasEventTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnEvent)
1739       Обновляет CompactState.bHasDelegateTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnDelegate)
1740       Обновляет CompactState.bHasCompletedTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnStateCompleted)
1741       Обновляет CompactState.bHasSucceededTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnStateSucceeded)
1742       Обновляет CompactState.bHasFailedTriggerTransitions операцией |= с EnumHasAnyFlags(Transition.Trigger, EStateTreeTransitionTrigger::OnStateFailed)
1745     Объявляет — const int32 ConditionsBegin = Nodes.Num();
1746     Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(ConditionsBegin); Validation.DidFail())
1748       Вызывает Validation.Log(Log, TEXT("ConditionsBegin"))
1749       Возвращает false
1751     Записывает в CompactTransition.ConditionsBegin значение uint16(ConditionsBegin)
1753     Если (!CreateConditions(*SourceState, StatePathWithTransition, Transition.Conditions))
1755       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to create condition for transition to '%s'."), *Transition.State.Name.ToString())
1758       Записывает в bTransitionSucceeded значение false
1759       Переходит к следующей итерации — continue;
1762     Объявляет — const int32 ConditionsNum = Nodes.Num() - ConditionsBegin;
1763     Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(ConditionsNum); Validation.DidFail())
1765       Вызывает Validation.Log(Log, TEXT("ConditionsNum"))
1766       Возвращает false
1768     Записывает в CompactTransition.ConditionsNum значение uint8(ConditionsNum)
1770     Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnableConditionWithEvaluationScopeInstanceData;
1771     Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
1772     Если (!CreateBindingsForNodes(Transition.Conditions, FStateTreeIndex16(ConditionsBegin), InstancedStructContainer))
1774       Записывает в bTransitionSucceeded значение false
1775       Переходит к следующей итерации — continue;
1779   Если (!bTransitionSucceeded)
1781     Записывает в bSucceeded значение false
1782     Переходит к следующей итерации — continue;
1785   Объявляет — const int32 TransitionsNum = StateTree->Transitions.Num() - TransitionsBegin;
1786   Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(TransitionsNum); Validation.DidFail())
1788     Вызывает Validation.Log(Log, TEXT("TransitionsNum"))
1789     Возвращает false
1791   Записывает в CompactState.TransitionsNum значение uint8(TransitionsNum)
1796 Возвращает bSucceeded
```

<a id="sym-749533"></a>

## FStateTreeCompiler::CreateStateConsideration

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1799 · function

```
bool FStateTreeCompiler::CreateStateConsideration(int32 StateIndex)
```

AST · строки 1799–1839

```
1801 Объявляет — FCompactStateTreeState& CompactState = StateTree->States[StateIndex];
1802 Объявляет — UStateTreeState* SourceState = SourceStates[StateIndex];
1803 Вызывает check(SourceState != nullptr)
1805 Объявляет — const FString& StatePath = GetStatePath(StateIndex);
1807 Объявляет — const int32 UtilityConsiderationsBegin = Nodes.Num();
1808 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount16(UtilityConsiderationsBegin); Validation.DidFail())
1810   Вызывает Validation.Log(Log, TEXT("UtilityConsiderationsBegin"))
1811   Возвращает false
1813 Записывает в CompactState.UtilityConsiderationsBegin значение uint16(UtilityConsiderationsBegin)
1815 Объявляет — const FString StatePathWithConsiderations = StatePath + TEXT("/Considerations");
1816 Если (!CreateConsiderations(*SourceState, StatePathWithConsiderations, SourceState->Considerations))
1818   Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to create state utility considerations."))
1820   Возвращает false
1823 Объявляет — const int32 UtilityConsiderationsNum = Nodes.Num() - UtilityConsiderationsBegin;
1824 Если (const auto Validation = UE::StateTree::Compiler::IsValidCount8(UtilityConsiderationsNum); Validation.DidFail())
1826   Вызывает Validation.Log(Log, TEXT("UtilityConsiderationsNum"))
1827   Возвращает false
1829 Записывает в CompactState.UtilityConsiderationsNum значение uint8(UtilityConsiderationsNum)
1831 Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnableUtilityConsiderationWithEvaluationScopeInstanceData;
1832 Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
1833 Если (!CreateBindingsForNodes(SourceState->Considerations, FStateTreeIndex16(UtilityConsiderationsBegin), InstancedStructContainer))
1835   Возвращает false
1838 Возвращает true
```

<a id="sym-749534"></a>

## FStateTreeCompiler::CreateStateConsiderations

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1841 · function

```
bool FStateTreeCompiler::CreateStateConsiderations()
```

AST · строки 1841–1862

```
1843 Вызывает check(StateTree)
1845 Объявляет — bool bSucceeded = true;
1847 Цикл — for (int32 StateIndex = 0; StateIndex < StateTree->States.Num(); ++StateIndex)
1849   Объявляет — UStateTreeState* SourceState = SourceStates[StateIndex];
1850   Вызывает check(SourceState != nullptr)
1852   Объявляет — FStateTreeCompilerLogStateScope LogStateScope(SourceState, Log);
1854   Если (!CreateStateConsideration(StateIndex))
1856     Записывает в bSucceeded значение false
1857     Переходит к следующей итерации — continue;
1861 Возвращает bSucceeded
```

<a id="sym-749535"></a>

## FStateTreeCompiler::CreateBindingsForNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1864 · function

```
bool FStateTreeCompiler::CreateBindingsForNodes(TConstArrayView<FStateTreeEditorNode> EditorNodes,FStateTreeIndex16 NodesBegin,TArray<FInstancedStruct> & Instances)
```

AST · строки 1864–1945

```
1866 Вызывает check(NodesBegin.IsValid())
1868 Объявляет — bool bSucceeded = true;
1870 Объявляет — int32 NodeIndex = NodesBegin.Get();
1871 Перебор — for (const FStateTreeEditorNode& EditorNode : EditorNodes)
1874   Если (!EditorNode.GetNode().IsValid())
1876     Переходит к следующей итерации — continue;
1879   Объявляет — FInstancedStruct& NodeInstancedStruct = Nodes[NodeIndex++];
1880   Объявляет — FStateTreeNodeBase& Node = NodeInstancedStruct.GetMutable<FStateTreeNodeBase>();
1882   Объявляет — FStateTreeIndex16 PropertyFunctionsBegin(Nodes.Num());
1883   Если (!CreatePropertyFunctionsForStruct(EditorNode.ID))
1885     Записывает в bSucceeded значение false
1886     Переходит к следующей итерации — continue;
1888   Объявляет — FStateTreeIndex16 PropertyFunctionsEnd(Nodes.Num());
1890   Если (PropertyFunctionsBegin == PropertyFunctionsEnd)
1892     Записывает в PropertyFunctionsBegin значение FStateTreeIndex16::Invalid
1893     Записывает в PropertyFunctionsEnd значение FStateTreeIndex16::Invalid
1896   Объявляет — FStateTreeDataView InstanceView;
1897   Вызывает check(Instances.IsValidIndex(Node.InstanceTemplateIndex.Get()))
1899   Объявляет — FInstancedStruct& Instance = Instances[Node.InstanceTemplateIndex.Get()];
1900   Если (FStateTreeInstanceObjectWrapper* ObjectWrapper = Instance.GetMutablePtr<FStateTreeInstanceObjectWrapper>())
1902     Вызывает check(EditorNode.GetInstance().GetStruct() == ObjectWrapper->InstanceObject->GetClass())
1903     Записывает в InstanceView значение FStateTreeDataView(ObjectWrapper->InstanceObject)
1905   Иначе
1907     Вызывает check(EditorNode.GetInstance().GetStruct() == Instance.GetScriptStruct())
1908     Записывает в InstanceView значение FStateTreeDataView(Instance)
1912   Объявляет — const FStateTreeBindableStructDesc* BindableInstanceStruct = BindingsCompiler.GetSourceStructDescByID(EditorNode.ID);
1913   Вызывает check(BindableInstanceStruct)
1914   Если (!CreateBindingsForStruct(*BindableInstanceStruct, InstanceView, PropertyFunctionsBegin, PropertyFunctionsEnd, Node.BindingsBatch, &Node.OutputBindingsBatch))
1916     Записывает в bSucceeded значение false
1917     Переходит к следующей итерации — continue;
1920   Если (const FStateTreeBindableStructDesc* BindableNodeStruct = BindingsCompiler.GetSourceStructDescByID(EditorNode.GetNodeID()))
1922     Если (UE::StateTree::Compiler::IsNodeStructEligibleForBinding(NodeInstancedStruct))
1924       Если (!CreateBindingsForStruct(*BindableNodeStruct, static_cast<FStructView>(NodeInstancedStruct), PropertyFunctionsBegin, PropertyFunctionsEnd, Node.BindingsBatch))
1926         Записывает в bSucceeded значение false
1927         Переходит к следующей итерации — continue;
1932     Если (TaskCompletionDispatcherIDs.Contains(EditorNode.GetNodeID()))
1934       Объявляет — const FStateTreeBindableStructDesc& TargetStruct = *BindableNodeStruct;
1935       Если (!BindingsCompiler.CompileTaskCompletionDelegateDispatchers(TargetStruct, EditorData->EditorBindings.GetBindings()))
1937         Возвращает false
1944 Возвращает bSucceeded
```

<a id="sym-749536"></a>

## FStateTreeCompiler::CreateBindingsForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1947 · function

```
bool FStateTreeCompiler::CreateBindingsForStruct(const FStateTreeBindableStructDesc & TargetStruct,FStateTreeDataView TargetValue,FStateTreeIndex16 PropertyFuncsBegin,FStateTreeIndex16 PropertyFuncsEnd,FStateTreeIndex16 & OutBatchIndex,FStateTreeIndex16 * OutOutputBindingBatchIndex)
```

AST · строки 1947–2020

```
1955 Объявляет — auto CopyBatch = [Self = this, &TargetStruct] (TConstArrayView<FStateTreePropertyPathBinding> InCopyBindings, FStateTreeIndex16 InPropertyFuncsBegin, FStateTreeIndex16 InPropertyFuncsEnd, const TCHAR* InLogContextText, FStateTreeIndex16& OutBatchIndex) { int32 BatchIndex = INDEX_NONE; // Compile batch copy for this struct, we pass in all the bindings, the compiler will pick up the ones for the target structs. if (!Self->BindingsCompiler.CompileBatch(TargetStruct, InCopyBindings, InPropertyFuncsBegin, InPropertyFuncsEnd, BatchIndex)) { return false; } if (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(BatchIndex); Validation.DidFail()) { Validation.Log(Self->Log, InLogContextText, TargetStruct); return false; } OutBatchIndex = FStateTreeIndex16(BatchIndex); return true; };
1976 Объявляет — FValidatedPathBindings Bindings;
1979 Если (!GetAndValidateBindings(TargetStruct, TargetValue, Bindings))
1981   Возвращает false
1986 Если (!CopyBatch(Bindings.CopyBindings, PropertyFuncsBegin, PropertyFuncsEnd, TEXT("CopiesBatchIndex"), OutBatchIndex))
1988   Возвращает false
1991 Если (OutOutputBindingBatchIndex)
1994   Если (!CopyBatch(Bindings.OutputCopyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, TEXT("OutputCopiesBatchIndex"), *OutOutputBindingBatchIndex))
1996     Возвращает false
2002 Если (!BindingsCompiler.CompileDelegateDispatchers(TargetStruct, EditorData->CompiledDispatchers, Bindings.DelegateDispatchers, TargetValue))
2004   Возвращает false
2008 Если (!BindingsCompiler.CompileDelegateListeners(TargetStruct, Bindings.DelegateListeners, TargetValue))
2010   Возвращает false
2014 Если (!BindingsCompiler.CompileReferences(TargetStruct, Bindings.ReferenceBindings, TargetValue, IDToStructValue))
2016   Возвращает false
2019 Возвращает true
```

<a id="sym-749537"></a>

## FStateTreeCompiler::CreateBindingsForStruct::__anonb2ef577d0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 1957 · function

```
FStateTreeCompiler::CreateBindingsForStruct::__anonb2ef577d0602(TConstArrayView<FStateTreePropertyPathBinding> InCopyBindings, FStateTreeIndex16 InPropertyFuncsBegin, FStateTreeIndex16 InPropertyFuncsEnd, const TCHAR* InLogContextText, FStateTreeIndex16& OutBatchIndex)
```

Лямбда AST · строки 1957–1974

```
1955 Захват лямбды — [Self = this, &TargetStruct]
1958 Объявляет — int32 BatchIndex = INDEX_NONE;
1961 Если (!Self->BindingsCompiler.CompileBatch(TargetStruct, InCopyBindings, InPropertyFuncsBegin, InPropertyFuncsEnd, BatchIndex))
1963   Возвращает false
1966 Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(BatchIndex); Validation.DidFail())
1968   Вызывает Validation.Log(Self->Log, InLogContextText, TargetStruct)
1969   Возвращает false
1972 Записывает в OutBatchIndex значение FStateTreeIndex16(BatchIndex)
1973 Возвращает true
```

<a id="sym-749538"></a>

## FStateTreeCompiler::CreatePropertyFunctionsForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2022 · function

```
bool FStateTreeCompiler::CreatePropertyFunctionsForStruct(FGuid StructID)
```

AST · строки 2022–2047

```
2024 Вызывает check(EditorBindingsNum == EditorData->EditorBindings.GetBindings().Num())
2025 Цикл — for (TMultiMap<FGuid, const FPropertyBindingBinding*>::TKeyIterator It = BindingsByTargetStructID.CreateKeyIterator(StructID); It; ++It)
2027   Объявляет — const FPropertyBindingBinding& Binding = *(It.Value());
2028   Если (!ensure(Binding.GetTargetPath().GetStructID() == StructID))
2030     Переходит к следующей итерации — continue;
2033   Объявляет — const FConstStructView NodeView = Binding.GetPropertyFunctionNode();
2034   Если (!NodeView.IsValid())
2036     Переходит к следующей итерации — continue;
2039   Объявляет — const FStateTreeEditorNode& FuncEditorNode = NodeView.Get<const FStateTreeEditorNode>();
2040   Если (!CreatePropertyFunction(FuncEditorNode))
2042     Возвращает false
2046 Возвращает true
```

<a id="sym-749539"></a>

## FStateTreeCompiler::CreatePropertyFunction

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2049 · function

```
bool FStateTreeCompiler::CreatePropertyFunction(const FStateTreeEditorNode & FuncEditorNode)
```

AST · строки 2049–2098

```
2051 Если (!CreatePropertyFunctionsForStruct(FuncEditorNode.ID))
2053   Возвращает false
2056 Объявляет — FStateTreeBindableStructDesc StructDesc;
2057 Записывает в StructDesc.StatePath значение UE::StateTree::Editor::PropertyFunctionStateName
2058 Записывает в StructDesc.ID значение FuncEditorNode.ID
2059 Записывает в StructDesc.Name значение FuncEditorNode.GetName()
2060 Записывает в StructDesc.DataSource значение EStateTreeBindableStructSource::PropertyFunction
2062 Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnablePropertyFunctionWithEvaluationScopeInstanceData;
2063 Объявляет — const FStateTreeDataHandle DataHandle = bUseEvaluationScopeInstanceData ? FStateTreeDataHandle(EStateTreeDataSourceType::EvaluationScopeInstanceData, EvaluationScopeStructs.Num()) : FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceData, SharedInstanceStructs.Num());
2066 Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
2067 Объявляет — FInstancedStruct* CreatedNode = CreateNode(nullptr, FuncEditorNode, StructDesc, DataHandle, InstancedStructContainer);
2068 Если (CreatedNode == nullptr)
2070   Возвращает false
2073 Объявляет — FStateTreeNodeBase* Function = CreatedNode->GetMutablePtr<FStateTreeNodeBase>();
2074 Если (Function == nullptr)
2076   Возвращает false
2079 Объявляет — const FStateTreeBindableStructDesc* BindableStruct = BindingsCompiler.GetSourceStructDescByID(FuncEditorNode.ID);
2080 Вызывает check(BindableStruct)
2082 Объявляет — FStateTreeDataView InstanceView;
2083 Вызывает check(InstancedStructContainer.IsValidIndex(Function->InstanceTemplateIndex.Get()))
2085 Объявляет — FInstancedStruct& Instance = InstancedStructContainer[Function->InstanceTemplateIndex.Get()];
2086 Если (FStateTreeInstanceObjectWrapper* ObjectWrapper = Instance.GetMutablePtr<FStateTreeInstanceObjectWrapper>())
2088   Вызывает check(FuncEditorNode.GetInstance().GetStruct() == ObjectWrapper->InstanceObject->GetClass())
2089   Записывает в InstanceView значение FStateTreeDataView(ObjectWrapper->InstanceObject)
2091 Иначе
2093   Вызывает check(FuncEditorNode.GetInstance().GetStruct() == Instance.GetScriptStruct())
2094   Записывает в InstanceView значение FStateTreeDataView(Instance)
2097 Возвращает CreateBindingsForStruct(*BindableStruct, InstanceView, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, Function->BindingsBatch)
```

<a id="sym-749540"></a>

## FStateTreeCompiler::CreateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2100 · function

```
FInstancedStruct * FStateTreeCompiler::CreateNode(UStateTreeState * State,const FStateTreeEditorNode & EditorNode,FStateTreeBindableStructDesc & InstanceDesc,const FStateTreeDataHandle DataHandle,TArray<FInstancedStruct> & InstancedStructContainer)
```

AST · строки 2100–2136

```
2102 Если (!EditorNode.GetNode().IsValid())
2104   Возвращает nullptr
2108 Если (!EditorNode.GetInstance().IsValid())
2110   Вызывает Log.Reportf(EMessageSeverity::Error, InstanceDesc, TEXT("Malformed node, missing instance value."))
2112   Возвращает nullptr
2116 Вызывает IDToNode.Add(EditorNode.ID, Nodes.Num())
2117 Объявляет — FInstancedStruct& RawNode = Nodes.Add_GetRef(FInstancedStruct(EditorNode.GetNode()));
2118 Вызывает InstantiateStructSubobjects(RawNode)
2120 Объявляет — FStateTreeNodeBase& Node = RawNode.GetMutable<FStateTreeNodeBase>();
2122 Объявляет — TOptional<FStateTreeDataView> InstanceDataView = CreateNodeInstanceData(EditorNode, Node, InstanceDesc, DataHandle, InstancedStructContainer);
2123 Если (!InstanceDataView.IsSet())
2125   Возвращает nullptr
2128 Если (!CompileAndValidateNode(State, InstanceDesc, RawNode, InstanceDataView.GetValue()))
2130   Возвращает nullptr
2133 Вызывает CreateBindingSourceStructsForNode(EditorNode, InstanceDesc)
2135 Возвращает &RawNode
```

<a id="sym-749541"></a>

## FStateTreeCompiler::CreateNodeWithSharedInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2138 · function

```
FInstancedStruct * FStateTreeCompiler::CreateNodeWithSharedInstanceData(UStateTreeState * State,const FStateTreeEditorNode & EditorNode,FStateTreeBindableStructDesc & InstanceDesc)
```

AST · строки 2138–2142

```
2140 Объявляет — const FStateTreeDataHandle DataHandle = FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceData, SharedInstanceStructs.Num());
2141 Возвращает CreateNode(State, EditorNode, InstanceDesc, DataHandle, SharedInstanceStructs)
```

<a id="sym-749542"></a>

## FStateTreeCompiler::CreateNodeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2144 · function

```
TOptional<FStateTreeDataView> FStateTreeCompiler::CreateNodeInstanceData(const FStateTreeEditorNode & EditorNode,FStateTreeNodeBase & Node,FStateTreeBindableStructDesc & StructDesc,const FStateTreeDataHandle DataHandle,TArray<FInstancedStruct> & InstancedStructContainer)
```

AST · строки 2144–2277

```
2146 Объявляет — FStateTreeDataView InstanceDataView;
2149 Записывает в Node.Name значение EditorNode.GetName()
2153 Объявляет — const FStateTreeDataView InstanceView = EditorNode.GetInstance();
2154 Если (InstanceView.IsValid())
2156   Если (InstanceView.GetStruct() == Node.GetInstanceDataType())
2158     Если (const UScriptStruct* InstanceStruct = Cast<const UScriptStruct>(InstanceView.GetStruct()))
2161       Объявляет — FInstancedStruct InstancedStruct;
2162       Вызывает InstancedStruct.InitializeAs(InstanceStruct, static_cast<const uint8*>(InstanceView.GetMemory()))
2163       Объявляет — const int32 InstanceIndex = InstancedStructContainer.Add(MoveTemp(InstancedStruct));
2164       Вызывает InstantiateStructSubobjects(InstancedStructContainer[InstanceIndex])
2167       Записывает в StructDesc.Struct значение InstanceStruct
2169       Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(InstanceIndex); Validation.DidFail())
2171         Вызывает Validation.Log(Log, TEXT("InstanceIndex"), StructDesc)
2172         Возвращает {}
2174       Записывает в Node.InstanceTemplateIndex значение FStateTreeIndex16(InstanceIndex)
2175       Записывает в Node.InstanceDataHandle значение DataHandle
2176       Записывает в InstanceDataView значение FStateTreeDataView(InstancedStructContainer[InstanceIndex])
2178     Иначе
2178       Если (const UClass* InstanceClass = Cast<const UClass>(InstanceView.GetStruct()))
2180         Объявляет — const UObject* InstanceObject = InstanceView.GetPtr<const UObject>();
2181         Объявляет — UObject* Instance = UE::StateTree::Compiler::DuplicateInstanceObject(Log, StructDesc, EditorNode.ID, InstanceObject, StateTree);
2183         Объявляет — FInstancedStruct Wrapper;
2184         Вызывает Wrapper.InitializeAs<FStateTreeInstanceObjectWrapper>(Instance)
2185         Объявляет — const int32 InstanceIndex = InstancedStructContainer.Add(MoveTemp(Wrapper));
2188         Записывает в StructDesc.Struct значение InstanceClass
2190         Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(InstanceIndex); Validation.DidFail())
2192           Вызывает Validation.Log(Log, TEXT("InstanceIndex"), StructDesc)
2193           Возвращает {}
2195         Записывает в Node.InstanceTemplateIndex значение FStateTreeIndex16(InstanceIndex)
2196         Записывает в Node.InstanceDataHandle значение DataHandle.ToObjectSource()
2197         Записывает в InstanceDataView значение FStateTreeDataView(Instance)
2199       Иначе
2201         Вызывает check(false)
2202         Возвращает {}
2205   Иначе
2207     Вызывает Log.Reportf(EMessageSeverity::Error, StructDesc, TEXT("The instance data type does not match."))
2208     Возвращает {}
2211 Иначе
2211   Если (Node.GetInstanceDataType() != nullptr)
2213     Вызывает Log.Reportf(EMessageSeverity::Error, StructDesc, TEXT("The instance data is missing."))
2214     Возвращает {}
2216 Записывает в StructDesc.DataHandle значение Node.InstanceDataHandle
2220 Объявляет — const FStateTreeDataView ExecutionRuntimeView = EditorNode.GetExecutionRuntimeData();
2221 Если (ExecutionRuntimeView.IsValid())
2223   Если (ExecutionRuntimeView.GetStruct() == Node.GetExecutionRuntimeDataType())
2225     Если (const UScriptStruct* ExecutionRuntimeStruct = Cast<const UScriptStruct>(ExecutionRuntimeView.GetStruct()))
2228       Объявляет — FInstancedStruct InstancedStruct;
2229       Вызывает InstancedStruct.InitializeAs(ExecutionRuntimeStruct, static_cast<const uint8*>(ExecutionRuntimeView.GetMemory()))
2230       Объявляет — const int32 InstanceIndex = ExecutionRuntimeStructs.Add(MoveTemp(InstancedStruct));
2231       Вызывает InstantiateStructSubobjects(ExecutionRuntimeStructs[InstanceIndex])
2233       Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(InstanceIndex); Validation.DidFail())
2235         Вызывает Validation.Log(Log, TEXT("ExecutionRuntime Index"), StructDesc)
2236         Возвращает {}
2238       Записывает в Node.ExecutionRuntimeTemplateIndex значение FStateTreeIndex16(InstanceIndex)
2240     Иначе
2240       Если (const UClass* ExecutionRuntimeClass = Cast<const UClass>(ExecutionRuntimeView.GetStruct()))
2243         Объявляет — const UObject* ExecutionRuntimeObject = ExecutionRuntimeView.GetPtr<const UObject>();
2244         Объявляет — UObject* Instance = UE::StateTree::Compiler::DuplicateInstanceObject(Log, StructDesc, EditorNode.ID, ExecutionRuntimeObject, StateTree);
2246         Объявляет — FInstancedStruct Wrapper;
2247         Вызывает Wrapper.InitializeAs<FStateTreeInstanceObjectWrapper>(Instance)
2248         Объявляет — const int32 InstanceIndex = ExecutionRuntimeStructs.Add(MoveTemp(Wrapper));
2250         Если (const auto Validation = UE::StateTree::Compiler::IsValidIndex16(InstanceIndex); Validation.DidFail())
2252           Вызывает Validation.Log(Log, TEXT("ExecutionRuntime Index"), StructDesc)
2253           Возвращает {}
2255         Записывает в Node.ExecutionRuntimeTemplateIndex значение FStateTreeIndex16(InstanceIndex)
2257       Иначе
2259         Вызывает check(false)
2260         Возвращает {}
2263   Иначе
2265     Вызывает Log.Reportf(EMessageSeverity::Error, StructDesc, TEXT("The execution runtime data type does not match."))
2266     Возвращает {}
2269 Иначе
2269   Если (Node.GetExecutionRuntimeDataType() != nullptr)
2271     Вызывает Log.Reportf(EMessageSeverity::Error, StructDesc, TEXT("The execution runtime data is missing."))
2272     Возвращает {}
2276 Возвращает TOptional<FStateTreeDataView>(InstanceDataView)
```

<a id="sym-749543"></a>

## FStateTreeCompiler::CreateTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2279 · function

```
bool FStateTreeCompiler::CreateTaskCompletionDispatchers()
```

AST · строки 2279–2324

```
2282 Объявляет — bool bTransitionSucceeded = true;
2283 Перебор — for (const FStateTreePropertyBindingCompiler::FTaskCompletionDispatcher& Info : BindingsCompiler.GetCompiledTaskCompletionDispatchers())
2285   Если (const int32* NodeIndexPtr = IDToNode.Find(Info.TaskNodeID))
2287     Объявляет — const int32 TaskIndex = *NodeIndexPtr;
2288     Если (!StateTree->Nodes.IsValidIndex(TaskIndex))
2290       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Internal error. A task completion delegate dispatcher index is invalid. (%d)"), TaskIndex)
2291       Записывает в bTransitionSucceeded значение false
2292       Переходит к следующей итерации — continue;
2295     Объявляет — FStateTreeTaskBase* Task = StateTree->Nodes[TaskIndex].GetPtr<FStateTreeTaskBase>();
2296     Если (Task == nullptr)
2298       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Internal error. A task completion delegate dispatcher index is not a task. (%d)"), TaskIndex)
2299       Записывает в bTransitionSucceeded значение false
2300       Переходит к следующей итерации — continue;
2302     Записывает в Task->bHasTaskCompletionDelegateDispatcher значение true
2304     Если (!Info.Dispatcher.IsValid())
2306       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Internal error. A task completion delegate dispatcher is invalid. (%d)"), TaskIndex)
2307       Записывает в bTransitionSucceeded значение false
2308       Переходит к следующей итерации — continue;
2311     Объявляет — UE::StateTree::FTaskCompletionDispatcher CompiledDispatcher;
2312     Записывает в CompiledDispatcher.TaskNodeIndex значение FStateTreeIndex16(TaskIndex)
2313     Записывает в CompiledDispatcher.Condition значение Info.Condition
2314     Записывает в CompiledDispatcher.Dispatcher значение Info.Dispatcher
2315     Вызывает StateTree->TaskCompletionDispatchers.Add(CompiledDispatcher)
2317   Иначе
2319     Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Internal error. Failed to resolve task node GUID for task completion dispatcher."))
2320     Записывает в bTransitionSucceeded значение false
2323 Возвращает bTransitionSucceeded
```

<a id="sym-749544"></a>

## FStateTreeCompiler::ResolveTransitionStateAndFallback

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2326 · function

```
bool FStateTreeCompiler::ResolveTransitionStateAndFallback(const UStateTreeState * SourceState,const FStateTreeStateLink & Link,FStateTreeStateHandle & OutTransitionHandle,EStateTreeSelectionFallback & OutFallback) const
```

AST с фрагментами · строки 2326–2448

```
2328 Если (Link.LinkType == EStateTreeTransitionType::GotoState)
2331   Если (const UStateTreeState* TargetState = GetState(Link.ID))
2333     Если (SourceState && TargetState->GetRootState() != SourceState->GetRootState())
2335       Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("Target state '%s' is in different subtree. Verify that this is intentional."), *Link.Name.ToString())
2340     Если (TargetState->SelectionBehavior == EStateTreeStateSelectionBehavior::None)
2342       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("The target State '%s' is not selectable, it's selection behavior is set to None."), *Link.Name.ToString())
2345       Возвращает false
2349   Записывает в OutTransitionHandle значение GetStateHandle(Link.ID)
2350   Если (!OutTransitionHandle.IsValid())
2352     Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition to state '%s'."), *Link.Name.ToString())
2355     Возвращает false
2358 Иначе
2358   Если (Link.LinkType == EStateTreeTransitionType::Parent)
2361     Объявляет — const UStateTreeState* Parent = SourceState && SourceState->Parent ? SourceState->Parent.Get() : nullptr;
2362     Если (Parent == nullptr)
2364       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition, there's no selectable parent state."))
2366       Возвращает false
2368     Записывает в OutTransitionHandle значение GetStateHandle(Parent->ID)
2369     Если (!OutTransitionHandle.IsValid())
2371       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition parent state, no handle found for '%s'."), *Parent->Name.ToString())
2374       Возвращает false
2377   Иначе
2377     Если (Link.LinkType == EStateTreeTransitionType::NextState || Link.LinkType == EStateTreeTransitionType::NextSelectableState)
2381       Объявляет — const UStateTreeState* NextState = SourceState ? SourceState->GetNextSelectableSiblingState() : nullptr;
2382       Если (NextState == nullptr)
2384         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition, there's no selectable next state."))
2386         Возвращает false
2388       Записывает в OutTransitionHandle значение GetStateHandle(NextState->ID)
2389       Если (!OutTransitionHandle.IsValid())
2391         Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition next state, no handle found for '%s'."), *NextState->Name.ToString())
2394         Возвращает false
2397     Иначе
2397       Если (Link.LinkType == EStateTreeTransitionType::NextParent || Link.LinkType == EStateTreeTransitionType::NextSelectableParent)
2401         Объявляет — const UStateTreeState* NextParent = SourceState && SourceState->Parent ? SourceState->Parent->GetNextSelectableSiblingState() : nullptr;
2402         Если (NextParent == nullptr)
2404           Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition, there's no selectable next state for the parent state."))
2406           Возвращает false
2408         Записывает в OutTransitionHandle значение GetStateHandle(NextParent->ID)
2409         Если (!OutTransitionHandle.IsValid())
2411           Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("Failed to resolve transition next state, no handle found for '%s'."), *NextParent->Name.ToString())
2414           Возвращает false
2417       Иначе
2417         Если (Link.LinkType == EStateTreeTransitionType::Failed)
2419           Записывает в OutTransitionHandle значение FStateTreeStateHandle::Failed
2421         Иначе
2421           Если (Link.LinkType == EStateTreeTransitionType::Succeeded)
2423             Записывает в OutTransitionHandle значение FStateTreeStateHandle::Succeeded
2425           Иначе
2425             Если (Link.LinkType == EStateTreeTransitionType::None)
2427               Записывает в OutTransitionHandle значение FStateTreeStateHandle::Invalid
2429 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (Link.LinkType == EStateTreeTransitionType::NotSet)
2432 Записывает в OutTransitionHandle значение FStateTreeStateHandle::Invalid
2434 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Set fallback type if (Link.LinkType == EStateTreeTransitionType::NextSelectableState || Link.LinkType == EStateTreeTransitionType::NextSelectableParent)
2440 Записывает в OutFallback значение EStateTreeSelectionFallback::NextSelectableSibling
2442 Операция — else { OutFallback = EStateTreeSelectionFallback::None
```

<a id="sym-749545"></a>

## FStateTreeCompiler::CreateCondition

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2450 · function

```
bool FStateTreeCompiler::CreateCondition(UStateTreeState & State,const FString & StatePath,const FStateTreeEditorNode & CondNode,const EStateTreeExpressionOperand Operand,const int8 DeltaIndent)
```

AST · строки 2450–2486

```
2452 Объявляет — FStateTreeBindableStructDesc InstanceDesc;
2453 Записывает в InstanceDesc.StatePath значение StatePath
2454 Записывает в InstanceDesc.ID значение CondNode.ID
2455 Записывает в InstanceDesc.Name значение CondNode.GetName()
2456 Записывает в InstanceDesc.DataSource значение EStateTreeBindableStructSource::Condition
2458 Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnableConditionWithEvaluationScopeInstanceData;
2459 Объявляет — const FStateTreeDataHandle DataHandle = bUseEvaluationScopeInstanceData ? FStateTreeDataHandle(EStateTreeDataSourceType::EvaluationScopeInstanceData, EvaluationScopeStructs.Num()) : FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceData, SharedInstanceStructs.Num());
2462 Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
2463 Объявляет — FInstancedStruct* CreatedNode = CreateNode(&State, CondNode, InstanceDesc, DataHandle, InstancedStructContainer);
2464 Если (CreatedNode == nullptr)
2466   Возвращает false
2469 Объявляет — FStateTreeConditionBase* Cond = CreatedNode->GetMutablePtr<FStateTreeConditionBase>();
2470 Если (ensure(Cond))
2472   Если (Cond->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedFalse || Cond->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue)
2475     Вызывает Log.Reportf(EMessageSeverity::Info, InstanceDesc, TEXT("The condition result will always be %s."), Cond->EvaluationMode == EStateTreeConditionEvaluationMode::ForcedTrue ? TEXT("True") : TEXT("False"))
2480   Записывает в Cond->Operand значение Operand
2481   Записывает в Cond->DeltaIndent значение DeltaIndent
2482   Возвращает true
2485 Возвращает false
```

<a id="sym-749546"></a>

## FStateTreeCompiler::CreateConsiderations

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2488 · function

```
bool FStateTreeCompiler::CreateConsiderations(UStateTreeState & State,const FString & StatePath,TConstArrayView<FStateTreeEditorNode> Considerations)
```

AST · строки 2488–2521

```
2490 Если (State.Considerations.Num() != 0)
2492   Если (State.Parent == nullptr || !UE::StateTree::IsSelectionBehaviorUsingUtility(State.Parent->SelectionBehavior))
2495     Вызывает Log.Reportf(EMessageSeverity::Warning, TEXT("State's Utility Considerations data are compiled but they don't have effect." "The Utility Considerations are used only when parent State's Selection Behavior is:" "\"Try Select Children with Highest Utility\" or \"Try Select Children At Random Weighted By Utility\"."))
2501 Цикл — for (int32 Index = 0; Index < Considerations.Num(); Index++)
2503   Объявляет — const bool bIsFirst = Index == 0;
2504   Объявляет — const FStateTreeEditorNode& ConsiderationNode = Considerations[Index];
2506   Объявляет — const EStateTreeExpressionOperand Operand = bIsFirst ? EStateTreeExpressionOperand::Copy : ConsiderationNode.ExpressionOperand;
2508   Объявляет — const int32 CurrIndent = bIsFirst ? 0 : FMath::Clamp((int32)ConsiderationNode.ExpressionIndent, 0, UE::StateTree::MaxExpressionIndent);
2510   Объявляет — const int32 NextIndent = Considerations.IsValidIndex(Index + 1) ? FMath::Clamp((int32)Considerations[Index + 1].ExpressionIndent, 0, UE::StateTree::MaxExpressionIndent) : 0;
2512   Объявляет — const int32 DeltaIndent = NextIndent - CurrIndent;
2514   Если (!CreateConsideration(State, StatePath, ConsiderationNode, Operand, (int8)DeltaIndent))
2516     Возвращает false
2520 Возвращает true
```

<a id="sym-749547"></a>

## FStateTreeCompiler::CreateConsideration

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2523 · function

```
bool FStateTreeCompiler::CreateConsideration(UStateTreeState & State,const FString & StatePath,const FStateTreeEditorNode & ConsiderationNode,const EStateTreeExpressionOperand Operand,const int8 DeltaIndent)
```

AST · строки 2523–2551

```
2525 Объявляет — FStateTreeBindableStructDesc InstanceDesc;
2526 Записывает в InstanceDesc.StatePath значение StatePath
2527 Записывает в InstanceDesc.ID значение ConsiderationNode.ID
2528 Записывает в InstanceDesc.Name значение ConsiderationNode.GetName()
2529 Записывает в InstanceDesc.DataSource значение EStateTreeBindableStructSource::Consideration
2531 Объявляет — const bool bUseEvaluationScopeInstanceData = UE::StateTree::Compiler::bEnableUtilityConsiderationWithEvaluationScopeInstanceData;
2532 Объявляет — const FStateTreeDataHandle DataHandle = bUseEvaluationScopeInstanceData ? FStateTreeDataHandle(EStateTreeDataSourceType::EvaluationScopeInstanceData, EvaluationScopeStructs.Num()) : FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceData, SharedInstanceStructs.Num());
2535 Объявляет — TArray<FInstancedStruct>& InstancedStructContainer = bUseEvaluationScopeInstanceData ? EvaluationScopeStructs : SharedInstanceStructs;
2536 Объявляет — FInstancedStruct* CreatedNode = CreateNode(&State, ConsiderationNode, InstanceDesc, DataHandle, InstancedStructContainer);
2537 Если (CreatedNode == nullptr)
2539   Возвращает false
2542 Объявляет — FStateTreeConsiderationBase* Consideration = CreatedNode->GetMutablePtr<FStateTreeConsiderationBase>();
2543 Если (ensure(Consideration))
2545   Записывает в Consideration->Operand значение Operand
2546   Записывает в Consideration->DeltaIndent значение DeltaIndent
2547   Возвращает true
2550 Возвращает false
```

<a id="sym-749548"></a>

## FStateTreeCompiler::CompileAndValidateNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2553 · function

```
bool FStateTreeCompiler::CompileAndValidateNode(const UStateTreeState * SourceState,const FStateTreeBindableStructDesc & InstanceDesc,FStructView NodeView,const FStateTreeDataView InstanceData)
```

AST · строки 2553–2620

```
2555 Если (!NodeView.IsValid())
2557   Возвращает false
2560 Объявляет — FStateTreeNodeBase& Node = NodeView.Get<FStateTreeNodeBase>();
2561 Вызывает check(InstanceData.IsValid())
2563 Объявляет — auto ValidateStateLinks = [this, SourceState](TPropertyValueIterator<FStructProperty> It) { for ( ; It; ++It) { if (It->Key->Struct == TBaseStructure<FStateTreeStateLink>::Get()) { FStateTreeStateLink& StateLink = *static_cast<FStateTreeStateLink*>(const_cast<void*>(It->Value)); if (!ResolveTransitionStateAndFallback(SourceState, StateLink, StateLink.StateHandle, StateLink.Fallback)) { return false; } } } return true; };
2582 Если (!ValidateStateLinks(TPropertyValueIterator<FStructProperty>(InstanceData.GetStruct(), InstanceData.GetMutableMemory())))
2584   Возвращает false
2586 Если (!ValidateStateLinks(TPropertyValueIterator<FStructProperty>(NodeView.GetScriptStruct(), NodeView.GetMemory())))
2588   Возвращает false
2591 Объявляет — const FStateTreeBindingLookup& BindingLookup = FStateTreeBindingLookup(EditorData);
2592 Объявляет — UE::StateTree::FCompileNodeContext CompileContext(InstanceData, InstanceDesc, BindingLookup);
2593 Объявляет — const EDataValidationResult Result = Node.Compile(CompileContext);
2595 Если (Result == EDataValidationResult::Invalid && CompileContext.ValidationErrors.IsEmpty())
2597   Вызывает Log.Report(EMessageSeverity::Error, InstanceDesc, TEXT("Node validation failed."))
2599 Иначе
2601   Объявляет — const EMessageSeverity::Type Severity = Result == EDataValidationResult::Invalid ? EMessageSeverity::Error : EMessageSeverity::Warning;
2602   Перебор — for (const FText& Error : CompileContext.ValidationErrors)
2604     Вызывает Log.Report(Severity, InstanceDesc, Error.ToString())
2609 Если (!UE::StateTree::Compiler::ValidateNoLevelActorReferences(Log, InstanceDesc, NodeView, InstanceData))
2611   Возвращает false
2614 Если (const UClass* InstanceDataClass = Cast<UClass>(InstanceData.GetStruct()); InstanceDataClass && InstanceDataClass->HasAllClassFlags(CLASS_Deprecated))
2616   Вызывает Log.Report(EMessageSeverity::Warning, InstanceDesc, TEXT("The instance data class is deprecated. It won't work in a cooked build."))
2619 Возвращает Result != EDataValidationResult::Invalid
```

<a id="sym-749549"></a>

## FStateTreeCompiler::CompileAndValidateNode::__anonb2ef577d0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2564 · function

```
FStateTreeCompiler::CompileAndValidateNode::__anonb2ef577d0702(TPropertyValueIterator<FStructProperty> It)
```

Лямбда AST · строки 2564–2579

```
2563 Захват лямбды — [this, SourceState]
2565 Цикл — for ( ; It; ++It)
2567   Если (It->Key->Struct == TBaseStructure<FStateTreeStateLink>::Get())
2569     Объявляет — FStateTreeStateLink& StateLink = *static_cast<FStateTreeStateLink*>(const_cast<void*>(It->Value));
2571     Если (!ResolveTransitionStateAndFallback(SourceState, StateLink, StateLink.StateHandle, StateLink.Fallback))
2573       Возвращает false
2578 Возвращает true
```

<a id="sym-749550"></a>

## FStateTreeCompiler::CreateTask

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2622 · function

```
bool FStateTreeCompiler::CreateTask(UStateTreeState * State,const FStateTreeEditorNode & TaskNode,const FStateTreeDataHandle TaskDataHandle)
```

AST · строки 2622–2674

```
2624 Если (!TaskNode.GetNode().IsValid())
2626   Возвращает false
2630 Объявляет — FStateTreeBindableStructDesc InstanceDesc;
2631 Записывает в InstanceDesc.StatePath значение State ? State->GetPath() : UE::StateTree::Editor::GlobalStateName
2632 Записывает в InstanceDesc.ID значение TaskNode.ID
2633 Записывает в InstanceDesc.Name значение TaskNode.GetName()
2634 Записывает в InstanceDesc.DataSource значение EStateTreeBindableStructSource::Task
2637 Если (!TaskNode.GetInstance().IsValid())
2639   Вызывает Log.Reportf(EMessageSeverity::Error, InstanceDesc, TEXT("Malformed task, missing instance value."))
2641   Возвращает false
2645 Объявляет — const int32 NewNodeIndex = Nodes.Num();
2646 Вызывает IDToNode.Add(TaskNode.ID, NewNodeIndex)
2647 Если (TaskCompletionDispatcherIDs.Contains(TaskNode.GetNodeID()))
2649   Вызывает IDToNode.Add(TaskNode.GetNodeID(), NewNodeIndex)
2651 Объявляет — FInstancedStruct& Node = Nodes.Add_GetRef(FInstancedStruct(TaskNode.GetNode()));
2652 Вызывает InstantiateStructSubobjects(Node)
2654 Объявляет — FStateTreeTaskBase& Task = Node.GetMutable<FStateTreeTaskBase>();
2655 Объявляет — TOptional<FStateTreeDataView> InstanceDataView = CreateNodeInstanceData(TaskNode, Task, InstanceDesc, TaskDataHandle, InstanceStructs);
2656 Если (!InstanceDataView.IsSet())
2658   Возвращает false
2661 Если (!Task.bTaskEnabled)
2663   Вызывает Log.Reportf(EMessageSeverity::Info, InstanceDesc, TEXT("Task is disabled and will have no effect."))
2666 Если (!CompileAndValidateNode(State, InstanceDesc, Node, InstanceDataView.GetValue()))
2668   Возвращает false
2671 Вызывает CreateBindingSourceStructsForNode(TaskNode, InstanceDesc)
2673 Возвращает true
```

<a id="sym-749551"></a>

## FStateTreeCompiler::CreateEvaluator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2676 · function

```
bool FStateTreeCompiler::CreateEvaluator(const FStateTreeEditorNode & EvalNode,const FStateTreeDataHandle EvalDataHandle)
```

AST · строки 2676–2719

```
2679 Если (!EvalNode.GetNode().IsValid())
2681   Возвращает true
2685 Объявляет — FStateTreeBindableStructDesc InstanceDesc;
2686 Записывает в InstanceDesc.StatePath значение UE::StateTree::Editor::GlobalStateName
2687 Записывает в InstanceDesc.ID значение EvalNode.ID
2688 Записывает в InstanceDesc.Name значение EvalNode.GetName()
2689 Записывает в InstanceDesc.DataSource значение EStateTreeBindableStructSource::Evaluator
2692 Если (!EvalNode.GetInstance().IsValid())
2694   Вызывает Log.Reportf(EMessageSeverity::Error, InstanceDesc, TEXT("Malformed evaluator, missing instance value."))
2696   Возвращает false
2700 Вызывает IDToNode.Add(EvalNode.ID, Nodes.Num())
2701 Объявляет — FInstancedStruct& Node = Nodes.Add_GetRef(FInstancedStruct(EvalNode.GetNode()));
2702 Вызывает InstantiateStructSubobjects(Node)
2704 Объявляет — FStateTreeEvaluatorBase& Eval = Node.GetMutable<FStateTreeEvaluatorBase>();
2705 Объявляет — TOptional<FStateTreeDataView> InstanceDataView = CreateNodeInstanceData(EvalNode, Eval, InstanceDesc, EvalDataHandle, InstanceStructs);
2706 Если (!InstanceDataView.IsSet())
2708   Возвращает false
2711 Если (!CompileAndValidateNode(nullptr, InstanceDesc, Node, InstanceDataView.GetValue()))
2713   Возвращает false
2716 Вызывает CreateBindingSourceStructsForNode(EvalNode, InstanceDesc)
2718 Возвращает true
```

<a id="sym-749552"></a>

## FStateTreeCompiler::ValidateStructRef

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2721 · function

```
bool FStateTreeCompiler::ValidateStructRef(const FStateTreeBindableStructDesc & SourceStruct,const FPropertyBindingPath & SourcePath,const FStateTreeBindableStructDesc & TargetStruct,const FPropertyBindingPath & TargetPath) const
```

AST · строки 2721–2804

```
2724 Объявляет — FString ResolveError;
2725 Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirection;
2726 Если (!TargetPath.ResolveIndirections(TargetStruct.Struct, TargetIndirection, &ResolveError))
2729   Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Failed to resolve binding path in %s: %s"), *TargetStruct.ToString(), *ResolveError)
2730   Возвращает false
2732 Объявляет — const FProperty* TargetLeafProperty = TargetIndirection.Num() > 0 ? TargetIndirection.Last().GetProperty() : nullptr;
2735 Объявляет — const FStructProperty* TargetStructProperty = CastField<FStructProperty>(TargetLeafProperty);
2736 Если (TargetStructProperty == nullptr || TargetStructProperty->Struct != TBaseStructure<FStateTreeStructRef>::Get())
2738   Возвращает true
2741 Объявляет — FString TargetBaseStructName;
2742 Объявляет — const UScriptStruct* TargetBaseStruct = UE::StateTree::Compiler::GetBaseStructFromMetaData(TargetStructProperty, TargetBaseStructName);
2743 Если (TargetBaseStruct == nullptr)
2745   Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find base struct type '%s' for target %s'."), *TargetBaseStructName, *UE::StateTree::GetDescAndPathAsString(TargetStruct, TargetPath))
2748   Возвращает false
2751 Объявляет — TArray<FPropertyBindingPathIndirection> SourceIndirection;
2752 Если (!SourcePath.ResolveIndirections(SourceStruct.Struct, SourceIndirection, &ResolveError))
2755   Вызывает Log.Reportf(EMessageSeverity::Error, SourceStruct, TEXT("Failed to resolve binding path in %s: %s"), *SourceStruct.ToString(), *ResolveError)
2756   Возвращает false
2758 Объявляет — const FProperty* SourceLeafProperty = SourceIndirection.Num() > 0 ? SourceIndirection.Last().GetProperty() : nullptr;
2761 Объявляет — const FStructProperty* SourceStructProperty = CastField<FStructProperty>(SourceLeafProperty);
2762 Если (SourceStructProperty == nullptr)
2764   Возвращает true
2767 Если (SourceStructProperty->Struct == TBaseStructure<FStateTreeStructRef>::Get())
2770   Объявляет — FString SourceBaseStructName;
2771   Объявляет — const UScriptStruct* SourceBaseStruct = UE::StateTree::Compiler::GetBaseStructFromMetaData(SourceStructProperty, SourceBaseStructName);
2772   Если (SourceBaseStruct == nullptr)
2774     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find base struct '%s' for binding source %s."), *SourceBaseStructName, *UE::StateTree::GetDescAndPathAsString(SourceStruct, SourcePath))
2777     Возвращает false
2780   Если (SourceBaseStruct->IsChildOf(TargetBaseStruct) == false)
2782     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Type mismatch between source %s and target %s types, '%s' is not child of '%s'."), *UE::StateTree::GetDescAndPathAsString(SourceStruct, SourcePath), *UE::StateTree::GetDescAndPathAsString(TargetStruct, TargetPath), *GetNameSafe(SourceBaseStruct), *GetNameSafe(TargetBaseStruct))
2787     Возвращает false
2790 Иначе
2792   Если (!SourceStructProperty->Struct || SourceStructProperty->Struct->IsChildOf(TargetBaseStruct) == false)
2794     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Type mismatch between source %s and target %s types, '%s' is not child of '%s'."), *UE::StateTree::GetDescAndPathAsString(SourceStruct, SourcePath), *UE::StateTree::GetDescAndPathAsString(TargetStruct, TargetPath), *GetNameSafe(SourceStructProperty->Struct), *GetNameSafe(TargetBaseStruct))
2799     Возвращает false
2803 Возвращает true
```

<a id="sym-749553"></a>

## FStateTreeCompiler::ValidateBindingOnNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2806 · function

```
bool FStateTreeCompiler::ValidateBindingOnNode(const FStateTreeBindableStructDesc & TargetStruct,const FPropertyBindingPath & TargetPath) const
```

AST · строки 2806–2831

```
2808 Объявляет — FString ResolveError;
2809 Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirection;
2810 Если (!TargetPath.ResolveIndirections(TargetStruct.Struct, TargetIndirection, &ResolveError))
2813   Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Failed to resolve binding path in %s: %s"), *TargetStruct.ToString(), *ResolveError)
2814   Возвращает false
2817 Вызывает check(TargetStruct.Struct)
2818 Если (TargetStruct.Struct->IsChildOf<FStateTreeNodeBase>())
2820   Если (!UE::StateTree::Compiler::IsPropertyChildOfAnyStruct<FStateTreePropertyRef, FStateTreeDelegateListener>(TargetStruct, TargetPath))
2822     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Node struct(non-instance) only supports DelegateListener and PropertyReference as binding targets. %s is not supported."), *UE::StateTree::GetDescAndPathAsString(TargetStruct, TargetPath))
2826     Возвращает false
2830 Возвращает true
```

<a id="sym-749554"></a>

## FStateTreeCompiler::GetAndValidateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2833 · function

```
bool FStateTreeCompiler::GetAndValidateBindings(const FStateTreeBindableStructDesc & TargetStruct,FStateTreeDataView TargetValue,FValidatedPathBindings & OutValidatedBindings) const
```

AST · строки 2833–3188

```
2835 Объявляет — using namespace UE::StateTree::Compiler;
2837 Вызывает check(EditorData)
2839 Записывает в OutValidatedBindings значение FValidatedPathBindings()
2842 Если (TargetStruct.Struct == nullptr)
2844   Возвращает true
2847 Объявляет — bool bSucceeded = true;
2850 Перебор — for (FStateTreePropertyPathBinding& Binding : EditorData->EditorBindings.GetMutableBindings())
2852   Если (Binding.GetSourcePath().GetStructID() == TargetStruct.ID)
2854     Если (IsPropertyChildOfAnyStruct<FStateTreeDelegateDispatcher>(TargetStruct, Binding.GetSourcePath()))
2856       Объявляет — FStateTreePropertyPathBinding& BindingCopy = OutValidatedBindings.DelegateDispatchers.Add_GetRef(Binding);
2857       Вызывает BindingCopy.SetSourceDataHandle(TargetStruct.DataHandle)
2863 Перебор — for (FStateTreePropertyPathBinding& Binding : EditorData->EditorBindings.GetMutableBindings())
2865   Если (Binding.GetTargetPath().GetStructID() != TargetStruct.ID)
2867     Переходит к следующей итерации — continue;
2870   Объявляет — const FGuid SourceStructID = Binding.GetSourcePath().GetStructID();
2871   Объявляет — const FStateTreeBindableStructDesc* SourceStruct = BindingsCompiler.GetSourceStructDescByID(SourceStructID);
2878   Если (!SourceStruct)
2880     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Failed to find binding source property '%s' for target %s."), *Binding.GetSourcePath().ToString(), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
2883     Записывает в bSucceeded значение false
2884     Переходит к следующей итерации — continue;
2888   Объявляет — TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> AccessibleStructs;
2889   Вызывает EditorData->GetBindableStructs(Binding.GetTargetPath().GetStructID(), AccessibleStructs)
2891   Объявляет — const bool bSourceAccessible = AccessibleStructs.ContainsByPredicate([SourceStructID](TConstStructView<FPropertyBindingBindableStructDescriptor> Struct) { return (Struct.Get().ID == SourceStructID); });
2896   Если (!bSourceAccessible)
2898     Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> SourceStructDescriptor;
2899     Объявляет — const bool bFoundSourceStructDescriptor = EditorData->GetBindableStructByID(SourceStructID, SourceStructDescriptor);
2900     Если (bFoundSourceStructDescriptor && SourceStructDescriptor.Get<FStateTreeBindableStructDesc>().DataSource == EStateTreeBindableStructSource::Task && !UE::StateTree::AcceptTaskInstanceData(TargetStruct.DataSource))
2904       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Property at %s cannot be bound to %s, because the binding source %s is a task instance data that is possibly not instantiated before %s in the tree."), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()), *SourceStruct->ToString(), *TargetStruct.ToString())
2910     Иначе
2912       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Property at %s cannot be bound to %s, because the binding source %s is not updated before %s in the tree."), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()), *SourceStruct->ToString(), *TargetStruct.ToString())
2918     Записывает в bSucceeded значение false
2919     Переходит к следующей итерации — continue;
2922   Если (!IDToStructValue.Contains(SourceStructID))
2924     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Failed to find value for binding source property '%s' for target %s."), *Binding.GetSourcePath().ToString(), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
2927     Записывает в bSucceeded значение false
2928     Переходит к следующей итерации — continue;
2932   Объявляет — const FStateTreeDataView SourceValue = IDToStructValue[SourceStructID];
2933   Если (SourceValue.GetStruct() != nullptr)
2935     Если (!Binding.GetMutableSourcePath().UpdateSegmentsFromValue(SourceValue))
2937       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Malformed target property path for binding source property '%s' for source %s."), *Binding.GetSourcePath().ToString(), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
2940       Записывает в bSucceeded значение false
2941       Переходит к следующей итерации — continue;
2945   Если (SourceStruct->Struct && !SourceStruct->Struct->IsChildOf<FStateTreeNodeBase>())
2947     Если (!SourceStruct->DataHandle.IsValid())
2949       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Malformed source'%s for property binding property '%s'."), *UE::StateTree::GetDescAndPathAsString(*SourceStruct, Binding.GetSourcePath()), *Binding.GetSourcePath().ToString())
2952       Записывает в bSucceeded значение false
2953       Переходит к следующей итерации — continue;
2958   Если (!Binding.GetMutableTargetPath().UpdateSegmentsFromValue(TargetValue))
2960     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Malformed target property path for binding source property '%s' for target %s."), *Binding.GetSourcePath().ToString(), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
2963     Записывает в bSucceeded значение false
2964     Переходит к следующей итерации — continue;
2967   Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
2968   Объявляет — const bool bResolveSucceeded = Binding.GetMutableTargetPath().ResolveIndirections(TargetStruct.Struct, Indirections);
2969   Вызывает check(bResolveSucceeded)
2971   Если (Indirections.IsEmpty())
2973     Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Malformed target property path. Target Struct can not be bound directly."))
2976     Записывает в bSucceeded значение false
2977     Переходит к следующей итерации — continue;
2980   Объявляет — const FProperty* TargetStructRootProperty = Indirections[0].GetProperty();
2981   Вызывает check(TargetStructRootProperty)
2984   Объявляет — const bool bIsOutputBinding = Binding.IsOutputBinding();
2985   Если (UE::StateTree::GetUsageFromMetaData(TargetStructRootProperty) == EStateTreePropertyUsage::Output)
2987     Если (!bIsOutputBinding)
2989       Вызывает Log.Reportf(EMessageSeverity::Info, TargetStruct, TEXT("Automatically fixed Binding to be output one because target property %s is output property."), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
2993       Объявляет — constexpr bool bOutputBinding = true;
2994       Вызывает Binding.SetIsOutputBinding(bOutputBinding)
2997     Если (IsPropertyChildOfAnyStruct<FStateTreeDelegateDispatcher, FStateTreeDelegateListener, FStateTreePropertyRef>(*SourceStruct, Binding.GetSourcePath()))
2999       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Property at %s cannot be bound to %s. Output binding doesn't accept Delegate or PropertyReference as source property."), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetSourcePath()))
3004       Записывает в bSucceeded значение false
3005       Переходит к следующей итерации — continue;
3008   Иначе
3008     Если (bIsOutputBinding)
3010       Вызывает Log.Reportf(EMessageSeverity::Info, TargetStruct, TEXT("Automatically fixed Binding to be non output one because target property %s is not output property."), *UE::StateTree::GetDescAndPathAsString(TargetStruct, Binding.GetTargetPath()))
3014       Объявляет — constexpr bool bOutputBinding = false;
3015       Вызывает Binding.SetIsOutputBinding(bOutputBinding)
3019   Объявляет — TArray<FStateTreePropertyPathBinding>* OutputBindings = nullptr;
3020   Если (IsPropertyChildOfAnyStruct<FStateTreeDelegateListener>(TargetStruct, Binding.GetTargetPath()))
3022     Записывает в OutputBindings значение &OutValidatedBindings.DelegateListeners
3024   Иначе
3024     Если (IsPropertyChildOfAnyStruct<FStateTreePropertyRef>(TargetStruct, Binding.GetTargetPath()))
3026       Записывает в OutputBindings значение &OutValidatedBindings.ReferenceBindings
3028     Иначе
3028       Если (Binding.IsOutputBinding())
3030         Записывает в OutputBindings значение &OutValidatedBindings.OutputCopyBindings
3032       Иначе
3034         Записывает в OutputBindings значение &OutValidatedBindings.CopyBindings
3037   Вызывает check(OutputBindings)
3039   Объявляет — FStateTreePropertyPathBinding& BindingCopy = OutputBindings->Add_GetRef(Binding);
3040   Вызывает BindingCopy.SetSourceDataHandle(SourceStruct->DataHandle)
3045   Объявляет — const bool bSourceIsAnyEnum = IsPropertyChildOfAnyStruct<FStateTreeAnyEnum>(*SourceStruct, Binding.GetSourcePath());
3046   Объявляет — const bool bTargetIsAnyEnum = IsPropertyChildOfAnyStruct<FStateTreeAnyEnum>(TargetStruct, Binding.GetTargetPath());
3047   Если (bSourceIsAnyEnum || bTargetIsAnyEnum)
3049     Если (bSourceIsAnyEnum)
3051       Вызывает BindingCopy.GetMutableSourcePath().AddPathSegment(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeAnyEnum, Value))
3053     Если (bTargetIsAnyEnum)
3055       Вызывает BindingCopy.GetMutableTargetPath().AddPathSegment(GET_MEMBER_NAME_STRING_CHECKED(FStateTreeAnyEnum, Value))
3060   Если (!ValidateStructRef(*SourceStruct, Binding.GetSourcePath(), TargetStruct, Binding.GetTargetPath()))
3062     Записывает в bSucceeded значение false
3063     Переходит к следующей итерации — continue;
3066   Если (!ValidateBindingOnNode(TargetStruct, Binding.GetTargetPath()))
3068     Записывает в bSucceeded значение false
3069     Переходит к следующей итерации — continue;
3073 Если (!bSucceeded)
3075   Возвращает false
3078 Объявляет — auto IsPropertyBound = [](const FName& PropertyName, TConstArrayView<FStateTreePropertyPathBinding> Bindings) { return Bindings.ContainsByPredicate([&PropertyName](const FStateTreePropertyPathBinding& Binding) { // We're looping over just the first level of properties on the struct, so we assume that the path is just one item // (or two in case of AnyEnum, because we expand the path to Property.Value, see code above). return Binding.GetTargetPath().GetSegments().Num() >= 1 && Binding.GetTargetPath().GetSegments()[0].GetName() == PropertyName; }); };
3089 Цикл — for (TFieldIterator<FProperty> It(TargetStruct.Struct); It; ++It)
3091   Объявляет — const FProperty* Property = *It;
3092   Вызывает check(Property)
3093   Объявляет — const FName PropertyName = Property->GetFName();
3095   Если (UE::StateTree::PropertyRefHelpers::IsPropertyRef(*Property))
3097     Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
3098     Объявляет — FPropertyBindingPath TargetPath(TargetStruct.ID, PropertyName);
3099     Если (!TargetPath.ResolveIndirectionsWithValue(TargetValue, TargetIndirections))
3101       Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Couldn't resolve path to '%s' for target %s."), *PropertyName.ToString(), *TargetStruct.ToString())
3104       Записывает в bSucceeded значение false
3105       Переходит к следующей итерации — continue;
3107     Иначе
3109       Объявляет — const void* PropertyRef = TargetIndirections.Last().GetPropertyAddress();
3110       Объявляет — const bool bIsOptional = UE::StateTree::PropertyRefHelpers::IsPropertyRefMarkedAsOptional(*Property, PropertyRef);
3112       Если (bIsOptional == false && !IsPropertyBound(PropertyName, OutValidatedBindings.ReferenceBindings))
3114         Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Property reference '%s' on % s is expected to have a binding."), *PropertyName.ToString(), *TargetStruct.ToString())
3117         Записывает в bSucceeded значение false
3118         Переходит к следующей итерации — continue;
3122   Иначе
3124     Объявляет — const bool bIsOptional = UE::StateTree::PropertyHelpers::HasOptionalMetadata(*Property);
3125     Объявляет — const EStateTreePropertyUsage Usage = UE::StateTree::GetUsageFromMetaData(Property);
3126     Если (Usage == EStateTreePropertyUsage::Input)
3129       Если (bIsOptional == false && !IsPropertyBound(PropertyName, OutValidatedBindings.CopyBindings) && !IsPropertyBound(PropertyName, OutValidatedBindings.DelegateListeners))
3133         Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Input property '%s' on %s is expected to have a binding."), *PropertyName.ToString(), *TargetStruct.ToString())
3136         Записывает в bSucceeded значение false
3137         Переходит к следующей итерации — continue;
3140     Иначе
3140       Если (Usage == EStateTreePropertyUsage::Context)
3143         Объявляет — const UStruct* ContextObjectType = nullptr;
3144         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
3146           Записывает в ContextObjectType значение StructProperty->Struct
3148         Иначе
3148           Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
3150             Записывает в ContextObjectType значение ObjectProperty->PropertyClass
3153         Если (ContextObjectType == nullptr)
3155           Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("The type of Context property '%s' on %s is expected to be Object Reference or Struct."), *PropertyName.ToString(), *TargetStruct.ToString())
3158           Записывает в bSucceeded значение false
3159           Переходит к следующей итерации — continue;
3162         Объявляет — const bool bIsBound = IsPropertyBound(PropertyName, OutValidatedBindings.CopyBindings);
3164         Если (!bIsBound)
3166           Объявляет — const FStateTreeBindableStructDesc Desc = EditorData->FindContextData(ContextObjectType, PropertyName.ToString());
3168           Если (Desc.IsValid())
3171             Объявляет — constexpr bool bIsOutputBinding = false;
3172             Вызывает OutValidatedBindings.CopyBindings.Emplace(FPropertyBindingPath(Desc.ID), FPropertyBindingPath(TargetStruct.ID, PropertyName), bIsOutputBinding)
3174           Иначе
3176             Вызывает Log.Reportf(EMessageSeverity::Error, TargetStruct, TEXT("Could not find matching Context object for Context property '%s' on '%s'. Property must have manual binding."), *PropertyName.ToString(), *TargetStruct.ToString())
3179             Записывает в bSucceeded значение false
3180             Переходит к следующей итерации — continue;
3187 Возвращает bSucceeded
```

<a id="sym-749555"></a>

## FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 2892 · function

```
FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0802(TConstStructView<FPropertyBindingBindableStructDescriptor> Struct)
```

Лямбда AST · строки 2892–2894

```
2891 Захват лямбды — [SourceStructID]
2893 Возвращает (Struct.Get().ID == SourceStructID)
```

<a id="sym-749556"></a>

## FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3079 · function

```
FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0902(const FName& PropertyName, TConstArrayView<FStateTreePropertyPathBinding> Bindings)
```

Лямбда AST · строки 3079–3086

```
3078 Захват лямбды — []
3080 Возвращает Bindings.ContainsByPredicate([&PropertyName](const FStateTreePropertyPathBinding& Binding) { // We're looping over just the first level of properties on the struct, so we assume that the path is just one item // (or two in case of AnyEnum, because we expand the path to Property.Value, see code above). return Binding.GetTargetPath().GetSegments().Num() >= 1 && Binding.GetTargetPath().GetSegments()[0].GetName() == PropertyName; })
```

<a id="sym-749557"></a>

## FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0902::__anonb2ef577d0a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3081 · function

```
FStateTreeCompiler::GetAndValidateBindings::__anonb2ef577d0902::__anonb2ef577d0a02(const FStateTreePropertyPathBinding& Binding)
```

Лямбда AST · строки 3081–3085

```
3080 Захват лямбды — [&PropertyName]
3084 Возвращает Binding.GetTargetPath().GetSegments().Num() >= 1 && Binding.GetTargetPath().GetSegments()[0].GetName() == PropertyName
```

<a id="sym-749558"></a>

## FStateTreeCompiler::InstantiateStructSubobjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3190 · function

```
void FStateTreeCompiler::InstantiateStructSubobjects(FStructView Struct)
```

AST · строки 3190–3223

```
3192 Вызывает check(StateTree)
3193 Вызывает check(EditorData)
3196 Если (!Struct.IsValid())
3198   Завершает вызов без значения
3201 Цикл — for (TPropertyValueIterator<FProperty> It(Struct.GetScriptStruct(), Struct.GetMemory()); It; ++It)
3203   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(It->Key))
3206     Если (ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
3208       Если (UObject* Object = ObjectProperty->GetObjectPropertyValue(It->Value))
3210         Объявляет — UObject* OuterObject = Object->GetOuter();
3213         Если (Object->IsInOuter(EditorData))
3215           Записывает в OuterObject значение StateTree
3217         Объявляет — UObject* DuplicatedObject = DuplicateObject(Object, OuterObject);
3218         Вызывает ObjectProperty->SetObjectPropertyValue(const_cast<void*>(It->Value), DuplicatedObject)
```

<a id="sym-749559"></a>

## FStateTreeCompiler::NotifyInternalPost

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3225 · function

```
bool FStateTreeCompiler::NotifyInternalPost()
```

AST · строки 3225–3289

```
3227 Операция — struct FPostInternalContextImpl : UE::StateTree::Compiler::FPostInternalContext { virtual TNotNull<const UStateTree*> GetStateTree() const override { return StateTree; } virtual TNotNull<const UStateTreeEditorData*> GetEditorData() const override { return EditorData; } virtual FStateTreeCompilerLog& GetLog() const override { return Log; } virtual UStateTreeExtension* AddExtension(TNotNull<TSubclassOf<UStateTreeExtension>> ExtensionType) const override { UClass* ExtensionClass = static_cast<TSubclassOf<UStateTreeExtension>>(ExtensionType).Get(); UStateTreeExtension* Result = NewObject<UStateTreeExtension>(StateTree.Get(), ExtensionClass); StateTree->Extensions.Add(Result); return Result; } FPostInternalContextImpl(TNotNull<UStateTree*> InStateTree, TNotNull<UStateTreeEditorData*> InEditorData, FStateTreeCompilerLog& InLog) : StateTree(InStateTree) , EditorData(InEditorData) , Log(InLog) { } TObjectPtr<UStateTree> StateTree = nullptr; TObjectPtr<UStateTreeEditorData> EditorData = nullptr; FStateTreeCompilerLog& Log; }
3262 Объявляет — FPostInternalContextImpl Context = FPostInternalContextImpl(StateTree, EditorData, Log);
3265 Вызывает FStateTreeEditorModule::GetModule().OnPostInternalCompile().Broadcast(Context)
3267 Если (EditorData->EditorSchema)
3269   Если (!EditorData->EditorSchema->HandlePostInternalCompile(Context))
3271     Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("The schema failed compilation. See log for more info."))
3272     Возвращает false
3276 Перебор — for (UStateTreeEditorDataExtension* Extension : EditorData->Extensions)
3278   Если (Extension)
3280     Если (!Extension->HandlePostInternalCompile(Context))
3282       Вызывает Log.Reportf(EMessageSeverity::Error, TEXT("An extension failed compilation. See log for more info."))
3283       Возвращает false
3288 Возвращает true
```

<a id="sym-749560"></a>

## FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3229 · function

```
TNotNull<const UStateTree * > FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetStateTree() const
```

AST · строки 3229–3232

```
3231 Возвращает StateTree
```

<a id="sym-749561"></a>

## FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3233 · function

```
TNotNull<const UStateTreeEditorData * > FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetEditorData() const
```

AST · строки 3233–3236

```
3235 Возвращает EditorData
```

<a id="sym-749562"></a>

## FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3238 · function

```
FStateTreeCompilerLog & FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::GetLog() const
```

Границы Ctags · строки 3238–3241

```
3240 Возвращает Log
```

<a id="sym-749563"></a>

## FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::AddExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3243 · function

```
UStateTreeExtension * FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::AddExtension(TNotNull<TSubclassOf<UStateTreeExtension>> ExtensionType) const
```

AST · строки 3243–3249

```
3245 Объявляет — UClass* ExtensionClass = static_cast<TSubclassOf<UStateTreeExtension>>(ExtensionType).Get();
3246 Объявляет — UStateTreeExtension* Result = NewObject<UStateTreeExtension>(StateTree.Get(), ExtensionClass);
3247 Вызывает StateTree->Extensions.Add(Result)
3248 Возвращает Result
```

<a id="sym-749564"></a>

## FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::FPostInternalContextImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3251 · function

```
FStateTreeCompiler::NotifyInternalPost::FPostInternalContextImpl::FPostInternalContextImpl(TNotNull<UStateTree * > InStateTree,TNotNull<UStateTreeEditorData * > InEditorData,FStateTreeCompilerLog & InLog)
```

AST · строки 3251–3255

```
3252 Инициализирует — : StateTree(InStateTree) , EditorData(InEditorData) , Log(InLog)
3255 Пустое тело функции.
```

<a id="sym-749565"></a>

## FStateTreeCompiler::CreateBindingSourceStructsForNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3291 · function

```
void FStateTreeCompiler::CreateBindingSourceStructsForNode(const FStateTreeEditorNode & EditorNode,const FStateTreeBindableStructDesc & InstanceDesc)
```

AST · строки 3291–3310

```
3293 Объявляет — using namespace UE::StateTree::Compiler;
3295 Вызывает check(EditorNode.GetNode().IsValid())
3297 Вызывает BindingsCompiler.AddSourceStruct(InstanceDesc)
3299 Объявляет — const bool bIsTaskCompletionNode = TaskCompletionDispatcherIDs.Contains(EditorNode.GetNodeID()) && EditorNode.GetNode().GetScriptStruct()->IsChildOf(FStateTreeTaskBase::StaticStruct());
3301 Если (bIsTaskCompletionNode || IsNodeStructEligibleForBinding(EditorNode.GetNode()))
3303   Объявляет — FStateTreeBindableStructDesc NodeDesc = InstanceDesc;
3304   Записывает в NodeDesc.ID значение EditorNode.GetNodeID()
3305   Записывает в NodeDesc.Struct значение EditorNode.GetNode().GetScriptStruct()
3306   Записывает в NodeDesc.DataHandle значение FStateTreeDataHandle::Invalid
3308   Вызывает BindingsCompiler.AddSourceStruct(NodeDesc)
```

<a id="sym-749566"></a>

## FStateTreeCompiler::GetStatePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompiler.cpp, строка 3312 · function

```
const FString & FStateTreeCompiler::GetStatePath(int32 StateIndex) const
```

Границы Ctags · строки 3312–3320

```
3314 Если (ensure(StatePaths.IsValidIndex(StateIndex)))
3316   Возвращает StatePaths[StateIndex]
3318 Объявляет — static FString EmptyString;
3319 Возвращает EmptyString
```

<a id="sym-749567"></a>

## FStateTreeCompilerLog::ToTokenizedMessages

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerLog.cpp, строка 13 · function

```
TArray<TSharedRef<FTokenizedMessage>> FStateTreeCompilerLog::ToTokenizedMessages() const
```

AST · строки 13–46

```
15 Объявляет — TArray<TSharedRef<FTokenizedMessage>> TokenisedMessages;
16 Перебор — for (const FStateTreeCompilerLogMessage& StateTreeMessage : Messages)
18   Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create((EMessageSeverity::Type)StateTreeMessage.Severity);
20   Если (StateTreeMessage.State != nullptr)
22     Объявляет — TSharedRef<FUObjectToken> ObjectToken = FUObjectToken::Create(StateTreeMessage.State, FText::FromName(StateTreeMessage.State->Name));
25     Объявляет — static auto DummyActivation = [](const TSharedRef<class IMessageToken>&) {};
26     Вызывает ObjectToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda(DummyActivation))
28     Вызывает Message->AddToken(ObjectToken)
31   Если (StateTreeMessage.Item.ID.IsValid())
33     Вызывает Message->AddToken(FTextToken::Create(FText::Format(LOCTEXT("LogMessageItem", " {0} '{1}': "), UEnum::GetDisplayValueAsText(StateTreeMessage.Item.DataSource), FText::FromName(StateTreeMessage.Item.Name))))
37   Если (!StateTreeMessage.Message.IsEmpty())
39     Вызывает Message->AddToken(FTextToken::Create(FText::FromString(StateTreeMessage.Message)))
42   Вызывает TokenisedMessages.Add(Message)
45 Возвращает TokenisedMessages
```

<a id="sym-749568"></a>

## FStateTreeCompilerLog::ToTokenizedMessages::__anond1142eff0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerLog.cpp, строка 25 · function

```
FStateTreeCompilerLog::ToTokenizedMessages::__anond1142eff0102(const TSharedRef<class IMessageToken>&)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Пустое тело функции.
```

<a id="sym-749569"></a>

## FStateTreeCompilerLog::AppendToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerLog.cpp, строка 48 · function

```
void FStateTreeCompilerLog::AppendToLog(IMessageLogListing * LogListing) const
```

AST · строки 48–51

```
50 Вызывает LogListing->AddMessages(ToTokenizedMessages())
```

<a id="sym-749570"></a>

## FStateTreeCompilerLog::DumpToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerLog.cpp, строка 53 · function

```
void FStateTreeCompilerLog::DumpToLog(const FLogCategoryBase & Category) const
```

Передаёт управление DumpToLog с аргументами nullptr, Category. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает DumpToLog(nullptr, Category)
```

<a id="sym-749571"></a>

## FStateTreeCompilerLog::DumpToLog

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerLog.cpp, строка 58 · function

```
void FStateTreeCompilerLog::DumpToLog(const UStateTree * Asset,const FLogCategoryBase & Category) const
```

AST · строки 58–96

```
60 Если (Messages.Num() > 0 && Asset)
62   Вызывает UE_LOG_REF(Category, Log, TEXT("Compile asset '%s' "), *Asset->GetPathName())
65 Перебор — for (const FStateTreeCompilerLogMessage& StateTreeMessage : Messages)
67   Объявляет — FString Message;
69   Если (StateTreeMessage.State != nullptr)
71     Обновляет Message операцией += с FString::Printf(TEXT("State '%s': "), *StateTreeMessage.State->Name.ToString())
74   Если (StateTreeMessage.Item.ID.IsValid())
76     Обновляет Message операцией += с FString::Printf(TEXT("%s '%s': "), *UEnum::GetDisplayValueAsText(StateTreeMessage.Item.DataSource).ToString(), *StateTreeMessage.Item.Name.ToString())
79   Обновляет Message операцией += с StateTreeMessage.Message
81   Выбор ветви — switch (StateTreeMessage.Severity)
83     Ветка EMessageSeverity::Error
84       Вызывает UE_LOG_REF(Category, Error, TEXT("%s"), *Message)
85       Выходит из ближайшего цикла или switch — break;
86     Ветка EMessageSeverity::PerformanceWarning
87     Ветка EMessageSeverity::Warning
88       Вызывает UE_LOG_REF(Category, Warning, TEXT("%s"), *Message)
89       Выходит из ближайшего цикла или switch — break;
90     Ветка EMessageSeverity::Info
91     Ветка default
92       Вызывает UE_LOG_REF(Category, Log, TEXT("%s"), *Message)
93       Выходит из ближайшего цикла или switch — break;
94   Операция — ;
```

<a id="sym-749572"></a>

## UE::StateTree::Compiler::Private::__anon354e2e580102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 72 · function

```
UE::StateTree::Compiler::Private::__anon354e2e580102()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает FCompilerManager::FlushCompilationQueue()
```

<a id="sym-749573"></a>

## UE::StateTree::Compiler::Private::ENUM_CLASS_FLAGS

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 93 · prototype

```
UE::StateTree::Compiler::Private::ENUM_CLASS_FLAGS(FStateTreeDependencies::EDependencyType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-749574"></a>

## UE::StateTree::Compiler::Private::IsStructCoreOrStateTreeInternal

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 95 · function

```
bool UE::StateTree::Compiler::Private::IsStructCoreOrStateTreeInternal(TNotNull<const UStruct * > InStruct)
```

AST · строки 95–104

```
97 Объявляет — const TNotNull<const UPackage*> StateTreeModulePackage = UStateTree::StaticClass()->GetOutermost();
98 Объявляет — const TNotNull<const UPackage*> StateTreeEditorModulePackage = UStateTreeEditorData::StaticClass()->GetOutermost();
99 Объявляет — const TNotNull<const UPackage*> CoreUObjectModulePackage = UObject::StaticClass()->GetOutermost();
101 Возвращает InStruct->IsInPackage(StateTreeModulePackage) || InStruct->IsInPackage(StateTreeEditorModulePackage) || InStruct->IsInPackage(CoreUObjectModulePackage)
```

<a id="sym-749575"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingPropertiesBase::FArchiveReferencingPropertiesBase

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 109 · function

```
UE::StateTree::Compiler::Private::FArchiveReferencingPropertiesBase::FArchiveReferencingPropertiesBase()
```

AST · строки 109–118

```
111 Записывает в ArIsObjectReferenceCollector значение true
112 Записывает в ArIgnoreOuterRef значение true
113 Записывает в ArIgnoreArchetypeRef значение true
114 Записывает в ArIgnoreClassGeneratedByRef значение true
115 Записывает в ArIgnoreClassRef значение true
117 Вызывает SetShouldSkipCompilingAssets(false)
```

<a id="sym-749576"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingPropertiesBase::IsSupportedObject

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 120 · function

```
bool UE::StateTree::Compiler::Private::FArchiveReferencingPropertiesBase::IsSupportedObject(TNotNull<const UStruct * > Struct)
```

AST · строки 120–124

```
123 Возвращает !IsStructCoreOrStateTreeInternal(Struct)
```

<a id="sym-749577"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingProperties::FArchiveReferencingProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 131 · function

```
UE::StateTree::Compiler::Private::FArchiveReferencingProperties::FArchiveReferencingProperties(TNotNull<const UObject * > InReferencingObject)
```

AST · строки 131–133

```
132 Инициализирует — : ReferencingObjectPackage(InReferencingObject->GetPackage())
133 Пустое тело функции.
```

<a id="sym-749578"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingProperties::operator <<

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 135 · function

```
FArchive & UE::StateTree::Compiler::Private::FArchiveReferencingProperties::operator <<(UObject * & InSerializedObject)
```

Границы Ctags · строки 135–168

```
137 Если (InSerializedObject)
139   Если (const UStruct* AsStruct = Cast<const UStruct>(InSerializedObject))
141     Если (IsSupportedObject(AsStruct))
143       Вызывает Dependencies.Add(AsStruct)
146   Иначе
148     Если (IsSupportedObject(InSerializedObject->GetClass()))
150       Вызывает Dependencies.Add(InSerializedObject->GetClass())
155   Если (InSerializedObject->IsInPackage(ReferencingObjectPackage))
157     Объявляет — bool bAlreadyExists;
158     Вызывает SerializedObjects.Add(InSerializedObject, &bAlreadyExists)
160     Если (!bAlreadyExists)
162       Вызывает InSerializedObject->Serialize(*this)
167 Возвращает *this
```

<a id="sym-749579"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingStateTree::FArchiveReferencingStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 183 · function

```
UE::StateTree::Compiler::Private::FArchiveReferencingStateTree::FArchiveReferencingStateTree(TNotNull<const UStateTree * > InReferencingObject)
```

AST · строки 183–186

```
184 Инициализирует — : ReferencingObjectPackage(InReferencingObject->GetPackage())
185 Пустое тело функции.
```

<a id="sym-749580"></a>

## UE::StateTree::Compiler::Private::FArchiveReferencingStateTree::operator <<

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 188 · function

```
FArchive & UE::StateTree::Compiler::Private::FArchiveReferencingStateTree::operator <<(UObject * & InSerializedObject)
```

Границы Ctags · строки 188–210

```
190 Если (UStateTree* StateTree = Cast<UStateTree>(InSerializedObject))
192   Вызывает Dependencies.Add(StateTree)
194 Иначе
194   Если (InSerializedObject)
197     Если (InSerializedObject->IsInPackage(ReferencingObjectPackage))
199       Объявляет — bool bAlreadyExists;
200       Вызывает SerializedObjects.Add(InSerializedObject, &bAlreadyExists)
202       Если (!bAlreadyExists)
204         Вызывает InSerializedObject->Serialize(*this)
209 Возвращает *this
```

<a id="sym-749581"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 224 · prototype

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl()
```

[Разбор связанной реализации](symbols-0750.md#sym-749610)

<a id="sym-749582"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::~FCompilerManagerImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 225 · prototype

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::~FCompilerManagerImpl()
```

[Разбор связанной реализации](symbols-0750.md#sym-749611)

<a id="sym-749583"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 226 · prototype

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl(const FCompilerManagerImpl &)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749584"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::operator =

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 227 · prototype

```
FCompilerManagerImpl & UE::StateTree::Compiler::Private::FCompilerManagerImpl::operator =(const FCompilerManagerImpl &)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-749585"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 229 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::MarkAsModified(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749632)

<a id="sym-749586"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::QueueForCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 230 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::QueueForCompilation(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749616)

<a id="sym-749587"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FlushCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 231 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::FlushCompilationQueue()
```

[Разбор связанной реализации](symbols-0750.md#sym-749617)

<a id="sym-749588"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompilePublicSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 233 · prototype

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompilePublicSynchronously(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749612)

<a id="sym-749589"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileInternalSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 234 · prototype

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileInternalSynchronously(TNotNull<UStateTree * > InStateTree,FStateTreeCompilerLog & InOutLog)
```

[Разбор связанной реализации](symbols-0750.md#sym-749613)

<a id="sym-749590"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileIfNeededSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 235 · prototype

```
TOptional<bool> UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileIfNeededSynchronously(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749614)

<a id="sym-749591"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CacheEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 237 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::CacheEditorBindingExternalDependencies(TNotNull<UStateTreeEditorData * > InEditorData)
```

[Разбор связанной реализации](symbols-0750.md#sym-749615)

<a id="sym-749592"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::AddToQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 240 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::AddToQueue_AnyThread(TNotNull<UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749619)

<a id="sym-749593"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 248 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded(TSet<const UStruct * > & InChangedStructs)
```

[Разбор связанной реализации](symbols-0750.md#sym-749627)

Комментарий исходника

```
Fix up editor bindings when external Blueprint or UserDefinedStruct that an EditorData is dependent on got changed and reinstanced
For editor bindings fixup, we don't need to recompile. Editor bindings are in sync with compiled bindings(otherwise the compilation would have already been dirty). 
When a UDS changes or an UObject reinstanced, we perform fix up on editor bindings, and relink the compiled data, during which it will also fix up the compiled bindings. So compiled bindings are still in sync with editor bindings.
@param InChangedStructs changed User Defined Structs or reinstanced UObjects
```

<a id="sym-749594"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 250 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749638)

<a id="sym-749595"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherStateTreeDependencies_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 251 · prototype

```
TSet<UStateTree * > UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherStateTreeDependencies_AnyThread(TNotNull<UStateTree * > StateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749643)

<a id="sym-749596"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 252 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies(TNotNull<UStateTree * > StateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749644)

<a id="sym-749597"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 254 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread()
```

[Разбор связанной реализации](symbols-0750.md#sym-749620)

<a id="sym-749598"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::BatchCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 255 · prototype

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::BatchCompilationQueue()
```

[Разбор связанной реализации](symbols-0750.md#sym-749622)

<a id="sym-749599"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 256 · prototype

```
int32 UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueue_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

[Разбор связанной реализации](symbols-0750.md#sym-749623)

<a id="sym-749600"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueueImpl_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 257 · prototype

```
int32 UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueueImpl_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log,TSet<TNotNull<const UStateTree * >> & ProcessedAssets)
```

[Разбор связанной реализации](symbols-0750.md#sym-749624)

<a id="sym-749601"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 258 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

[Разбор связанной реализации](symbols-0750.md#sym-749625)

<a id="sym-749602"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::AllowQueuedCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 259 · prototype

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::AllowQueuedCompilation(TNotNull<UStateTree * > StateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749618)

<a id="sym-749603"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleStateTreeCooking

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 261 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleStateTreeCooking(TNotNull<UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749631)

<a id="sym-749604"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleObjectsReinstanced

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 263 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleObjectsReinstanced(const FReplacementObjectMap & ObjectMap)
```

[Разбор связанной реализации](symbols-0750.md#sym-749635)

<a id="sym-749605"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandlePreBeginPIE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 264 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandlePreBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0750.md#sym-749633)

<a id="sym-749606"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleEndPIE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 265 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0750.md#sym-749634)

<a id="sym-749607"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleUserDefinedStructReinstanced

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 266 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleUserDefinedStructReinstanced(const UUserDefinedStruct & UserDefinedStruct)
```

[Разбор связанной реализации](symbols-0750.md#sym-749636)

<a id="sym-749608"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::PurgeEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 268 · prototype

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::PurgeEditorBindingExternalDependencies()
```

[Разбор связанной реализации](symbols-0750.md#sym-749637)

<a id="sym-749609"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FEditorBindingDependencies::IsExternalDependency

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 283 · function

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::FEditorBindingDependencies::IsExternalDependency(TNotNull<const UStruct * > InStruct)
```

AST · строки 283–286

```
285 Возвращает IsStructCoreOrStateTreeInternal(InStruct) == false
```

<a id="sym-749610"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 307 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::FCompilerManagerImpl()
```

AST · строки 307–320

```
309 Вызывает UE::StateTree::Delegates::Private::OnPreCookStateTreeAsset.BindRaw(this, &FCompilerManagerImpl::HandleStateTreeCooking)
310 Записывает в ObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddRaw(this, &FCompilerManagerImpl::HandleObjectsReinstanced)
311 Записывает в UserDefinedStructReinstancedHandle значение UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.AddRaw(this, &FCompilerManagerImpl::HandleUserDefinedStructReinstanced)
312 Записывает в PreBeginPIEHandle значение FEditorDelegates::PreBeginPIE.AddRaw(this, &FCompilerManagerImpl::HandlePreBeginPIE)
313 Записывает в EndPIEHandle значение FEditorDelegates::EndPIE.AddRaw(this, &FCompilerManagerImpl::HandleEndPIE)
316 Если (IsRunningGame())
318   Записывает в bCanQueueCompilation значение !Private::bEnableForceCompileSynchronouslyInPIESession
```

<a id="sym-749611"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::~FCompilerManagerImpl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 322 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::~FCompilerManagerImpl()
```

AST · строки 322–329

```
324 Вызывает FEditorDelegates::EndPIE.Remove(EndPIEHandle)
325 Вызывает FEditorDelegates::PreBeginPIE.Remove(PreBeginPIEHandle)
326 Вызывает UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.Remove(UserDefinedStructReinstancedHandle)
327 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(ObjectsReinstancedHandle)
328 Вызывает UE::StateTree::Delegates::Private::OnPreCookStateTreeAsset.Unbind()
```

<a id="sym-749612"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompilePublicSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 331 · function

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompilePublicSynchronously(TNotNull<UStateTree * > StateTree)
```

AST · строки 331–342

```
333 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
335 Вызывает UStateTreeEditingSubsystem::ValidateStateTree(StateTree)
337 Записывает в StateTree->CompileStatus значение UStateTree::ECompileStatus::Public
339 Объявляет — FStateTreeCompilerLog Log;
340 Объявляет — FStateTreeCompiler Compiler(Log);
341 Возвращает Compiler.CompilePublic(StateTree)
```

<a id="sym-749613"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileInternalSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 344 · function

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileInternalSynchronously(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

AST · строки 344–361

```
346 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
348 Вызывает UStateTreeEditingSubsystem::ValidateStateTree(StateTree)
351 Объявляет — UE::TScopeLock _(QueueLock);
352 Объявляет — const int32 DirtyAssetsIndex = DirtyAssets_AnyThread.IndexOfByKey(TObjectKey<UStateTree>(StateTree));
353 Если (DirtyAssetsIndex != INDEX_NONE)
355   Вызывает DirtyAssets_AnyThread.RemoveAtSwap(DirtyAssetsIndex)
357 Вызывает CompileWithQueue_AnyThread(StateTree, Log)
360 Возвращает StateTree->CompileStatus == UStateTree::ECompileStatus::Executable
```

<a id="sym-749614"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileIfNeededSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 363 · function

```
TOptional<bool> UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileIfNeededSynchronously(TNotNull<UStateTree * > StateTree)
```

AST · строки 363–377

```
365 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
368 Объявляет — const bool bIsDirty = StateTree->bCompilationPending || UStateTreeEditingSubsystem::NeedsRecompile(StateTree);
370 Если (bIsDirty)
372   Объявляет — FStateTreeCompilerLog Log;
373   Объявляет — const bool bResult = CompileInternalSynchronously(StateTree, Log);
374   Возвращает TOptional<bool>(bResult)
376 Возвращает {}
```

<a id="sym-749615"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CacheEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 379 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::CacheEditorBindingExternalDependencies(TNotNull<UStateTreeEditorData * > InEditorData)
```

AST · строки 379–418

```
382 Вызывает check(IsInGameThread())
384 Вызывает PurgeEditorBindingExternalDependencies()
386 Объявляет — const UStateTree* StateTree = InEditorData->GetTypedOuter<UStateTree>();
387 Вызывает check(StateTree)
389 Объявляет — TSet<TObjectKey<const UStruct>>& CurrentExternalDependencies = EditorBindingExternalDependencies.TreeToDependencyMap.FindOrAdd(StateTree);
392 Перебор — for (TObjectKey<const UStruct> DependentStruct : CurrentExternalDependencies)
394   Объявляет — TSet<TObjectKey<const UStateTree>>* Trees = EditorBindingExternalDependencies.DependencyToTreeMap.Find(DependentStruct);
395   Вызывает check(Trees)
397   Объявляет — const int32 RemovedCnt = Trees->Remove(StateTree);
398   Вызывает check(RemovedCnt == 1)
399   Если (Trees->IsEmpty())
401     Вызывает EditorBindingExternalDependencies.DependencyToTreeMap.Remove(DependentStruct)
405 Вызывает CurrentExternalDependencies.Reset()
407 Объявляет — const FStateTreeEditorPropertyBindings* EditorBindings = InEditorData->GetPropertyEditorBindings();
408 Вызывает check(EditorBindings)
410 Объявляет — const TArray<TNotNull<const UStruct*>> NewExternalDependencies = EditorBindings->GatherDependenciesByPredicate(FEditorBindingDependencies::IsExternalDependency);
411 Вызывает Algo::Copy(NewExternalDependencies, CurrentExternalDependencies, Algo::NoRef)
413 Перебор — for (TObjectKey<const UStruct> DependentStruct : CurrentExternalDependencies)
415   Объявляет — TSet<TObjectKey<const UStateTree>>& Trees = EditorBindingExternalDependencies.DependencyToTreeMap.FindOrAdd(DependentStruct);
416   Вызывает Trees.Emplace(StateTree)
```

<a id="sym-749616"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::QueueForCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 420 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::QueueForCompilation(TNotNull<UStateTree * > StateTree)
```

AST · строки 420–443

```
422 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
426 Если (bCanQueueCompilation && AllowQueuedCompilation(StateTree))
428   Объявляет — const bool bCompiled = CompilePublicSynchronously(StateTree);
429   Если (bCompiled)
431     Вызывает check(StateTree->CompileStatus == UStateTree::ECompileStatus::Internal)
434     Объявляет — UE::TScopeLock _(QueueLock);
435     Вызывает AddToQueue_AnyThread(StateTree)
438 Иначе
440   Объявляет — FStateTreeCompilerLog Log;
441   Вызывает CompileInternalSynchronously(StateTree, Log)
```

<a id="sym-749617"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::FlushCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 445 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::FlushCompilationQueue()
```

AST · строки 445–463

```
447 Вызывает check(IsInGameThread())
449 Объявляет — UE::TScopeLock _(QueueLock);
450 Цикл с условием — while (!DirtyAssets_AnyThread.IsEmpty())
452   Объявляет — TObjectKey<UStateTree> StateTreeKey = DirtyAssets_AnyThread.Pop();
453   Объявляет — UStateTree* StateTree = StateTreeKey.ResolveObjectPtr();
454   Если (StateTree == nullptr)
456     Переходит к следующей итерации — continue;
459   Объявляет — FStateTreeCompilerLog Log;
460   Вызывает CompileWithQueue_AnyThread(StateTree, Log)
462 Записывает в bPushedBatchOnGameThread_AnyThread значение !DirtyAssets_AnyThread.IsEmpty()
```

<a id="sym-749618"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::AllowQueuedCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 465 · function

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::AllowQueuedCompilation(TNotNull<UStateTree * > StateTree) const
```

AST · строки 465–475

```
467 Если (UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
469   Если (ensure(EditorData->Schema))
471     Возвращает EditorData->Schema->AllowQueuedCompilation()
474 Возвращает true
```

<a id="sym-749619"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::AddToQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 477 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::AddToQueue_AnyThread(TNotNull<UStateTree * > StateTree)
```

AST · строки 477–485

```
479 Объявляет — TObjectKey<UStateTree> StateTreeKey = StateTree;
480 Вызывает DirtyAssets_AnyThread.AddUnique(StateTreeKey)
482 Записывает в StateTree->bCompilationPending значение true
484 Вызывает SendToBatchCompilationQueue_AnyThread()
```

<a id="sym-749620"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 487 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread()
```

AST · строки 487–504

```
489 Если (!bPushedBatchOnGameThread_AnyThread && NumberOfQueuedCompilationPerBatch > 0)
491   Записывает в bPushedBatchOnGameThread_AnyThread значение true
492   Вызывает FTSTicker::GetCoreTicker().AddTicker(UE_SOURCE_LOCATION, UE_SMALL_NUMBER, [](float) { if (CompilerManagerImpl.IsValid()) { const bool bContinue = CompilerManagerImpl->BatchCompilationQueue(); return bContinue; } return false; } )
```

<a id="sym-749621"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread::__anon354e2e580202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 494 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::SendToBatchCompilationQueue_AnyThread::__anon354e2e580202(float)
```

Лямбда AST · строки 494–501

```
493 Захват лямбды — []
495 Если (CompilerManagerImpl.IsValid())
497   Объявляет — const bool bContinue = CompilerManagerImpl->BatchCompilationQueue();
498   Возвращает bContinue
500 Возвращает false
```

<a id="sym-749622"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::BatchCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 506 · function

```
bool UE::StateTree::Compiler::Private::FCompilerManagerImpl::BatchCompilationQueue()
```

AST · строки 506–536

```
509 Если (bCompileWithQueueInProgress_AnyThread)
511   Объявляет — constexpr bool bContinue = true;
512   Возвращает bContinue
515 Объявляет — UE::TScopeLock _(QueueLock);
517 Цикл с условием — while (!DirtyAssets_AnyThread.IsEmpty())
519   Объявляет — TObjectKey<UStateTree> StateTreeKey = DirtyAssets_AnyThread.Pop();
520   Объявляет — UStateTree* StateTree = StateTreeKey.ResolveObjectPtr();
521   Если (StateTree == nullptr)
523     Переходит к следующей итерации — continue;
526   Объявляет — FStateTreeCompilerLog Log;
527   Объявляет — const int32 CompileCounter = CompileWithQueue_AnyThread(StateTree, Log);
528   Если (CompileCounter >= NumberOfQueuedCompilationPerBatch)
530     Выходит из ближайшего цикла или switch — break;
533 Объявляет — const bool bContinue = !DirtyAssets_AnyThread.IsEmpty();
534 Записывает в bPushedBatchOnGameThread_AnyThread значение bContinue
535 Возвращает bContinue
```

<a id="sym-749623"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueue_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 538 · function

```
int32 UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueue_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

AST · строки 538–549

```
540 Записывает в bCompileWithQueueInProgress_AnyThread значение true
542 Объявляет — TSet<TNotNull<const UStateTree*>> ProcessedAssets;
543 Вызывает ProcessedAssets.Add(StateTree)
544 Объявляет — int32 CompiledStateTreeCount = CompileWithQueueImpl_AnyThread(StateTree, Log, ProcessedAssets);
546 Записывает в bCompileWithQueueInProgress_AnyThread значение false
548 Возвращает CompiledStateTreeCount
```

<a id="sym-749624"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueueImpl_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 551 · function

```
int32 UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileWithQueueImpl_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log,TSet<TNotNull<const UStateTree * >> & ProcessedAssets)
```

AST · строки 551–594

```
558 Объявляет — int32 CompiledStateTreeCount = 0;
559 Если (DirtyAssets_AnyThread.Num() == 0)
561   Вызывает CompileStateTree_AnyThread(StateTree, Log)
562   Операция — ++CompiledStateTreeCount
564 Иначе
566   Объявляет — const TSet<UStateTree*> Dependencies = GatherStateTreeDependencies_AnyThread(StateTree);
567   Перебор — for (UStateTree* Dependency : Dependencies)
569     Если (Dependency->IsEditorDataDirty())
571       Если (ProcessedAssets.Contains(Dependency))
573         Вызывает UE_LOGF(LogStateTree, Warning, "Circular dependency detected while processing %ls and %ls.", *StateTree->GetFullName(), *Dependency->GetFullName())
575       Иначе
577         Объявляет — const int32 DirtyAssetsIndex = DirtyAssets_AnyThread.IndexOfByKey(TObjectKey<UStateTree>(Dependency));
578         Если (DirtyAssetsIndex != INDEX_NONE)
580           Вызывает DirtyAssets_AnyThread.RemoveAtSwap(DirtyAssetsIndex, EAllowShrinking::No)
582           Объявляет — FStateTreeCompilerLog NewLog;
583           Вызывает ProcessedAssets.Add(Dependency)
584           Обновляет CompiledStateTreeCount операцией += с CompileWithQueueImpl_AnyThread(Dependency, NewLog, ProcessedAssets)
590   Вызывает CompileStateTree_AnyThread(StateTree, Log)
591   Операция — ++CompiledStateTreeCount
593 Возвращает CompiledStateTreeCount
```

<a id="sym-749625"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 596 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

AST · строки 596–639

```
598 Объявляет — FStateTreeCompiler Compiler(Log);
599 Объявляет — const bool bCompilationResult = Compiler.Compile(StateTree);
601 Объявляет — const uint32 NewHash = UStateTreeEditingSubsystem::CalculateStateTreeHash(StateTree);
602 Вызывает checkf(StateTree->LastCompiledEditorDataHash == 0, TEXT("The compilation has to reset the statetree data. Including the hash value."))
604 Записывает в StateTree->bCompilationPending значение false
606 Если (bCompilationResult)
608   Записывает в StateTree->LastCompiledEditorDataHash значение NewHash
609   Вызывает UE_LOGF(LogStateTreeEditor, Log, "Compile StateTree '%ls' succeeded.", *StateTree->GetFullName())
611 Иначе
613   Вызывает UE_LOGF(LogStateTreeEditor, Error, "Failed to compile '%ls', errors follow.", *StateTree->GetFullName())
614   Вызывает Log.DumpToLog(StateTree, LogStateTreeEditor)
617 Вызывает DirtyStateTrees_AnyThread.Remove(TObjectKey<UStateTree>(StateTree))
618 Если (IsInGameThread())
620   Вызывает UE::StateTree::Delegates::OnPostCompile.Broadcast(*StateTree)
622 Иначе
624   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakStateTree = TWeakObjectPtr<UStateTree>(StateTree)]() { if (UStateTree* StateTree = WeakStateTree.Get()) { UE::StateTree::Delegates::OnPostCompile.Broadcast(*StateTree); } })
633 Вызывает GatherDependencies(StateTree)
635 Если (CVarLogStateTreeDependencies->GetBool())
637   Вызывает LogDependencies(StateTree)
```

<a id="sym-749626"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread::__anon354e2e580302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 625 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::CompileStateTree_AnyThread::__anon354e2e580302()
```

Лямбда AST · строки 625–630

```
624 Захват лямбды — [WeakStateTree = TWeakObjectPtr<UStateTree>(StateTree)]
626 Если (UStateTree* StateTree = WeakStateTree.Get())
628   Вызывает UE::StateTree::Delegates::OnPostCompile.Broadcast(*StateTree)
```

<a id="sym-749627"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 641 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded(TSet<const UStruct * > & InChangedStructs)
```

AST · строки 641–710

```
643 Перебор — for (const UStruct* ChangedStruct : InChangedStructs)
645   Если (const TSet<TObjectKey<const UStateTree>>* Trees = EditorBindingExternalDependencies.DependencyToTreeMap.Find(ChangedStruct))
647     Перебор — for (TObjectKey<const UStateTree> Tree : *Trees)
649       Если (const UStateTree* TreePtr = Tree.ResolveObjectPtr())
651         Объявляет — UStateTreeEditorData* EditorDataPtr = Cast<UStateTreeEditorData>(TreePtr->EditorData);
652         Вызывает check(EditorDataPtr)
654         Объявляет — FStateTreeEditorPropertyBindings* EditorBindings = EditorDataPtr->GetPropertyEditorBindings();
655         Вызывает check(EditorBindings)
657         Объявляет — TMap<FGuid, const FStateTreeDataView> AllValues;
658         Вызывает EditorDataPtr->GetAllStructValues(AllValues)
660         Объявляет — bool bAnyBindingChanged = false;
662         Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
663         Объявляет — auto UpdateBindingPathIfNeeded = [&AllValues, &bAnyBindingChanged, &Indirections, ChangedStruct](FPropertyBindingPath& InBindingPath) { if (const FStateTreeDataView* StructValue = AllValues.Find(InBindingPath.GetStructID())) { constexpr FString* Error = nullptr; constexpr bool bHandleRedirects = true; // Will reset the last Indirections if (InBindingPath.ResolveIndirectionsWithValue(*StructValue, Indirections, Error, bHandleRedirects)) { if (FPropertyBindingPath::IndirectionsContainAnyStruct({ ChangedStruct }, Indirections)) { const FPropertyBindingPath BindingPathBeforeUpdate = InBindingPath; InBindingPath.UpdateSegmentsFromIndirections(Indirections); bAnyBindingChanged |= (InBindingPath != BindingPathBeforeUpdate); } } } };
684         Вызывает EditorBindings->ForEachMutableBinding([&UpdateBindingPathIfNeeded](FPropertyBindingBinding& Binding) { UpdateBindingPathIfNeeded(Binding.GetMutableSourcePath()); })
689         Объявляет — const UPackage* Package = EditorDataPtr->GetPackage();
690         Вызывает check(Package)
696         Если (!Package->IsDirty() && bAnyBindingChanged)
698           Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakEditorData = TWeakObjectPtr<UStateTreeEditorData>(EditorDataPtr)]() { if (UStateTreeEditorData* EditorDataPtr = WeakEditorData.Get()) { EditorDataPtr->MarkPackageDirty(); } })
```

<a id="sym-749628"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 664 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580402(FPropertyBindingPath& InBindingPath)
```

Лямбда AST · строки 664–682

```
663 Захват лямбды — [&AllValues, &bAnyBindingChanged, &Indirections, ChangedStruct]
665 Если (const FStateTreeDataView* StructValue = AllValues.Find(InBindingPath.GetStructID()))
667   Объявляет — constexpr FString* Error = nullptr;
668   Объявляет — constexpr bool bHandleRedirects = true;
671   Если (InBindingPath.ResolveIndirectionsWithValue(*StructValue, Indirections, Error, bHandleRedirects))
673     Если (FPropertyBindingPath::IndirectionsContainAnyStruct({ ChangedStruct }, Indirections))
675       Объявляет — const FPropertyBindingPath BindingPathBeforeUpdate = InBindingPath;
676       Вызывает InBindingPath.UpdateSegmentsFromIndirections(Indirections)
678       Обновляет bAnyBindingChanged операцией |= с (InBindingPath != BindingPathBeforeUpdate)
```

<a id="sym-749629"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 685 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580502(FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [&UpdateBindingPathIfNeeded]
686 Вызывает UpdateBindingPathIfNeeded(Binding.GetMutableSourcePath())
```

<a id="sym-749630"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 699 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::UpdateEditorBindingsIfNeeded::__anon354e2e580602()
```

Лямбда AST · строки 699–704

```
698 Захват лямбды — [WeakEditorData = TWeakObjectPtr<UStateTreeEditorData>(EditorDataPtr)]
700 Если (UStateTreeEditorData* EditorDataPtr = WeakEditorData.Get())
702   Вызывает EditorDataPtr->MarkPackageDirty()
```

<a id="sym-749631"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleStateTreeCooking

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 712 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleStateTreeCooking(TNotNull<UStateTree * > StateTree)
```

AST · строки 712–752

```
714 Если (StateTree->IsEditorDataDirty())
716   Выбор ветви — switch (StateTree->CompileStatus)
718     Ветка UStateTree::ECompileStatus::Public
719     Ветка UStateTree::ECompileStatus::Internal
720     Ветка UStateTree::ECompileStatus::Executable
722       Объявляет — FStateTreeCompilerLog Log;
723       Вызывает CompileInternalSynchronously(StateTree, Log)
724       Выходит из ближайшего цикла или switch — break;
726     Ветка UStateTree::ECompileStatus::Link
727       Записывает в std::ignore значение StateTree->Link()
728       Выходит из ближайшего цикла или switch — break;
731 Иначе
736   Если (StateTree->CompileStatus == UStateTree::ECompileStatus::Link)
739     Записывает в std::ignore значение StateTree->Link()
741   Иначе
741     Если (StateTree->CompileStatus != UStateTree::ECompileStatus::Executable)
743       Объявляет — FStateTreeCompilerLog Log;
744       Вызывает CompileInternalSynchronously(StateTree, Log)
748 Если (StateTree->CompileStatus != UStateTree::ECompileStatus::Executable)
750   Вызывает UE_LOGF(LogStateTree, Error, "StateTree asset '%ls' failed compilation.", *StateTree->GetPathName())
```

<a id="sym-749632"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 754 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::MarkAsModified(TNotNull<UStateTree * > InStateTree)
```

AST · строки 754–760

```
756 Вызывает check(IsInGameThread())
758 Объявляет — UE::TScopeLock _(QueueLock);
759 Вызывает DirtyStateTrees_AnyThread.Add(TObjectKey<UStateTree>(InStateTree))
```

<a id="sym-749633"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandlePreBeginPIE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 762 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandlePreBeginPIE(const bool bIsSimulating)
```

AST · строки 762–807

```
764 Вызывает check(IsInGameThread())
766 Если (Private::bEnableCompileAllIfChangedOnBeginPIE)
768   Объявляет — TArray<TNotNull<UStateTree*>> DirtyStateTrees;
770   Объявляет — UE::TScopeLock _(QueueLock);
771   Если (Private::bEnableCompileAllIfChangedOnBeginPIE_UseCachedList)
773     Вызывает DirtyStateTrees.Reserve(DirtyStateTrees_AnyThread.Num())
774     Перебор — for (const TObjectKey<UStateTree>& StateTreeKey : DirtyStateTrees_AnyThread)
776       Если (UStateTree* StateTree = StateTreeKey.ResolveObjectPtr())
778         Вызывает check(!StateTree->HasAnyFlags(RF_ClassDefaultObject))
779         Вызывает DirtyStateTrees.Add(StateTree)
783   Вызывает DirtyStateTrees_AnyThread.Reset()
786   Если (!Private::bEnableCompileAllIfChangedOnBeginPIE_UseCachedList)
788     Цикл — for (TObjectIterator<UStateTree> It; It; ++It)
790       Вызывает check(!It->HasAnyFlags(RF_ClassDefaultObject))
791       Если (It->IsEditorDataDirty())
793         Вызывает DirtyStateTrees.Add(*It)
799   Перебор — for (TNotNull<UStateTree*> StateTree : DirtyStateTrees)
801     Вызывает QueueForCompilation(StateTree)
805 Записывает в bCanQueueCompilation значение !Private::bEnableForceCompileSynchronouslyInPIESession
806 Вызывает FlushCompilationQueue()
```

<a id="sym-749634"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleEndPIE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 809 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleEndPIE(const bool bIsSimulating)
```

Выполняет присваивание bCanQueueCompilation из Private::bEnableForceCompileSynchronouslyInPIESession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в bCanQueueCompilation значение Private::bEnableForceCompileSynchronouslyInPIESession
```

<a id="sym-749635"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleObjectsReinstanced

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 814 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleObjectsReinstanced(const FReplacementObjectMap & ObjectMap)
```

AST · строки 814–969

```
845 Если (ObjectMap.IsEmpty())
847   Завершает вызов без значения
850 Объявляет — TArray<const UObject*, TInlineAllocator<8>> ObjectsToBeReplaced;
851 Вызывает ObjectsToBeReplaced.Reserve(ObjectMap.Num())
852 Цикл — for (TMap<UObject*, UObject*>::TConstIterator It(ObjectMap); It; ++It)
854   Если (const UObject* ObjectToBeReplaced = It->Value)
856     Вызывает ObjectsToBeReplaced.Add(ObjectToBeReplaced)
860 Объявляет — TSet<const UStruct*> StructsToBeReplaced;
861 Вызывает StructsToBeReplaced.Reserve(ObjectsToBeReplaced.Num())
862 Перебор — for (const UObject* ObjectToBeReplaced : ObjectsToBeReplaced)
865   Если (const UStruct* StructToBeReplaced = Cast<const UStruct>(ObjectToBeReplaced))
867     Вызывает StructsToBeReplaced.Add(StructToBeReplaced)
869   Иначе
871     Вызывает StructsToBeReplaced.Add(ObjectToBeReplaced->GetClass())
875 Вызывает UpdateEditorBindingsIfNeeded(StructsToBeReplaced)
877 Если (bUseDependenciesToTriggerCompilation)
879   Объявляет — TArray<TNotNull<UStateTree*>, TInlineAllocator<8>> StateTreeToLink;
880   Объявляет — TArray<FObjectKey, TInlineAllocator<8>> StructsToBeReplacedAsKey;
881   Вызывает StructsToBeReplacedAsKey.Reserve(StructsToBeReplaced.Num())
883   Перебор — for (const UStruct* StructToBeReplaced : StructsToBeReplaced)
885     Объявляет — const FObjectKey StructToReplacedKey = StructToBeReplaced;
886     Вызывает StructsToBeReplacedAsKey.Add(StructToReplacedKey)
888     Объявляет — TArray<TObjectKey<UStateTree>>* Dependencies = DependenciesToStateTree.Find(StructToReplacedKey);
889     Если (Dependencies)
891       Перебор — for (const TObjectKey<UStateTree>& StateTreeKey : *Dependencies)
893         Если (UStateTree* StateTree = StateTreeKey.ResolveObjectPtr())
895           Вызывает StateTreeToLink.AddUnique(StateTree)
901   Перебор — for (UStateTree* StateTree : StateTreeToLink)
903     Если (!StateTree->Link())
905       Вызывает UE_LOGF(LogStateTree, Error, "%ls failed to link after Object reinstantiation. Take a look at the asset for any errors. Asset will not be usable at runtime.", *StateTree->GetPathName())
909 Иначе
911   Цикл — for (TObjectIterator<UStateTree> It; It; ++It)
913     Объявляет — UStateTree* StateTree = *It;
914     Вызывает check(!StateTree->HasAnyFlags(RF_ClassDefaultObject))
917     Если (StateTree->CompileStatus != UStateTree::ECompileStatus::Executable && StateTree->CompileStatus != UStateTree::ECompileStatus::Link)
920       Переходит к следующей итерации — continue;
923     Объявляет — bool bShouldRelink = false;
926     Если (StateTree->OutOfDateStructs.Num() > 0)
928       Перебор — for (const FObjectKey& OutOfDateObjectKey : StateTree->OutOfDateStructs)
930         Если (const UObject* OutOfDateObject = OutOfDateObjectKey.ResolveObjectPtr())
932           Если (ObjectMap.Contains(OutOfDateObject))
934             Записывает в bShouldRelink значение true
935             Выходит из ближайшего цикла или switch — break;
943     Если (!bShouldRelink)
945       Перебор — for (const UObject* ObjectToBeReplaced : ObjectsToBeReplaced)
947         Если (ObjectToBeReplaced->IsInOuter(StateTree))
949           Записывает в bShouldRelink значение true
950           Выходит из ближайшего цикла или switch — break;
955     Если (!bShouldRelink)
957       Обновляет bShouldRelink операцией |= с StateTree->PropertyBindings.ContainsAnyStruct(StructsToBeReplaced)
960     Если (bShouldRelink)
962       Если (!StateTree->Link())
964         Вызывает UE_LOGF(LogStateTree, Error, "%ls failed to link after Object reinstantiation. Take a look at the asset for any errors. Asset will not be usable at runtime.", *StateTree->GetPathName())
```

<a id="sym-749636"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleUserDefinedStructReinstanced

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 971 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::HandleUserDefinedStructReinstanced(const UUserDefinedStruct & UserDefinedStruct)
```

AST · строки 971–1018

```
975 Объявляет — TSet<const UStruct*> Structs;
976 Вызывает Structs.Add(&UserDefinedStruct)
978 Вызывает UpdateEditorBindingsIfNeeded(Structs)
980 Если (bUseDependenciesToTriggerCompilation)
982   Объявляет — TSet<TNotNull<UStateTree*>> StateTreeToLink;
983   Объявляет — const FObjectKey StructToReplacedKey = &UserDefinedStruct;
984   Объявляет — TArray<TObjectKey<UStateTree>>* Dependencies = DependenciesToStateTree.Find(StructToReplacedKey);
985   Если (Dependencies)
987     Перебор — for (const TObjectKey<UStateTree>& StateTreeKey : *Dependencies)
989       Если (UStateTree* StateTree = StateTreeKey.ResolveObjectPtr())
991         Вызывает StateTreeToLink.Add(StateTree)
996   Перебор — for (UStateTree* StateTree : StateTreeToLink)
998     Если (!StateTree->Link())
1000       Вызывает UE_LOGF(LogStateTree, Error, "%ls failed to link after Object reinstantiation. Take a look at the asset for any errors. Asset will not be usable at runtime.", *StateTree->GetPathName())
1004 Иначе
1006   Цикл — for (TObjectIterator<UStateTree> It; It; ++It)
1008     Объявляет — UStateTree* StateTree = *It;
1009     Если (StateTree->PropertyBindings.ContainsAnyStruct(Structs))
1011       Если (!StateTree->Link())
1013         Вызывает UE_LOGF(LogStateTree, Error, "%ls failed to link after Struct reinstantiation. Take a look at the asset for any errors. Asset will not be usable at runtime.", *StateTree->GetPathName())
```

<a id="sym-749637"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::PurgeEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1020 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::PurgeEditorBindingExternalDependencies()
```

AST · строки 1020–1046

```
1022 Объявляет — auto PurgeImpl = []<typename MapType>(MapType& InMap) requires std::is_same_v<MapType, FEditorBindingDependencies::FDependencyToTreeMap> || std::is_same_v<MapType, FEditorBindingDependencies::FTreeToDependencyMap> { for (auto MapIt = InMap.CreateIterator(); MapIt; ++MapIt) { if (!MapIt->Key.ResolveObjectPtr()) { MapIt.RemoveCurrent(); } else { for (auto SetIt = MapIt->Value.CreateIterator(); SetIt; ++SetIt) { if (!SetIt->ResolveObjectPtr()) { SetIt.RemoveCurrent(); } } } } };
1044 Вызывает PurgeImpl(EditorBindingExternalDependencies.TreeToDependencyMap)
1045 Вызывает PurgeImpl(EditorBindingExternalDependencies.DependencyToTreeMap)
```

<a id="sym-749638"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1048 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies(TNotNull<UStateTree * > StateTree)
```

AST · строки 1048–1154

```
1051 Объявляет — const TObjectKey<UStateTree> StateTreeKey = StateTree;
1052 Объявляет — TSharedPtr<FStateTreeDependencies>& FoundDependencies = StateTreeToDependencies.FindOrAdd(StateTreeKey);
1055 Если (FoundDependencies)
1057   Перебор — for (FStateTreeDependencies::FItem& Item : FoundDependencies->Dependencies)
1059     Объявляет — TArray<TObjectKey<UStateTree>>* FoundKey = DependenciesToStateTree.Find(Item.Key);
1060     Если (FoundKey)
1062       Вызывает FoundKey->RemoveSingleSwap(StateTreeKey)
1065   Вызывает FoundDependencies->Dependencies.Reset()
1067 Иначе
1069   Записывает в FoundDependencies значение MakeShared<FStateTreeDependencies>()
1072 Объявляет — auto AddDependency = [this, StateTreeKey, FoundDependencies](TNotNull<const UStruct*> Object, FStateTreeDependencies::EDependencyType DependencyType) { const FObjectKey ObjectKey = Object; DependenciesToStateTree.FindOrAdd(ObjectKey).AddUnique(StateTreeKey); if (FStateTreeDependencies::FItem* FoundItem = FoundDependencies->Dependencies.FindByPredicate([ObjectKey](const FStateTreeDependencies::FItem& Other) { return Other.Key == ObjectKey; })) { FoundItem->Type |= DependencyType; } else { FoundDependencies->Dependencies.Add(FStateTreeDependencies::FItem{.Key = ObjectKey, .Type = DependencyType}); } };
1091 Если (UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData))
1095   Объявляет — FArchiveReferencingProperties DependencyArchive(StateTree);
1096   Вызывает EditorData->Serialize(DependencyArchive)
1097   Перебор — for (const UStruct* Dependency : DependencyArchive.Dependencies)
1099     Вызывает AddDependency(Dependency, FStateTreeDependencies::EDependencyType::DT_Internal)
1106   Объявляет — FArchiveReferencingProperties DependencyArchive(StateTree);
1107   Вызывает const_cast<FInstancedPropertyBag&>(EditorData->GetRootParametersPropertyBag()).Serialize(DependencyArchive)
1108   Перебор — for (const UStruct* Dependency : DependencyArchive.Dependencies)
1110     Вызывает AddDependency(Dependency, FStateTreeDependencies::EDependencyType::DT_Public)
1112   Если (EditorData->Schema)
1114     Вызывает AddDependency(EditorData->Schema->GetClass(), FStateTreeDependencies::EDependencyType::DT_Public)
1119   Объявляет — TMap<FGuid, const FPropertyBindingDataView> AllStructValues;
1120   Вызывает EditorData->GetAllStructValues(AllStructValues)
1121   Объявляет — auto AddBindingPathDependencies = [&AddDependency, &AllStructValues](const FPropertyBindingPath& PropertyPath) { const FPropertyBindingDataView* FoundStruct = AllStructValues.Find(PropertyPath.GetStructID()); if (FoundStruct) { FString Error; TArray<FPropertyBindingPathIndirection> Indirections; if (PropertyPath.ResolveIndirectionsWithValue(*FoundStruct, Indirections, &Error)) { for (const FPropertyBindingPathIndirection& Indirection : Indirections) { if (Indirection.GetInstanceStruct()) { AddDependency(Indirection.GetInstanceStruct(), FStateTreeDependencies::EDependencyType::DT_Link); } if (Indirection.GetContainerStruct()) { AddDependency(Indirection.GetContainerStruct(), FStateTreeDependencies::EDependencyType::DT_Link); } } } } };
1146   Вызывает EditorData->GetEditorPropertyBindings()->VisitBindings([&AddBindingPathDependencies](const FPropertyBindingBinding& Binding) { AddBindingPathDependencies(Binding.GetSourcePath()); AddBindingPathDependencies(Binding.GetTargetPath()); return FPropertyBindingBindingCollection::EVisitResult::Continue; })
```

<a id="sym-749639"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1073 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580702(TNotNull<const UStruct*> Object, FStateTreeDependencies::EDependencyType DependencyType)
```

Лямбда AST · строки 1073–1088

```
1072 Захват лямбды — [this, StateTreeKey, FoundDependencies]
1074 Объявляет — const FObjectKey ObjectKey = Object;
1075 Вызывает DependenciesToStateTree.FindOrAdd(ObjectKey).AddUnique(StateTreeKey)
1077 Если (FStateTreeDependencies::FItem* FoundItem = FoundDependencies->Dependencies.FindByPredicate([ObjectKey](const FStateTreeDependencies::FItem& Other) { return Other.Key == ObjectKey; }))
1082   Обновляет FoundItem->Type операцией |= с DependencyType
1084 Иначе
1086   Вызывает FoundDependencies->Dependencies.Add(FStateTreeDependencies::FItem{.Key = ObjectKey, .Type = DependencyType})
```

<a id="sym-749640"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580702::__anon354e2e580802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1078 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580702::__anon354e2e580802(const FStateTreeDependencies::FItem& Other)
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — [ObjectKey]
1079 Возвращает Other.Key == ObjectKey
```

<a id="sym-749641"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1122 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580902(const FPropertyBindingPath& PropertyPath)
```

Лямбда AST · строки 1122–1144

```
1121 Захват лямбды — [&AddDependency, &AllStructValues]
1123 Объявляет — const FPropertyBindingDataView* FoundStruct = AllStructValues.Find(PropertyPath.GetStructID());
1124 Если (FoundStruct)
1126   Объявляет — FString Error;
1127   Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
1128   Если (PropertyPath.ResolveIndirectionsWithValue(*FoundStruct, Indirections, &Error))
1130     Перебор — for (const FPropertyBindingPathIndirection& Indirection : Indirections)
1132       Если (Indirection.GetInstanceStruct())
1134         Вызывает AddDependency(Indirection.GetInstanceStruct(), FStateTreeDependencies::EDependencyType::DT_Link)
1137       Если (Indirection.GetContainerStruct())
1139         Вызывает AddDependency(Indirection.GetContainerStruct(), FStateTreeDependencies::EDependencyType::DT_Link)
```

<a id="sym-749642"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1147 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherDependencies::__anon354e2e580a02(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 1147–1151

```
1146 Захват лямбды — [&AddBindingPathDependencies]
1148 Вызывает AddBindingPathDependencies(Binding.GetSourcePath())
1149 Вызывает AddBindingPathDependencies(Binding.GetTargetPath())
1150 Возвращает FPropertyBindingBindingCollection::EVisitResult::Continue
```

<a id="sym-749643"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherStateTreeDependencies_AnyThread

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1156 · function

```
TSet<UStateTree * > UE::StateTree::Compiler::Private::FCompilerManagerImpl::GatherStateTreeDependencies_AnyThread(TNotNull<UStateTree * > StateTree) const
```

AST · строки 1156–1167

```
1158 Объявляет — FArchiveReferencingStateTree DependencyArchive(StateTree);
1159 Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData);
1160 Если (EditorData)
1162   Вызывает EditorData->Serialize(DependencyArchive)
1164   Вызывает const_cast<FInstancedPropertyBag&>(EditorData->GetRootParametersPropertyBag()).Serialize(DependencyArchive)
1166 Возвращает DependencyArchive.Dependencies
```

<a id="sym-749644"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1169 · function

```
void UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies(TNotNull<UStateTree * > StateTree) const
```

AST · строки 1169–1230

```
1171 Объявляет — TStringBuilder<0> LogString;
1172 Операция — LogString << TEXT("StateTree Dependencies (asset: '")
1173 Вызывает StateTree->GetFullName(LogString)
1174 Операция — LogString << TEXT("')\n")
1176 Объявляет — const TObjectKey<UStateTree> StateTreeKey = StateTree;
1177 Объявляет — const TSharedPtr<FStateTreeDependencies>* FoundDependencies = StateTreeToDependencies.Find(StateTreeKey);
1178 Если (FoundDependencies != nullptr && FoundDependencies->IsValid())
1180   Объявляет — auto PrintType = [&LogString](FStateTreeDependencies::EDependencyType Type) { bool bPrinted = false; auto PrintSeparator = [&bPrinted, &LogString]() { if (bPrinted) { LogString << TEXT(" | "); } bPrinted = true; }; if (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Public)) { PrintSeparator(); LogString << TEXT("Public"); } if (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Internal)) { PrintSeparator(); LogString << TEXT("Internal"); } if (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Link)) { PrintSeparator(); LogString << TEXT("Link"); } };
1207   Перебор — for (const FStateTreeDependencies::FItem& Item : (*FoundDependencies)->Dependencies)
1209     Операция — LogString << TEXT("  ")
1210     Если (const UObject* Object = Item.Key.ResolveObjectPtr())
1212       Вызывает Object->GetFullName(LogString)
1214     Иначе
1216       Операция — LogString << TEXT(" [None]")
1219     Операция — LogString << TEXT(" [")
1220     Вызывает PrintType(Item.Type)
1221     Операция — LogString << TEXT("]\n")
1224 Иначе
1226   Операция — LogString << TEXT("  No Dependency")
1229 Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls", *LogString)
```

<a id="sym-749645"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies::__anon354e2e580b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1181 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies::__anon354e2e580b02(FStateTreeDependencies::EDependencyType Type)
```

Лямбда AST · строки 1181–1206

```
1180 Захват лямбды — [&LogString]
1182 Объявляет — bool bPrinted = false;
1183 Объявляет — auto PrintSeparator = [&bPrinted, &LogString]() { if (bPrinted) { LogString << TEXT(" | "); } bPrinted = true; };
1191 Если (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Public))
1193   Вызывает PrintSeparator()
1194   Операция — LogString << TEXT("Public")
1196 Если (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Internal))
1198   Вызывает PrintSeparator()
1199   Операция — LogString << TEXT("Internal")
1201 Если (EnumHasAnyFlags(Type, FStateTreeDependencies::EDependencyType::DT_Link))
1203   Вызывает PrintSeparator()
1204   Операция — LogString << TEXT("Link")
```

<a id="sym-749646"></a>

## UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies::__anon354e2e580b02::__anon354e2e580c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1184 · function

```
UE::StateTree::Compiler::Private::FCompilerManagerImpl::LogDependencies::__anon354e2e580b02::__anon354e2e580c02()
```

Лямбда AST · строки 1184–1190

```
1183 Захват лямбды — [&bPrinted, &LogString]
1185 Если (bPrinted)
1187   Операция — LogString << TEXT(" | ")
1189 Записывает в bPrinted значение true
```

<a id="sym-749647"></a>

## UE::StateTree::Compiler::FCompilerManager::Startup

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1239 · function

```
void UE::StateTree::Compiler::FCompilerManager::Startup()
```

AST · строки 1239–1242

```
1241 Записывает в Private::CompilerManagerImpl значение MakeUnique<Private::FCompilerManagerImpl>()
```

<a id="sym-749648"></a>

## UE::StateTree::Compiler::FCompilerManager::Shutdown

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1244 · function

```
void UE::StateTree::Compiler::FCompilerManager::Shutdown()
```

Передаёт управление Private::CompilerManagerImpl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1244–1247

```
1246 Вызывает Private::CompilerManagerImpl.Reset()
```

<a id="sym-749649"></a>

## UE::StateTree::Compiler::FCompilerManager::QueueForCompilation

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1249 · function

```
void UE::StateTree::Compiler::FCompilerManager::QueueForCompilation(TNotNull<UStateTree * > StateTree)
```

AST с фрагментами · строки 1249–1256

```
1251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompilerManager::QueueForCompilation)
1252 Если (ensureMsgf(Private::CompilerManagerImpl.IsValid(), TEXT("Can't queue the asset when the module is not available.")))
1254   Вызывает Private::CompilerManagerImpl->QueueForCompilation(StateTree)
```

<a id="sym-749650"></a>

## UE::StateTree::Compiler::FCompilerManager::FlushCompilationQueue

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1258 · function

```
void UE::StateTree::Compiler::FCompilerManager::FlushCompilationQueue()
```

AST с фрагментами · строки 1258–1265

```
1260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompilerManager::FlushCompilationQueue)
1261 Если (Private::CompilerManagerImpl.IsValid())
1263   Вызывает Private::CompilerManagerImpl->FlushCompilationQueue()
```

<a id="sym-749651"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1267 · function

```
bool UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(TNotNull<UStateTree * > StateTree)
```

AST · строки 1267–1271

```
1269 Объявляет — FStateTreeCompilerLog Log;
1270 Возвращает CompileSynchronously(StateTree, Log)
```

<a id="sym-749652"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1273 · function

```
bool UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(TNotNull<UStateTree * > StateTree,FStateTreeCompilerLog & Log)
```

AST с фрагментами · строки 1273–1281

```
1275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompilerManager::CompileSynchronously)
1276 Если (ensureMsgf(Private::CompilerManagerImpl.IsValid(), TEXT("Can't compile the asset when the module is not available.")))
1278   Возвращает Private::CompilerManagerImpl->CompileInternalSynchronously(StateTree, Log)
1280 Возвращает false
```

<a id="sym-749653"></a>

## UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1284 · function

```
TOptional<bool> UE::StateTree::Compiler::FCompilerManager::CompileIfNeededSynchronously(TNotNull<UStateTree * > StateTree)
```

AST с фрагментами · строки 1284–1292

```
1286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompilerManager::CompileIfNeededSynchronously)
1287 Если (ensureMsgf(Private::CompilerManagerImpl.IsValid(), TEXT("Can't compile the asset when the module is not available.")))
1289   Возвращает Private::CompilerManagerImpl->CompileIfNeededSynchronously(StateTree)
1291 Возвращает {}
```

<a id="sym-749654"></a>

## UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1294 · function

```
void UE::StateTree::Compiler::FCompilerManager::CacheEditorBindingExternalDependencies(TNotNull<UStateTreeEditorData * > EditorData)
```

AST с фрагментами · строки 1294–1301

```
1296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompilerManager::CacheEditorBindingExternalDependencies)
1297 Если (ensureMsgf(Private::CompilerManagerImpl.IsValid(), TEXT("Can't compile the asset when the module is not available.")))
1299   Возвращает Private::CompilerManagerImpl->CacheEditorBindingExternalDependencies(EditorData)
```

<a id="sym-749655"></a>

## UE::StateTree::Compiler::FCompilerManager::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeCompilerManager.cpp, строка 1303 · function

```
void UE::StateTree::Compiler::FCompilerManager::MarkAsModified(TNotNull<UStateTree * > StateTree)
```

AST · строки 1303–1309

```
1305 Если (Private::CompilerManagerImpl.IsValid())
1307   Вызывает Private::CompilerManagerImpl->MarkAsModified(StateTree)
```

<a id="sym-749656"></a>

## UE::StateTree::Editor::GetStateLinkDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.cpp, строка 16 · function

```
FText UE::StateTree::Editor::GetStateLinkDesc(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link,EStateTreeNodeFormatting Formatting,bool bShowStatePath)
```

AST · строки 16–94

```
18 Если (!EditorData)
20   Возвращает FText::GetEmpty()
23 Если (Link.LinkType == EStateTreeTransitionType::None)
25   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionNoneRich", "<i>None</>") : LOCTEXT("TransitionNone", "None")
29 Если (Link.LinkType == EStateTreeTransitionType::Parent)
31   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionParentRich", "<i>Parent</>") : LOCTEXT("TransitionParent", "Parent")
35 Если (Link.LinkType == EStateTreeTransitionType::NextState)
37   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionNextStateRich", "<i>Next State</>") : LOCTEXT("TransitionNextState", "Next State")
41 Если (Link.LinkType == EStateTreeTransitionType::NextSelectableState)
43   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionNextSelectableStateRich", "<i>Next Selectable State</>") : LOCTEXT("TransitionNextSelectableState", "Next Selectable State")
47 Если (Link.LinkType == EStateTreeTransitionType::NextParent)
49   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionNextParentRich", "<i>Next Parent</>") : LOCTEXT("TransitionNextParent", "Next Parent")
53 Если (Link.LinkType == EStateTreeTransitionType::NextSelectableParent)
55   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionNextSelectableParentRich", "<i>Next Selectable Parent</>") : LOCTEXT("TransitionNextSelectableParent", "Next Selectable Parent")
59 Если (Link.LinkType == EStateTreeTransitionType::Succeeded)
61   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionTreeSucceededRich", "<i>Tree Succeeded</>") : LOCTEXT("TransitionTreeSucceeded", "Tree Succeeded")
65 Если (Link.LinkType == EStateTreeTransitionType::Failed)
67   Возвращает Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionTreeFailedRich", "<i>Tree Failed</>") : LOCTEXT("TransitionTreeFailed", "Tree Failed")
71 Если (Link.LinkType == EStateTreeTransitionType::GotoState)
73   Если (const UStateTreeState* State = EditorData->GetStateByID(Link.ID))
75     Если (bShowStatePath)
77       Объявляет — TArray<FText> Path;
78       Цикл с условием — while (State)
80         Вызывает Path.Insert(FText::FromName(State->Name), 0)
81         Записывает в State значение State->Parent
83       Возвращает FText::Join(FText::FromString(TEXT("/")), Path)
85     Иначе
87       Возвращает FText::FromName(State->Name)
90   Возвращает FText::FromName(Link.Name)
93 Возвращает LOCTEXT("TransitionInvalid", "Invalid")
```

<a id="sym-749657"></a>

## UE::StateTree::Editor::GetStateLinkIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.cpp, строка 96 · function

```
const FSlateBrush * UE::StateTree::Editor::GetStateLinkIcon(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link)
```

AST · строки 96–169

```
98 Если (!EditorData)
100   Возвращает nullptr
103 Если (Link.LinkType == EStateTreeTransitionType::None)
105   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.None")
107 Если (Link.LinkType == EStateTreeTransitionType::Parent)
109   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
111 Если (Link.LinkType == EStateTreeTransitionType::NextState)
113   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Next")
115 Если (Link.LinkType == EStateTreeTransitionType::NextSelectableState)
117   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Next")
119 Если (Link.LinkType == EStateTreeTransitionType::NextParent)
121   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
123 Если (Link.LinkType == EStateTreeTransitionType::NextSelectableParent)
125   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
127 Если (Link.LinkType == EStateTreeTransitionType::Succeeded)
129   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Succeeded")
131 Если (Link.LinkType == EStateTreeTransitionType::Failed)
133   Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Failed")
135 Если (Link.LinkType == EStateTreeTransitionType::GotoState)
137   Если (const UStateTreeState* State = EditorData->GetStateByID(Link.ID))
140     Если (State->SelectionBehavior == EStateTreeStateSelectionBehavior::None)
142       Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.SelectNone")
144     Иначе
144       Если (State->SelectionBehavior == EStateTreeStateSelectionBehavior::TryEnterState)
146         Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TryEnterState")
148       Иначе
148         Если (State->SelectionBehavior == EStateTreeStateSelectionBehavior::TrySelectChildrenInOrder)
150           Если (State->Children.IsEmpty() || State->Type == EStateTreeStateType::Linked || State->Type == EStateTreeStateType::LinkedAsset)
154             Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TryEnterState")
156           Иначе
158             Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TrySelectChildrenInOrder")
161         Иначе
161           Если (State->SelectionBehavior == EStateTreeStateSelectionBehavior::TryFollowTransitions)
163             Возвращает FStateTreeEditorStyle::Get().GetBrush("StateTreeEditor.TryFollowTransitions")
168 Возвращает nullptr
```

<a id="sym-749658"></a>

## UE::StateTree::Editor::GetStateLinkColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.cpp, строка 171 · function

```
FSlateColor UE::StateTree::Editor::GetStateLinkColor(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link)
```

AST · строки 171–193

```
173 Если (!EditorData)
175   Возвращает FLinearColor::White
178 Если (Link.LinkType == EStateTreeTransitionType::GotoState)
180   Если (const UStateTreeState* State = EditorData->GetStateByID(Link.ID))
182     Объявляет — FLinearColor Color = FColor(31, 151, 167);
183     Если (const FStateTreeEditorColor* FoundColor = EditorData->FindColor(State->ColorRef))
185       Записывает в Color значение FoundColor->Color
187     Возвращает Color
190   Возвращает FLinearColor(1.f, 1.f, 1.f, 0.25f)
192 Возвращает FLinearColor::White
```

<a id="sym-749659"></a>

## UE::StateTree::Editor::GetTransitionDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.cpp, строка 195 · function

```
FText UE::StateTree::Editor::GetTransitionDesc(const UStateTreeEditorData * EditorData,const FStateTreeTransition & Transition,EStateTreeNodeFormatting Formatting,bool bShowStatePath)
```

AST · строки 195–295

```
197 Если (!EditorData)
199   Возвращает FText::GetEmpty()
202 Объявляет — FText TriggerText;
203 Если (Transition.Trigger == EStateTreeTransitionTrigger::OnStateCompleted)
205   Записывает в TriggerText значение Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnStateCompletedRich", "<b>On State Completed</>") : LOCTEXT("TransitionOnStateCompleted", "On State Completed")
209 Иначе
209   Если (Transition.Trigger == EStateTreeTransitionTrigger::OnStateSucceeded)
211     Записывает в TriggerText значение Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnStateSucceededRich", "<b>On State Succeeded</b>") : LOCTEXT("TransitionOnStateSucceeded", "On State Succeeded")
215   Иначе
215     Если (Transition.Trigger == EStateTreeTransitionTrigger::OnStateFailed)
217       Записывает в TriggerText значение Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnStateFailedRich", "<b>On State Failed</>") : LOCTEXT("TransitionOnStateFailed", "On State Failed")
221     Иначе
221       Если (Transition.Trigger == EStateTreeTransitionTrigger::OnTick)
223         Записывает в TriggerText значение Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnTickRich", "<b>On Tick</b>") : LOCTEXT("TransitionOnTick", "On Tick")
227       Иначе
227         Если (Transition.Trigger == EStateTreeTransitionTrigger::OnEvent)
229           Объявляет — TArray<FText> PayloadItems;
231           Если (Transition.RequiredEvent.IsValid())
233             Если (Transition.RequiredEvent.Tag.IsValid())
235               Объявляет — const FText TagFormat = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionEventTagRich", "<s>Tag:</> '{0}'") : LOCTEXT("TransitionEventTag", "Tag: '{0}'");
238               Вызывает PayloadItems.Add(FText::Format(TagFormat, FText::FromName(Transition.RequiredEvent.Tag.GetTagName())))
241             Если (Transition.RequiredEvent.PayloadStruct)
243               Объявляет — const FText PayloadFormat = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionEventPayloadRich", "<s>Payload:</> '{0}'") : LOCTEXT("TransitionEventPayload", "Payload: '{0}'");
246               Вызывает PayloadItems.Add(FText::Format(PayloadFormat, Transition.RequiredEvent.PayloadStruct->GetDisplayNameText()))
249           Иначе
251             Вызывает PayloadItems.Add(LOCTEXT("TransitionInvalidEvent", "Invalid"))
254           Объявляет — const FText TransitionFormat = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnEventRich", "<b>On Event</> ({0})") : LOCTEXT("TransitionOnEvent", "On Event ({0})");
258           Записывает в TriggerText значение FText::Format(TransitionFormat, FText::Join(INVTEXT(", "), PayloadItems))
260         Иначе
260           Если (Transition.Trigger == EStateTreeTransitionTrigger::OnDelegate)
262             Объявляет — FStateTreeBindingLookup BindingLookup(EditorData);
264             Объявляет — const FText BoundDelegateText = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(Transition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)), Formatting);
266             Объявляет — const FText TransitionFormat = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("TransitionOnDelegateRich", "<b>On Delegate</> ({0})") : LOCTEXT("TransitionOnDelegate", "On Delegate ({0})");
270             Записывает в TriggerText значение FText::Format(TransitionFormat, BoundDelegateText)
273 Объявляет — FText ActionText = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("ActionGotoRichRich", "<s>go to</>") : LOCTEXT("ActionGoto", "go to");
277 Если (Transition.State.LinkType == EStateTreeTransitionType::Succeeded || Transition.State.LinkType == EStateTreeTransitionType::Failed)
280   Записывает в ActionText значение Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("ActionReturnRich", "<s>return</>") : LOCTEXT("ActionReturn", "return")
285 Объявляет — FText ReactivateText = Formatting == EStateTreeNodeFormatting::RichText ? LOCTEXT("ReselectionTextRich", "<s>(Re-Activate)</>") : LOCTEXT("ReselectionText", "(Re-Activate)");
289 Если (Transition.ReactivateTargetState != EStateTreeTransitionChangeTypeRules::ForceChanged)
291   Записывает в ReactivateText значение FText::GetEmpty()
294 Возвращает FText::Format(LOCTEXT("TransitionDesc", "{0} {1} {2} {3}"), TriggerText, ActionText, GetStateLinkDesc(EditorData, Transition.State, Formatting, bShowStatePath), ReactivateText)
```

<a id="sym-749660"></a>

## UE::StateTree::Editor::GetStateLinkDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.h, строка 18 · prototype

```
FText UE::StateTree::Editor::GetStateLinkDesc(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link,EStateTreeNodeFormatting Formatting,bool bShowStatePath=false)
```

[Разбор связанной реализации](symbols-0750.md#sym-749656)

<a id="sym-749661"></a>

## UE::StateTree::Editor::GetStateLinkIcon

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.h, строка 19 · prototype

```
const FSlateBrush * UE::StateTree::Editor::GetStateLinkIcon(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link)
```

[Разбор связанной реализации](symbols-0750.md#sym-749657)

<a id="sym-749662"></a>

## UE::StateTree::Editor::GetStateLinkColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.h, строка 20 · prototype

```
FSlateColor UE::StateTree::Editor::GetStateLinkColor(const UStateTreeEditorData * EditorData,const FStateTreeStateLink & Link)
```

[Разбор связанной реализации](symbols-0750.md#sym-749658)

<a id="sym-749663"></a>

## UE::StateTree::Editor::GetTransitionDesc

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDescriptionHelpers.h, строка 22 · prototype

```
FText UE::StateTree::Editor::GetTransitionDesc(const UStateTreeEditorData * EditorData,const FStateTreeTransition & Transition,EStateTreeNodeFormatting Formatting,bool bShowStatePath=false)
```

[Разбор связанной реализации](symbols-0750.md#sym-749659)

<a id="sym-749664"></a>

## UE::StateTree::Diff::FDiffControl::GenerateSingleEntryWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 18 · function

```
TSharedRef<SWidget> UE::StateTree::Diff::FDiffControl::GenerateSingleEntryWidget(FSingleDiffEntry DiffEntry,const FText ObjectName)
```

AST · строки 18–24

```
20 Возвращает SNew(STextBlock) .Text(GetStateTreeDiffMessage(DiffEntry, ObjectName, true)) .ToolTipText(GetStateTreeDiffMessage(DiffEntry, ObjectName)) .ColorAndOpacity(GetStateTreeDiffMessageColor(DiffEntry))
```

<a id="sym-749665"></a>

## UE::StateTree::Diff::FDiffControl::OnSelectDiffEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 26 · function

```
void UE::StateTree::Diff::FDiffControl::OnSelectDiffEntry(const FSingleDiffEntry StateDiff)
```

AST · строки 26–30

```
28 Вызывает OnDiffEntryFocused.ExecuteIfBound()
29 Вызывает OnStateDiffEntryFocused.Broadcast(StateDiff)
```

<a id="sym-749666"></a>

## UE::StateTree::Diff::FDiffControl::GenerateTreeEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 32 · function

```
void UE::StateTree::Diff::FDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutDifferences)
```

AST · строки 32–71

```
34 Объявляет — TArray<FSingleDiffEntry> DifferingProperties;
36 Цикл — for (int32 LeftIndex = 0; LeftIndex < DisplayedAssets.Num() - 1; ++LeftIndex)
38   Объявляет — const UStateTree* LeftStateTree = DisplayedAssets[LeftIndex].Get();
39   Если (!ensure(LeftStateTree))
41     Переходит к следующей итерации — continue;
43   Объявляет — const TSharedPtr<FAsyncDiff> Diff = StateTreeDifferences[LeftStateTree].Right;
44   Вызывает Diff->FlushQueue()
45   Вызывает Diff->GetStateTreeDifferences(DifferingProperties)
48 Вызывает BindingDiffs.Empty()
50 Объявляет — TSet<FString> ExistingEntryPaths;
52 Перебор — for (const FSingleDiffEntry& Difference : DifferingProperties)
54   Объявляет — FString DiffPath = Difference.Identifier.ToDisplayName();
55   Объявляет — bool bGenerateNewEntry = true;
56   Если (IsBindingDiff(Difference.DiffType))
58     Вызывает BindingDiffs.Add(Difference)
59     Записывает в bGenerateNewEntry значение !ExistingEntryPaths.Contains(DiffPath)
62   Если (bGenerateNewEntry)
64     Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(AsShared(), &FDiffControl::OnSelectDiffEntry, Difference), FGenerateDiffEntryWidget::CreateStatic(&GenerateSingleEntryWidget, Difference, RightRevision));
67     Вызывает OutDifferences.Push(Entry)
68     Вызывает ExistingEntryPaths.Add(Difference.Identifier.ToDisplayName())
```

<a id="sym-749667"></a>

## UE::StateTree::Diff::FDiffControl::FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 73 · function

```
UE::StateTree::Diff::FDiffControl::FDiffControl(const UStateTree * InOldObject,const UStateTree * InNewObject,const FOnDiffEntryFocused & InSelectionCallback)
```

AST · строки 73–88

```
77 Инициализирует — : OnDiffEntryFocused(InSelectionCallback)
79 Если (InOldObject)
81   Вызывает InsertObject(InOldObject)
84 Если (InNewObject)
86   Вызывает InsertObject(InNewObject)
```

<a id="sym-749668"></a>

## UE::StateTree::Diff::FDiffControl::~FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 90 · function

```
UE::StateTree::Diff::FDiffControl::~FDiffControl()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-749669"></a>

## UE::StateTree::Diff::FDiffControl::InsertObject

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 94 · function

```
TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffControl::InsertObject(TNotNull<const UStateTree * > StateTree)
```

AST · строки 94–127

```
96 Объявляет — const FDiffWidgets DiffWidgets(StateTree);
97 Объявляет — TSharedRef<SStateTreeView> TreeView = DiffWidgets.GetStateTreeWidget();
99 Объявляет — const int32 Index = DisplayedAssets.Num();
100 Вызывает DisplayedAssets.Insert(TStrongObjectPtr<const UStateTree>(StateTree), Index)
102 Вызывает StateTreeDifferences.Add(StateTree, {})
103 Вызывает StateTreeDiffWidgets.Add(StateTree, DiffWidgets)
106 Если (DisplayedAssets.IsValidIndex(Index - 1))
108   Объявляет — const UStateTree* OtherStateTree = DisplayedAssets[Index - 1].Get();
109   Объявляет — const FDiffWidgets& OtherStateTreeDiff = StateTreeDiffWidgets[OtherStateTree];
110   Объявляет — const TSharedRef<SStateTreeView> OtherTreeView = OtherStateTreeDiff.GetStateTreeWidget();
112   Записывает в StateTreeDifferences[OtherStateTree].Right значение MakeShared<FAsyncDiff>(OtherTreeView, TreeView)
113   Записывает в StateTreeDifferences[StateTree].Left значение StateTreeDifferences[OtherStateTree].Right
116 Если (DisplayedAssets.IsValidIndex(Index + 1))
118   Объявляет — const UStateTree* OtherStateTree = DisplayedAssets[Index + 1].Get();
119   Объявляет — const FDiffWidgets& OtherStateTreeDiff = StateTreeDiffWidgets[OtherStateTree];
120   Объявляет — const TSharedRef<SStateTreeView> OtherTreeView = OtherStateTreeDiff.GetStateTreeWidget();
122   Записывает в StateTreeDifferences[OtherStateTree].Left значение MakeShared<FAsyncDiff>(TreeView, OtherTreeView)
123   Записывает в StateTreeDifferences[StateTree].Right значение StateTreeDifferences[OtherStateTree].Left
126 Возвращает TreeView
```

<a id="sym-749670"></a>

## UE::StateTree::Diff::FDiffControl::GetDetailsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 129 · function

```
TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffControl::GetDetailsWidget(const UStateTree * Object) const
```

AST · строки 129–132

```
131 Возвращает StateTreeDiffWidgets[Object].GetStateTreeWidget()
```

<a id="sym-749671"></a>

## UE::StateTree::Diff::FDiffWidgets::FDiffWidgets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 134 · function

```
UE::StateTree::Diff::FDiffWidgets::FDiffWidgets(const UStateTree * InStateTree)
```

AST · строки 134–140

```
136 Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(InStateTree->EditorData);
137 Записывает в StateTreeViewModel значение MakeShareable(new FStateTreeViewModel())
138 Вызывает StateTreeViewModel->Init(EditorData)
139 Вызывает SAssignNew(StateTreeTreeView, SStateTreeView, StateTreeViewModel.ToSharedRef(), MakeShared<FUICommandList>())
```

<a id="sym-749672"></a>

## UE::StateTree::Diff::FDiffWidgets::GetStateTreeWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.cpp, строка 142 · function

```
TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffWidgets::GetStateTreeWidget() const
```

Возвращает результат StateTreeTreeView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает StateTreeTreeView.ToSharedRef()
```

<a id="sym-749673"></a>

## UE::StateTree::Diff::FDiffWidgets::FDiffWidgets

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 29 · prototype

```
UE_API UE::StateTree::Diff::FDiffWidgets::FDiffWidgets(const UStateTree * InStateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749671)

<a id="sym-749674"></a>

## UE::StateTree::Diff::FDiffWidgets::GetStateTreeWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 32 · prototype

```
UE_API TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffWidgets::GetStateTreeWidget() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749672)

Комментарий исходника

```
Returns actual widget that is used to display trees
```

<a id="sym-749675"></a>

## UE::StateTree::Diff::FDiffControl::FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 44 · prototype

```
UE::StateTree::Diff::FDiffControl::FDiffControl()
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749676"></a>

## UE::StateTree::Diff::FDiffControl::FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 45 · prototype

```
UE::StateTree::Diff::FDiffControl::FDiffControl(const FDiffControl & Other)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749677"></a>

## UE::StateTree::Diff::FDiffControl::FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 46 · prototype

```
UE::StateTree::Diff::FDiffControl::FDiffControl(const FDiffControl && Other)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-749678"></a>

## UE::StateTree::Diff::FDiffControl::FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 47 · prototype

```
UE_API UE::StateTree::Diff::FDiffControl::FDiffControl(const UStateTree * InOldObject,const UStateTree * InNewObject,const FOnDiffEntryFocused & InSelectionCallback)
```

[Разбор связанной реализации](symbols-0750.md#sym-749667)

<a id="sym-749679"></a>

## UE::StateTree::Diff::FDiffControl::~FDiffControl

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 48 · prototype

```
UE_API UE::StateTree::Diff::FDiffControl::~FDiffControl()
```

[Разбор связанной реализации](symbols-0750.md#sym-749668)

<a id="sym-749680"></a>

## UE::StateTree::Diff::FDiffControl::GetDetailsWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 50 · prototype

```
UE_API TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffControl::GetDetailsWidget(const UStateTree * Object) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749670)

<a id="sym-749681"></a>

## UE::StateTree::Diff::FDiffControl::GetOnStateDiffEntryFocused

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 52 · function

```
FOnStateDiffEntryFocused & UE::StateTree::Diff::FDiffControl::GetOnStateDiffEntryFocused()
```

Границы Ctags · строки 52–55

```
54 Возвращает OnStateDiffEntryFocused
```

<a id="sym-749682"></a>

## UE::StateTree::Diff::FDiffControl::GenerateTreeEntries

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 57 · prototype

```
UE_API void UE::StateTree::Diff::FDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutDifferences)
```

[Разбор связанной реализации](symbols-0750.md#sym-749666)

<a id="sym-749683"></a>

## UE::StateTree::Diff::FDiffControl::GetBindingDifferences

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 58 · function

```
TConstArrayView<FSingleDiffEntry> UE::StateTree::Diff::FDiffControl::GetBindingDifferences() const
```

AST · строки 58–61

```
60 Возвращает BindingDiffs
```

<a id="sym-749684"></a>

## UE::StateTree::Diff::FDiffControl::GenerateSingleEntryWidget

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 65 · prototype

```
UE_API TSharedRef<SWidget> UE::StateTree::Diff::FDiffControl::GenerateSingleEntryWidget(FSingleDiffEntry DiffEntry,FText ObjectName)
```

[Разбор связанной реализации](symbols-0750.md#sym-749664)

<a id="sym-749685"></a>

## UE::StateTree::Diff::FDiffControl::InsertObject

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 67 · prototype

```
UE_API TSharedRef<SStateTreeView> UE::StateTree::Diff::FDiffControl::InsertObject(TNotNull<const UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749669)

<a id="sym-749686"></a>

## UE::StateTree::Diff::FDiffControl::OnSelectDiffEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffControl.h, строка 69 · prototype

```
UE_API void UE::StateTree::Diff::FDiffControl::OnSelectDiffEntry(const FSingleDiffEntry StateDiff)
```

[Разбор связанной реализации](symbols-0750.md#sym-749665)

<a id="sym-749687"></a>

## UE::StateTree::Diff::IsBindingDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 11 · function

```
bool UE::StateTree::Diff::IsBindingDiff(EStateDiffType DiffType)
```

AST · строки 11–14

```
13 Возвращает DiffType == EStateDiffType::BindingAddedToA || DiffType == EStateDiffType::BindingAddedToB || DiffType == EStateDiffType::BindingChanged
```

<a id="sym-749688"></a>

## UE::StateTree::Diff::FStateSoftPath::PostOrderChain

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 16 · function

```
void UE::StateTree::Diff::FStateSoftPath::PostOrderChain(const UStateTreeState * CurBackwardsState)
```

AST · строки 16–23

```
18 Если (CurBackwardsState)
20   Вызывает PostOrderChain(CurBackwardsState->Parent)
21   Вызывает StateChain.Push(FChainElement(CurBackwardsState))
```

<a id="sym-749689"></a>

## UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 25 · function

```
UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement(const UStateTreeState * State)
```

Границы Ctags · строки 25–33

```
27 Если (State)
29   Записывает в StateName значение State->Name
30   Записывает в DisplayString значение State->Name.ToString()
31   Записывает в ID значение State->ID
```

<a id="sym-749690"></a>

## UE::StateTree::Diff::FStateSoftPath::FStateSoftPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 35 · function

```
UE::StateTree::Diff::FStateSoftPath::FStateSoftPath(TNotNull<const UStateTreeState * > InState)
```

AST · строки 35–46

```
37 Объявляет — int32 ChainCount = 1;
38 Объявляет — const UStateTreeState* CurState = InState;
39 Цикл с условием — while (CurState->Parent)
41   Операция — ChainCount++
42   Записывает в CurState значение CurState->Parent
44 Вызывает StateChain.Reserve(ChainCount)
45 Вызывает PostOrderChain(InState)
```

<a id="sym-749691"></a>

## UE::StateTree::Diff::FStateSoftPath::ToDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 48 · function

```
FString UE::StateTree::Diff::FStateSoftPath::ToDisplayName(bool Short) const
```

AST · строки 48–69

```
50 Если (Short && StateChain.Num() > 0)
52   Возвращает StateChain.Last().DisplayString
54 Объявляет — FString Ret;
55 Перебор — for (FChainElement Element : StateChain)
57   Объявляет — FString PropertyAsString = Element.DisplayString;
58   Если (Ret.IsEmpty())
60     Вызывает Ret.Append(PropertyAsString)
62   Иначе
64     Вызывает Ret.AppendChar('.')
65     Вызывает Ret.Append(PropertyAsString)
68 Возвращает Ret
```

<a id="sym-749692"></a>

## UE::StateTree::Diff::FStateSoftPath::ResolvePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 71 · function

```
UStateTreeState * UE::StateTree::Diff::FStateSoftPath::ResolvePath(TNotNull<const UStateTree * > StateTree) const
```

AST · строки 71–79

```
73 Если (StateChain.Num() == 0)
75   Возвращает nullptr
77 Возвращает StateTree->EditorData != nullptr ? ResolvePath(Cast<UStateTreeEditorData>(StateTree->EditorData)) : nullptr
```

<a id="sym-749693"></a>

## UE::StateTree::Diff::FStateSoftPath::ResolvePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 81 · function

```
UStateTreeState * UE::StateTree::Diff::FStateSoftPath::ResolvePath(TNotNull<const UStateTreeEditorData * > EditorData) const
```

AST · строки 81–131

```
83 Если (StateChain.Num() == 0)
85   Возвращает nullptr
88 Объявляет — UStateTreeState* CurState = nullptr;
89 Перебор — for (FChainElement Element : StateChain)
92   Если (CurState == nullptr)
94     Перебор — for (UStateTreeState* RootState : EditorData->SubTrees)
96       Если (RootState->ID == Element.ID || RootState->Name == Element.StateName)
98         Записывает в CurState значение RootState
99         Выходит из ближайшего цикла или switch — break;
104     Если (CurState == nullptr)
106       Выходит из ближайшего цикла или switch — break;
108     Переходит к следующей итерации — continue;
111   Объявляет — bool bHasChild = false;
112   Перебор — for (UStateTreeState* ChildState : CurState->Children)
114     Если (ChildState->ID == Element.ID || ChildState->Name == Element.StateName)
116       Записывает в CurState значение ChildState
117       Записывает в bHasChild значение true
118       Выходит из ближайшего цикла или switch — break;
123   Если (!bHasChild)
125     Записывает в CurState значение nullptr
126     Выходит из ближайшего цикла или switch — break;
130 Возвращает CurState
```

<a id="sym-749694"></a>

## UE::StateTree::Diff::GetStateTreeDiffMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 133 · function

```
FText UE::StateTree::Diff::GetStateTreeDiffMessage(const FSingleDiffEntry & Difference,const FText ObjectName,const bool bShort)
```

AST · строки 133–169

```
135 Объявляет — FText Message;
136 Объявляет — const FString StateName = Difference.Identifier.ToDisplayName(bShort);
138 Выбор ветви — switch (Difference.DiffType)
140   Ветка EStateDiffType::StateAddedToA
141     Записывает в Message значение FText::Format(LOCTEXT("StateChange_Removed", "{0} removed from {1}"), FText::FromString(StateName), ObjectName)
142     Выходит из ближайшего цикла или switch — break;
143   Ветка EStateDiffType::StateAddedToB
144     Записывает в Message значение FText::Format(LOCTEXT("StateChange_Added", "{0} added to {1}"), FText::FromString(StateName), ObjectName)
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EStateDiffType::StateChanged
147   Ветка EStateDiffType::BindingChanged
148   Ветка EStateDiffType::BindingAddedToB
149   Ветка EStateDiffType::BindingAddedToA
150     Записывает в Message значение FText::Format(LOCTEXT("StateChange", "{0} changed values"), FText::FromString(StateName))
151     Выходит из ближайшего цикла или switch — break;
152   Ветка EStateDiffType::StateEnabled
153     Записывает в Message значение FText::Format(LOCTEXT("StateEnabled", "{0} enabled in {1}"), FText::FromString(StateName), ObjectName)
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EStateDiffType::StateDisabled
156     Записывает в Message значение FText::Format(LOCTEXT("StateDisabled", "{0} disabled in {1}"), FText::FromString(StateName), ObjectName)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EStateDiffType::StateMoved
159     Записывает в Message значение FText::Format(LOCTEXT("StateMoved", "{0} moved"), FText::FromString(StateName))
160     Выходит из ближайшего цикла или switch — break;
161   Ветка EStateDiffType::StateTreePropertiesChanged
162     Записывает в Message значение FText::Format(LOCTEXT("StateTreeChange", "State Tree Properties changed value in {0}"), ObjectName)
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EStateDiffType::Invalid
165   Ветка EStateDiffType::Identical
166     Выходит из ближайшего цикла или switch — break;
168 Возвращает Message
```

<a id="sym-749695"></a>

## UE::StateTree::Diff::GetStateTreeDiffMessageColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 171 · function

```
FLinearColor UE::StateTree::Diff::GetStateTreeDiffMessageColor(const FSingleDiffEntry & Difference)
```

AST · строки 171–196

```
173 Объявляет — const static FLinearColor ForegroundColor = FAppStyle::GetColor("Graph.ForegroundColor");
174 Выбор ветви — switch (Difference.DiffType)
176   Ветка EStateDiffType::StateAddedToA
177     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Removed")
178   Ветка EStateDiffType::StateAddedToB
179     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Added")
180   Ветка EStateDiffType::StateChanged
181   Ветка EStateDiffType::BindingChanged
182   Ветка EStateDiffType::BindingAddedToB
183   Ветка EStateDiffType::BindingAddedToA
184     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Changed")
185   Ветка EStateDiffType::StateMoved
186     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Moved")
187   Ветка EStateDiffType::StateEnabled
188     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Enabled")
189   Ветка EStateDiffType::StateDisabled
190     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Disabled")
191   Ветка EStateDiffType::StateTreePropertiesChanged
192     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Properties")
193   Ветка default
194     Возвращает ForegroundColor
```

<a id="sym-749696"></a>

## UE::StateTree::Diff::GetStateDiffMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 198 · function

```
FText UE::StateTree::Diff::GetStateDiffMessage(const FSingleObjectDiffEntry & Difference,FText PropertyName)
```

AST · строки 198–211

```
200 Выбор ветви — switch (Difference.DiffType)
202   Ветка EPropertyDiffType::PropertyAddedToA
203     Возвращает FText::Format(LOCTEXT("StatePropertyChange_Removed", "{0} removed"), PropertyName)
204   Ветка EPropertyDiffType::PropertyAddedToB
205     Возвращает FText::Format(LOCTEXT("StatePropertyChange_Added", "{0} added"), PropertyName)
206   Ветка EPropertyDiffType::PropertyValueChanged
207     Возвращает FText::Format(LOCTEXT("StatePropertyChange", "{0} changed value"), PropertyName)
208   Ветка default
209     Возвращает PropertyName
```

<a id="sym-749697"></a>

## UE::StateTree::Diff::GetStateDiffMessageColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.cpp, строка 213 · function

```
FLinearColor UE::StateTree::Diff::GetStateDiffMessageColor(const FSingleObjectDiffEntry & Difference)
```

AST · строки 213–226

```
215 Выбор ветви — switch (Difference.DiffType)
217   Ветка EPropertyDiffType::PropertyAddedToA
218     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Removed")
219   Ветка EPropertyDiffType::PropertyAddedToB
220     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Added")
221   Ветка EPropertyDiffType::PropertyValueChanged
222     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Changed")
223   Ветка default
224     Возвращает FStateTreeEditorStyle::Get().GetColor("DiffTools.Properties")
```

<a id="sym-749698"></a>

## UE::StateTree::Diff::FStateSoftPath::FStateSoftPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 37 · prototype

```
UE::StateTree::Diff::FStateSoftPath::FStateSoftPath()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-749699"></a>

## UE::StateTree::Diff::FStateSoftPath::FStateSoftPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 38 · prototype

```
UE::StateTree::Diff::FStateSoftPath::FStateSoftPath(TNotNull<const UStateTreeState * > InState)
```

[Разбор связанной реализации](symbols-0750.md#sym-749690)

<a id="sym-749700"></a>

## UE::StateTree::Diff::FStateSoftPath::ResolvePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 40 · prototype

```
UStateTreeState * UE::StateTree::Diff::FStateSoftPath::ResolvePath(TNotNull<const UStateTree * > StateTree) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749692)

<a id="sym-749701"></a>

## UE::StateTree::Diff::FStateSoftPath::ResolvePath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 41 · prototype

```
UStateTreeState * UE::StateTree::Diff::FStateSoftPath::ResolvePath(TNotNull<const UStateTreeEditorData * > EditorData) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749693)

<a id="sym-749702"></a>

## UE::StateTree::Diff::FStateSoftPath::ToDisplayName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 42 · prototype

```
FString UE::StateTree::Diff::FStateSoftPath::ToDisplayName(bool Short=false) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749691)

<a id="sym-749703"></a>

## UE::StateTree::Diff::FStateSoftPath::IsSubStateMatch

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 49 · function

```
bool UE::StateTree::Diff::FStateSoftPath::IsSubStateMatch(const FStateSoftPath & BaseStatePath) const
```

AST · строки 49–65

```
51 Если (StateChain.Num() <= BaseStatePath.StateChain.Num())
53   Возвращает false
56 Цикл — for (int32 ElementIndex = 0; ElementIndex < BaseStatePath.StateChain.Num(); ElementIndex++)
58   Если (BaseStatePath.StateChain[ElementIndex] != StateChain[ElementIndex])
60     Возвращает false
64 Возвращает true
```

<a id="sym-749704"></a>

## UE::StateTree::Diff::FStateSoftPath::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 67 · function

```
bool UE::StateTree::Diff::FStateSoftPath::operator ==(FStateSoftPath const & RHS) const
```

Результат определяет оператор == для левого операнда StateChain и правого операнда RHS.StateChain.

AST · строки 67–70

```
69 Возвращает StateChain == RHS.StateChain
```

<a id="sym-749705"></a>

## UE::StateTree::Diff::FStateSoftPath::operator !=

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 72 · function

```
bool UE::StateTree::Diff::FStateSoftPath::operator !=(FStateSoftPath const & RHS) const
```

AST · строки 72–75

```
74 Возвращает !(*this == RHS)
```

<a id="sym-749706"></a>

## UE::StateTree::Diff::FStateSoftPath::operator bool

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 77 · function

```
UE::StateTree::Diff::FStateSoftPath::operator bool() const
```

Границы Ctags · строки 77–80

```
79 Возвращает StateChain.Num() > 0
```

<a id="sym-749707"></a>

## UE::StateTree::Diff::FStateSoftPath::PostOrderChain

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 83 · prototype

```
void UE::StateTree::Diff::FStateSoftPath::PostOrderChain(const UStateTreeState * CurBackwardsState)
```

[Разбор связанной реализации](symbols-0750.md#sym-749688)

<a id="sym-749708"></a>

## UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 91 · prototype

```
UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-749709"></a>

## UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 92 · prototype

```
UE::StateTree::Diff::FStateSoftPath::FChainElement::FChainElement(const UStateTreeState * State)
```

[Разбор связанной реализации](symbols-0750.md#sym-749689)

<a id="sym-749710"></a>

## UE::StateTree::Diff::FStateSoftPath::FChainElement::operator ==

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 94 · function

```
bool UE::StateTree::Diff::FStateSoftPath::FChainElement::operator ==(FChainElement const & RHS) const
```

AST · строки 94–97

```
96 Возвращает ID == RHS.ID || (StateName == RHS.StateName)
```

<a id="sym-749711"></a>

## UE::StateTree::Diff::FStateSoftPath::FChainElement::operator !=

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 99 · function

```
bool UE::StateTree::Diff::FStateSoftPath::FChainElement::operator !=(FChainElement const & RHS) const
```

AST · строки 99–102

```
101 Возвращает !(*this == RHS)
```

<a id="sym-749712"></a>

## UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 109 · function

```
UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry(const FStateSoftPath & InIdentifier,const FStateSoftPath & InSecondaryIdentifier,const EStateDiffType InDiffType,const FPropertySoftPath & InBindingPath)
```

AST · строки 109–115

```
110 Инициализирует — : Identifier(InIdentifier) , SecondaryIdentifier(InSecondaryIdentifier) , BindingPath(InBindingPath) , DiffType(InDiffType)
114 Пустое тело функции.
```

<a id="sym-749713"></a>

## UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 117 · function

```
UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry(const FStateSoftPath & InIdentifier,const FStateSoftPath & InSecondaryIdentifier,const EStateDiffType InDiffType)
```

AST · строки 117–120

```
118 Инициализирует — : FSingleDiffEntry(InIdentifier, InSecondaryIdentifier, InDiffType, FPropertySoftPath())
119 Пустое тело функции.
```

<a id="sym-749714"></a>

## UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 122 · function

```
UE::StateTree::Diff::FSingleDiffEntry::FSingleDiffEntry(const FStateSoftPath & InIdentifier,const EStateDiffType InDiffType)
```

AST · строки 122–125

```
123 Инициализирует — : FSingleDiffEntry(InIdentifier, FStateSoftPath(), InDiffType)
124 Пустое тело функции.
```

<a id="sym-749715"></a>

## UE::StateTree::Diff::GetStateTreeDiffMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 133 · prototype

```
FText UE::StateTree::Diff::GetStateTreeDiffMessage(const FSingleDiffEntry & Difference,FText ObjectName,bool bShort=false)
```

[Разбор связанной реализации](symbols-0750.md#sym-749694)

<a id="sym-749716"></a>

## UE::StateTree::Diff::GetStateTreeDiffMessageColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 135 · prototype

```
FLinearColor UE::StateTree::Diff::GetStateTreeDiffMessageColor(const FSingleDiffEntry & Difference)
```

[Разбор связанной реализации](symbols-0750.md#sym-749695)

<a id="sym-749717"></a>

## UE::StateTree::Diff::GetStateDiffMessage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 137 · prototype

```
FText UE::StateTree::Diff::GetStateDiffMessage(const FSingleObjectDiffEntry & Difference,FText PropertyName)
```

[Разбор связанной реализации](symbols-0750.md#sym-749696)

<a id="sym-749718"></a>

## UE::StateTree::Diff::GetStateDiffMessageColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 139 · prototype

```
FLinearColor UE::StateTree::Diff::GetStateDiffMessageColor(const FSingleObjectDiffEntry & Difference)
```

[Разбор связанной реализации](symbols-0750.md#sym-749697)

<a id="sym-749719"></a>

## UE::StateTree::Diff::IsBindingDiff

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDiffHelper.h, строка 141 · prototype

```
bool UE::StateTree::Diff::IsBindingDiff(EStateDiffType DiffType)
```

[Разбор связанной реализации](symbols-0750.md#sym-749687)

<a id="sym-749720"></a>

## FStateTreeSelectedDragDrop::GetDefaultDecorator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.cpp, строка 13 · function

```
TSharedPtr<SWidget> FStateTreeSelectedDragDrop::GetDefaultDecorator() const
```

AST · строки 13–65

```
16 Объявляет — const TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
18 Объявляет — TWeakPtr<const FStateTreeSelectedDragDrop> Weak = SharedThis(this);
19 Объявляет — auto AddTextToBox = [Weak, &Box](const FText& Text) { Box->AddSlot() .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Text(Text) .IsEnabled_Lambda([Weak]() { TSharedPtr<const FStateTreeSelectedDragDrop> DragDrop = Weak.Pin(); return DragDrop && DragDrop->bCanDrop; }) ]; };
34 Если (IsDraggingNode())
36   Объявляет — const FStateTreeEditorNode* Node = OriginState->GetNodeByID(NodeID);
37   Объявляет — FText NodeDescription;
38   Если (Node)
40     Записывает в NodeDescription значение ViewModel->GetNodeDescription(*Node, EStateTreeNodeFormatting::Text)
43   Объявляет — FFormatNamedArguments Args;
44   Вызывает Args.Add(TEXT("ActionName"), bIsControlKeyDown ? LOCTEXT("StateTreeDragDropCopyAction", "Copy") : LOCTEXT("StateTreeDragDropMoveAction", "Move"))
45   Вызывает Args.Add(TEXT("NodeDescription"), NodeDescription)
46   Объявляет — FText ActionText = FText::Format(INVTEXT("{ActionName} {NodeDescription}"), Args);
47   Вызывает AddTextToBox(ActionText)
49 Иначе
49   Если (ViewModel)
51     Объявляет — TArray<UStateTreeState*> SelectedStates;
52     Вызывает ViewModel->GetSelectedStates(SelectedStates)
54     Перебор — for (UStateTreeState* State : SelectedStates)
56       Вызывает AddTextToBox(FText::FromName(State->Name))
60 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ Box ]
```

<a id="sym-749721"></a>

## FStateTreeSelectedDragDrop::GetDefaultDecorator::__anoneaa31b550102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.cpp, строка 20 · function

```
FStateTreeSelectedDragDrop::GetDefaultDecorator::__anoneaa31b550102(const FText& Text)
```

Лямбда AST · строки 20–32

```
19 Захват лямбды — [Weak, &Box]
21 Операция — Box->AddSlot() .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Text(Text) .IsEnabled_Lambda([Weak]() { TSharedPtr<const FStateTreeSelectedDragDrop> DragDrop = Weak.Pin(); return DragDrop && DragDrop->bCanDrop; }) ]
```

<a id="sym-749722"></a>

## FStateTreeSelectedDragDrop::GetDefaultDecorator::__anoneaa31b550102::__anoneaa31b550202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.cpp, строка 27 · function

```
FStateTreeSelectedDragDrop::GetDefaultDecorator::__anoneaa31b550102::__anoneaa31b550202()
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [Weak]
28 Объявляет — TSharedPtr<const FStateTreeSelectedDragDrop> DragDrop = Weak.Pin();
29 Возвращает DragDrop && DragDrop->bCanDrop
```

<a id="sym-749723"></a>

## FStateTreeSelectedDragDrop::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 14 · prototype

```
FStateTreeSelectedDragDrop::DRAG_DROP_OPERATOR_TYPE(FActionTreeViewDragDrop,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-749724"></a>

## FStateTreeSelectedDragDrop::New

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 16 · function

```
TSharedRef<FStateTreeSelectedDragDrop> FStateTreeSelectedDragDrop::New(TSharedPtr<FStateTreeViewModel> InViewModel)
```

AST · строки 16–23

```
18 Объявляет — TSharedRef<FStateTreeSelectedDragDrop> Operation = MakeShared<FStateTreeSelectedDragDrop>();
19 Записывает в Operation->ViewModel значение InViewModel
20 Вызывает Operation->Construct()
22 Возвращает Operation
```

<a id="sym-749725"></a>

## FStateTreeSelectedDragDrop::New

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 25 · function

```
TSharedRef<FStateTreeSelectedDragDrop> FStateTreeSelectedDragDrop::New(TSharedPtr<FStateTreeViewModel> InViewModel,FGuid NodeID,TWeakObjectPtr<UStateTreeState> OriginState,bool bIsControlKeyDown)
```

AST · строки 25–35

```
27 Объявляет — TSharedRef<FStateTreeSelectedDragDrop> Operation = MakeShared<FStateTreeSelectedDragDrop>();
28 Записывает в Operation->ViewModel значение InViewModel
29 Записывает в Operation->OriginState значение OriginState
30 Записывает в Operation->NodeID значение NodeID
31 Записывает в Operation->bIsControlKeyDown значение bIsControlKeyDown
32 Вызывает Operation->Construct()
34 Возвращает Operation
```

<a id="sym-749726"></a>

## FStateTreeSelectedDragDrop::GetDefaultDecorator

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 37 · prototype

```
TSharedPtr<SWidget> FStateTreeSelectedDragDrop::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749720)

<a id="sym-749727"></a>

## FStateTreeSelectedDragDrop::SetCanDrop

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 39 · function

```
void FStateTreeSelectedDragDrop::SetCanDrop(const bool bState)
```

Выполняет присваивание bCanDrop из bState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в bCanDrop значение bState
```

<a id="sym-749728"></a>

## FStateTreeSelectedDragDrop::IsDraggingNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeDragDrop.h, строка 44 · function

```
bool FStateTreeSelectedDragDrop::IsDraggingNode() const
```

AST · строки 44–47

```
46 Возвращает ViewModel.IsValid() && OriginState.IsValid() && NodeID.IsValid()
```

<a id="sym-749729"></a>

## UStateTreeEditingSubsystem::UStateTreeEditingSubsystem

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 31 · function

```
UStateTreeEditingSubsystem::UStateTreeEditingSubsystem()
```

AST · строки 31–35

```
33 Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UStateTreeEditingSubsystem::HandlePostGarbageCollect)
34 Записывает в PostCompileHandle значение UE::StateTree::Delegates::OnPostCompile.AddUObject(this, &UStateTreeEditingSubsystem::HandlePostCompile)
```

<a id="sym-749730"></a>

## UStateTreeEditingSubsystem::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 37 · function

```
void UStateTreeEditingSubsystem::BeginDestroy()
```

AST · строки 37–42

```
39 Вызывает UE::StateTree::Delegates::OnPostCompile.Remove(PostCompileHandle)
40 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
41 Вызывает Super::BeginDestroy()
```

<a id="sym-749731"></a>

## UStateTreeEditingSubsystem::CompileStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 44 · function

```
bool UStateTreeEditingSubsystem::CompileStateTree(TNotNull<UStateTree * > InStateTree,FStateTreeCompilerLog & InOutLog)
```

Возвращает результат UE::StateTree::Compiler::FCompilerManager::CompileSynchronously с аргументами InStateTree, InOutLog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает UE::StateTree::Compiler::FCompilerManager::CompileSynchronously(InStateTree, InOutLog)
```

<a id="sym-749732"></a>

## UStateTreeEditingSubsystem::NeedsRecompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 49 · function

```
bool UStateTreeEditingSubsystem::NeedsRecompile(TNotNull<const UStateTree * > InStateTree)
```

AST · строки 49–58

```
51 Объявляет — bool bIsDirty = InStateTree->IsEditorDataDirty();
52 Если (!bIsDirty && UE::StateTree::Editor::bUseHashToDetermineIfAssetNeedsCompile)
54   Объявляет — const uint32 CurrentHash = CalculateStateTreeHash(InStateTree);
55   Записывает в bIsDirty значение InStateTree->LastCompiledEditorDataHash != CurrentHash
57 Возвращает bIsDirty
```

<a id="sym-749733"></a>

## UStateTreeEditingSubsystem::MarkAsPubliclyModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 60 · function

```
void UStateTreeEditingSubsystem::MarkAsPubliclyModified(TNotNull<UStateTree * > InStateTree)
```

AST · строки 60–64

```
62 Объявляет — constexpr bool bPubliclyModified = true;
63 Вызывает InStateTree->MarkAsModified(bPubliclyModified)
```

<a id="sym-749734"></a>

## UStateTreeEditingSubsystem::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 66 · function

```
void UStateTreeEditingSubsystem::MarkAsModified(TNotNull<UStateTree * > InStateTree)
```

AST · строки 66–70

```
68 Объявляет — constexpr bool bPubliclyModified = false;
69 Вызывает InStateTree->MarkAsModified(bPubliclyModified)
```

<a id="sym-749735"></a>

## UStateTreeEditingSubsystem::FindViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 72 · function

```
TSharedPtr<FStateTreeViewModel> UStateTreeEditingSubsystem::FindViewModel(TNotNull<const UStateTree * > InStateTree) const
```

AST · строки 72–86

```
74 Объявляет — const FObjectKey StateTreeKey = InStateTree;
75 Объявляет — TSharedPtr<FStateTreeViewModel> ViewModelPtr = StateTreeViewModels.FindRef(StateTreeKey);
76 Если (ViewModelPtr)
80   Если (ViewModelPtr->GetStateTree() == InStateTree)
82     Возвращает ViewModelPtr.ToSharedRef()
85 Возвращает nullptr
```

<a id="sym-749736"></a>

## UStateTreeEditingSubsystem::FindOrAddViewModel

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 88 · function

```
TSharedRef<FStateTreeViewModel> UStateTreeEditingSubsystem::FindOrAddViewModel(TNotNull<UStateTree * > InStateTree)
```

AST · строки 88–114

```
90 Объявляет — const FObjectKey StateTreeKey = InStateTree;
91 Объявляет — TSharedPtr<FStateTreeViewModel> ViewModelPtr = StateTreeViewModels.FindRef(StateTreeKey);
92 Если (ViewModelPtr)
96   Если (ViewModelPtr->GetStateTree() == InStateTree)
98     Возвращает ViewModelPtr.ToSharedRef()
100   Иначе
102     Вызывает StateTreeViewModels.Remove(StateTreeKey)
103     Записывает в ViewModelPtr значение nullptr
107 Вызывает ValidateStateTree(InStateTree)
109 Объявляет — TSharedRef<FStateTreeViewModel> SharedModel = StateTreeViewModels.Add(StateTreeKey, MakeShared<FStateTreeViewModel>()).ToSharedRef();
110 Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(InStateTree->EditorData);
111 Вызывает SharedModel->Init(EditorData)
113 Возвращает SharedModel
```

<a id="sym-749737"></a>

## UStateTreeEditingSubsystem::GetStateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 116 · function

```
TSharedRef<SWidget> UStateTreeEditingSubsystem::GetStateTreeView(TSharedRef<FStateTreeViewModel> InViewModel,const TSharedRef<FUICommandList> & TreeViewCommandList)
```

Возвращает результат SNew с аргументами SStateTreeView, InViewModel, TreeViewCommandList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает SNew(SStateTreeView, InViewModel, TreeViewCommandList)
```

<a id="sym-749738"></a>

## UStateTreeEditingSubsystem::ValidateStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 121 · function

```
void UStateTreeEditingSubsystem::ValidateStateTree(TNotNull<UStateTree * > InStateTree)
```

AST с фрагментами · строки 121–384

```
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStateTreeEditingSubsystem::ValidateStateTree)
125 Объявляет — auto ModifyStateTree = [InStateTree](const bool bPubliclyModified) { constexpr bool bMarkDirty = false; InStateTree->Modify(bMarkDirty); };
130 Объявляет — auto ModifyState = [&ModifyStateTree](TNotNull<UStateTreeState*> State) { constexpr bool bMarkDirty = false; State->Modify(bMarkDirty); constexpr bool bPubliclyModified = false; ModifyStateTree(bPubliclyModified); };
139 Объявляет — auto FixChangedStateLinkName = [&ModifyState](TNotNull<UStateTreeState*> State, FStateTreeStateLink& StateLink, const TMap<FGuid, FName>& IDToName) -> bool { if (StateLink.ID.IsValid()) { const FName* Name = IDToName.Find(StateLink.ID); if (Name == nullptr) { // Missing link, we'll show these in the UI return false; } if (StateLink.Name != *Name) { // Name changed, fix! ModifyState(State); StateLink.Name = *Name; return true; } } return false; };
160 Объявляет — auto ValidateLinkedStates = [&FixChangedStateLinkName](TNotNull<UStateTreeEditorData*> TreeData) { // Make sure all state links are valid and update the names if needed. // Create ID to state name map. TMap<FGuid, FName> IDToName; TreeData->VisitHierarchy([&IDToName](const UStateTreeState& State, UStateTreeState* /*ParentState*/) { IDToName.Add(State.ID, State.Name); return EStateTreeVisitor::Continue; }); // Fix changed names. TreeData->VisitHierarchy([&IDToName, FixChangedStateLinkName](UStateTreeState& State, UStateTreeState* /*ParentState*/) { constexpr bool bMarkDirty = false; State.Modify(bMarkDirty); if (State.Type == EStateTreeStateType::Linked) { FixChangedStateLinkName(&State, State.LinkedSubtree, IDToName); } for (FStateTreeTransition& Transition : State.Transitions) { FixChangedStateLinkName(&State, Transition.State, IDToName); } return EStateTreeVisitor::Continue; }); };
192 Объявляет — auto FixEditorData = [&ModifyStateTree](TNotNull<UStateTree*> StateTree) { UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData); // The schema is defined in the EditorData. If we can't find the editor data (probably because the class doesn't exist anymore), then try the compiled schema in the state tree asset. TSubclassOf<const UStateTreeSchema> SchemaClass; if (EditorData && EditorData->Schema) { SchemaClass = EditorData->Schema->GetClass(); } else if (StateTree->GetSchema()) { SchemaClass = StateTree->GetSchema()->GetClass(); } if (SchemaClass.Get() == nullptr) { UE_LOGF(LogStateTreeEditor, Error, "The state tree '%ls' does not have a schema.", *StateTree->GetPathName()); return; } TNonNullSubclassOf<UStateTreeEditorData> EditorDataClass = FStateTreeEditorModule::GetModule().GetEditorDataClass(SchemaClass.Get()); if (EditorData == nullptr) { EditorData = NewObject<UStateTreeEditorData>(StateTree, EditorDataClass.Get(), FName(), RF_Transactional); EditorData->AddRootState(); EditorData->Schema = NewObject<UStateTreeSchema>(EditorData, SchemaClass.Get()); EditorData->EditorBindings.SetBindingsOwner(EditorData); constexpr bool bPubliclyModified = true; ModifyStateTree(bPubliclyModified); StateTree->EditorData = EditorData; } else if (!EditorData->IsA(EditorDataClass.Get())) { // The current EditorData is not of the correct type. The data needs to be patched by the schema desired editor data subclass. UStateTreeEditorData* PreviousEditorData = EditorData; EditorData = CastChecked<UStateTreeEditorData>(StaticDuplicateObject(EditorData, StateTree, FName(), RF_Transactional, EditorDataClass.Get())); if (EditorData->SubTrees.Num() == 0) { EditorData->AddRootState(); } if (EditorData->Schema == nullptr || !EditorData->Schema->IsA(SchemaClass.Get())) { EditorData->Schema = NewObject<UStateTreeSchema>(EditorData, SchemaClass.Get()); } EditorData->EditorBindings.SetBindingsOwner(EditorData); constexpr bool bPubliclyModified = true; ModifyStateTree(bPubliclyModified); StateTree->EditorData = EditorData; // Trash the previous EditorData const FString TrashEditorDataName = FString::Printf(TEXT("TRASH_%s"), *PreviousEditorData->GetName()); UE::StateTree::Compiler::RenameObjectToTransientPackage(PreviousEditorData, TrashEditorDataName); } };
249 Объявляет — auto FixEditorSchema = [&ModifyStateTree](TNotNull<UStateTreeEditorData*> EditorData) { TSubclassOf<const UStateTreeSchema> SchemaClass = EditorData->Schema ? EditorData->Schema->GetClass() : nullptr; if (SchemaClass.Get() == nullptr) { return; } TNonNullSubclassOf<UStateTreeEditorSchema> EditorSchemaClass = FStateTreeEditorModule::GetModule().GetEditorSchemaClass(SchemaClass.Get()); if (EditorData->EditorSchema == nullptr) { constexpr bool bPubliclyModified = false; ModifyStateTree(bPubliclyModified); EditorData->EditorSchema = NewObject<UStateTreeEditorSchema>(EditorData, EditorSchemaClass.Get(), FName(), RF_Transactional); } else if (!EditorData->EditorSchema->IsA(EditorSchemaClass.Get())) { // The current EditorSchema is not of the correct type. The data needs to be patched by the schema desired editor data subclass. UStateTreeEditorSchema* PreviousEditorSchema = EditorData->EditorSchema; constexpr bool bPubliclyModified = false; ModifyStateTree(bPubliclyModified); EditorData->EditorSchema = CastChecked<UStateTreeEditorSchema>(StaticDuplicateObject(PreviousEditorSchema, EditorData, FName(), RF_Transactional, EditorSchemaClass.Get())); // Trash the previous EditorDataSchema const FString TrashEditorSchemaName = FString::Printf(TEXT("TRASH_%s"), *PreviousEditorSchema->GetName()); UE::StateTree::Compiler::RenameObjectToTransientPackage(PreviousEditorSchema, TrashEditorSchemaName ); } };
278 Объявляет — auto RemoveUnusedBindings = [](TNotNull<UStateTreeEditorData*> EditorData) { EditorData->RemoveInvalidBindings(); };
283 Объявляет — auto UpdateLinkedStateParameters = [](TNotNull<UStateTreeEditorData*> TreeData) { const EStateTreeVisitor Result = TreeData->VisitHierarchy([](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.Type == EStateTreeStateType::Linked || State.Type == EStateTreeStateType::LinkedAsset) { constexpr bool bMarkDirty = false; State.Modify(bMarkDirty); //@todo detect if the tree is dirty and call ModifyStateTree if modified State.UpdateParametersFromLinkedSubtree(); } return EStateTreeVisitor::Continue; }); };
299 Объявляет — auto UpdateTransactionalFlags = [](TNotNull<UStateTreeEditorData*> EditorData) { for (UStateTreeState* SubTree : EditorData->SubTrees) { TArray<UStateTreeState*> Stack; Stack.Add(SubTree); while (!Stack.IsEmpty()) { if (UStateTreeState* State = Stack.Pop()) { State->SetFlags(RF_Transactional); for (UStateTreeState* ChildState : State->Children) { Stack.Add(ChildState); } } } } };
321 Объявляет — auto RemoveEmptyExtension = [](TNotNull<UStateTreeEditorData*> EditorData) { EditorData->Extensions.Remove(TObjectPtr<UStateTreeEditorDataExtension>()); };
326 Вызывает FixEditorData(InStateTree)
327 Если (InStateTree->EditorData)
329   Объявляет — constexpr bool bMarkDirty = false;
330   Вызывает InStateTree->EditorData->Modify(bMarkDirty)
332   Объявляет — UStateTreeEditorData* EditorData = CastChecked<UStateTreeEditorData>(InStateTree->EditorData);
333   Вызывает FixEditorSchema(EditorData)
337   Вызывает FStateTreeEditorModule::GetModule().OnPreValidateStateTree().Broadcast(InStateTree)
339   Если (EditorData->EditorSchema)
341     Вызывает EditorData->EditorSchema->PreValidate(InStateTree)
344   Объявляет — TArray<UStateTreeEditorDataExtension*> LocalExtensions = EditorData->Extensions;
345   Перебор — for (UStateTreeEditorDataExtension* Extension : LocalExtensions)
347     Если (Extension)
349       Вызывает Extension->PreValidate()
354   Вызывает EditorData->ReparentStates()
355   Вызывает EditorData->FixDuplicateIDs()
357   Вызывает RemoveUnusedBindings(EditorData)
358   Вызывает EditorData->UpdateBindings()
359   Вызывает ValidateLinkedStates(EditorData)
360   Вызывает UpdateLinkedStateParameters(EditorData)
361   Вызывает UpdateTransactionalFlags(EditorData)
362   Вызывает RemoveEmptyExtension(EditorData)
366   Вызывает FStateTreeEditorModule::GetModule().OnValidateStateTree().Broadcast(InStateTree)
368   Если (EditorData->EditorSchema)
370     Вызывает EditorData->EditorSchema->Validate(InStateTree)
373   Объявляет — TArray<UStateTreeEditorDataExtension*> LocalExtensions = EditorData->Extensions;
374   Перебор — for (UStateTreeEditorDataExtension* Extension : LocalExtensions)
376     Если (Extension)
378       Вызывает Extension->Validate()
382   Вызывает RemoveEmptyExtension(EditorData)
```

<a id="sym-749739"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 126 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950102(const bool bPubliclyModified)
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [InStateTree]
127 Объявляет — constexpr bool bMarkDirty = false;
128 Вызывает InStateTree->Modify(bMarkDirty)
```

<a id="sym-749740"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 131 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950202(TNotNull<UStateTreeState*> State)
```

Лямбда AST · строки 131–137

```
130 Захват лямбды — [&ModifyStateTree]
132 Объявляет — constexpr bool bMarkDirty = false;
133 Вызывает State->Modify(bMarkDirty)
135 Объявляет — constexpr bool bPubliclyModified = false;
136 Вызывает ModifyStateTree(bPubliclyModified)
```

<a id="sym-749741"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 140 · function

```
bool UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950302(TNotNull<UStateTreeState*> State, FStateTreeStateLink& StateLink, const TMap<FGuid, FName>& IDToName)
```

Лямбда AST · строки 140–158

```
139 Захват лямбды — [&ModifyState]
141 Если (StateLink.ID.IsValid())
143   Объявляет — const FName* Name = IDToName.Find(StateLink.ID);
144   Если (Name == nullptr)
147     Возвращает false
149   Если (StateLink.Name != *Name)
152     Вызывает ModifyState(State)
153     Записывает в StateLink.Name значение *Name
154     Возвращает true
157 Возвращает false
```

<a id="sym-749742"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 161 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402(TNotNull<UStateTreeEditorData*> TreeData)
```

Лямбда AST · строки 161–190

```
160 Захват лямбды — [&FixChangedStateLinkName]
165 Объявляет — TMap<FGuid, FName> IDToName;
167 Вызывает TreeData->VisitHierarchy([&IDToName](const UStateTreeState& State, UStateTreeState* /*ParentState*/) { IDToName.Add(State.ID, State.Name); return EStateTreeVisitor::Continue; })
174 Вызывает TreeData->VisitHierarchy([&IDToName, FixChangedStateLinkName](UStateTreeState& State, UStateTreeState* /*ParentState*/) { constexpr bool bMarkDirty = false; State.Modify(bMarkDirty); if (State.Type == EStateTreeStateType::Linked) { FixChangedStateLinkName(&State, State.LinkedSubtree, IDToName); } for (FStateTreeTransition& Transition : State.Transitions) { FixChangedStateLinkName(&State, Transition.State, IDToName); } return EStateTreeVisitor::Continue; })
```

<a id="sym-749743"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402::__anon38a20d950502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 168 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402::__anon38a20d950502(const UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [&IDToName]
169 Вызывает IDToName.Add(State.ID, State.Name)
170 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749744"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402::__anon38a20d950602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 175 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950402::__anon38a20d950602(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 175–189

```
174 Захват лямбды — [&IDToName, FixChangedStateLinkName]
176 Объявляет — constexpr bool bMarkDirty = false;
177 Вызывает State.Modify(bMarkDirty)
178 Если (State.Type == EStateTreeStateType::Linked)
180   Вызывает FixChangedStateLinkName(&State, State.LinkedSubtree, IDToName)
183 Перебор — for (FStateTreeTransition& Transition : State.Transitions)
185   Вызывает FixChangedStateLinkName(&State, Transition.State, IDToName)
188 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749745"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 193 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950702(TNotNull<UStateTree*> StateTree)
```

Лямбда AST · строки 193–247

```
192 Захват лямбды — [&ModifyStateTree]
194 Объявляет — UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData);
196 Объявляет — TSubclassOf<const UStateTreeSchema> SchemaClass;
197 Если (EditorData && EditorData->Schema)
199   Записывает в SchemaClass значение EditorData->Schema->GetClass()
201 Иначе
201   Если (StateTree->GetSchema())
203     Записывает в SchemaClass значение StateTree->GetSchema()->GetClass()
206 Если (SchemaClass.Get() == nullptr)
208   Вызывает UE_LOGF(LogStateTreeEditor, Error, "The state tree '%ls' does not have a schema.", *StateTree->GetPathName())
209   Завершает вызов без значения
212 Объявляет — TNonNullSubclassOf<UStateTreeEditorData> EditorDataClass = FStateTreeEditorModule::GetModule().GetEditorDataClass(SchemaClass.Get());
213 Если (EditorData == nullptr)
215   Записывает в EditorData значение NewObject<UStateTreeEditorData>(StateTree, EditorDataClass.Get(), FName(), RF_Transactional)
216   Вызывает EditorData->AddRootState()
217   Записывает в EditorData->Schema значение NewObject<UStateTreeSchema>(EditorData, SchemaClass.Get())
218   Вызывает EditorData->EditorBindings.SetBindingsOwner(EditorData)
220   Объявляет — constexpr bool bPubliclyModified = true;
221   Вызывает ModifyStateTree(bPubliclyModified)
222   Записывает в StateTree->EditorData значение EditorData
224 Иначе
224   Если (!EditorData->IsA(EditorDataClass.Get()))
227     Объявляет — UStateTreeEditorData* PreviousEditorData = EditorData;
228     Записывает в EditorData значение CastChecked<UStateTreeEditorData>(StaticDuplicateObject(EditorData, StateTree, FName(), RF_Transactional, EditorDataClass.Get()))
229     Если (EditorData->SubTrees.Num() == 0)
231       Вызывает EditorData->AddRootState()
233     Если (EditorData->Schema == nullptr || !EditorData->Schema->IsA(SchemaClass.Get()))
235       Записывает в EditorData->Schema значение NewObject<UStateTreeSchema>(EditorData, SchemaClass.Get())
237     Вызывает EditorData->EditorBindings.SetBindingsOwner(EditorData)
239     Объявляет — constexpr bool bPubliclyModified = true;
240     Вызывает ModifyStateTree(bPubliclyModified)
241     Записывает в StateTree->EditorData значение EditorData
244     Объявляет — const FString TrashEditorDataName = FString::Printf(TEXT("TRASH_%s"), *PreviousEditorData->GetName());
245     Вызывает UE::StateTree::Compiler::RenameObjectToTransientPackage(PreviousEditorData, TrashEditorDataName)
```

<a id="sym-749746"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 250 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950802(TNotNull<UStateTreeEditorData*> EditorData)
```

Лямбда AST · строки 250–276

```
249 Захват лямбды — [&ModifyStateTree]
251 Объявляет — TSubclassOf<const UStateTreeSchema> SchemaClass = EditorData->Schema ? EditorData->Schema->GetClass() : nullptr;
252 Если (SchemaClass.Get() == nullptr)
254   Завершает вызов без значения
257 Объявляет — TNonNullSubclassOf<UStateTreeEditorSchema> EditorSchemaClass = FStateTreeEditorModule::GetModule().GetEditorSchemaClass(SchemaClass.Get());
258 Если (EditorData->EditorSchema == nullptr)
260   Объявляет — constexpr bool bPubliclyModified = false;
261   Вызывает ModifyStateTree(bPubliclyModified)
262   Записывает в EditorData->EditorSchema значение NewObject<UStateTreeEditorSchema>(EditorData, EditorSchemaClass.Get(), FName(), RF_Transactional)
264 Иначе
264   Если (!EditorData->EditorSchema->IsA(EditorSchemaClass.Get()))
267     Объявляет — UStateTreeEditorSchema* PreviousEditorSchema = EditorData->EditorSchema;
268     Объявляет — constexpr bool bPubliclyModified = false;
269     Вызывает ModifyStateTree(bPubliclyModified)
270     Записывает в EditorData->EditorSchema значение CastChecked<UStateTreeEditorSchema>(StaticDuplicateObject(PreviousEditorSchema, EditorData, FName(), RF_Transactional, EditorSchemaClass.Get()))
273     Объявляет — const FString TrashEditorSchemaName = FString::Printf(TEXT("TRASH_%s"), *PreviousEditorSchema->GetName());
274     Вызывает UE::StateTree::Compiler::RenameObjectToTransientPackage(PreviousEditorSchema, TrashEditorSchemaName )
```

<a id="sym-749747"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 279 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950902(TNotNull<UStateTreeEditorData*> EditorData)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — []
280 Вызывает EditorData->RemoveInvalidBindings()
```

<a id="sym-749748"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 284 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950a02(TNotNull<UStateTreeEditorData*> TreeData)
```

Лямбда AST · строки 284–297

```
283 Захват лямбды — []
285 Объявляет — const EStateTreeVisitor Result = TreeData->VisitHierarchy([](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.Type == EStateTreeStateType::Linked || State.Type == EStateTreeStateType::LinkedAsset) { constexpr bool bMarkDirty = false; State.Modify(bMarkDirty); //@todo detect if the tree is dirty and call ModifyStateTree if modified State.UpdateParametersFromLinkedSubtree(); } return EStateTreeVisitor::Continue; });
```

<a id="sym-749749"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950a02::__anon38a20d950b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 286 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950a02::__anon38a20d950b02(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 286–296

```
285 Захват лямбды — []
287 Если (State.Type == EStateTreeStateType::Linked || State.Type == EStateTreeStateType::LinkedAsset)
290   Объявляет — constexpr bool bMarkDirty = false;
291   Вызывает State.Modify(bMarkDirty)
293   Вызывает State.UpdateParametersFromLinkedSubtree()
295 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749750"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 300 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950c02(TNotNull<UStateTreeEditorData*> EditorData)
```

Лямбда AST · строки 300–319

```
299 Захват лямбды — []
301 Перебор — for (UStateTreeState* SubTree : EditorData->SubTrees)
303   Объявляет — TArray<UStateTreeState*> Stack;
305   Вызывает Stack.Add(SubTree)
306   Цикл с условием — while (!Stack.IsEmpty())
308     Если (UStateTreeState* State = Stack.Pop())
310       Вызывает State->SetFlags(RF_Transactional)
312       Перебор — for (UStateTreeState* ChildState : State->Children)
314         Вызывает Stack.Add(ChildState)
```

<a id="sym-749751"></a>

## UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 322 · function

```
UStateTreeEditingSubsystem::ValidateStateTree::__anon38a20d950d02(TNotNull<UStateTreeEditorData*> EditorData)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — []
323 Вызывает EditorData->Extensions.Remove(TObjectPtr<UStateTreeEditorDataExtension>())
```

<a id="sym-749752"></a>

## UStateTreeEditingSubsystem::CalculateStateTreeHash

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 386 · function

```
uint32 UStateTreeEditingSubsystem::CalculateStateTreeHash(TNotNull<const UStateTree * > InStateTree)
```

AST · строки 386–396

```
388 Объявляет — uint32 EditorDataHash = 0;
389 Если (InStateTree->EditorData != nullptr)
391   Объявляет — FStateTreeObjectCRC32 Archive;
392   Записывает в EditorDataHash значение Archive.Crc32(InStateTree->EditorData, 0)
395 Возвращает EditorDataHash
```

<a id="sym-749753"></a>

## UStateTreeEditingSubsystem::HandlePostGarbageCollect

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 398 · function

```
void UStateTreeEditingSubsystem::HandlePostGarbageCollect()
```

AST · строки 398–412

```
401 Цикл — for (TMap<FObjectKey, TSharedPtr<FStateTreeViewModel>>::TIterator It(StateTreeViewModels); It; ++It)
403   Если (!It.Key().ResolveObjectPtr())
405     Вызывает It.RemoveCurrent()
407   Иначе
407     Если (!It.Value() || !It.Value()->GetStateTree())
409       Вызывает It.RemoveCurrent()
```

<a id="sym-749754"></a>

## UStateTreeEditingSubsystem::HandlePostCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditingSubsystem.cpp, строка 414 · function

```
void UStateTreeEditingSubsystem::HandlePostCompile(const UStateTree & InStateTree)
```

AST · строки 414–421

```
417 Если (TSharedPtr<FStateTreeViewModel> ViewModel = FindViewModel(&InStateTree))
419   Вызывает ViewModel->NotifyAssetChangedExternally()
```

<a id="sym-749755"></a>

## FStateTreeEditor::AddReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 78 · function

```
void FStateTreeEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 78–84

```
80 Если (StateTree != nullptr)
82   Вызывает Collector.AddReferencedObject(StateTree)
```

<a id="sym-749756"></a>

## FStateTreeEditor::RegisterTabSpawners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 86 · function

```
void FStateTreeEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 86–127

```
88 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_StateTreeEditor", "StateTree Editor"))
89 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
91 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
93 Вызывает InTabManager->RegisterTabSpawner(SelectionDetailsTabId, FOnSpawnTab::CreateSP(this, &FStateTreeEditor::SpawnTab_SelectionDetails) ) .SetDisplayName( NSLOCTEXT("StateTreeEditor", "SelectionDetailsTab", "Details" ) ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
98 Вызывает InTabManager->RegisterTabSpawner(AssetDetailsTabId, FOnSpawnTab::CreateSP(this, &FStateTreeEditor::SpawnTab_AssetDetails)) .SetDisplayName(NSLOCTEXT("StateTreeEditor", "AssetDetailsTab", "Asset Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
103 Вызывает InTabManager->RegisterTabSpawner(StateTreeViewTabId, FOnSpawnTab::CreateSP(this, &FStateTreeEditor::SpawnTab_StateTreeView)) .SetDisplayName(NSLOCTEXT("StateTreeEditor", "StateTreeViewTab", "States")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
108 Вызывает InTabManager->RegisterTabSpawner(CompilerResultsTabId, FOnSpawnTab::CreateSP(this, &FStateTreeEditor::SpawnTab_CompilerResults)) .SetDisplayName(NSLOCTEXT("StateTreeEditor", "CompilerResultsTab", "Compiler Results")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Log.TabIcon"))
113 Если (EditorHost)
115   Объявляет — using namespace UE::StateTreeEditor;
116   Объявляет — TSharedPtr<FWorkspaceTabHost> TabHost = EditorHost->GetTabHost();
117   Перебор — for (const FMinorWorkspaceTabConfig& Config : TabHost->GetTabConfigs())
119     Объявляет — FOnSpawnTab Delegate = TabHost->CreateSpawnDelegate(Config.ID);
120     Вызывает InTabManager->RegisterTabSpawner(Config.ID, Delegate) .SetDisplayName(Config.Label) .SetGroup(WorkspaceMenuCategoryRef) .SetTooltipText(Config.Tooltip) .SetIcon(Config.Icon)
```

<a id="sym-749757"></a>

## FStateTreeEditor::UnregisterTabSpawners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 130 · function

```
void FStateTreeEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 130–148

```
132 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
134 Вызывает InTabManager->UnregisterTabSpawner(SelectionDetailsTabId)
135 Вызывает InTabManager->UnregisterTabSpawner(AssetDetailsTabId)
136 Вызывает InTabManager->UnregisterTabSpawner(StateTreeViewTabId)
137 Вызывает InTabManager->UnregisterTabSpawner(CompilerResultsTabId)
139 Если (EditorHost)
141   Объявляет — using namespace UE::StateTreeEditor;
142   Объявляет — TSharedPtr<FWorkspaceTabHost> TabHost = EditorHost->GetTabHost();
143   Перебор — for (const FMinorWorkspaceTabConfig& Config : TabHost->GetTabConfigs())
145     Вызывает InTabManager->UnregisterTabSpawner(Config.ID)
```

<a id="sym-749758"></a>

## FStateTreeEditor::InitEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 150 · function

```
void FStateTreeEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStateTree * InStateTree)
```

AST · строки 150–240

```
152 Записывает в StateTree значение InStateTree
153 Вызывает check(StateTree != NULL)
155 Объявляет — UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>();
156 Вызывает check(StateTreeEditingSubsystem)
158 Записывает в EditorHost значение MakeShared<FStandaloneStateTreeEditorHost>()
159 Вызывает EditorHost->Init(StaticCastSharedRef<FStateTreeEditor>(AsShared()))
161 Записывает в StateTreeViewModel значение StateTreeEditingSubsystem->FindOrAddViewModel(InStateTree)
163 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
164 Объявляет — FMessageLogInitializationOptions LogOptions;
166 Записывает в LogOptions.bShowPages значение false
167 Записывает в LogOptions.bShowFilters значение false
168 Записывает в LogOptions.bAllowClear значение false
169 Записывает в LogOptions.MaxPageCount значение 1
171 Вызывает MessageLogModule.RegisterLogListing(CompilerLogListingName, FText::FromName(CompilerLogListingName), LogOptions)
172 Записывает в CompilerResultsListing значение MessageLogModule.GetLogListing(CompilerLogListingName)
173 Записывает в CompilerResults значение MessageLogModule.CreateLogListingWidget(CompilerResultsListing.ToSharedRef())
175 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_StateTree_Layout_v5") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetExtensionId(LayoutLeftStackId) ->AddTab(AssetDetailsTabId, ETabState::OpenedTab) ->AddTab(UE::StateTreeEditor::FWorkspaceTabHost::OutlinerTabId.Resolve(), ETabState::ClosedTab) ->AddTab(UE::StateTreeEditor::FWorkspaceTabHost::StatisticsTabId.Resolve(), ETabState::ClosedTab) ->SetForegroundTab(AssetDetailsTabId) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.5f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(StateTreeViewTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetExtensionId(LayoutBottomMiddleStackId) ->AddTab(CompilerResultsTabId, ETabState::ClosedTab) ->AddTab(UE::StateTreeEditor::FWorkspaceTabHost::SearchTabId.Resolve(), ETabState::ClosedTab) ->AddTab(UE::StateTreeEditor::FWorkspaceTabHost::DebuggerTabId.Resolve(), ETabState::ClosedTab) ->AddTab(UE::StateTreeEditor::FWorkspaceTabHost::BindingTabId.Resolve(), ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(SelectionDetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(SelectionDetailsTabId) ) ) );
223 Объявляет — FLayoutExtender LayoutExtender;
224 Объявляет — FStateTreeEditorModule& StateTreeEditorModule = FModuleManager::LoadModuleChecked<FStateTreeEditorModule>("StateTreeEditorModule");
225 Вызывает StateTreeEditorModule.OnRegisterLayoutExtensions().Broadcast(LayoutExtender)
226 Вызывает StandaloneDefaultLayout->ProcessExtensions(LayoutExtender)
228 Вызывает CreateEditorModeManager()
230 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
231 Объявляет — constexpr bool bCreateDefaultToolbar = true;
232 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, StateTreeEditorAppName, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, StateTree)
234 Вызывает RegisterMenu()
235 Вызывает RegisterToolbar()
237 Вызывает AddMenuExtender(StateTreeEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
239 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-749759"></a>

## FStateTreeEditor::PostInitAssetEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 242 · function

```
void FStateTreeEditor::PostInitAssetEditor()
```

AST · строки 242–264

```
244 Вызывает IStateTreeEditor::PostInitAssetEditor()
246 Записывает в ModeUILayer значение MakeShared<FStateTreeEditorModeUILayer>(ToolkitHost.Pin().Get())
247 Вызывает ModeUILayer->SetModeMenuCategory(WorkspaceMenuCategory)
248 Вызывает ModeUILayer->SetSecondaryModeToolbarName(GetToolMenuToolbarName())
249 Вызывает ToolkitCommands->Append(ModeUILayer->GetModeCommands())
251 Если (UContextObjectStore* ContextStore = EditorModeManager->GetInteractiveToolsContext()->ContextObjectStore)
253   Объявляет — UStateTreeEditorContext* StateTreeEditorContext = ContextStore->FindContext<UStateTreeEditorContext>();
254   Если (!StateTreeEditorContext)
256     Записывает в StateTreeEditorContext значение NewObject<UStateTreeEditorContext>()
257     Записывает в StateTreeEditorContext->EditorHostInterface значение EditorHost
258     Вызывает ContextStore->AddContextObject(StateTreeEditorContext)
262 Вызывает EditorModeManager->SetDefaultMode(UStateTreeEditorMode::EM_StateTree)
263 Вызывает EditorModeManager->ActivateDefaultMode()
```

<a id="sym-749760"></a>

## FStateTreeEditor::OnToolkitHostingStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 266 · function

```
void FStateTreeEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 266–270

```
268 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
269 Записывает в HostedToolkit значение Toolkit
```

<a id="sym-749761"></a>

## FStateTreeEditor::InitToolMenuContext

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 272 · function

```
void FStateTreeEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 272–279

```
274 Вызывает IStateTreeEditor::InitToolMenuContext(MenuContext)
276 Объявляет — UStateTreeEditorContext* EditorContext = NewObject<UStateTreeEditorContext>();
277 Записывает в EditorContext->EditorHostInterface значение EditorHost
278 Вызывает MenuContext.AddObject(EditorContext)
```

<a id="sym-749762"></a>

## FStateTreeEditor::OnToolkitHostingFinished

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 281 · function

```
void FStateTreeEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 281–285

```
283 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
284 Записывает в HostedToolkit значение nullptr
```

<a id="sym-749763"></a>

## FStateTreeEditor::GetToolkitFName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 287 · function

```
FName FStateTreeEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "StateTreeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает FName("StateTreeEditor")
```

<a id="sym-749764"></a>

## FStateTreeEditor::GetBaseToolkitName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 292 · function

```
FText FStateTreeEditor::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "StateTreeEditor", "AppLabel", "State Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает NSLOCTEXT("StateTreeEditor", "AppLabel", "State Tree")
```

<a id="sym-749765"></a>

## FStateTreeEditor::GetWorldCentricTabPrefix

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 297 · function

```
FString FStateTreeEditor::GetWorldCentricTabPrefix() const
```

AST · строки 297–300

```
299 Возвращает NSLOCTEXT("StateTreeEditor", "WorldCentricTabPrefix", "State Tree").ToString()
```

<a id="sym-749766"></a>

## FStateTreeEditor::GetWorldCentricTabColorScale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 302 · function

```
FLinearColor FStateTreeEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-749767"></a>

## FStateTreeEditor::OnClose

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 307 · function

```
void FStateTreeEditor::OnClose()
```

AST · строки 307–314

```
309 Если (HostedToolkit.IsValid())
311   Вызывает UToolMenus::UnregisterOwner(&(*HostedToolkit))
312   Записывает в HostedToolkit значение nullptr
```

<a id="sym-749768"></a>

## FStateTreeEditor::SpawnTab_StateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 316 · function

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_StateTreeView(const FSpawnTabArgs & Args)
```

AST · строки 316–326

```
318 Вызывает check(Args.GetTabId() == StateTreeViewTabId)
320 Возвращает SNew(SDockTab) .Label(NSLOCTEXT("StateTreeEditor", "StateTreeViewTab", "States")) .TabColorScale(GetTabColorScale()) [ SAssignNew(StateTreeView, SStateTreeView, StateTreeViewModel.ToSharedRef(), TreeViewCommandList) ]
```

<a id="sym-749769"></a>

## FStateTreeEditor::SpawnTab_SelectionDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 328 · function

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

AST · строки 328–351

```
330 Вызывает check(Args.GetTabId() == SelectionDetailsTabId)
332 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
333 Объявляет — FDetailsViewArgs DetailsViewArgs;
334 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
336 Записывает в SelectionDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
338 Объявляет — TArray<UStateTreeState*> SelectedStates;
339 Вызывает StateTreeViewModel->GetSelectedStates(SelectedStates)
341 Объявляет — const TArray<UObject*> SelectedObjects = TArray<UObject*>(SelectedStates);
342 Вызывает SelectionDetailsView->SetObjects(SelectedObjects)
344 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("StateTreeEditor", "SelectionDetailsTab", "Details")) [ SelectionDetailsView.ToSharedRef() ];
350 Возвращает SpawnedTab
```

<a id="sym-749770"></a>

## FStateTreeEditor::SpawnTab_AssetDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 353 · function

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

AST · строки 353–371

```
355 Вызывает check(Args.GetTabId() == AssetDetailsTabId)
357 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
358 Объявляет — FDetailsViewArgs DetailsViewArgs;
359 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
361 Записывает в AssetDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
362 Вызывает AssetDetailsView->SetObject(StateTree ? StateTree->EditorData : nullptr)
364 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(NSLOCTEXT("StateTreeEditor", "AssetDetailsTabLabel", "Asset Details")) [ AssetDetailsView.ToSharedRef() ];
370 Возвращает SpawnedTab
```

<a id="sym-749771"></a>

## FStateTreeEditor::SpawnTab_CompilerResults

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 373 · function

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_CompilerResults(const FSpawnTabArgs & Args) const
```

AST · строки 373–385

```
375 Вызывает check(Args.GetTabId() == CompilerResultsTabId)
376 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("CompilerResultsTitle", "Compiler Results")) [ SNew(SBox) [ CompilerResults.ToSharedRef() ] ];
384 Возвращает SpawnedTab
```

<a id="sym-749772"></a>

## FStateTreeEditor::SaveAsset_Execute

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 387 · function

```
void FStateTreeEditor::SaveAsset_Execute()
```

AST · строки 387–397

```
390 Если (StateTreeView)
392   Вызывает StateTreeView->SavePersistentExpandedStates()
396 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-749773"></a>

## UE::StateTree::Editor::Private::FillDeveloperMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 401 · function

```
void UE::StateTree::Editor::Private::FillDeveloperMenu(UToolMenu * InMenu)
```

AST · строки 401–430

```
403 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
405 Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloperCompilerSettings", LOCTEXT("CompileOptionsHeading", "Compiler Settings"));
406 Вызывает Section.AddMenuEntry(Commands.LogCompilationResult)
407 Вызывает Section.AddMenuEntry(Commands.LogDependencies)
410 Объявляет — FToolMenuSection& Section = InMenu->AddSection("FileDeveloperSettings", LOCTEXT("DeveloperOptionsHeading", "Settings"));
411 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( "DisplayItemIds", LOCTEXT("DisplayItemIds", "Display Nodes IDs"), UE::StateTree::Editor::CVarDisplayItemIds->GetDetailedHelp(), TAttribute<FSlateIcon>(), FUIAction( FExecuteAction::CreateLambda([]() { UE::StateTree::Editor::CVarDisplayItemIds->Set(!UE::StateTree::Editor::CVarDisplayItemIds->GetBool(), ECVF_SetByConsole); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return UE::StateTree::Editor::CVarDisplayItemIds->GetBool(); }) ), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-749774"></a>

## UE::StateTree::Editor::Private::FillDeveloperMenu::__anon4a458ac90102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 418 · function

```
UE::StateTree::Editor::Private::FillDeveloperMenu::__anon4a458ac90102()
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — []
419 Вызывает UE::StateTree::Editor::CVarDisplayItemIds->Set(!UE::StateTree::Editor::CVarDisplayItemIds->GetBool(), ECVF_SetByConsole)
```

<a id="sym-749775"></a>

## UE::StateTree::Editor::Private::FillDeveloperMenu::__anon4a458ac90202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 423 · function

```
UE::StateTree::Editor::Private::FillDeveloperMenu::__anon4a458ac90202()
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — []
424 Возвращает UE::StateTree::Editor::CVarDisplayItemIds->GetBool()
```

<a id="sym-749776"></a>

## UE::StateTree::Editor::Private::FillDynamicDeveloperMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 431 · function

```
void UE::StateTree::Editor::Private::FillDynamicDeveloperMenu(FToolMenuSection & Section)
```

AST · строки 431–444

```
434 Объявляет — ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::GetModulePtr<ISourceCodeAccessModule>("SourceCodeAccess");
435 Если (SourceCodeAccessModule != nullptr && SourceCodeAccessModule->GetAccessor().CanAccessSourceCode())
437   Вызывает Section.AddSubMenu( "DeveloperMenu", LOCTEXT("DeveloperMenu", "Developer"), LOCTEXT("DeveloperMenu_ToolTip", "Open the developer menu"), FNewToolMenuDelegate::CreateStatic(FillDeveloperMenu), false)
```

<a id="sym-749777"></a>

## FStateTreeEditor::RegisterMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 447 · function

```
void FStateTreeEditor::RegisterMenu()
```

AST · строки 447–475

```
449 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
450 Объявляет — const FName FileMenuName = *(GetToolMenuName().ToString() + TEXT(".File"));
451 Если (!ToolMenus->IsMenuRegistered(FileMenuName))
453   Объявляет — const FName ParentFileMenuName = TEXT("MainFrame.MainMenu.File");
454   Вызывает UToolMenus::Get()->RegisterMenu(FileMenuName, ParentFileMenuName, EMultiBoxType::ToolBar)
456   Объявляет — UToolMenu* FileMenu = UToolMenus::Get()->RegisterMenu(FileMenuName, ParentFileMenuName);
457   Объявляет — const FName FileStateTreeSection = "FileStateTree";
458   Объявляет — FToolMenuSection& Section = FileMenu->AddSection("StateTree", LOCTEXT("StateTreeHeading", "State Tree"));
459   Объявляет — FToolMenuInsert InsertPosition("FileLoadAndSave", EToolMenuInsertType::After);
460   Записывает в Section.InsertPosition значение InsertPosition
462   Вызывает Section.AddDynamicEntry("FileDeveloper", FNewToolMenuSectionDelegate::CreateStatic(UE::StateTree::Editor::Private::FillDynamicDeveloperMenu))
466 Объявляет — const FName EditMenuName = *(GetToolMenuName().ToString() + TEXT(".Edit"));
467 Если (!UToolMenus::Get()->IsMenuRegistered(EditMenuName))
469   Объявляет — const FName ParentEditMenuName = TEXT("MainFrame.MainMenu.Edit");
470   Объявляет — UToolMenu* EditMenu = UToolMenus::Get()->RegisterMenu(EditMenuName, ParentEditMenuName);
471   Объявляет — FToolMenuSection& Section = EditMenu->AddSection("StateTree", LOCTEXT("StateTreeHeading", "State Tree"));
472   Объявляет — FToolMenuInsert InsertPosition("Configuration", EToolMenuInsertType::After);
473   Записывает в Section.InsertPosition значение InsertPosition
```

<a id="sym-749778"></a>

## FStateTreeEditor::RegisterToolbar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.cpp, строка 477 · function

```
void FStateTreeEditor::RegisterToolbar()
```

AST · строки 477–486

```
479 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
480 Объявляет — FName ParentName;
481 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
482 Если (!ToolMenus->IsMenuRegistered(MenuName))
484   Вызывает UToolMenus::Get()->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar)
```

<a id="sym-749779"></a>

## FStateTreeEditor::FStateTreeEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 35 · function

```
FStateTreeEditor::FStateTreeEditor()
```

AST · строки 35–35

```
35 Инициализирует — : TreeViewCommandList(new FUICommandList())
35 Пустое тело функции.
```

<a id="sym-749780"></a>

## FStateTreeEditor::RegisterTabSpawners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 37 · prototype

```
void FStateTreeEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0750.md#sym-749756)

<a id="sym-749781"></a>

## FStateTreeEditor::UnregisterTabSpawners

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 38 · prototype

```
void FStateTreeEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0750.md#sym-749757)

<a id="sym-749782"></a>

## FStateTreeEditor::InitEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 40 · prototype

```
void FStateTreeEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0750.md#sym-749758)

<a id="sym-749783"></a>

## FStateTreeEditor::PostInitAssetEditor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 43 · prototype

```
void FStateTreeEditor::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0750.md#sym-749759)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-749784"></a>

## FStateTreeEditor::OnToolkitHostingFinished

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 44 · prototype

```
void FStateTreeEditor::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0750.md#sym-749762)

<a id="sym-749785"></a>

## FStateTreeEditor::OnToolkitHostingStarted

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 45 · prototype

```
void FStateTreeEditor::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0750.md#sym-749760)

<a id="sym-749786"></a>

## FStateTreeEditor::InitToolMenuContext

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 46 · prototype

```
void FStateTreeEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0750.md#sym-749761)

<a id="sym-749787"></a>

## FStateTreeEditor::GetToolkitFName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 50 · prototype

```
FName FStateTreeEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749763)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-749788"></a>

## FStateTreeEditor::GetBaseToolkitName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 51 · prototype

```
FText FStateTreeEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749764)

<a id="sym-749789"></a>

## FStateTreeEditor::GetWorldCentricTabPrefix

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 52 · prototype

```
FString FStateTreeEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749765)

<a id="sym-749790"></a>

## FStateTreeEditor::GetWorldCentricTabColorScale

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 53 · prototype

```
FLinearColor FStateTreeEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0750.md#sym-749766)

<a id="sym-749791"></a>

## FStateTreeEditor::OnClose

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 54 · prototype

```
void FStateTreeEditor::OnClose()
```

[Разбор связанной реализации](symbols-0750.md#sym-749767)

<a id="sym-749792"></a>

## FStateTreeEditor::AddReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 57 · prototype

```
void FStateTreeEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0750.md#sym-749755)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-749793"></a>

## FStateTreeEditor::GetReferencerName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 58 · function

```
FString FStateTreeEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FStateTreeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("FStateTreeEditor")
```

<a id="sym-749794"></a>

## FStateTreeEditor::SaveAsset_Execute

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 65 · prototype

```
void FStateTreeEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0750.md#sym-749772)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-749795"></a>

## FStateTreeEditor::SpawnTab_StateTreeView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 69 · prototype

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_StateTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0750.md#sym-749768)

Комментарий исходника

```
Spawns the tab with the update graph inside
```

<a id="sym-749796"></a>

## FStateTreeEditor::SpawnTab_SelectionDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 70 · prototype

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_SelectionDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0750.md#sym-749769)

<a id="sym-749797"></a>

## FStateTreeEditor::SpawnTab_AssetDetails

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 71 · prototype

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0750.md#sym-749770)

<a id="sym-749798"></a>

## FStateTreeEditor::SpawnTab_CompilerResults

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 72 · prototype

```
TSharedRef<SDockTab> FStateTreeEditor::SpawnTab_CompilerResults(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0750.md#sym-749771)

<a id="sym-749799"></a>

## FStateTreeEditor::RegisterMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 74 · prototype

```
void FStateTreeEditor::RegisterMenu()
```

[Разбор связанной реализации](symbols-0750.md#sym-749777)

<a id="sym-749800"></a>

## FStateTreeEditor::RegisterToolbar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditor.h, строка 75 · prototype

```
void FStateTreeEditor::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0750.md#sym-749778)

<a id="sym-749801"></a>

## FStateTreeEditorCommands::FStateTreeEditorCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorCommands.cpp, строка 8 · function

```
FStateTreeEditorCommands::FStateTreeEditorCommands()
```

AST · строки 8–16

```
9 Инициализирует — : TCommands( TEXT("StateTreeEditor"), // Context name for fast lookup LOCTEXT("StateTreeEditor", "StateTree Editor"), // Localized context name for displaying NAME_None, TEXT("StateTreeEditorStyle") )
15 Пустое тело функции.
```

<a id="sym-749802"></a>

## FStateTreeEditorCommands::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorCommands.cpp, строка 18 · function

```
void FStateTreeEditorCommands::RegisterCommands()
```

AST · строки 18–43

```
20 Вызывает UI_COMMAND(Compile, "Compile", "Compile the current StateTree.", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
21 Вызывает UI_COMMAND(SaveOnCompile_Never, "Never", "Sets the save-on-compile option to 'Never', meaning that your StateTree will not be saved when they are compiled", EUserInterfaceActionType::RadioButton, FInputChord())
22 Вызывает UI_COMMAND(SaveOnCompile_SuccessOnly, "On Success Only", "Sets the save-on-compile option to 'Success Only', meaning that your StateTree will be saved whenever they are successfully compiled", EUserInterfaceActionType::RadioButton, FInputChord())
23 Вызывает UI_COMMAND(SaveOnCompile_Always, "Always", "Sets the save-on-compile option to 'Always', meaning that your StateTree will be saved whenever they are compiled (even if there were errors)", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(LogCompilationResult, "Log compilation result", "After a StateTree compiles, log the internal content of the StateTree.", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(LogDependencies, "Log dependencies", "After a StateTree compiles, log the compilation dependencies of the StateTree.", EUserInterfaceActionType::ToggleButton, FInputChord())
27 Вызывает UI_COMMAND(AddSiblingState, "Add Sibling State", "Add a Sibling State", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(AddChildState, "Add Child State", "Add a Child State", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(CutStates, "Cut", "Cut Selected States", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::X))
30 Вызывает UI_COMMAND(CopyStates, "Copy", "Copy Selected States", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
31 Вызывает UI_COMMAND(PasteStatesAsSiblings, "Paste As Siblings", "Paste States as Siblings", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::V))
32 Вызывает UI_COMMAND(PasteStatesAsChildren, "Paste As Children", "Paste States as Children", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::V))
33 Вызывает UI_COMMAND(PasteNodesToSelectedStates, "Paste As Nodes and Transitions", "Append Nodes and Transitions to Selected States", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(DuplicateStates, "Duplicate", "Duplicate Selected States", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::D))
35 Вызывает UI_COMMAND(DeleteStates, "Delete", "Delete Selected States", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
36 Вызывает UI_COMMAND(RenameState, "Rename", "Rename Selected State", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
37 Вызывает UI_COMMAND(EnableStates, "State Enabled", "Enables Selected States", EUserInterfaceActionType::Check, FInputChord())
39 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
40   Вызывает UI_COMMAND(EnableOnEnterStateBreakpoint, "Break on Enter", "Adds or removes a breakpoint when entering the selected state(s). (Debugger Window required)", EUserInterfaceActionType::Check, FInputChord(EKeys::F9))
41   Вызывает UI_COMMAND(EnableOnExitStateBreakpoint, "Break on Exit", "Adds or removes a breakpoint when exiting the selected state(s). (Debugger Window required)", EUserInterfaceActionType::Check, FInputChord(EModifierKey::Shift, EKeys::F9))
```

<a id="sym-749803"></a>

## FStateTreeEditorCommands::FStateTreeEditorCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorCommands.h, строка 14 · prototype

```
FStateTreeEditorCommands::FStateTreeEditorCommands()
```

[Разбор связанной реализации](symbols-0750.md#sym-749801)

<a id="sym-749804"></a>

## FStateTreeEditorCommands::RegisterCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorCommands.h, строка 17 · prototype

```
void FStateTreeEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0750.md#sym-749802)

Комментарий исходника

```
TCommands<> overrides
```

<a id="sym-749805"></a>

## UE::StateTree::Editor::IsPropertyFunctionOwnedByNode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 58 · function

```
bool UE::StateTree::Editor::IsPropertyFunctionOwnedByNode(FGuid NodeID,FGuid PropertyFuncID,const FStateTreeEditorPropertyBindings & EditorBindings)
```

AST · строки 58–79

```
60 Перебор — for (const FPropertyBindingBinding& Binding : EditorBindings.GetBindings())
62   Объявляет — const FGuid TargetID = Binding.GetTargetPath().GetStructID();
63   Если (TargetID == NodeID)
65     Возвращает true
68   Объявляет — FConstStructView NodeView = Binding.GetPropertyFunctionNode();
69   Если (const FStateTreeEditorNode* Node = NodeView.GetPtr<const FStateTreeEditorNode>())
71     Если (Node->ID == PropertyFuncID)
73       Записывает в PropertyFuncID значение TargetID
78 Возвращает false
```

<a id="sym-749806"></a>

## UE::StateTree::Editor::CreateDefaultColor

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 81 · function

```
FStateTreeEditorColor UE::StateTree::Editor::CreateDefaultColor()
```

AST · строки 81–88

```
83 Объявляет — FStateTreeEditorColor DefaultColor;
84 Записывает в DefaultColor.ColorRef значение FStateTreeEditorColorRef()
85 Записывает в DefaultColor.Color значение FLinearColor(FColor(31, 151, 167))
86 Записывает в DefaultColor.DisplayName значение TEXT("Default Color")
87 Возвращает DefaultColor
```

<a id="sym-749807"></a>

## UStateTreeEditorData::UStateTreeEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 91 · function

```
UStateTreeEditorData::UStateTreeEditorData()
```

AST · строки 91–96

```
93 Вызывает Colors.Add(UE::StateTree::Editor::CreateDefaultColor())
95 Вызывает EditorBindings.SetBindingsOwner(this)
```

<a id="sym-749808"></a>

## UStateTreeEditorData::GetEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 98 · function

```
UStateTreeEditorData * UStateTreeEditorData::GetEditorData(UStateTree * StateTree)
```

AST · строки 98–105

```
100 Если (StateTree == nullptr)
102   Возвращает nullptr
104 Возвращает Cast<UStateTreeEditorData>(StateTree->EditorData)
```

<a id="sym-749809"></a>

## UStateTreeEditorData::OnNodeAdded

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 107 · function

```
void UStateTreeEditorData::OnNodeAdded(FStateTreeEditorNode & EditorNode)
```

AST · строки 107–113

```
109 Если (UStateTree* StateTree = GetTypedOuter<UStateTree>())
111   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-749810"></a>

## UStateTreeEditorData::PostInitProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 115 · function

```
void UStateTreeEditorData::PostInitProperties()
```

AST · строки 115–132

```
117 Вызывает Super::PostInitProperties()
119 Если (!IsTemplate())
121   Записывает в RootParametersGuid значение FGuid::NewGuid()
124 Ветка препроцессора — #if WITH_EDITOR
125   Если (!HasAnyFlags(RF_ClassDefaultObject))
127     Записывает в OnParametersChangedHandle значение UE::StateTree::Delegates::OnParametersChanged.AddUObject(this, &UStateTreeEditorData::OnParametersChanged)
128     Записывает в OnStateParametersChangedHandle значение UE::StateTree::Delegates::OnStateParametersChanged.AddUObject(this, &UStateTreeEditorData::OnStateParametersChanged)
```

<a id="sym-749811"></a>

## UStateTreeEditorData::Serialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 134 · function

```
void UStateTreeEditorData::Serialize(FArchive & Ar)
```

AST · строки 134–138

```
136 Вызывает Super::Serialize(Ar)
137 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
```

<a id="sym-749812"></a>

## UStateTreeEditorData::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 142 · function

```
void UStateTreeEditorData::BeginDestroy()
```

AST · строки 142–156

```
144 Если (OnParametersChangedHandle.IsValid())
146   Вызывает UE::StateTree::Delegates::OnParametersChanged.Remove(OnParametersChangedHandle)
147   Вызывает OnParametersChangedHandle.Reset()
149 Если (OnStateParametersChangedHandle.IsValid())
151   Вызывает UE::StateTree::Delegates::OnStateParametersChanged.Remove(OnStateParametersChangedHandle)
152   Вызывает OnStateParametersChangedHandle.Reset()
155 Вызывает Super::BeginDestroy()
```

<a id="sym-749813"></a>

## UStateTreeEditorData::OnParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 158 · function

```
void UStateTreeEditorData::OnParametersChanged(const UStateTree & StateTree)
```

AST · строки 158–167

```
160 Если (const UStateTree* OwnerStateTree = GetTypedOuter<UStateTree>())
162   Если (OwnerStateTree == &StateTree)
164     Вызывает UpdateBindings()
```

<a id="sym-749814"></a>

## UStateTreeEditorData::OnStateParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 169 · function

```
void UStateTreeEditorData::OnStateParametersChanged(const UStateTree & StateTree,const FGuid StateID)
```

AST · строки 169–181

```
171 Если (const UStateTree* OwnerStateTree = GetTypedOuter<UStateTree>())
173   Если (OwnerStateTree == &StateTree)
175     Если (UStateTreeState* State = GetMutableStateByID(StateID))
177       Вызывает UpdateBindings()
```

<a id="sym-749815"></a>

## UStateTreeEditorData::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 183 · function

```
void UStateTreeEditorData::PostLoad()
```

AST с фрагментами · строки 183–227

```
185 Вызывает Super::PostLoad()
187 Если (GetLinkerCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID) < FUE5SpecialProjectStreamObjectVersion::StateTreeGlobalParameterChanges)
189   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RootParameterPropertyBag = RootParameters.Parameters;
191   Записывает в RootParametersGuid значение RootParameters.ID
192   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
196 Если (Schema)
198   Вызывает Schema->ConditionalPostLoad()
200 Если (EditorSchema)
202   Вызывает EditorSchema->ConditionalPostLoad()
205 Перебор — for (UStateTreeEditorDataExtension* Extension : Extensions)
207   Если (Extension)
209     Вызывает Extension->ConditionalPostLoad()
213 Вызывает VisitHierarchy([](UStateTreeState& State, UStateTreeState* ParentState) mutable { State.ConditionalPostLoad(); return EStateTreeVisitor::Continue; })
218 Вызывает CallPostLoadOnNodes()
220 Вызывает ReparentStates()
221 Вызывает FixObjectNodes()
222 Вызывает FixDuplicateIDs()
224 Вызывает RemoveInvalidBindings()
226 Вызывает UpdateBindings()
```

<a id="sym-749816"></a>

## UStateTreeEditorData::PostLoad::__anon7043b9830102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 214 · function

```
UStateTreeEditorData::PostLoad::__anon7043b9830102(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — []
215 Вызывает State.ConditionalPostLoad()
216 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749817"></a>

## UStateTreeEditorData::PostEditChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 229 · function

```
void UStateTreeEditorData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 229–328

```
231 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
233 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
234 Объявляет — FProperty* MemberProperty = nullptr;
235 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
237   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
240 Если (MemberProperty && Property)
242   Объявляет — UStateTree* StateTree = GetTypedOuter<UStateTree>();
243   Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
245   Объявляет — const FName MemberName = MemberProperty->GetFName();
246   Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Schema) || MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, EditorSchema))
249     Если (EditorSchema && !EditorSchema->AllowExtensions())
251       Вызывает Extensions.Reset()
253     Вызывает UE::StateTree::Delegates::OnSchemaChanged.Broadcast(*StateTree)
254     Вызывает UStateTreeEditingSubsystem::MarkAsPubliclyModified(StateTree)
256   Иначе
256     Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, RootParameterPropertyBag))
258       Вызывает UE::StateTree::Delegates::OnParametersChanged.Broadcast(*StateTree)
259       Вызывает UStateTreeEditingSubsystem::MarkAsPubliclyModified(StateTree)
262     Иначе
262       Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Colors))
264         Если (Colors.IsEmpty())
267           Вызывает Colors.Add(UE::StateTree::Editor::CreateDefaultColor())
269         Вызывает VisitHierarchy([Self = this](UStateTreeState& State, UStateTreeState* ParentState) { if (!Self->FindColor(State.ColorRef)) { State.Modify(); State.ColorRef = FStateTreeEditorColorRef(); } return EStateTreeVisitor::Continue; })
279         Вызывает UE::StateTree::Delegates::OnVisualThemeChanged.Broadcast(*StateTree)
281       Иначе
283         Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
287   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
289     Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators))
291       Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(MemberProperty->GetFName().ToString());
292       Если (Evaluators.IsValidIndex(ArrayIndex))
294         Объявляет — const FGuid OldStructID = Evaluators[ArrayIndex].ID;
295         Записывает в Evaluators[ArrayIndex].ID значение FGuid::NewGuid()
296         Вызывает EditorBindings.CopyBindings(OldStructID, Evaluators[ArrayIndex].ID)
299     Иначе
299       Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks))
301         Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(MemberProperty->GetFName().ToString());
302         Если (GlobalTasks.IsValidIndex(ArrayIndex))
304           Объявляет — const FGuid OldStructID = GlobalTasks[ArrayIndex].ID;
305           Записывает в GlobalTasks[ArrayIndex].ID значение FGuid::NewGuid()
306           Вызывает EditorBindings.CopyBindings(OldStructID, GlobalTasks[ArrayIndex].ID)
310   Иначе
310     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
312       Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators) || MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks))
315         Вызывает RemoveInvalidBindings()
320   Если (MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators) || MemberName == GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks))
323     Вызывает UE::StateTree::Delegates::OnGlobalDataChanged.Broadcast(*StateTree)
327 Вызывает UE::StateTree::PropertyHelpers::DispatchPostEditToNodes(*this, PropertyChangedEvent, *this)
```

<a id="sym-749818"></a>

## UStateTreeEditorData::PostEditChangeChainProperty::__anon7043b9830202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 270 · function

```
UStateTreeEditorData::PostEditChangeChainProperty::__anon7043b9830202(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 270–277

```
269 Захват лямбды — [Self = this]
271 Если (!Self->FindColor(State.ColorRef))
273   Вызывает State.Modify()
274   Записывает в State.ColorRef значение FStateTreeEditorColorRef()
276 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749819"></a>

## UStateTreeEditorData::PostDuplicate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 330 · function

```
void UStateTreeEditorData::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 330–337

```
332 Вызывает Super::PostDuplicate(DuplicateMode)
334 Вызывает EditorBindings.SetBindingsOwner(this)
335 Вызывает DuplicateIDs()
336 Вызывает UStateTreeEditingSubsystem::MarkAsPubliclyModified(GetTypedOuter<UStateTree>())
```

<a id="sym-749820"></a>

## UStateTreeEditorData::GetBindableStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 340 · function

```
void UStateTreeEditorData::GetBindableStructs(const FGuid TargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

AST · строки 340–359

```
343 Объявляет — TArray<const UStateTreeState*> Path;
344 Объявляет — const UStateTreeState* State = GetStateByStructID(TargetStructID);
345 Цикл с условием — while (State != nullptr)
347   Вызывает Path.Insert(State, 0)
350   Если (State->Type == EStateTreeStateType::Subtree)
352     Выходит из ближайшего цикла или switch — break;
355   Записывает в State значение State->Parent
358 Вызывает GetAccessibleStructsInExecutionPath(Path, TargetStructID, OutStructDescs)
```

<a id="sym-749821"></a>

## UStateTreeEditorData::GetAccessibleStructsInExecutionPath

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 361 · function

```
void UStateTreeEditorData::GetAccessibleStructsInExecutionPath(const TConstArrayView<const UStateTreeState * > Path,const FGuid TargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

AST · строки 361–481

```
363 Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
364 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
366 Объявляет — bool bAcceptTaskInstanceData = true;
367 Объявляет — TInstancedStruct<FPropertyBindingBindableStructDescriptor> TargetStructDesc;
368 Объявляет — bool bIsTargetPropertyFunction = false;
369 Если (GetBindableStructByID(TargetStructID, TargetStructDesc))
371   Записывает в bIsTargetPropertyFunction значение TargetStructDesc.Get<FStateTreeBindableStructDesc>().DataSource == EStateTreeBindableStructSource::PropertyFunction
372   Если (!UE::StateTree::Editor::CVarLogEnableBindingSelectionNodeToInstanceData->GetBool())
374     Записывает в bAcceptTaskInstanceData значение UE::StateTree::AcceptTaskInstanceData(TargetStructDesc.Get<FStateTreeBindableStructDesc>().DataSource)
378 Объявляет — EStateTreeVisitor BaseProgress = VisitGlobalNodes([&OutStructDescs, TargetStructID] (const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == TargetStructID) { return EStateTreeVisitor::Break; } OutStructDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); return EStateTreeVisitor::Continue; });
391 Если (BaseProgress == EStateTreeVisitor::Continue)
393   Объявляет — TArray<TInstancedStruct<FStateTreeBindableStructDesc>, TInlineAllocator<32>> BindableDescs;
395   Перебор — for (const UStateTreeState* State : Path)
397     Если (State == nullptr)
399       Переходит к следующей итерации — continue;
402     Объявляет — const EStateTreeVisitor StateProgress = VisitStateNodes(*State, [&OutStructDescs, &BindableDescs, &Path, TargetStructID, bIsTargetPropertyFunction, bAcceptTaskInstanceData, this] (const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { // Stop iterating as soon as we find the target node. if (Desc.ID == TargetStructID) { OutStructDescs.Append(BindableDescs); return EStateTreeVisitor::Break; } // Not at target yet, collect all bindable source accessible so far. switch (Desc.DataSource) { case EStateTreeBindableStructSource::StateParameter: case EStateTreeBindableStructSource::StateEvent: BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); break; case EStateTreeBindableStructSource::Task: if (bAcceptTaskInstanceData) { BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); } break; case EStateTreeBindableStructSource::TransitionEvent: { // Checking if BindableStruct's owning Transition contains the Target. if (State == Path.Last()) { for (const FStateTreeTransition& Transition : State->Transitions) { bool bFoundOwningTransition = false; for (const FStateTreeEditorNode& ConditionNode : Transition.Conditions) { if (ConditionNode.ID == TargetStructID || (bIsTargetPropertyFunction && UE::StateTree::Editor::IsPropertyFunctionOwnedByNode(ConditionNode.ID, TargetStructID, EditorBindings))) { if (Transition.GetEventID() == Desc.ID) { BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); } bFoundOwningTransition = true; break; } } if (bFoundOwningTransition) { break; } } } break; } case EStateTreeBindableStructSource::PropertyFunction: { if (State == Path.Last()) { if (UE::StateTree::Editor::IsPropertyFunctionOwnedByNode(TargetStructID, Desc.ID, EditorBindings)) { BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); } } } } return EStateTreeVisitor::Continue; });
475     Если (StateProgress == EStateTreeVisitor::Break)
477       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-749822"></a>

## UStateTreeEditorData::GetAccessibleStructsInExecutionPath::__anon7043b9830302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 380 · function

```
UStateTreeEditorData::GetAccessibleStructsInExecutionPath::__anon7043b9830302(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 380–389

```
378 Захват лямбды — [&OutStructDescs, TargetStructID]
381 Если (Desc.ID == TargetStructID)
383   Возвращает EStateTreeVisitor::Break
386 Вызывает OutStructDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
388 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749823"></a>

## UStateTreeEditorData::GetAccessibleStructsInExecutionPath::__anon7043b9830402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 405 · function

```
UStateTreeEditorData::GetAccessibleStructsInExecutionPath::__anon7043b9830402(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 405–473

```
403 Захват лямбды — [&OutStructDescs, &BindableDescs, &Path, TargetStructID, bIsTargetPropertyFunction, bAcceptTaskInstanceData, this]
407 Если (Desc.ID == TargetStructID)
409   Вызывает OutStructDescs.Append(BindableDescs)
410   Возвращает EStateTreeVisitor::Break
414 Выбор ветви — switch (Desc.DataSource)
416   Ветка EStateTreeBindableStructSource::StateParameter
417   Ветка EStateTreeBindableStructSource::StateEvent
418     Вызывает BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
419     Выходит из ближайшего цикла или switch — break;
421   Ветка EStateTreeBindableStructSource::Task
422     Если (bAcceptTaskInstanceData)
424       Вызывает BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
426     Выходит из ближайшего цикла или switch — break;
428   Ветка EStateTreeBindableStructSource::TransitionEvent
431     Если (State == Path.Last())
433       Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
435         Объявляет — bool bFoundOwningTransition = false;
436         Перебор — for (const FStateTreeEditorNode& ConditionNode : Transition.Conditions)
438           Если (ConditionNode.ID == TargetStructID || (bIsTargetPropertyFunction && UE::StateTree::Editor::IsPropertyFunctionOwnedByNode(ConditionNode.ID, TargetStructID, EditorBindings)))
441             Если (Transition.GetEventID() == Desc.ID)
443               Вызывает BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
446             Записывает в bFoundOwningTransition значение true
447             Выходит из ближайшего цикла или switch — break;
451         Если (bFoundOwningTransition)
453           Выходит из ближайшего цикла или switch — break;
457     Выходит из ближайшего цикла или switch — break;
460   Ветка EStateTreeBindableStructSource::PropertyFunction
462     Если (State == Path.Last())
464       Если (UE::StateTree::Editor::IsPropertyFunctionOwnedByNode(TargetStructID, Desc.ID, EditorBindings))
466         Вызывает BindableDescs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
472 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749824"></a>

## UStateTreeEditorData::K2_GetExtension

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 483 · function

```
UStateTreeEditorDataExtension * UStateTreeEditorData::K2_GetExtension(TSubclassOf<UStateTreeEditorDataExtension> InExtensionType)
```

AST · строки 483–493

```
485 Перебор — for (UStateTreeEditorDataExtension* Extension : Extensions)
487   Если (Extension && Extension->IsA(InExtensionType))
489     Возвращает Extension
492 Возвращает nullptr
```

<a id="sym-749825"></a>

## UStateTreeEditorData::FindContextData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 495 · function

```
FStateTreeBindableStructDesc UStateTreeEditorData::FindContextData(const UStruct * ObjectType,const FString ObjectNameHint) const
```

AST · строки 495–553

```
497 Если (Schema == nullptr)
499   Возвращает FStateTreeBindableStructDesc()
503 Объявляет — TArray<FStateTreeBindableStructDesc> Candidates;
504 Перебор — for (const FStateTreeExternalDataDesc& Desc : Schema->GetContextDataDescs())
506   Если (Desc.Struct != nullptr && Desc.Struct->IsChildOf(ObjectType))
509     Вызывает Candidates.Emplace(UE::StateTree::Editor::GlobalStateName, Desc.Name, Desc.Struct, FStateTreeDataHandle(), EStateTreeBindableStructSource::Context, Desc.ID)
514 Если (Candidates.IsEmpty())
516   Возвращает FStateTreeBindableStructDesc()
519 Если (Candidates.Num() == 1)
521   Возвращает Candidates[0]
524 Вызывает check(!Candidates.IsEmpty())
527 Объявляет — auto CalculateScore = [](const FString& Name, const FString& CandidateName) { if (CandidateName.IsEmpty()) { return 1.0f; } const float WorstCase = static_cast<float>(Name.Len() + CandidateName.Len()); return 1.0f - (static_cast<float>(Algo::LevenshteinDistance(Name, CandidateName)) / WorstCase); };
537 Объявляет — const FString ObjectNameLowerCase = ObjectNameHint.ToLower();
539 Объявляет — int32 HighestScoreIndex = 0;
540 Объявляет — float HighestScore = CalculateScore(ObjectNameLowerCase, Candidates[0].Name.ToString().ToLower());
542 Цикл — for (int32 Index = 1; Index < Candidates.Num(); Index++)
544   Объявляет — const float Score = CalculateScore(ObjectNameLowerCase, Candidates[Index].Name.ToString().ToLower());
545   Если (Score > HighestScore)
547     Записывает в HighestScore значение Score
548     Записывает в HighestScoreIndex значение Index
552 Возвращает Candidates[HighestScoreIndex]
```

<a id="sym-749826"></a>

## UStateTreeEditorData::FindContextData::__anon7043b9830502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 528 · function

```
UStateTreeEditorData::FindContextData::__anon7043b9830502(const FString& Name, const FString& CandidateName)
```

Лямбда AST · строки 528–535

```
527 Захват лямбды — []
529 Если (CandidateName.IsEmpty())
531   Возвращает 1.0f
533 Объявляет — const float WorstCase = static_cast<float>(Name.Len() + CandidateName.Len());
534 Возвращает 1.0f - (static_cast<float>(Algo::LevenshteinDistance(Name, CandidateName)) / WorstCase)
```

<a id="sym-749827"></a>

## UStateTreeEditorData::EnumerateBindablePropertyFunctionNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 555 · function

```
EStateTreeVisitor UStateTreeEditorData::EnumerateBindablePropertyFunctionNodes(TFunctionRef<EStateTreeVisitor (const UScriptStruct * NodeStruct,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 555–599

```
557 Если (Schema == nullptr)
559   Возвращает EStateTreeVisitor::Continue
562 Объявляет — FStateTreeEditorModule& EditorModule = FModuleManager::GetModuleChecked<FStateTreeEditorModule>(TEXT("StateTreeEditorModule"));
563 Объявляет — FStateTreeNodeClassCache* ClassCache = EditorModule.GetNodeClassCache().Get();
564 Вызывает check(ClassCache)
566 Объявляет — TArray<TSharedPtr<FStateTreeNodeClassData>> StructNodes;
567 Вызывает ClassCache->GetStructs(FStateTreePropertyFunctionBase::StaticStruct(), StructNodes)
568 Перебор — for (const TSharedPtr<FStateTreeNodeClassData>& NodeClassData : StructNodes)
570   Если (const UScriptStruct* NodeStruct = NodeClassData->GetScriptStruct())
572     Если (NodeStruct == FStateTreePropertyFunctionBase::StaticStruct() || NodeStruct->HasMetaData(TEXT("Hidden")))
574       Переходит к следующей итерации — continue;
577     Если (Schema->IsStructAllowed(NodeStruct))
579       Если (const UStruct* InstanceDataStruct = NodeClassData->GetInstanceDataStruct())
581         Объявляет — FStateTreeBindableStructDesc Desc;
582         Записывает в Desc.Struct значение InstanceDataStruct
583         Записывает в Desc.ID значение FGuid::NewDeterministicGuid(NodeStruct->GetName())
584         Записывает в Desc.DataSource значение EStateTreeBindableStructSource::PropertyFunction
585         Записывает в Desc.Name значение FName(NodeStruct->GetDisplayNameText().ToString())
586         Записывает в Desc.StatePath значение UE::StateTree::Editor::PropertyFunctionStateName
587         Записывает в Desc.Category значение NodeStruct->GetMetaData(TEXT("Category"))
589         Если (InFunc(NodeStruct, Desc, FStateTreeDataView(InstanceDataStruct, nullptr)) == EStateTreeVisitor::Break)
591           Возвращает EStateTreeVisitor::Break
598 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749828"></a>

## UStateTreeEditorData::AppendBindablePropertyFunctionStructs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 601 · function

```
void UStateTreeEditorData::AppendBindablePropertyFunctionStructs(TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InOutStructs) const
```

AST · строки 601–608

```
603 Вызывает EnumerateBindablePropertyFunctionNodes([&InOutStructs](const UScriptStruct*, const FStateTreeBindableStructDesc& Desc, const FPropertyBindingDataView) { InOutStructs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)); return EStateTreeVisitor::Continue; })
```

<a id="sym-749829"></a>

## UStateTreeEditorData::AppendBindablePropertyFunctionStructs::__anon7043b9830602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 604 · function

```
UStateTreeEditorData::AppendBindablePropertyFunctionStructs::__anon7043b9830602(const UScriptStruct*, const FStateTreeBindableStructDesc& Desc, const FPropertyBindingDataView)
```

Лямбда AST · строки 604–607

```
603 Захват лямбды — [&InOutStructs]
605 Вызывает InOutStructs.Add(TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc))
606 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749830"></a>

## UStateTreeEditorData::CanCreateParameter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 610 · function

```
bool UStateTreeEditorData::CanCreateParameter(const FGuid StructID) const
```

AST · строки 610–631

```
612 Если (RootParametersGuid == StructID)
614   Возвращает true
617 Объявляет — bool bFoundStructID = false;
619 Вызывает VisitHierarchy([&StructID, &bFoundStructID](UStateTreeState& State, UStateTreeState* ParentState)->EStateTreeVisitor { if (State.Type != EStateTreeStateType::Linked && State.Type != EStateTreeStateType::LinkedAsset && State.Parameters.ID == StructID) { // Linked State parameter is fixed. No promotion is allowed bFoundStructID = true; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
630 Возвращает bFoundStructID
```

<a id="sym-749831"></a>

## UStateTreeEditorData::CanCreateParameter::__anon7043b9830702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 620 · function

```
EStateTreeVisitor UStateTreeEditorData::CanCreateParameter::__anon7043b9830702(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 620–628

```
619 Захват лямбды — [&StructID, &bFoundStructID]
621 Если (State.Type != EStateTreeStateType::Linked && State.Type != EStateTreeStateType::LinkedAsset && State.Parameters.ID == StructID)
624   Записывает в bFoundStructID значение true
625   Возвращает EStateTreeVisitor::Break
627 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749832"></a>

## UStateTreeEditorData::CreateParametersForStruct

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 633 · function

```
void UStateTreeEditorData::CreateParametersForStruct(const FGuid StructID,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

AST · строки 633–662

```
635 Если (InOutCreationDescs.IsEmpty())
637   Завершает вызов без значения
640 Объявляет — UStateTree* StateTree = GetTypedOuter<UStateTree>();
641 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
643 Если (RootParametersGuid == StructID)
645   Вызывает CreateRootProperties(InOutCreationDescs)
646   Вызывает UE::StateTree::Delegates::OnParametersChanged.Broadcast(*StateTree)
647   Вызывает UStateTreeEditingSubsystem::MarkAsPubliclyModified(StateTree)
648   Завершает вызов без значения
651 Вызывает VisitHierarchy([&StructID, StateTree, &InOutCreationDescs](UStateTreeState& State, UStateTreeState* ParentState)->EStateTreeVisitor { if (State.Parameters.ID == StructID) { UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs,State.Parameters.Parameters); UE::StateTree::Delegates::OnStateParametersChanged.Broadcast(*StateTree, State.ID); UStateTreeEditingSubsystem::MarkAsModified(StateTree); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
```

<a id="sym-749833"></a>

## UStateTreeEditorData::CreateParametersForStruct::__anon7043b9830802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 652 · function

```
EStateTreeVisitor UStateTreeEditorData::CreateParametersForStruct::__anon7043b9830802(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 652–661

```
651 Захват лямбды — [&StructID, StateTree, &InOutCreationDescs]
653 Если (State.Parameters.ID == StructID)
655   Вызывает UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs,State.Parameters.Parameters)
656   Вызывает UE::StateTree::Delegates::OnStateParametersChanged.Broadcast(*StateTree, State.ID)
657   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
658   Возвращает EStateTreeVisitor::Break
660 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749834"></a>

## UStateTreeEditorData::OnPropertyBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 664 · function

```
void UStateTreeEditorData::OnPropertyBindingChanged(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

Передаёт управление UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.Broadcast с аргументами InSourcePath, InTargetPath. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.Broadcast(InSourcePath, InTargetPath)
```

<a id="sym-749835"></a>

## UStateTreeEditorData::GetBindableStructByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 669 · function

```
bool UStateTreeEditorData::GetBindableStructByID(const FGuid StructID,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutStructDesc) const
```

AST · строки 669–682

```
671 Вызывает VisitAllNodes([&OutStructDesc, StructID](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == StructID) { OutStructDesc = TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
681 Возвращает OutStructDesc.IsValid()
```

<a id="sym-749836"></a>

## UStateTreeEditorData::GetBindableStructByID::__anon7043b9830902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 672 · function

```
UStateTreeEditorData::GetBindableStructByID::__anon7043b9830902(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 672–679

```
671 Захват лямбды — [&OutStructDesc, StructID]
673 Если (Desc.ID == StructID)
675   Записывает в OutStructDesc значение TInstancedStruct<FStateTreeBindableStructDesc>::Make(Desc)
676   Возвращает EStateTreeVisitor::Break
678 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749837"></a>

## UStateTreeEditorData::GetBindingDataViewByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 684 · function

```
bool UStateTreeEditorData::GetBindingDataViewByID(const FGuid StructID,FPropertyBindingDataView & OutDataView) const
```

AST · строки 684–699

```
686 Объявляет — bool bFound = false;
687 Вызывает VisitAllNodes([&OutDataView, &bFound, StructID](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == StructID) { bFound = true; OutDataView = Value; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
698 Возвращает bFound
```

<a id="sym-749838"></a>

## UStateTreeEditorData::GetBindingDataViewByID::__anon7043b9830a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 688 · function

```
UStateTreeEditorData::GetBindingDataViewByID::__anon7043b9830a02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 688–696

```
687 Захват лямбды — [&OutDataView, &bFound, StructID]
689 Если (Desc.ID == StructID)
691   Записывает в bFound значение true
692   Записывает в OutDataView значение Value
693   Возвращает EStateTreeVisitor::Break
695 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749839"></a>

## UStateTreeEditorData::GetStateByStructID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 701 · function

```
const UStateTreeState * UStateTreeEditorData::GetStateByStructID(const FGuid TargetStructID) const
```

AST · строки 701–717

```
703 Объявляет — const UStateTreeState* Result = nullptr;
705 Вызывает VisitHierarchyNodes([&Result, TargetStructID](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == TargetStructID) { Result = State; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
716 Возвращает Result
```

<a id="sym-749840"></a>

## UStateTreeEditorData::GetStateByStructID::__anon7043b9830b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 706 · function

```
UStateTreeEditorData::GetStateByStructID::__anon7043b9830b02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 706–714

```
705 Захват лямбды — [&Result, TargetStructID]
707 Если (Desc.ID == TargetStructID)
709   Записывает в Result значение State
710   Возвращает EStateTreeVisitor::Break
712 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749841"></a>

## UStateTreeEditorData::GetStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 719 · function

```
const UStateTreeState * UStateTreeEditorData::GetStateByID(const FGuid StateID) const
```

AST · строки 719–722

```
721 Возвращает const_cast<UStateTreeEditorData*>(this)->GetMutableStateByID(StateID)
```

<a id="sym-749842"></a>

## UStateTreeEditorData::GetMutableStateByID

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 724 · function

```
UStateTreeState * UStateTreeEditorData::GetMutableStateByID(const FGuid StateID)
```

AST · строки 724–740

```
726 Объявляет — UStateTreeState* Result = nullptr;
728 Вызывает VisitHierarchy([&Result, &StateID](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.ID == StateID) { Result = &State; return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
739 Возвращает Result
```

<a id="sym-749843"></a>

## UStateTreeEditorData::GetMutableStateByID::__anon7043b9830c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 729 · function

```
UStateTreeEditorData::GetMutableStateByID::__anon7043b9830c02(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 729–737

```
728 Захват лямбды — [&Result, &StateID]
730 Если (State.ID == StateID)
732   Записывает в Result значение &State
733   Возвращает EStateTreeVisitor::Break
736 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749844"></a>

## UStateTreeEditorData::GetAllStructValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 742 · function

```
void UStateTreeEditorData::GetAllStructValues(TMap<FGuid,const FPropertyBindingDataView> & OutAllValues) const
```

AST · строки 742–754

```
744 Вызывает OutAllValues.Reset()
746 Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
747 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
749 Вызывает VisitAllNodes([&OutAllValues](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { OutAllValues.Emplace(Desc.ID, Value); return EStateTreeVisitor::Continue; })
```

<a id="sym-749845"></a>

## UStateTreeEditorData::GetAllStructValues::__anon7043b9830d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 750 · function

```
UStateTreeEditorData::GetAllStructValues::__anon7043b9830d02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 750–753

```
749 Захват лямбды — [&OutAllValues]
751 Вызывает OutAllValues.Emplace(Desc.ID, Value)
752 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749846"></a>

## UStateTreeEditorData::GetAllStructValues

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 756 · function

```
void UStateTreeEditorData::GetAllStructValues(TMap<FGuid,const FStateTreeDataView> & OutAllValues) const
```

AST · строки 756–768

```
758 Вызывает OutAllValues.Reset()
760 Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
761 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
763 Вызывает VisitAllNodes([&OutAllValues](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { OutAllValues.Emplace(Desc.ID, Value); return EStateTreeVisitor::Continue; })
```

<a id="sym-749847"></a>

## UStateTreeEditorData::GetAllStructValues::__anon7043b9830e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 764 · function

```
UStateTreeEditorData::GetAllStructValues::__anon7043b9830e02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 764–767

```
763 Захват лямбды — [&OutAllValues]
765 Вызывает OutAllValues.Emplace(Desc.ID, Value)
766 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749848"></a>

## UStateTreeEditorData::ReparentStates

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 770 · function

```
void UStateTreeEditorData::ReparentStates()
```

AST · строки 770–789

```
772 Вызывает VisitHierarchy([TreeData = this](UStateTreeState& State, UStateTreeState* ParentState) mutable { UObject* ExpectedOuter = ParentState ? Cast<UObject>(ParentState) : Cast<UObject>(TreeData); if (State.GetOuter() != ExpectedOuter) { UE_LOGF(LogStateTreeEditor, Log, "%ls: Fixing outer on state %ls.", *TreeData->GetFullName(), *GetNameSafe(&State)); State.Rename(nullptr, ExpectedOuter, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } if (State.Parent != ParentState) { UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>()); State.Parent = ParentState; } return EStateTreeVisitor::Continue; })
```

<a id="sym-749849"></a>

## UStateTreeEditorData::ReparentStates::__anon7043b9830f02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 773 · function

```
UStateTreeEditorData::ReparentStates::__anon7043b9830f02(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 773–788

```
772 Захват лямбды — [TreeData = this]
774 Объявляет — UObject* ExpectedOuter = ParentState ? Cast<UObject>(ParentState) : Cast<UObject>(TreeData);
775 Если (State.GetOuter() != ExpectedOuter)
777   Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Fixing outer on state %ls.", *TreeData->GetFullName(), *GetNameSafe(&State))
778   Вызывает State.Rename(nullptr, ExpectedOuter, REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
781 Если (State.Parent != ParentState)
783   Вызывает UStateTreeEditingSubsystem::MarkAsModified(TreeData->GetTypedOuter<UStateTree>())
784   Записывает в State.Parent значение ParentState
787 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749850"></a>

## UStateTreeEditorData::CreateRootProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 791 · function

```
void UStateTreeEditorData::CreateRootProperties(TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

AST · строки 791–795

```
793 Вызывает UE::PropertyBinding::CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs, RootParameterPropertyBag)
794 Вызывает UStateTreeEditingSubsystem::MarkAsPubliclyModified(GetTypedOuter<UStateTree>())
```

<a id="sym-749851"></a>

## UStateTreeEditorData::FixObjectNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 797 · function

```
void UStateTreeEditorData::FixObjectNodes()
```

AST · строки 797–876

```
804 Объявляет — TSet<UObject*> SeenObjects;
805 Объявляет — bool bDirty = false;
806 Вызывает VisitHierarchy([&SeenObjects, &bDirty](UStateTreeState& State, UStateTreeState* ParentState) mutable { // Enter conditions for (FStateTreeEditorNode& Node : State.EnterConditions) { if (Node.FixObjectInstances(SeenObjects, &State)) { bDirty = true; } } // Consideration Utilities for (FStateTreeEditorNode& Node : State.Considerations) { if (Node.FixObjectInstances(SeenObjects, &State)) { bDirty = true; } } // Tasks for (FStateTreeEditorNode& Node : State.Tasks) { if (Node.FixObjectInstances(SeenObjects, &State)) { bDirty = true; } } if (State.SingleTask.FixObjectInstances(SeenObjects, &State)) { bDirty = true; } // Transitions for (FStateTreeTransition& Transition : State.Transitions) { for (FStateTreeEditorNode& Node : Transition.Conditions) { if (Node.FixObjectInstances(SeenObjects, &State)) { bDirty = true; } } } return EStateTreeVisitor::Continue; })
856 Перебор — for (FStateTreeEditorNode& Node : Evaluators)
858   Если (Node.FixObjectInstances(SeenObjects, this))
860     Записывает в bDirty значение true
864 Перебор — for (FStateTreeEditorNode& Node : GlobalTasks)
866   Если (Node.FixObjectInstances(SeenObjects, this))
868     Записывает в bDirty значение true
872 Если (bDirty)
874   Вызывает UStateTreeEditingSubsystem::MarkAsModified(GetTypedOuter<UStateTree>())
```

<a id="sym-749852"></a>

## UStateTreeEditorData::FixObjectNodes::__anon7043b9831002

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 807 · function

```
UStateTreeEditorData::FixObjectNodes::__anon7043b9831002(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 807–854

```
806 Захват лямбды — [&SeenObjects, &bDirty]
810 Перебор — for (FStateTreeEditorNode& Node : State.EnterConditions)
812   Если (Node.FixObjectInstances(SeenObjects, &State))
814     Записывает в bDirty значение true
819 Перебор — for (FStateTreeEditorNode& Node : State.Considerations)
821   Если (Node.FixObjectInstances(SeenObjects, &State))
823     Записывает в bDirty значение true
828 Перебор — for (FStateTreeEditorNode& Node : State.Tasks)
830   Если (Node.FixObjectInstances(SeenObjects, &State))
832     Записывает в bDirty значение true
836 Если (State.SingleTask.FixObjectInstances(SeenObjects, &State))
838   Записывает в bDirty значение true
842 Перебор — for (FStateTreeTransition& Transition : State.Transitions)
844   Перебор — for (FStateTreeEditorNode& Node : Transition.Conditions)
846     Если (Node.FixObjectInstances(SeenObjects, &State))
848       Записывает в bDirty значение true
853 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749853"></a>

## UStateTreeEditorData::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 878 · function

```
FText UStateTreeEditorData::GetNodeDescription(const FStateTreeEditorNode & Node,const EStateTreeNodeFormatting Formatting) const
```

AST · строки 878–908

```
880 Если (const FStateTreeNodeBase* NodePtr = Node.GetNode().GetPtr<FStateTreeNodeBase>())
883   Если (!NodePtr->Name.IsNone())
885     Возвращает FText::FromName(NodePtr->Name)
889   Объявляет — const FStateTreeBindingLookup BindingLookup(this);
890   Объявляет — const FStateTreeDataView InstanceData = Node.GetInstance();
891   Если (InstanceData.IsValid())
894     Объявляет — const FText Description = NodePtr->GetDescription(Node.ID, InstanceData, BindingLookup, Formatting);
895     Если (!Description.IsEmpty())
897       Возвращает Description
902   Вызывает check(Node.GetNode().GetScriptStruct())
903   Возвращает Node.GetNode().GetScriptStruct()->GetDisplayNameText()
907 Возвращает LOCTEXT("EmptyNode", "None")
```

<a id="sym-749854"></a>

## UStateTreeEditorData::FixDuplicateIDs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 910 · function

```
void UStateTreeEditorData::FixDuplicateIDs()
```

AST · строки 910–1074

```
914 Объявляет — TSet<FGuid> FoundNodeIDs;
915 Объявляет — bool bDirty = false;
918 Цикл — for (int32 Index = 0; Index < Evaluators.Num(); Index++)
920   Объявляет — FStateTreeEditorNode& Node = Evaluators[Index];
921   Если (const FStateTreeEvaluatorBase* Evaluator = Node.GetNode().GetPtr<FStateTreeEvaluatorBase>())
923     Объявляет — const FGuid OldID = Node.ID;
924     Если (FoundNodeIDs.Contains(Node.ID))
926       Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(*this, TEXT("Evaluators"), Index)
928       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Evaluator '%ls' with duplicate ID, changing ID:%ls to ID:%ls.", *GetFullName(), *Node.GetName().ToString(), *OldID.ToString(), *Node.ID.ToString())
930       Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
931       Записывает в bDirty значение true
933     Вызывает FoundNodeIDs.Add(Node.ID)
938 Цикл — for (int32 Index = 0; Index < GlobalTasks.Num(); Index++)
940   Объявляет — FStateTreeEditorNode& Node = GlobalTasks[Index];
941   Если (const FStateTreeTaskBase* Task = Node.GetNode().GetPtr<FStateTreeTaskBase>())
943     Объявляет — const FGuid OldID = Node.ID;
944     Если (FoundNodeIDs.Contains(Node.ID))
946       Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(*this, TEXT("GlobalTasks"), Index)
948       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found GlobalTask '%ls' with duplicate ID, changing ID:%ls to ID:%ls.", *GetFullName(), *Node.GetName().ToString(), *OldID.ToString(), *Node.ID.ToString())
950       Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
951       Записывает в bDirty значение true
953     Вызывает FoundNodeIDs.Add(Node.ID)
957 Вызывает VisitHierarchy([&bDirty, &FoundNodeIDs, &EditorBindings = EditorBindings, &Self = *this](UStateTreeState& State, UStateTreeState* ParentState) { // Enter conditions for (int32 Index = 0; Index < State.EnterConditions.Num(); Index++) { FStateTreeEditorNode& Node = State.EnterConditions[Index]; if (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>()) { const FGuid OldID = Node.ID; bool bIsAlreadyInSet = false; FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet); if (bIsAlreadyInSet) { Node.ID = UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("EnterConditions"), Index); UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Enter Condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString()); EditorBindings.CopyBindings(OldID, Node.ID); bDirty = true; } } } // Consideration Utilities for (int32 Index = 0; Index < State.Considerations.Num(); Index++) { FStateTreeEditorNode& Node = State.Considerations[Index]; if (const FStateTreeConsiderationBase* Cond = Node.GetNode().GetPtr<FStateTreeConsiderationBase>()) { const FGuid OldID = Node.ID; bool bIsAlreadyInSet = false; FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet); if (bIsAlreadyInSet) { Node.ID = UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("Consideration"), Index); UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Consideration '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString()); EditorBindings.CopyBindings(OldID, Node.ID); bDirty = true; } } } // Tasks for (int32 Index = 0; Index < State.Tasks.Num(); Index++) { FStateTreeEditorNode& Node = State.Tasks[Index]; if (const FStateTreeTaskBase* Task = Node.GetNode().GetPtr<FStateTreeTaskBase>()) { const FGuid OldID = Node.ID; bool bIsAlreadyInSet = false; FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet); if (bIsAlreadyInSet) { Node.ID = UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("Tasks"), Index); UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Task '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString()); EditorBindings.CopyBindings(OldID, Node.ID); bDirty = true; } } } if (FStateTreeTaskBase* Task = State.SingleTask.GetNode().GetPtr<FStateTreeTaskBase>()) { const FGuid OldID = State.SingleTask.ID; bool bIsAlreadyInSet = false; FoundNodeIDs.Add(State.SingleTask.ID, &bIsAlreadyInSet); if (bIsAlreadyInSet) { State.SingleTask.ID = UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("SingleTask"), 0); UE_LOGF(LogStateTreeEditor, Log, "%ls: Found enter condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *State.SingleTask.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *State.SingleTask.ID.ToString()); EditorBindings.CopyBindings(OldID, State.SingleTask.ID); bDirty = true; } } // Transitions for (int32 TransitionIndex = 0; TransitionIndex < State.Transitions.Num(); TransitionIndex++) { FStateTreeTransition& Transition = State.Transitions[TransitionIndex]; for (int32 Index = 0; Index < Transition.Conditions.Num(); Index++) { FStateTreeEditorNode& Node = Transition.Conditions[Index]; if (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>()) { const FGuid OldID = Node.ID; bool bIsAlreadyInSet = false; FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet); if (bIsAlreadyInSet) { Node.ID = UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("TransitionConditions"), ((uint64)TransitionIndex << 32) | (uint64)Index); UE_LOGF(LogStateTreeEditor, Log, "%ls: Found transition condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString()); EditorBindings.CopyBindings(OldID, Node.ID); bDirty = true; } } } } return EStateTreeVisitor::Continue; })
1070 Если (bDirty)
1072   Вызывает UStateTreeEditingSubsystem::MarkAsModified(GetTypedOuter<UStateTree>())
```

<a id="sym-749855"></a>

## UStateTreeEditorData::FixDuplicateIDs::__anon7043b9831102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 958 · function

```
UStateTreeEditorData::FixDuplicateIDs::__anon7043b9831102(UStateTreeState& State, UStateTreeState* ParentState)
```

Лямбда AST · строки 958–1068

```
957 Захват лямбды — [&bDirty, &FoundNodeIDs, &EditorBindings = EditorBindings, &Self = *this]
960 Цикл — for (int32 Index = 0; Index < State.EnterConditions.Num(); Index++)
962   Объявляет — FStateTreeEditorNode& Node = State.EnterConditions[Index];
963   Если (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>())
965     Объявляет — const FGuid OldID = Node.ID;
967     Объявляет — bool bIsAlreadyInSet = false;
968     Вызывает FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet)
969     Если (bIsAlreadyInSet)
971       Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("EnterConditions"), Index)
973       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Enter Condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString())
975       Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
976       Записывает в bDirty значение true
982 Цикл — for (int32 Index = 0; Index < State.Considerations.Num(); Index++)
984   Объявляет — FStateTreeEditorNode& Node = State.Considerations[Index];
985   Если (const FStateTreeConsiderationBase* Cond = Node.GetNode().GetPtr<FStateTreeConsiderationBase>())
987     Объявляет — const FGuid OldID = Node.ID;
989     Объявляет — bool bIsAlreadyInSet = false;
990     Вызывает FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet)
991     Если (bIsAlreadyInSet)
993       Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("Consideration"), Index)
995       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Consideration '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString())
997       Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
998       Записывает в bDirty значение true
1004 Цикл — for (int32 Index = 0; Index < State.Tasks.Num(); Index++)
1006   Объявляет — FStateTreeEditorNode& Node = State.Tasks[Index];
1007   Если (const FStateTreeTaskBase* Task = Node.GetNode().GetPtr<FStateTreeTaskBase>())
1009     Объявляет — const FGuid OldID = Node.ID;
1011     Объявляет — bool bIsAlreadyInSet = false;
1012     Вызывает FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet)
1013     Если (bIsAlreadyInSet)
1015       Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("Tasks"), Index)
1017       Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found Task '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString())
1019       Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
1020       Записывает в bDirty значение true
1025 Если (FStateTreeTaskBase* Task = State.SingleTask.GetNode().GetPtr<FStateTreeTaskBase>())
1027   Объявляет — const FGuid OldID = State.SingleTask.ID;
1029   Объявляет — bool bIsAlreadyInSet = false;
1030   Вызывает FoundNodeIDs.Add(State.SingleTask.ID, &bIsAlreadyInSet)
1031   Если (bIsAlreadyInSet)
1033     Записывает в State.SingleTask.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("SingleTask"), 0)
1035     Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found enter condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *State.SingleTask.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *State.SingleTask.ID.ToString())
1037     Вызывает EditorBindings.CopyBindings(OldID, State.SingleTask.ID)
1038     Записывает в bDirty значение true
1043 Цикл — for (int32 TransitionIndex = 0; TransitionIndex < State.Transitions.Num(); TransitionIndex++)
1045   Объявляет — FStateTreeTransition& Transition = State.Transitions[TransitionIndex];
1046   Цикл — for (int32 Index = 0; Index < Transition.Conditions.Num(); Index++)
1048     Объявляет — FStateTreeEditorNode& Node = Transition.Conditions[Index];
1049     Если (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>())
1051       Объявляет — const FGuid OldID = Node.ID;
1052       Объявляет — bool bIsAlreadyInSet = false;
1053       Вызывает FoundNodeIDs.Add(Node.ID, &bIsAlreadyInSet)
1054       Если (bIsAlreadyInSet)
1056         Записывает в Node.ID значение UE::StateTree::PropertyHelpers::MakeDeterministicID(State, TEXT("TransitionConditions"), ((uint64)TransitionIndex << 32) | (uint64)Index)
1058         Вызывает UE_LOGF(LogStateTreeEditor, Log, "%ls: Found transition condition '%ls' with duplicate ID on state '%ls', changing ID:%ls to ID:%ls.", *Self.GetFullName(), *Node.GetName().ToString(), *GetNameSafe(&State), *OldID.ToString(), *Node.ID.ToString())
1060         Вызывает EditorBindings.CopyBindings(OldID, Node.ID)
1061         Записывает в bDirty значение true
1067 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749856"></a>

## UStateTreeEditorData::DuplicateIDs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1076 · function

```
void UStateTreeEditorData::DuplicateIDs()
```

AST · строки 1076–1177

```
1078 Объявляет — TMap<FGuid, FGuid> OldToNewIDs;
1082 Объявляет — auto AddId = [&OldToNewIDs](const FGuid& OldID, bool bTestIfContains) { ensureAlwaysMsgf(bTestIfContains == false || !OldToNewIDs.Contains(OldID), TEXT("The id is duplicated and FixDuplicateIDs failed to fix it.")); if (OldID.IsValid()) { const FGuid NewID = FGuid::NewGuid(); OldToNewIDs.Add(OldID, NewID); } };
1093 Вызывает VisitAllNodes([&AddId](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (State) { AddId(State->ID, false); AddId(State->GetEventID(), false); } // Schema should not be included in OldToNewIDs if(Desc.DataSource != EStateTreeBindableStructSource::Context) { AddId(Desc.ID, true); } return EStateTreeVisitor::Continue; })
1113 Объявляет — bool bDirty = false;
1114 Объявляет — TArray<const UObject*> ObjectToSearch;
1115 Объявляет — TSet<const UObject*> ObjectSearched;
1116 Вызывает ObjectToSearch.Add(this)
1117 Вызывает ObjectSearched.Add(this)
1118 Цикл с условием — while (ObjectToSearch.Num())
1120   Объявляет — const UObject* CurrentObject = ObjectToSearch.Pop();
1121   Цикл — for (TPropertyValueIterator<FProperty> It(CurrentObject->GetClass(), CurrentObject, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
1123     Объявляет — const FProperty* Property = It.Key();
1124     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1126       Если (StructProperty->Struct == TBaseStructure<FGuid>::Get())
1129         Вызывает It.SkipRecursiveProperty()
1133         Объявляет — FGuid* GuidValue = static_cast<FGuid*>(const_cast<void*>(It.Value()));
1134         Если (FGuid* NewGuidValue = OldToNewIDs.Find(*GuidValue))
1136           Если (*GuidValue != *NewGuidValue)
1138             Записывает в *GuidValue значение *NewGuidValue
1139             Записывает в bDirty значение true
1144     Иначе
1144       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
1146         Если (const UObject* ObjectValue = ObjectProperty->GetPropertyValue(It.Value()))
1148           Если (!ObjectSearched.Contains(ObjectValue))
1151             Объявляет — bool bAddObject = false;
1152             Если (Property->HasAllPropertyFlags(CPF_ExportObject) && ObjectValue->GetClass()->HasAllClassFlags(CLASS_EditInlineNew))
1154               Записывает в bAddObject значение true
1156             Иначе
1156               Если (Property->HasAllPropertyFlags(CPF_InstancedReference))
1158                 Записывает в bAddObject значение true
1161             Если (bAddObject)
1163               Вызывает ObjectSearched.Add(ObjectValue)
1164               Вызывает ObjectToSearch.Add(ObjectValue)
1172 Если (bDirty)
1174   Вызывает UStateTreeEditingSubsystem::MarkAsModified(GetTypedOuter<UStateTree>())
```

<a id="sym-749857"></a>

## UStateTreeEditorData::DuplicateIDs::__anon7043b9831202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1083 · function

```
UStateTreeEditorData::DuplicateIDs::__anon7043b9831202(const FGuid& OldID, bool bTestIfContains)
```

Лямбда AST · строки 1083–1091

```
1082 Захват лямбды — [&OldToNewIDs]
1084 Вызывает ensureAlwaysMsgf(bTestIfContains == false || !OldToNewIDs.Contains(OldID), TEXT("The id is duplicated and FixDuplicateIDs failed to fix it."))
1086 Если (OldID.IsValid())
1088   Объявляет — const FGuid NewID = FGuid::NewGuid();
1089   Вызывает OldToNewIDs.Add(OldID, NewID)
```

<a id="sym-749858"></a>

## UStateTreeEditorData::DuplicateIDs::__anon7043b9831302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1094 · function

```
UStateTreeEditorData::DuplicateIDs::__anon7043b9831302(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 1094–1108

```
1093 Захват лямбды — [&AddId]
1095 Если (State)
1097   Вызывает AddId(State->ID, false)
1098   Вызывает AddId(State->GetEventID(), false)
1102 Если (Desc.DataSource != EStateTreeBindableStructSource::Context)
1104   Вызывает AddId(Desc.ID, true)
1107 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749859"></a>

## UStateTreeEditorData::UpdateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1179 · function

```
void UStateTreeEditorData::UpdateBindings()
```

AST · строки 1179–1228

```
1181 Объявляет — TMap<FGuid, const FStateTreeDataView> AllValues;
1182 Вызывает GetAllStructValues(AllValues)
1184 Объявляет — TArray<TNotNull<const UStruct*>, TInlineAllocator<32>> BindingsDependentStructs;
1186 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
1188 Объявляет — auto UpdateBindingPathAndAddDependencies = [&AllValues, &Indirections, &BindingsDependentStructs](FPropertyBindingPath& InBindingPath) { constexpr bool bHandleRedirects = true; constexpr FString* Error = nullptr; // For failed to resolve bindings, we need to log dependency on structs found so far constexpr bool bResetIndirectionsIfFailed = false; if (AllValues.Contains(InBindingPath.GetStructID())) { // Will reset Indirection if (InBindingPath.ResolveIndirectionsWithValue(AllValues[InBindingPath.GetStructID()], Indirections, Error, bHandleRedirects, bResetIndirectionsIfFailed)) { InBindingPath.UpdateSegmentsFromIndirections(Indirections); } for (const FPropertyBindingPathIndirection& Indirection : Indirections) { if (const UStruct* InstanceStruct = Indirection.GetInstanceStruct()) { BindingsDependentStructs.Emplace(InstanceStruct); } if (const UStruct* ContainerStruct = Indirection.GetContainerStruct()) { BindingsDependentStructs.Emplace(ContainerStruct); } } } };
1219 Перебор — for (FPropertyBindingBinding& Binding : EditorBindings.GetMutableBindings())
1221   Вызывает UpdateBindingPathAndAddDependencies(Binding.GetMutableSourcePath())
1222   Вызывает UpdateBindingPathAndAddDependencies(Binding.GetMutableTargetPath())
1225 Вызывает EditorBindings.CacheDependency(BindingsDependentStructs)
1227 Вызывает UE::StateTree::Delegates::Private::OnStateTreeEditorBindingUpdated.ExecuteIfBound(this)
```

<a id="sym-749860"></a>

## UStateTreeEditorData::UpdateBindings::__anon7043b9831402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1189 · function

```
UStateTreeEditorData::UpdateBindings::__anon7043b9831402(FPropertyBindingPath& InBindingPath)
```

Лямбда AST · строки 1189–1217

```
1188 Захват лямбды — [&AllValues, &Indirections, &BindingsDependentStructs]
1190 Объявляет — constexpr bool bHandleRedirects = true;
1191 Объявляет — constexpr FString* Error = nullptr;
1194 Объявляет — constexpr bool bResetIndirectionsIfFailed = false;
1196 Если (AllValues.Contains(InBindingPath.GetStructID()))
1199   Если (InBindingPath.ResolveIndirectionsWithValue(AllValues[InBindingPath.GetStructID()], Indirections, Error, bHandleRedirects, bResetIndirectionsIfFailed))
1201     Вызывает InBindingPath.UpdateSegmentsFromIndirections(Indirections)
1204   Перебор — for (const FPropertyBindingPathIndirection& Indirection : Indirections)
1206     Если (const UStruct* InstanceStruct = Indirection.GetInstanceStruct())
1208       Вызывает BindingsDependentStructs.Emplace(InstanceStruct)
1211     Если (const UStruct* ContainerStruct = Indirection.GetContainerStruct())
1213       Вызывает BindingsDependentStructs.Emplace(ContainerStruct)
```

<a id="sym-749861"></a>

## UStateTreeEditorData::RemoveInvalidBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1230 · function

```
void UStateTreeEditorData::RemoveInvalidBindings()
```

AST · строки 1230–1245

```
1232 Объявляет — TMap<FGuid, const FPropertyBindingDataView> AllStructValues;
1233 Вызывает GetAllStructValues(AllStructValues)
1235 Объявляет — FPropertyBindingBindingCollection::EInvalidBindingCriteria Criteria = FPropertyBindingBindingCollection::EInvalidBindingCriteria::RemoveMissingTargetStruct | FPropertyBindingBindingCollection::EInvalidBindingCriteria::RemoveFailedToResolveTargetPath;
1239 Если (UE::StateTree::Editor::CVarAutoRemoveSourcePathInvalidPropertyBindings->GetBool())
1241   Обновляет Criteria операцией |= с FPropertyBindingBindingCollection::EInvalidBindingCriteria::RemoveFailedToResolveSourcePath
1244 Вызывает EditorBindings.RemoveInvalidBindings(AllStructValues, Criteria)
```

<a id="sym-749862"></a>

## UStateTreeEditorData::CallPostLoadOnNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1247 · function

```
void UStateTreeEditorData::CallPostLoadOnNodes()
```

AST · строки 1247–1266

```
1249 Перебор — for (FStateTreeEditorNode& EvaluatorEditorNode : Evaluators)
1251   Если (FStateTreeNodeBase* EvaluatorNode = EvaluatorEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
1253     Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(EvaluatorEditorNode, *this)
1254     Вызывает EvaluatorNode->PostLoad(EvaluatorEditorNode.GetInstance())
1258 Перебор — for (FStateTreeEditorNode& GlobalTaskEditorNode : GlobalTasks)
1260   Если (FStateTreeNodeBase* GlobalTaskNode = GlobalTaskEditorNode.GetNode().GetPtr<FStateTreeNodeBase>())
1262     Вызывает UE::StateTreeEditor::EditorNodeUtils::ConditionalUpdateNodeInstanceData(GlobalTaskEditorNode, *this)
1263     Вызывает GlobalTaskNode->PostLoad(GlobalTaskEditorNode.GetInstance())
```

<a id="sym-749863"></a>

## UStateTreeEditorData::VisitStateNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1268 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitStateNodes(const UStateTreeState & State,TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 1268–1564

```
1270 Объявляет — auto VisitFuncNodes = [&InFunc, &State, this](const FGuid StructID, const FName NodeName) { const FString StatePath = FString::Printf(TEXT("%s/%s"), *State.GetPath(), *NodeName.ToString()); return VisitStructBoundPropertyFunctions(StructID, StatePath, [&InFunc, &State](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value) { return InFunc(&State, Desc, Value); }); };
1279 Объявляет — bool bContinue = true;
1281 Объявляет — const FString StatePath = State.GetPath();
1283 Если (bContinue)
1285   Вызывает check(State.Parameters.ID.IsValid())
1287   Если (VisitFuncNodes(State.Parameters.ID, UE::StateTree::Editor::ParametersNodeName) == EStateTreeVisitor::Break)
1289     Записывает в bContinue значение false
1291   Иначе
1293     Объявляет — FStateTreeBindableStructDesc Desc;
1294     Записывает в Desc.StatePath значение StatePath
1295     Записывает в Desc.Struct значение State.Parameters.Parameters.GetPropertyBagStruct()
1296     Записывает в Desc.Name значение FName("Parameters")
1297     Записывает в Desc.ID значение State.Parameters.ID
1298     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::StateParameter
1300     Если (InFunc(&State, Desc, FStateTreeDataView(const_cast<FInstancedPropertyBag&>(State.Parameters.Parameters).GetMutableValue())) == EStateTreeVisitor::Break)
1302       Записывает в bContinue значение false
1307 Объявляет — const FString StatePathWithConditions = StatePath + TEXT("/EnterConditions");
1309 Если (bContinue)
1311   Если (State.bHasRequiredEventToEnter )
1313     Объявляет — FStateTreeBindableStructDesc Desc;
1314     Записывает в Desc.StatePath значение StatePathWithConditions
1315     Записывает в Desc.Struct значение FStateTreeEvent::StaticStruct()
1316     Записывает в Desc.Name значение FName("Enter Event")
1317     Записывает в Desc.ID значение State.GetEventID()
1318     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::StateEvent
1320     Если (InFunc(&State, Desc, FStateTreeDataView(FStructView::Make(const_cast<UStateTreeState&>(State).RequiredEventToEnter.GetTemporaryEvent()))) == EStateTreeVisitor::Break)
1322       Записывает в bContinue значение false
1327 Если (bContinue)
1330   Перебор — for (const FStateTreeEditorNode& Node : State.EnterConditions)
1332     Если (VisitFuncNodes(Node.ID, Node.GetName()) == EStateTreeVisitor::Break)
1334       Записывает в bContinue значение false
1335       Выходит из ближайшего цикла или switch — break;
1337     Иначе
1337       Если (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>())
1339         Объявляет — FStateTreeBindableStructDesc Desc;
1340         Записывает в Desc.StatePath значение StatePathWithConditions
1341         Записывает в Desc.Struct значение Cond->GetInstanceDataType()
1342         Записывает в Desc.Name значение Node.GetName()
1343         Записывает в Desc.ID значение Node.ID
1344         Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Condition
1346         Если (InFunc(&State, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1348           Записывает в bContinue значение false
1349           Выходит из ближайшего цикла или switch — break;
1352         Объявляет — FStateTreeBindableStructDesc NodeDesc;
1353         Записывает в NodeDesc.StatePath значение StatePathWithConditions
1354         Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1355         Записывает в NodeDesc.Name значение Node.GetName()
1356         Записывает в NodeDesc.ID значение Node.GetNodeID()
1357         Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Condition
1359         Если (InFunc(&State, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1361           Записывает в bContinue значение false
1362           Выходит из ближайшего цикла или switch — break;
1367 Если (bContinue)
1369   Объявляет — const FString StatePathWithConsiderations = StatePath + TEXT("/Considerations");
1371   Перебор — for (const FStateTreeEditorNode& Node : State.Considerations)
1373     Если (VisitFuncNodes(Node.ID, Node.GetName()) == EStateTreeVisitor::Break)
1375       Записывает в bContinue значение false
1376       Выходит из ближайшего цикла или switch — break;
1378     Иначе
1378       Если (const FStateTreeConsiderationBase* Consideration = Node.GetNode().GetPtr<FStateTreeConsiderationBase>())
1380         Объявляет — FStateTreeBindableStructDesc Desc;
1381         Записывает в Desc.StatePath значение StatePathWithConsiderations
1382         Записывает в Desc.Struct значение Consideration->GetInstanceDataType()
1383         Записывает в Desc.Name значение Node.GetName()
1384         Записывает в Desc.ID значение Node.ID
1385         Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Consideration
1387         Если (InFunc(&State, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1389           Записывает в bContinue значение false
1390           Выходит из ближайшего цикла или switch — break;
1393         Объявляет — FStateTreeBindableStructDesc NodeDesc;
1394         Записывает в NodeDesc.StatePath значение StatePathWithConsiderations
1395         Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1396         Записывает в NodeDesc.Name значение Node.GetName()
1397         Записывает в NodeDesc.ID значение Node.GetNodeID()
1398         Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Consideration
1400         Если (InFunc(&State, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1402           Записывает в bContinue значение false
1403           Выходит из ближайшего цикла или switch — break;
1408 Если (bContinue)
1411   Перебор — for (const FStateTreeEditorNode& Node : State.Tasks)
1413     Если (VisitFuncNodes(Node.ID, Node.GetName()) == EStateTreeVisitor::Break)
1415       Записывает в bContinue значение false
1416       Выходит из ближайшего цикла или switch — break;
1418     Иначе
1418       Если (const FStateTreeTaskBase* Task = Node.GetNode().GetPtr<FStateTreeTaskBase>())
1420         Объявляет — FStateTreeBindableStructDesc Desc;
1421         Записывает в Desc.StatePath значение StatePath
1422         Записывает в Desc.Struct значение Task->GetInstanceDataType()
1423         Записывает в Desc.Name значение Node.GetName()
1424         Записывает в Desc.ID значение Node.ID
1425         Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Task
1427         Если (InFunc(&State, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1429           Записывает в bContinue значение false
1430           Выходит из ближайшего цикла или switch — break;
1433         Объявляет — FStateTreeBindableStructDesc NodeDesc;
1434         Записывает в NodeDesc.StatePath значение StatePath
1435         Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1436         Записывает в NodeDesc.Name значение Node.GetName()
1437         Записывает в NodeDesc.ID значение Node.GetNodeID()
1438         Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Task
1440         Если (InFunc(&State, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1442           Записывает в bContinue значение false
1443           Выходит из ближайшего цикла или switch — break;
1448 Если (bContinue)
1450   Если (const FStateTreeTaskBase* Task = State.SingleTask.GetNode().GetPtr<FStateTreeTaskBase>())
1452     Если (VisitFuncNodes(State.SingleTask.ID, State.SingleTask.GetName()) == EStateTreeVisitor::Break)
1454       Записывает в bContinue значение false
1456     Иначе
1458       Объявляет — FStateTreeBindableStructDesc Desc;
1459       Записывает в Desc.StatePath значение StatePath
1460       Записывает в Desc.Struct значение Task->GetInstanceDataType()
1461       Записывает в Desc.Name значение State.SingleTask.GetName()
1462       Записывает в Desc.ID значение State.SingleTask.ID
1463       Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Task
1465       Если (InFunc(&State, Desc, State.SingleTask.GetInstance()) == EStateTreeVisitor::Break)
1467         Записывает в bContinue значение false
1470       Объявляет — FStateTreeBindableStructDesc NodeDesc;
1471       Записывает в NodeDesc.StatePath значение StatePath
1472       Записывает в NodeDesc.Struct значение State.SingleTask.GetNode().GetScriptStruct()
1473       Записывает в NodeDesc.Name значение State.SingleTask.GetName()
1474       Записывает в NodeDesc.ID значение State.SingleTask.GetNodeID()
1475       Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Task
1477       Если (InFunc(&State, NodeDesc, State.SingleTask.GetNode()) == EStateTreeVisitor::Break)
1479         Записывает в bContinue значение false
1485 Если (bContinue)
1488   Цикл — for (int32 TransitionIndex = 0; TransitionIndex < State.Transitions.Num(); TransitionIndex++)
1490     Объявляет — const FStateTreeTransition& Transition = State.Transitions[TransitionIndex];
1491     Объявляет — const FString StatePathWithTransition = StatePath + FString::Printf(TEXT("/Transition[%d]"), TransitionIndex);
1494     Объявляет — FStateTreeBindableStructDesc Desc;
1495     Записывает в Desc.StatePath значение StatePathWithTransition
1496     Записывает в Desc.Struct значение FStateTreeTransition::StaticStruct()
1497     Записывает в Desc.Name значение FName(TEXT("Transition"))
1498     Записывает в Desc.ID значение Transition.ID
1499     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Transition
1501     Если (InFunc(&State, Desc, FStateTreeDataView(FStructView::Make(const_cast<FStateTreeTransition&>(Transition)))) == EStateTreeVisitor::Break)
1503       Записывает в bContinue значение false
1504       Выходит из ближайшего цикла или switch — break;
1508     Если (Transition.Trigger == EStateTreeTransitionTrigger::OnEvent)
1510       Объявляет — FStateTreeBindableStructDesc Desc;
1511       Записывает в Desc.StatePath значение StatePathWithTransition
1512       Записывает в Desc.Struct значение FStateTreeEvent::StaticStruct()
1513       Записывает в Desc.Name значение FName(TEXT("Transition Event"))
1514       Записывает в Desc.ID значение Transition.GetEventID()
1515       Записывает в Desc.DataSource значение EStateTreeBindableStructSource::TransitionEvent
1517       Если (InFunc(&State, Desc, FStateTreeDataView(FStructView::Make(const_cast<FStateTreeTransition&>(Transition).RequiredEvent.GetTemporaryEvent()))) == EStateTreeVisitor::Break)
1519         Записывает в bContinue значение false
1520         Выходит из ближайшего цикла или switch — break;
1524     Перебор — for (const FStateTreeEditorNode& Node : Transition.Conditions)
1526       Если (VisitFuncNodes(Node.ID, Node.GetName()) == EStateTreeVisitor::Break)
1528         Записывает в bContinue значение false
1529         Выходит из ближайшего цикла или switch — break;
1531       Иначе
1531         Если (const FStateTreeConditionBase* Cond = Node.GetNode().GetPtr<FStateTreeConditionBase>())
1533           Объявляет — FStateTreeBindableStructDesc Desc;
1534           Записывает в Desc.StatePath значение StatePathWithTransition
1535           Записывает в Desc.Struct значение Cond->GetInstanceDataType()
1536           Записывает в Desc.Name значение Node.GetName()
1537           Записывает в Desc.ID значение Node.ID
1538           Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Condition
1540           Если (InFunc(&State, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1542             Записывает в bContinue значение false
1543             Выходит из ближайшего цикла или switch — break;
1546           Объявляет — FStateTreeBindableStructDesc NodeDesc;
1547           Записывает в NodeDesc.StatePath значение StatePathWithTransition
1548           Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1549           Записывает в NodeDesc.Name значение Node.GetName()
1550           Записывает в NodeDesc.ID значение Node.GetNodeID()
1551           Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Condition
1553           Если (InFunc(&State, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1555             Записывает в bContinue значение false
1556             Выходит из ближайшего цикла или switch — break;
1563 Возвращает bContinue ? EStateTreeVisitor::Continue : EStateTreeVisitor::Break
```

<a id="sym-749864"></a>

## UStateTreeEditorData::VisitStateNodes::__anon7043b9831502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1271 · function

```
UStateTreeEditorData::VisitStateNodes::__anon7043b9831502(const FGuid StructID, const FName NodeName)
```

Лямбда AST · строки 1271–1277

```
1270 Захват лямбды — [&InFunc, &State, this]
1272 Объявляет — const FString StatePath = FString::Printf(TEXT("%s/%s"), *State.GetPath(), *NodeName.ToString());
1273 Возвращает VisitStructBoundPropertyFunctions(StructID, StatePath, [&InFunc, &State](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value) { return InFunc(&State, Desc, Value); })
```

<a id="sym-749865"></a>

## UStateTreeEditorData::VisitStateNodes::__anon7043b9831502::__anon7043b9831602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1274 · function

```
UStateTreeEditorData::VisitStateNodes::__anon7043b9831502::__anon7043b9831602(const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value)
```

Лямбда AST · строки 1274–1276

```
1273 Захват лямбды — [&InFunc, &State]
1275 Возвращает InFunc(&State, Desc, Value)
```

<a id="sym-749866"></a>

## UStateTreeEditorData::VisitStructBoundPropertyFunctions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1566 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitStructBoundPropertyFunctions(FGuid StructID,const FString & StatePath,TFunctionRef<EStateTreeVisitor (const FStateTreeEditorNode & EditorNode,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 1566–1611

```
1568 Объявляет — TArray<const FPropertyBindingBinding*> Bindings;
1569 Вызывает EditorBindings.FPropertyBindingBindingCollection::GetBindingsFor(StructID, Bindings)
1571 Перебор — for (const FPropertyBindingBinding* Binding : Bindings)
1573   Объявляет — const FConstStructView FunctionNodeView = Binding->GetPropertyFunctionNode();
1574   Если (const FStateTreeEditorNode* FunctionNode = FunctionNodeView.GetPtr<const FStateTreeEditorNode>())
1576     Если (VisitStructBoundPropertyFunctions(FunctionNode->ID, StatePath, InFunc) == EStateTreeVisitor::Break)
1578       Возвращает EStateTreeVisitor::Break
1581     Если (const UStruct* NodeStruct = FunctionNode->GetNode().GetScriptStruct())
1583       Объявляет — FStateTreeBindableStructDesc Desc;
1584       Записывает в Desc.Struct значение FunctionNode->GetInstance().GetStruct()
1585       Записывает в Desc.ID значение FunctionNode->ID
1586       Записывает в Desc.DataSource значение EStateTreeBindableStructSource::PropertyFunction
1587       Записывает в Desc.Name значение FName(NodeStruct->GetDisplayNameText().ToString())
1588       Записывает в Desc.StatePath значение FString::Printf(TEXT("%s/%s"), *StatePath, *UE::StateTree::Editor::PropertyFunctionStateName)
1590       Если (InFunc(*FunctionNode, Desc, FunctionNode->GetInstance()) == EStateTreeVisitor::Break)
1592         Возвращает EStateTreeVisitor::Break
1595       Объявляет — FStateTreeBindableStructDesc NodeDesc;
1596       Записывает в NodeDesc.Struct значение FunctionNode->GetNode().GetScriptStruct()
1597       Записывает в NodeDesc.ID значение FunctionNode->GetNodeID()
1598       Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::PropertyFunction
1599       Записывает в NodeDesc.Name значение FName(NodeStruct->GetDisplayNameText().ToString())
1600       Записывает в NodeDesc.StatePath значение FString::Printf(TEXT("%s/%s"), *StatePath, *UE::StateTree::Editor::PropertyFunctionStateName)
1602       Если (InFunc(*FunctionNode, NodeDesc, FunctionNode->GetNode()) == EStateTreeVisitor::Break)
1604         Возвращает EStateTreeVisitor::Break
1610 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749867"></a>

## UStateTreeEditorData::VisitStateBindings

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1613 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitStateBindings(TNotNull<const UStateTreeState * > State,TFunctionRef<EStateTreeVisitor (TNotNull<const UStateTreeState * > State,const FStateTreePropertyPathBinding & Binding,const FStateTreeBindableStructDesc & BindingTargetNodeDesc,const FStateTreeDataView BindingTargetNodeValue)> InFunc) const
```

AST · строки 1613–1639

```
1617 Возвращает VisitStateNodes(*State, [&InFunc, Self = this](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { check(State); EStateTreeVisitor VisitResult = EStateTreeVisitor::Continue; Self->EditorBindings.VisitBindings([&InFunc, &Desc, &Value, State, &VisitResult](const FPropertyBindingBinding& Binding) { const FStateTreePropertyPathBinding& StateTreeBinding = static_cast<const FStateTreePropertyPathBinding&>(Binding); if (Desc.ID == StateTreeBinding.GetTargetPath().GetStructID()) { if (InFunc(State, static_cast<const FStateTreePropertyPathBinding&>(Binding), Desc, Value) == EStateTreeVisitor::Break) { VisitResult = EStateTreeVisitor::Break; return FPropertyBindingBindingCollection::EVisitResult::Break; } } return FPropertyBindingBindingCollection::EVisitResult::Continue; }); return VisitResult; })
```

<a id="sym-749868"></a>

## UStateTreeEditorData::VisitStateBindings::__anon7043b9831702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1618 · function

```
UStateTreeEditorData::VisitStateBindings::__anon7043b9831702(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 1618–1638

```
1617 Захват лямбды — [&InFunc, Self = this]
1619 Вызывает check(State)
1620 Объявляет — EStateTreeVisitor VisitResult = EStateTreeVisitor::Continue;
1622 Вызывает Self->EditorBindings.VisitBindings([&InFunc, &Desc, &Value, State, &VisitResult](const FPropertyBindingBinding& Binding) { const FStateTreePropertyPathBinding& StateTreeBinding = static_cast<const FStateTreePropertyPathBinding&>(Binding); if (Desc.ID == StateTreeBinding.GetTargetPath().GetStructID()) { if (InFunc(State, static_cast<const FStateTreePropertyPathBinding&>(Binding), Desc, Value) == EStateTreeVisitor::Break) { VisitResult = EStateTreeVisitor::Break; return FPropertyBindingBindingCollection::EVisitResult::Break; } } return FPropertyBindingBindingCollection::EVisitResult::Continue; })
1637 Возвращает VisitResult
```

<a id="sym-749869"></a>

## UStateTreeEditorData::VisitStateBindings::__anon7043b9831702::__anon7043b9831802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1623 · function

```
UStateTreeEditorData::VisitStateBindings::__anon7043b9831702::__anon7043b9831802(const FPropertyBindingBinding& Binding)
```

Лямбда AST · строки 1623–1635

```
1622 Захват лямбды — [&InFunc, &Desc, &Value, State, &VisitResult]
1624 Объявляет — const FStateTreePropertyPathBinding& StateTreeBinding = static_cast<const FStateTreePropertyPathBinding&>(Binding);
1625 Если (Desc.ID == StateTreeBinding.GetTargetPath().GetStructID())
1627   Если (InFunc(State, static_cast<const FStateTreePropertyPathBinding&>(Binding), Desc, Value) == EStateTreeVisitor::Break)
1629     Записывает в VisitResult значение EStateTreeVisitor::Break
1630     Возвращает FPropertyBindingBindingCollection::EVisitResult::Break
1634 Возвращает FPropertyBindingBindingCollection::EVisitResult::Continue
```

<a id="sym-749870"></a>

## UStateTreeEditorData::VisitHierarchy

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1641 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitHierarchy(TFunctionRef<EStateTreeVisitor (UStateTreeState & State,UStateTreeState * ParentState)> InFunc) const
```

AST · строки 1641–1684

```
1643 Операция — using FStatePair = TTuple<UStateTreeState*, UStateTreeState*>;
1644 Объявляет — TArray<FStatePair> Stack;
1645 Объявляет — bool bContinue = true;
1647 Перебор — for (UStateTreeState* SubTree : SubTrees)
1649   Если (!SubTree)
1651     Переходит к следующей итерации — continue;
1654   Вызывает Stack.Add( FStatePair(nullptr, SubTree))
1656   Цикл с условием — while (!Stack.IsEmpty() && bContinue)
1658     Объявляет — FStatePair Current = Stack[0];
1659     Объявляет — UStateTreeState* ParentState = Current.Get<0>();
1660     Объявляет — UStateTreeState* State = Current.Get<1>();
1661     Вызывает check(State)
1663     Вызывает Stack.RemoveAt(0)
1665     Записывает в bContinue значение InFunc(*State, ParentState) == EStateTreeVisitor::Continue
1667     Если (bContinue)
1670       Перебор — for (UStateTreeState* ChildState : State->Children)
1672         Вызывает Stack.Add(FStatePair(State, ChildState))
1677   Если (!bContinue)
1679     Выходит из ближайшего цикла или switch — break;
1683 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749871"></a>

## UStateTreeEditorData::VisitGlobalNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1686 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitGlobalNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 1686–1808

```
1690 Объявляет — FStateTreeBindableStructDesc Desc;
1691 Записывает в Desc.StatePath значение UE::StateTree::Editor::GlobalStateName
1692 Записывает в Desc.Struct значение GetRootParametersPropertyBag().GetPropertyBagStruct()
1693 Записывает в Desc.Name значение FName(TEXT("Parameters"))
1694 Записывает в Desc.ID значение RootParametersGuid
1695 Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Parameter
1697 Если (InFunc(nullptr, Desc, FStateTreeDataView(const_cast<FInstancedPropertyBag&>(GetRootParametersPropertyBag()).GetMutableValue())) == EStateTreeVisitor::Break)
1699   Возвращает EStateTreeVisitor::Break
1704 Если (Schema != nullptr)
1706   Перебор — for (const FStateTreeExternalDataDesc& ContextDesc : Schema->GetContextDataDescs())
1708     Если (ContextDesc.Struct)
1710       Объявляет — FStateTreeBindableStructDesc Desc;
1711       Записывает в Desc.StatePath значение UE::StateTree::Editor::GlobalStateName
1712       Записывает в Desc.Struct значение ContextDesc.Struct
1713       Записывает в Desc.Name значение ContextDesc.Name
1714       Записывает в Desc.ID значение ContextDesc.ID
1715       Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Context
1718       Если (InFunc(nullptr, Desc, FStateTreeDataView(Desc.Struct, nullptr)) == EStateTreeVisitor::Break)
1720         Возвращает EStateTreeVisitor::Break
1726 Объявляет — auto VisitFuncNodesFunc = [&InFunc, this](const FStateTreeEditorNode& Node) { const FString StatePath = FString::Printf(TEXT("%s/%s"), *UE::StateTree::Editor::GlobalStateName, *Node.GetName().ToString()); return VisitStructBoundPropertyFunctions(Node.ID, StatePath, [&InFunc](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value) { return InFunc(nullptr, Desc, Value); }); };
1736 Перебор — for (const FStateTreeEditorNode& Node : Evaluators)
1738   Если (VisitFuncNodesFunc(Node) == EStateTreeVisitor::Break)
1740     Возвращает EStateTreeVisitor::Break
1743   Если (const FStateTreeEvaluatorBase* Evaluator = Node.GetNode().GetPtr<FStateTreeEvaluatorBase>())
1745     Объявляет — FStateTreeBindableStructDesc Desc;
1746     Записывает в Desc.StatePath значение UE::StateTree::Editor::GlobalStateName
1747     Записывает в Desc.Struct значение Evaluator->GetInstanceDataType()
1748     Записывает в Desc.Name значение Node.GetName()
1749     Записывает в Desc.ID значение Node.ID
1750     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::Evaluator
1752     Если (InFunc(nullptr, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1754       Возвращает EStateTreeVisitor::Break
1757     Объявляет — FStateTreeBindableStructDesc NodeDesc;
1758     Записывает в NodeDesc.StatePath значение UE::StateTree::Editor::GlobalStateName
1759     Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1760     Записывает в NodeDesc.Name значение Node.GetName()
1761     Записывает в NodeDesc.ID значение Node.GetNodeID()
1762     Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::Evaluator
1764     Если (InFunc(nullptr, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1766       Возвращает EStateTreeVisitor::Break
1772 Перебор — for (const FStateTreeEditorNode& Node : GlobalTasks)
1774   Если (VisitFuncNodesFunc(Node) == EStateTreeVisitor::Break)
1776     Возвращает EStateTreeVisitor::Break
1779   Если (const FStateTreeTaskBase* Task = Node.GetNode().GetPtr<FStateTreeTaskBase>())
1781     Объявляет — FStateTreeBindableStructDesc Desc;
1782     Записывает в Desc.StatePath значение UE::StateTree::Editor::GlobalStateName
1783     Записывает в Desc.Struct значение Task->GetInstanceDataType()
1784     Записывает в Desc.Name значение Node.GetName()
1785     Записывает в Desc.ID значение Node.ID
1786     Записывает в Desc.DataSource значение EStateTreeBindableStructSource::GlobalTask
1788     Если (InFunc(nullptr, Desc, Node.GetInstance()) == EStateTreeVisitor::Break)
1790       Возвращает EStateTreeVisitor::Break
1793     Объявляет — FStateTreeBindableStructDesc NodeDesc;
1794     Записывает в NodeDesc.StatePath значение UE::StateTree::Editor::GlobalStateName
1795     Записывает в NodeDesc.Struct значение Node.GetNode().GetScriptStruct()
1796     Записывает в NodeDesc.Name значение Node.GetName()
1797     Записывает в NodeDesc.ID значение Node.GetNodeID()
1798     Записывает в NodeDesc.DataSource значение EStateTreeBindableStructSource::GlobalTask
1800     Если (InFunc(nullptr, NodeDesc, Node.GetNode()) == EStateTreeVisitor::Break)
1802       Возвращает EStateTreeVisitor::Break
1807 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749872"></a>

## UStateTreeEditorData::VisitGlobalNodes::__anon7043b9831902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1727 · function

```
UStateTreeEditorData::VisitGlobalNodes::__anon7043b9831902(const FStateTreeEditorNode& Node)
```

Лямбда AST · строки 1727–1733

```
1726 Захват лямбды — [&InFunc, this]
1728 Объявляет — const FString StatePath = FString::Printf(TEXT("%s/%s"), *UE::StateTree::Editor::GlobalStateName, *Node.GetName().ToString());
1729 Возвращает VisitStructBoundPropertyFunctions(Node.ID, StatePath, [&InFunc](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value) { return InFunc(nullptr, Desc, Value); })
```

<a id="sym-749873"></a>

## UStateTreeEditorData::VisitGlobalNodes::__anon7043b9831902::__anon7043b9831a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1730 · function

```
UStateTreeEditorData::VisitGlobalNodes::__anon7043b9831902::__anon7043b9831a02(const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, FStateTreeDataView Value)
```

Лямбда AST · строки 1730–1732

```
1729 Захват лямбды — [&InFunc]
1731 Возвращает InFunc(nullptr, Desc, Value)
```

<a id="sym-749874"></a>

## UStateTreeEditorData::VisitHierarchyNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1810 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitHierarchyNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 1810–1816

```
1812 Возвращает VisitHierarchy([this, &InFunc](const UStateTreeState& State, UStateTreeState* /*ParentState*/) { return VisitStateNodes(State, InFunc); })
```

<a id="sym-749875"></a>

## UStateTreeEditorData::VisitHierarchyNodes::__anon7043b9831b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1813 · function

```
UStateTreeEditorData::VisitHierarchyNodes::__anon7043b9831b02(const UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 1813–1815

```
1812 Захват лямбды — [this, &InFunc]
1814 Возвращает VisitStateNodes(State, InFunc)
```

<a id="sym-749876"></a>

## UStateTreeEditorData::VisitAllNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1818 · function

```
EStateTreeVisitor UStateTreeEditorData::VisitAllNodes(TFunctionRef<EStateTreeVisitor (const UStateTreeState * State,const FStateTreeBindableStructDesc & Desc,const FStateTreeDataView Value)> InFunc) const
```

AST · строки 1818–1831

```
1820 Если (VisitGlobalNodes(InFunc) == EStateTreeVisitor::Break)
1822   Возвращает EStateTreeVisitor::Break
1825 Если (VisitHierarchyNodes(InFunc) == EStateTreeVisitor::Break)
1827   Возвращает EStateTreeVisitor::Break
1830 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749877"></a>

## UStateTreeEditorData::HasAnyBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1834 · function

```
bool UStateTreeEditorData::HasAnyBreakpoint(const FGuid ID) const
```

AST · строки 1834–1837

```
1836 Возвращает Breakpoints.ContainsByPredicate([ID](const FStateTreeEditorBreakpoint& Breakpoint) { return Breakpoint.ID == ID; })
```

<a id="sym-749878"></a>

## UStateTreeEditorData::HasAnyBreakpoint::__anon7043b9831c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1836 · function

```
UStateTreeEditorData::HasAnyBreakpoint::__anon7043b9831c02(const FStateTreeEditorBreakpoint& Breakpoint)
```

Лямбда AST · строки 1836–1836

```
1836 Захват лямбды — [ID]
1836 Возвращает Breakpoint.ID == ID
```

<a id="sym-749879"></a>

## UStateTreeEditorData::HasBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1839 · function

```
bool UStateTreeEditorData::HasBreakpoint(const FGuid ID,const EStateTreeBreakpointType BreakpointType) const
```

AST · строки 1839–1842

```
1841 Возвращает GetBreakpoint(ID, BreakpointType) != nullptr
```

<a id="sym-749880"></a>

## UStateTreeEditorData::GetBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1844 · function

```
const FStateTreeEditorBreakpoint * UStateTreeEditorData::GetBreakpoint(const FGuid ID,const EStateTreeBreakpointType BreakpointType) const
```

AST · строки 1844–1850

```
1846 Возвращает Breakpoints.FindByPredicate([ID, BreakpointType](const FStateTreeEditorBreakpoint& Breakpoint) { return Breakpoint.ID == ID && Breakpoint.BreakpointType == BreakpointType; })
```

<a id="sym-749881"></a>

## UStateTreeEditorData::GetBreakpoint::__anon7043b9831d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1847 · function

```
UStateTreeEditorData::GetBreakpoint::__anon7043b9831d02(const FStateTreeEditorBreakpoint& Breakpoint)
```

Лямбда AST · строки 1847–1849

```
1846 Захват лямбды — [ID, BreakpointType]
1848 Возвращает Breakpoint.ID == ID && Breakpoint.BreakpointType == BreakpointType
```

<a id="sym-749882"></a>

## UStateTreeEditorData::AddBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1852 · function

```
void UStateTreeEditorData::AddBreakpoint(const FGuid ID,const EStateTreeBreakpointType BreakpointType)
```

AST · строки 1852–1859

```
1854 Вызывает Breakpoints.Emplace(ID, BreakpointType)
1856 Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
1857 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
1858 Вызывает UE::StateTree::Delegates::OnBreakpointsChanged.Broadcast(*StateTree)
```

<a id="sym-749883"></a>

## UStateTreeEditorData::RemoveBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1861 · function

```
bool UStateTreeEditorData::RemoveBreakpoint(const FGuid ID,const EStateTreeBreakpointType BreakpointType)
```

AST · строки 1861–1878

```
1863 Объявляет — const int32 Index = Breakpoints.IndexOfByPredicate([ID, BreakpointType](const FStateTreeEditorBreakpoint& Breakpoint) { return Breakpoint.ID == ID && Breakpoint.BreakpointType == BreakpointType; });
1868 Если (Index != INDEX_NONE)
1870   Вызывает Breakpoints.RemoveAtSwap(Index)
1872   Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
1873   Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
1874   Вызывает UE::StateTree::Delegates::OnBreakpointsChanged.Broadcast(*StateTree)
1877 Возвращает Index != INDEX_NONE
```

<a id="sym-749884"></a>

## UStateTreeEditorData::RemoveBreakpoint::__anon7043b9831e02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1864 · function

```
UStateTreeEditorData::RemoveBreakpoint::__anon7043b9831e02(const FStateTreeEditorBreakpoint& Breakpoint)
```

Лямбда AST · строки 1864–1866

```
1863 Захват лямбды — [ID, BreakpointType]
1865 Возвращает Breakpoint.ID == ID && Breakpoint.BreakpointType == BreakpointType
```

<a id="sym-749885"></a>

## UStateTreeEditorData::RemoveAllBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorData.cpp, строка 1880 · function

```
void UStateTreeEditorData::RemoveAllBreakpoints()
```

AST · строки 1880–1887

```
1882 Вызывает Breakpoints.Reset()
1884 Объявляет — const UStateTree* StateTree = GetTypedOuter<UStateTree>();
1885 Вызывает checkf(StateTree, TEXT("UStateTreeEditorData should only be allocated within a UStateTree"))
1886 Вызывает UE::StateTree::Delegates::OnBreakpointsChanged.Broadcast(*StateTree)
```

<a id="sym-749886"></a>

## UE::StateTreeEditor::FDefaultValueImportErrorContext::FDefaultValueImportErrorContext

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 26 · prototype

```
UE::StateTreeEditor::FDefaultValueImportErrorContext::FDefaultValueImportErrorContext()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-749887"></a>

## UE::StateTreeEditor::FDefaultValueImportErrorContext::Serialize

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 28 · function

```
void UE::StateTreeEditor::FDefaultValueImportErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 28–31

```
30 Операция — ++NumErrors
```

<a id="sym-749888"></a>

## UE::StateTreeEditor::ExportTextAsClipboardEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 34 · function

```
void UE::StateTreeEditor::ExportTextAsClipboardEditorData(const FClipboardEditorData & InClipboardEditorData)
```

AST · строки 34–43

```
36 Объявляет — FString Value;
39 Объявляет — constexpr EPropertyPortFlags PortFlags = PPF_Copy;
40 Вызывает TBaseStructure<FClipboardEditorData>::Get()->ExportText(Value, &InClipboardEditorData, nullptr, nullptr, PortFlags, nullptr)
42 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-749889"></a>

## UE::StateTreeEditor::ImportTextAsClipboardEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 45 · function

```
bool UE::StateTreeEditor::ImportTextAsClipboardEditorData(const UScriptStruct * InTargetType,TNotNull<UStateTreeEditorData * > InTargetTree,TNotNull<UObject * > InOwner,FClipboardEditorData & OutClipboardEditorData,bool bProcessBuffer)
```

AST · строки 45–69

```
48 Вызывает OutClipboardEditorData.Reset()
50 Объявляет — FString PastedText;
52 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
54 Если (PastedText.IsEmpty())
56   Возвращает false
59 Объявляет — const UScriptStruct* ScriptStruct = TBaseStructure<FClipboardEditorData>::Get();
60 Объявляет — FDefaultValueImportErrorContext ErrorPipe;
61 Вызывает ScriptStruct->ImportText(*PastedText, &OutClipboardEditorData, nullptr, PPF_None, &ErrorPipe, ScriptStruct->GetName())
63 Если (bProcessBuffer)
65   Вызывает OutClipboardEditorData.ProcessBuffer(InTargetType, InTargetTree, InOwner)
68 Возвращает !bProcessBuffer || OutClipboardEditorData.IsValid()
```

<a id="sym-749890"></a>

## UE::StateTreeEditor::AddErrorNotification

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 71 · function

```
void UE::StateTreeEditor::AddErrorNotification(const FText & InText,float InExpiredDuration)
```

AST · строки 71–77

```
73 Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
74 Записывает в NotificationInfo.Text значение InText
75 Записывает в NotificationInfo.ExpireDuration значение InExpiredDuration
76 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-749891"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::FScopedEditorDataFixer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 81 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::FScopedEditorDataFixer(TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UObject * > InOwner,bool InbShouldRegenerateGUID=true,bool InbShouldReinstantiateInstanceData=true)
```

AST · строки 81–88

```
83 Инициализирует — : EditorData(InEditorData) , Owner(InOwner) , bShouldRegenerateGUID(InbShouldRegenerateGUID) , bShouldReinstantiateInstanceData(InbShouldReinstantiateInstanceData)
87 Пустое тело функции.
```

<a id="sym-749892"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::FScopedEditorDataFixer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 90 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::FScopedEditorDataFixer(TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UObject * > InOwner,FClipboardEditorData & InClipboardEditorData)
```

AST · строки 90–97

```
91 Инициализирует — : FScopedEditorDataFixer(InEditorData, InOwner)
94 Записывает в EditorNodesToFix значение InClipboardEditorData.GetEditorNodesInBuffer()
95 Записывает в TransitionsToFix значение InClipboardEditorData.GetTransitionsInBuffer()
96 Записывает в BindingsToFix значение InClipboardEditorData.GetBindingsInBuffer()
```

<a id="sym-749893"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 99 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer()
```

AST · строки 99–181

```
102 Объявляет — TMap<FGuid, FGuid> IDsMap;
104 Объявляет — auto UpdateBindings = [Self = this, &IDsMap]() { for (FStateTreePropertyPathBinding& Binding : Self->BindingsToFix) { if (FGuid* NewSourceID = IDsMap.Find(Binding.GetSourcePath().GetStructID())) { Binding.GetMutableSourcePath().SetStructID(*NewSourceID); } if (FGuid* NewTargetID = IDsMap.Find(Binding.GetTargetPath().GetStructID())) { Binding.GetMutableTargetPath().SetStructID(*NewTargetID); } } };
120 Объявляет — auto ReinstantiateEditorNodeInstanceData = [Self = this](FStateTreeEditorNode& EditorNode) { EditorNodeUtils::InstantiateStructSubobjects(*Self->Owner, EditorNode.GetNode()); if (EditorNode.InstanceObject) { EditorNode.InstanceObject = DuplicateObject(EditorNode.InstanceObject, Self->Owner); } else { EditorNodeUtils::InstantiateStructSubobjects(*Self->Owner, EditorNode.Instance); } };
133 Объявляет — auto FixEditorNode = [Self = this, &IDsMap, &ReinstantiateEditorNodeInstanceData](FStateTreeEditorNode& EditorNode) { FGuid OldInstanceID = EditorNode.ID; FGuid OldTemplateID = EditorNode.GetNodeID(); if (Self->bShouldRegenerateGUID) { EditorNode.ID = FGuid::NewGuid(); IDsMap.Add(OldInstanceID, EditorNode.ID); IDsMap.Add(OldTemplateID, EditorNode.GetNodeID()); } if (Self->bShouldReinstantiateInstanceData) { ReinstantiateEditorNodeInstanceData(EditorNode); } };
151 Перебор — for (FStateTreeEditorNode& EditorNode : EditorNodesToFix)
153   Вызывает FixEditorNode(EditorNode)
156 Перебор — for (FStateTreeTransition& Transition : TransitionsToFix)
158   Если (bShouldRegenerateGUID)
160     Объявляет — FGuid OldTransitionID = Transition.ID;
161     Записывает в Transition.ID значение FGuid::NewGuid()
162     Вызывает IDsMap.Add(OldTransitionID, Transition.ID)
165   Перебор — for (FStateTreeEditorNode& CondNode : Transition.Conditions)
167     Вызывает FixEditorNode(CondNode)
171 Перебор — for (FStateTreePropertyPathBinding& Binding : BindingsToFix)
173   Объявляет — FStructView PropertyFunctionView = Binding.GetMutablePropertyFunctionNode();
174   Если (FStateTreeEditorNode* PropertyFunctionNode = PropertyFunctionView.GetPtr<FStateTreeEditorNode>())
176     Вызывает FixEditorNode(*PropertyFunctionNode)
180 Вызывает UpdateBindings()
```

<a id="sym-749894"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 105 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660102()
```

Лямбда AST · строки 105–118

```
104 Захват лямбды — [Self = this, &IDsMap]
106 Перебор — for (FStateTreePropertyPathBinding& Binding : Self->BindingsToFix)
108   Если (FGuid* NewSourceID = IDsMap.Find(Binding.GetSourcePath().GetStructID()))
110     Вызывает Binding.GetMutableSourcePath().SetStructID(*NewSourceID)
113   Если (FGuid* NewTargetID = IDsMap.Find(Binding.GetTargetPath().GetStructID()))
115     Вызывает Binding.GetMutableTargetPath().SetStructID(*NewTargetID)
```

<a id="sym-749895"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 121 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660202(FStateTreeEditorNode& EditorNode)
```

Лямбда AST · строки 121–131

```
120 Захват лямбды — [Self = this]
122 Вызывает EditorNodeUtils::InstantiateStructSubobjects(*Self->Owner, EditorNode.GetNode())
123 Если (EditorNode.InstanceObject)
125   Записывает в EditorNode.InstanceObject значение DuplicateObject(EditorNode.InstanceObject, Self->Owner)
127 Иначе
129   Вызывает EditorNodeUtils::InstantiateStructSubobjects(*Self->Owner, EditorNode.Instance)
```

<a id="sym-749896"></a>

## UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 134 · function

```
UE::StateTreeEditor::FScopedEditorDataFixer::~FScopedEditorDataFixer::__anon13d483660302(FStateTreeEditorNode& EditorNode)
```

Лямбда AST · строки 134–149

```
133 Захват лямбды — [Self = this, &IDsMap, &ReinstantiateEditorNodeInstanceData]
135 Объявляет — FGuid OldInstanceID = EditorNode.ID;
136 Объявляет — FGuid OldTemplateID = EditorNode.GetNodeID();
137 Если (Self->bShouldRegenerateGUID)
139   Записывает в EditorNode.ID значение FGuid::NewGuid()
141   Вызывает IDsMap.Add(OldInstanceID, EditorNode.ID)
142   Вызывает IDsMap.Add(OldTemplateID, EditorNode.GetNodeID())
145 Если (Self->bShouldReinstantiateInstanceData)
147   Вызывает ReinstantiateEditorNodeInstanceData(EditorNode)
```

<a id="sym-749897"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 195 · function

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeEditorNode> InEditorNodes)
```

AST · строки 195–201

```
197 Записывает в bBufferProcessed значение false
198 Вызывает EditorNodesBuffer.Append(InEditorNodes)
200 Вызывает CollectBindingsForEditorNodes(InStateTree, InEditorNodes)
```

<a id="sym-749898"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 203 · function

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeTransition> InTransitions)
```

AST · строки 203–213

```
205 Записывает в bBufferProcessed значение false
206 Вызывает TransitionsBuffer.Append(InTransitions)
208 Вызывает CollectBindingsForTransitions(InStateTree, InTransitions)
209 Перебор — for (const FStateTreeTransition& Transition : InTransitions)
211   Вызывает CollectBindingsForEditorNodes(InStateTree, Transition.Conditions)
```

<a id="sym-749899"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 215 · function

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<const FPropertyBindingBinding * > InBindingPtrs)
```

AST · строки 215–235

```
217 Записывает в bBufferProcessed значение false
218 Перебор — for (const FPropertyBindingBinding* BindingPtr : InBindingPtrs)
220   Если (BindingsBuffer.ContainsByPredicate([BindingPtr](const FStateTreePropertyPathBinding& InBinding) { return BindingPtr && BindingPtr->GetSourcePath() == InBinding.GetSourcePath() && BindingPtr->GetTargetPath() == InBinding.GetTargetPath(); }))
225     Переходит к следующей итерации — continue;
228   Вызывает BindingsBuffer.Add(*static_cast<const FStateTreePropertyPathBinding*>(BindingPtr))
229   Объявляет — const FConstStructView FunctionNodeView = BindingPtr->GetPropertyFunctionNode();
230   Если (const FStateTreeEditorNode* FunctionNode = FunctionNodeView.GetPtr<const FStateTreeEditorNode>())
232     Вызывает CollectBindingsForEditorNodes(InStateTree, { FunctionNode, 1 })
```

<a id="sym-749900"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append::__anon13d483660402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 221 · function

```
UE::StateTreeEditor::FClipboardEditorData::Append::__anon13d483660402(const FStateTreePropertyPathBinding& InBinding)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [BindingPtr]
222 Возвращает BindingPtr && BindingPtr->GetSourcePath() == InBinding.GetSourcePath() && BindingPtr->GetTargetPath() == InBinding.GetTargetPath()
```

<a id="sym-749901"></a>

## UE::StateTreeEditor::FClipboardEditorData::Reset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 237 · function

```
void UE::StateTreeEditor::FClipboardEditorData::Reset()
```

AST · строки 237–243

```
239 Вызывает EditorNodesBuffer.Reset()
240 Вызывает TransitionsBuffer.Reset()
241 Вызывает BindingsBuffer.Reset()
242 Записывает в bBufferProcessed значение false
```

<a id="sym-749902"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 245 · function

```
void UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeEditorNode> InEditorNodes)
```

AST · строки 245–267

```
247 Объявляет — TArray<const FPropertyBindingBinding*> TempBindingPtrs;
249 Перебор — for (const FStateTreeEditorNode& EditorNode : InEditorNodes)
251   Вызывает InStateTree->GetPropertyEditorBindings()->GetBindingsFor(EditorNode.ID, TempBindingPtrs)
254   Объявляет — constexpr auto EmptyStatePath = TEXT("");
255   Вызывает InStateTree->VisitStructBoundPropertyFunctions(EditorNode.ID, EmptyStatePath, [InStateTree, &TempBindingPtrs](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { TArray<const FPropertyBindingBinding*> StructBindingsPtr; InStateTree->GetPropertyEditorBindings()->GetBindingsFor(Desc.ID, StructBindingsPtr); TempBindingPtrs.Append(MoveTemp(StructBindingsPtr)); return EStateTreeVisitor::Continue; })
266 Вызывает Algo::Transform(TempBindingPtrs, BindingsBuffer, [](const FPropertyBindingBinding* BindingPtr) { return *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr); })
```

<a id="sym-749903"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes::__anon13d483660502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 257 · function

```
UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes::__anon13d483660502(const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — [InStateTree, &TempBindingPtrs]
258 Объявляет — TArray<const FPropertyBindingBinding*> StructBindingsPtr;
259 Вызывает InStateTree->GetPropertyEditorBindings()->GetBindingsFor(Desc.ID, StructBindingsPtr)
260 Вызывает TempBindingPtrs.Append(MoveTemp(StructBindingsPtr))
262 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749904"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes::__anon13d483660602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 266 · function

```
UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes::__anon13d483660602(const FPropertyBindingBinding* BindingPtr)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr)
```

<a id="sym-749905"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 269 · function

```
void UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeTransition> InTransitions)
```

AST · строки 269–291

```
271 Объявляет — TArray<const FPropertyBindingBinding*> TempBindingPtrs;
273 Перебор — for (const FStateTreeTransition& Transition : InTransitions)
275   Вызывает InStateTree->GetPropertyEditorBindings()->GetBindingsFor(Transition.ID, TempBindingPtrs)
278   Объявляет — constexpr auto EmptyStatePath = TEXT("");
279   Вызывает InStateTree->VisitStructBoundPropertyFunctions(Transition.ID, EmptyStatePath, [InStateTree, &TempBindingPtrs](const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { TArray<const FPropertyBindingBinding*> StructBindingsPtr; InStateTree->GetPropertyEditorBindings()->GetBindingsFor(Desc.ID, StructBindingsPtr); TempBindingPtrs.Append(MoveTemp(StructBindingsPtr)); return EStateTreeVisitor::Continue; })
290 Вызывает Algo::Transform(TempBindingPtrs, BindingsBuffer, [](const FPropertyBindingBinding* BindingPtr) { return *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr); })
```

<a id="sym-749906"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions::__anon13d483660702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 281 · function

```
UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions::__anon13d483660702(const FStateTreeEditorNode& EditorNode, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 281–287

```
280 Захват лямбды — [InStateTree, &TempBindingPtrs]
282 Объявляет — TArray<const FPropertyBindingBinding*> StructBindingsPtr;
283 Вызывает InStateTree->GetPropertyEditorBindings()->GetBindingsFor(Desc.ID, StructBindingsPtr)
284 Вызывает TempBindingPtrs.Append(MoveTemp(StructBindingsPtr))
286 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749907"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions::__anon13d483660802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 290 · function

```
UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions::__anon13d483660802(const FPropertyBindingBinding* BindingPtr)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает *static_cast<const FStateTreePropertyPathBinding*>(BindingPtr)
```

<a id="sym-749908"></a>

## UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 293 · function

```
void UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer(const UScriptStruct * InTargetType,TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UObject * > InTargetOwner)
```

AST · строки 293–378

```
295 Записывает в bBufferProcessed значение false
296 Вызывает check(!InTargetType || InTargetType->IsChildOf(TBaseStructure<FStateTreeNodeBase>::Get()) || InTargetType->IsChildOf(TBaseStructure<FStateTreeTransition>::Get()))
297 Вызывает check(InTargetOwner->IsA<UStateTreeState>() || InTargetOwner->IsA<UStateTreeEditorData>())
299 Объявляет — auto ValidateEditorNodes = [&InEditorData](TConstArrayView<FStateTreeEditorNode> InEditorNodes, const UScriptStruct* InRequiredType) { for (const FStateTreeEditorNode& EditorNode : InEditorNodes) { FStructView NodeView = EditorNode.GetNode(); FStateTreeDataView InstanceView = EditorNode.GetInstance(); if (!NodeView.IsValid() || !InstanceView.IsValid()) { AddErrorNotification(LOCTEXT("MalformedNode", "Clipboard text contains invalid data.")); return false; } if (InRequiredType && !NodeView.GetScriptStruct()->IsChildOf(InRequiredType)) { AddErrorNotification(FText::Format(LOCTEXT("NotSupportedByType", "This property only accepts nodes of type {0}."), InRequiredType->GetDisplayNameText())); return false; } if (const UStateTreeSchema* TargetSchema = InEditorData->Schema) { bool bIsNodeAllowed = true; const UStruct* InstanceType = InstanceView.GetStruct(); if (const UScriptStruct* InstanceTypeStruct = Cast<UScriptStruct>(InstanceType)) { if (!TargetSchema->IsStructAllowed(NodeView.GetScriptStruct())) { bIsNodeAllowed = false; } } else if (const UClass* InstanceTypeClass = Cast<UClass>(InstanceType)) { if (!TargetSchema->IsClassAllowed(InstanceTypeClass)) { bIsNodeAllowed = false; } } if (!bIsNodeAllowed) { AddErrorNotification(FText::Format(LOCTEXT("NotSupportedBySchema", "Node {0} is not supported by {1} schema."), NodeView.GetScriptStruct()->GetDisplayNameText(), TargetSchema->GetClass()->GetDisplayNameText())); return false; } } } return true; };
349 Объявляет — auto ValidateTransitions = [Self = this, &ValidateEditorNodes](TConstArrayView<FStateTreeTransition> InTransitions, const UScriptStruct* InRequiredType) { if (Self->TransitionsBuffer.Num() && InRequiredType && InRequiredType != TBaseStructure<FStateTreeTransition>::Get()) { AddErrorNotification(FText::Format(LOCTEXT("NotSupportedByType", "This property only accepts nodes of type {0}."), InRequiredType->GetDisplayNameText())); return false; } for (const FStateTreeTransition& Transition : InTransitions) { static const UScriptStruct* ConditionRequiredType = TBaseStructure<FStateTreeConditionBase>::Get(); if (!ValidateEditorNodes(Transition.Conditions, ConditionRequiredType)) { return false; } } return true; };
369 Если (ValidateEditorNodes(EditorNodesBuffer, InTargetType) && ValidateTransitions(TransitionsBuffer, InTargetType))
371   Объявляет — FScopedEditorDataFixer Fixer(InEditorData, InTargetOwner, *this);
372   Записывает в bBufferProcessed значение true
374 Иначе
376   Вызывает Reset()
```

<a id="sym-749909"></a>

## UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer::__anon13d483660902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 300 · function

```
UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer::__anon13d483660902(TConstArrayView<FStateTreeEditorNode> InEditorNodes, const UScriptStruct* InRequiredType)
```

Лямбда AST · строки 300–347

```
299 Захват лямбды — [&InEditorData]
301 Перебор — for (const FStateTreeEditorNode& EditorNode : InEditorNodes)
303   Объявляет — FStructView NodeView = EditorNode.GetNode();
304   Объявляет — FStateTreeDataView InstanceView = EditorNode.GetInstance();
305   Если (!NodeView.IsValid() || !InstanceView.IsValid())
307     Вызывает AddErrorNotification(LOCTEXT("MalformedNode", "Clipboard text contains invalid data."))
308     Возвращает false
311   Если (InRequiredType && !NodeView.GetScriptStruct()->IsChildOf(InRequiredType))
313     Вызывает AddErrorNotification(FText::Format(LOCTEXT("NotSupportedByType", "This property only accepts nodes of type {0}."), InRequiredType->GetDisplayNameText()))
314     Возвращает false
317   Если (const UStateTreeSchema* TargetSchema = InEditorData->Schema)
319     Объявляет — bool bIsNodeAllowed = true;
320     Объявляет — const UStruct* InstanceType = InstanceView.GetStruct();
321     Если (const UScriptStruct* InstanceTypeStruct = Cast<UScriptStruct>(InstanceType))
323       Если (!TargetSchema->IsStructAllowed(NodeView.GetScriptStruct()))
325         Записывает в bIsNodeAllowed значение false
328     Иначе
328       Если (const UClass* InstanceTypeClass = Cast<UClass>(InstanceType))
330         Если (!TargetSchema->IsClassAllowed(InstanceTypeClass))
332           Записывает в bIsNodeAllowed значение false
336     Если (!bIsNodeAllowed)
338       Вызывает AddErrorNotification(FText::Format(LOCTEXT("NotSupportedBySchema", "Node {0} is not supported by {1} schema."), NodeView.GetScriptStruct()->GetDisplayNameText(), TargetSchema->GetClass()->GetDisplayNameText()))
341       Возвращает false
346 Возвращает true
```

<a id="sym-749910"></a>

## UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer::__anon13d483660a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.cpp, строка 350 · function

```
UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer::__anon13d483660a02(TConstArrayView<FStateTreeTransition> InTransitions, const UScriptStruct* InRequiredType)
```

Лямбда AST · строки 350–367

```
349 Захват лямбды — [Self = this, &ValidateEditorNodes]
351 Если (Self->TransitionsBuffer.Num() && InRequiredType && InRequiredType != TBaseStructure<FStateTreeTransition>::Get())
353   Вызывает AddErrorNotification(FText::Format(LOCTEXT("NotSupportedByType", "This property only accepts nodes of type {0}."), InRequiredType->GetDisplayNameText()))
354   Возвращает false
357 Перебор — for (const FStateTreeTransition& Transition : InTransitions)
359   Объявляет — static const UScriptStruct* ConditionRequiredType = TBaseStructure<FStateTreeConditionBase>::Get();
360   Если (!ValidateEditorNodes(Transition.Conditions, ConditionRequiredType))
362     Возвращает false
366 Возвращает true
```

<a id="sym-749911"></a>

## UE::StateTreeEditor::ExportTextAsClipboardEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 21 · prototype

```
void UE::StateTreeEditor::ExportTextAsClipboardEditorData(const FClipboardEditorData & InClipboardEditorData)
```

[Разбор связанной реализации](symbols-0750.md#sym-749888)

<a id="sym-749912"></a>

## UE::StateTreeEditor::ImportTextAsClipboardEditorData

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 23 · prototype

```
bool UE::StateTreeEditor::ImportTextAsClipboardEditorData(const UScriptStruct * InTargetType,TNotNull<UStateTreeEditorData * > InTargetTree,TNotNull<UObject * > InOwner,FClipboardEditorData & OutClipboardEditorData,bool bProcessBuffer=true)
```

[Разбор связанной реализации](symbols-0750.md#sym-749889)

<a id="sym-749913"></a>

## UE::StateTreeEditor::AddErrorNotification

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 26 · prototype

```
void UE::StateTreeEditor::AddErrorNotification(const FText & InText,float InExpiredDuration=5.f)
```

[Разбор связанной реализации](symbols-0750.md#sym-749890)

<a id="sym-749914"></a>

## UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 33 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::ProcessBuffer(const UScriptStruct * InTargetType,TNotNull<UStateTreeEditorData * > InEditorData,TNotNull<UObject * > InOwner)
```

[Разбор связанной реализации](symbols-0750.md#sym-749908)

<a id="sym-749915"></a>

## UE::StateTreeEditor::FClipboardEditorData::IsValid

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 35 · function

```
bool UE::StateTreeEditor::FClipboardEditorData::IsValid() const
```

AST · строки 35–38

```
37 Возвращает bBufferProcessed
```

<a id="sym-749916"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 40 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeEditorNode> InEditorNodes)
```

[Разбор связанной реализации](symbols-0750.md#sym-749897)

<a id="sym-749917"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 41 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeTransition> InTransitions)
```

[Разбор связанной реализации](symbols-0750.md#sym-749898)

<a id="sym-749918"></a>

## UE::StateTreeEditor::FClipboardEditorData::Append

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 42 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::Append(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<const FPropertyBindingBinding * > InBindingPtrs)
```

[Разбор связанной реализации](symbols-0750.md#sym-749899)

<a id="sym-749919"></a>

## UE::StateTreeEditor::FClipboardEditorData::Reset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 44 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::Reset()
```

[Разбор связанной реализации](symbols-0750.md#sym-749901)

<a id="sym-749920"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetEditorNodesInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 46 · function

```
TArrayView<FStateTreeEditorNode> UE::StateTreeEditor::FClipboardEditorData::GetEditorNodesInBuffer()
```

AST · строки 46–49

```
48 Возвращает EditorNodesBuffer
```

<a id="sym-749921"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetEditorNodesInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 51 · function

```
TConstArrayView<FStateTreeEditorNode> UE::StateTreeEditor::FClipboardEditorData::GetEditorNodesInBuffer() const
```

AST · строки 51–54

```
53 Возвращает EditorNodesBuffer
```

<a id="sym-749922"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetTransitionsInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 56 · function

```
TArrayView<FStateTreeTransition> UE::StateTreeEditor::FClipboardEditorData::GetTransitionsInBuffer()
```

AST · строки 56–59

```
58 Возвращает TransitionsBuffer
```

<a id="sym-749923"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetTransitionsInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 61 · function

```
TConstArrayView<FStateTreeTransition> UE::StateTreeEditor::FClipboardEditorData::GetTransitionsInBuffer() const
```

AST · строки 61–64

```
63 Возвращает TransitionsBuffer
```

<a id="sym-749924"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetBindingsInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 66 · function

```
TArrayView<FStateTreePropertyPathBinding> UE::StateTreeEditor::FClipboardEditorData::GetBindingsInBuffer()
```

AST · строки 66–69

```
68 Возвращает BindingsBuffer
```

<a id="sym-749925"></a>

## UE::StateTreeEditor::FClipboardEditorData::GetBindingsInBuffer

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 71 · function

```
TConstArrayView<FStateTreePropertyPathBinding> UE::StateTreeEditor::FClipboardEditorData::GetBindingsInBuffer() const
```

AST · строки 71–74

```
73 Возвращает BindingsBuffer
```

<a id="sym-749926"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 77 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForEditorNodes(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeEditorNode> InEditorNodes)
```

[Разбор связанной реализации](symbols-0750.md#sym-749902)

<a id="sym-749927"></a>

## UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorDataClipboardHelpers.h, строка 78 · prototype

```
void UE::StateTreeEditor::FClipboardEditorData::CollectBindingsForTransitions(TNotNull<const UStateTreeEditorData * > InStateTree,TConstArrayView<FStateTreeTransition> InEditorNodes)
```

[Разбор связанной реализации](symbols-0750.md#sym-749905)

<a id="sym-749928"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 20 · function

```
TConstArrayView<FMinorWorkspaceTabConfig> UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs() const
```

AST · строки 20–36

```
22 Объявляет — auto BuildTabConfigs = []() { TArray<FMinorWorkspaceTabConfig> TabConfigs; TabConfigs.Emplace(BindingTabId.Resolve(), LOCTEXT("StateTreeBindingTab", "Bindings"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Link"), UAssetEditorUISubsystem::BottomRightTabID); TabConfigs.Emplace(OutlinerTabId.Resolve(), LOCTEXT("StateTreeOutlinerTab", "Outliner"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"), UAssetEditorUISubsystem::TopLeftTabID); TabConfigs.Emplace(SearchTabId.Resolve(), LOCTEXT("StateTreeSearchTab", "Find"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.FindInBlueprints.MenuIcon"), UAssetEditorUISubsystem::BottomLeftTabID); TabConfigs.Emplace(StatisticsTabId.Resolve(), LOCTEXT("StatisticsTitle", "Statistics"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.ToggleStats"), UAssetEditorUISubsystem::BottomRightTabID); #if WITH_STATETREE_TRACE_DEBUGGER TabConfigs.Emplace(DebuggerTabId.Resolve(), LOCTEXT("DebuggerTab", "Debugger"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"), UAssetEditorUISubsystem::BottomRightTabID); #endif return TabConfigs; };
34 Объявляет — static TArray<FMinorWorkspaceTabConfig> TabConfigs = BuildTabConfigs();
35 Возвращает TabConfigs
```

<a id="sym-749929"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs::__anon62c9a2c50102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 23 · function

```
UE::StateTreeEditor::FWorkspaceTabHost::GetTabConfigs::__anon62c9a2c50102()
```

Лямбда AST · строки 23–33

```
22 Захват лямбды — []
24 Объявляет — TArray<FMinorWorkspaceTabConfig> TabConfigs;
25 Вызывает TabConfigs.Emplace(BindingTabId.Resolve(), LOCTEXT("StateTreeBindingTab", "Bindings"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Link"), UAssetEditorUISubsystem::BottomRightTabID)
26 Вызывает TabConfigs.Emplace(OutlinerTabId.Resolve(), LOCTEXT("StateTreeOutlinerTab", "Outliner"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"), UAssetEditorUISubsystem::TopLeftTabID)
27 Вызывает TabConfigs.Emplace(SearchTabId.Resolve(), LOCTEXT("StateTreeSearchTab", "Find"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.FindInBlueprints.MenuIcon"), UAssetEditorUISubsystem::BottomLeftTabID)
28 Вызывает TabConfigs.Emplace(StatisticsTabId.Resolve(), LOCTEXT("StatisticsTitle", "Statistics"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.ToggleStats"), UAssetEditorUISubsystem::BottomRightTabID)
29 Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
30   Вызывает TabConfigs.Emplace(DebuggerTabId.Resolve(), LOCTEXT("DebuggerTab", "Debugger"), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"), UAssetEditorUISubsystem::BottomRightTabID)
32 Возвращает TabConfigs
```

<a id="sym-749930"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::CreateSpawnDelegate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 38 · function

```
FOnSpawnTab UE::StateTreeEditor::FWorkspaceTabHost::CreateSpawnDelegate(FName TabID)
```

AST · строки 38–41

```
40 Возвращает ::FOnSpawnTab::CreateSP(this, &FWorkspaceTabHost::HandleSpawnDelegate, TabID)
```

<a id="sym-749931"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::HandleSpawnDelegate

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 43 · function

```
TSharedRef<SDockTab> UE::StateTreeEditor::FWorkspaceTabHost::HandleSpawnDelegate(const FSpawnTabArgs & Args,FName TabID)
```

Возвращает результат Spawn с аргументами TabID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Spawn(TabID)
```

<a id="sym-749932"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::Spawn

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 48 · function

```
TSharedRef<SDockTab> UE::StateTreeEditor::FWorkspaceTabHost::Spawn(FName TabID)
```

AST · строки 48–83

```
50 Объявляет — const FMinorWorkspaceTabConfig* Found = GetTabConfigs().FindByPredicate([TabID](const FMinorWorkspaceTabConfig& Config) { return Config.ID == TabID; });
55 Если (Found)
57   Объявляет — TSharedRef<SDockTab> Result = SNew(SDockTab) .Label(Found->Label);
59   Вызывает Result->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &FWorkspaceTabHost::HandleTabClosed))
61   Объявляет — FSpawnedWorkspaceTab* SpawnedTab = SpawnedTabs.FindByPredicate([TabID](const FSpawnedWorkspaceTab& SpawnedTab) { return SpawnedTab.TabID == TabID; });
65   Если (SpawnedTab)
67     Вызывает ensureMsgf(false, TEXT("The tab is already spawned."))
68     Записывает в SpawnedTab->DockTab значение Result
70   Иначе
72     Вызывает SpawnedTabs.Emplace(TabID, TWeakPtr<SDockTab>(Result))
75   Вызывает OnTabSpawned.Broadcast(FSpawnedWorkspaceTab{ TabID, Result })
76   Возвращает Result
78 Иначе
80   Возвращает SNew(SDockTab) .Label(LOCTEXT("StateTreeErrorNotFoundDockTab", "<NOT FOUND>"))
```

<a id="sym-749933"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::Spawn::__anon62c9a2c50202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 51 · function

```
UE::StateTreeEditor::FWorkspaceTabHost::Spawn::__anon62c9a2c50202(const FMinorWorkspaceTabConfig& Config)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [TabID]
52 Возвращает Config.ID == TabID
```

<a id="sym-749934"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::Spawn::__anon62c9a2c50302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 62 · function

```
UE::StateTreeEditor::FWorkspaceTabHost::Spawn::__anon62c9a2c50302(const FSpawnedWorkspaceTab& SpawnedTab)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [TabID]
63 Возвращает SpawnedTab.TabID == TabID
```

<a id="sym-749935"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 85 · function

```
void UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 85–100

```
88 Перебор — for (const FSpawnedWorkspaceTab& SpawnedTab : SpawnedTabs)
90   Если (SpawnedTab.DockTab == Tab)
92     Вызывает OnTabClosed.Broadcast(SpawnedTab)
96 Вызывает SpawnedTabs.RemoveAllSwap([Tab](const FSpawnedWorkspaceTab& SpawnedTab) { return SpawnedTab.DockTab == Tab; })
```

<a id="sym-749936"></a>

## UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed::__anon62c9a2c50402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorLayoutHost.cpp, строка 97 · function

```
UE::StateTreeEditor::FWorkspaceTabHost::HandleTabClosed::__anon62c9a2c50402(const FSpawnedWorkspaceTab& SpawnedTab)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [Tab]
98 Возвращает SpawnedTab.DockTab == Tab
```

<a id="sym-749937"></a>

## UStateTreeEditorMode::UStateTreeEditorMode

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 36 · function

```
UStateTreeEditorMode::UStateTreeEditorMode()
```

AST · строки 36–42

```
38 Записывает в Info значение FEditorModeInfo(UStateTreeEditorMode::EM_StateTree, LOCTEXT("StateTreeEditorModeName", "StateTreeEditorMode"), FSlateIcon(), false)
```

<a id="sym-749938"></a>

## UStateTreeEditorMode::Enter

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 44 · function

```
void UStateTreeEditorMode::Enter()
```

AST · строки 44–89

```
46 Вызывает Super::Enter()
48 Записывает в DetailsViewExtensionHandler значение MakeShared<FStateTreeBindingExtension>()
49 Записывает в DetailsViewChildrenCustomizationHandler значение MakeShared<FStateTreeBindingsChildrenCustomization>()
51 Если (const UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
53   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
55     Объявляет — TSharedRef<IStateTreeEditorHost> Host = Context->EditorHostInterface.ToSharedRef();
56     Вызывает Host->OnStateTreeChanged().AddUObject(this, &UStateTreeEditorMode::OnStateTreeChanged)
58     Если (TSharedPtr<IMessageLogListing> MessageLogListing = GetMessageLogListing())
60       Вызывает MessageLogListing->OnMessageTokenClicked().AddUObject(this, &UStateTreeEditorMode::HandleMessageTokenClicked)
63     Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
65       Вызывает DetailsView->OnFinishedChangingProperties().AddUObject(this, &UStateTreeEditorMode::OnSelectionFinishedChangingProperties)
67       Вызывает DetailsView->SetExtensionHandler(DetailsViewExtensionHandler)
68       Вызывает DetailsView->SetChildrenCustomizationHandler(DetailsViewChildrenCustomizationHandler)
71     Если (TSharedPtr<IDetailsView> AssetDetailsView = GetAssetDetailsView())
73       Вызывает AssetDetailsView->OnFinishedChangingProperties().AddUObject(this, &UStateTreeEditorMode::OnAssetFinishedChangingProperties)
75       Вызывает AssetDetailsView->SetExtensionHandler(DetailsViewExtensionHandler)
76       Вызывает AssetDetailsView->SetChildrenCustomizationHandler(DetailsViewChildrenCustomizationHandler)
77       Записывает в bForceAssetDetailViewToRefresh значение true
82 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.AddUObject(this, &UStateTreeEditorMode::OnIdentifierChanged)
83 Вызывает UE::StateTree::Delegates::OnSchemaChanged.AddUObject(this, &UStateTreeEditorMode::OnSchemaChanged)
84 Вызывает UE::StateTree::Delegates::OnParametersChanged.AddUObject(this, &UStateTreeEditorMode::OnRefreshDetailsView)
85 Вызывает UE::StateTree::Delegates::OnGlobalDataChanged.AddUObject(this, &UStateTreeEditorMode::OnRefreshDetailsView)
86 Вызывает UE::StateTree::Delegates::OnStateParametersChanged.AddUObject(this, &UStateTreeEditorMode::OnStateParametersChanged)
87 Вызывает UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.AddUObject(this, &UStateTreeEditorMode::OnPropertyBindingChanged)
88 Вызывает OnStateTreeChanged()
```

<a id="sym-749939"></a>

## UStateTreeEditorMode::OnIdentifierChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 92 · function

```
void UStateTreeEditorMode::OnIdentifierChanged(const UStateTree & InStateTree)
```

AST · строки 92–98

```
94 Если (GetStateTree() == &InStateTree)
96   Вызывает UpdateAsset()
```

<a id="sym-749940"></a>

## UStateTreeEditorMode::OnSchemaChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 100 · function

```
void UStateTreeEditorMode::OnSchemaChanged(const UStateTree & InStateTree)
```

AST · строки 100–114

```
102 Если (GetStateTree() == &InStateTree)
104   Вызывает UpdateAsset()
106   Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
108     Объявляет — TSharedRef<FStateTreeViewModel> ViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(GetStateTree());
109     Вызывает ViewModel->NotifyAssetChangedExternally()
112   Вызывает ForceRefreshDetailsView()
```

<a id="sym-749941"></a>

## UStateTreeEditorMode::ForceRefreshDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 116 · function

```
void UStateTreeEditorMode::ForceRefreshDetailsView() const
```

AST · строки 116–125

```
118 Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
120   Если (!GEditor->GetTimerManager()->IsTimerActive(SetObjectTimerHandle))
122     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-749942"></a>

## UStateTreeEditorMode::OnRefreshDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 127 · function

```
void UStateTreeEditorMode::OnRefreshDetailsView(const UStateTree & InStateTree) const
```

AST · строки 127–135

```
129 Если (GetStateTree() == &InStateTree)
133   Вызывает ForceRefreshDetailsView()
```

<a id="sym-749943"></a>

## UStateTreeEditorMode::OnStateParametersChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 137 · function

```
void UStateTreeEditorMode::OnStateParametersChanged(const UStateTree & InStateTree,const FGuid ChangedStateID) const
```

AST · строки 137–158

```
139 Объявляет — UStateTree* StateTree = GetStateTree();
140 Если (StateTree == &InStateTree)
142   Если (const UStateTreeEditorData* TreeData = Cast<UStateTreeEditorData>(StateTree->EditorData))
144     Вызывает TreeData->VisitHierarchy([&ChangedStateID](UStateTreeState& State, UStateTreeState* /*ParentState*/) { if (State.Type == EStateTreeStateType::Linked && State.LinkedSubtree.ID == ChangedStateID) { State.UpdateParametersFromLinkedSubtree(); } return EStateTreeVisitor::Continue; })
156   Вызывает ForceRefreshDetailsView()
```

<a id="sym-749944"></a>

## UStateTreeEditorMode::OnStateParametersChanged::__anoncf395fee0102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 145 · function

```
UStateTreeEditorMode::OnStateParametersChanged::__anoncf395fee0102(UStateTreeState& State, UStateTreeState* )
```

Лямбда AST · строки 145–151

```
144 Захват лямбды — [&ChangedStateID]
146 Если (State.Type == EStateTreeStateType::Linked && State.LinkedSubtree.ID == ChangedStateID)
148   Вызывает State.UpdateParametersFromLinkedSubtree()
150 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749945"></a>

## UStateTreeEditorMode::HandleMessageTokenClicked

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 160 · function

```
void UStateTreeEditorMode::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken) const
```

AST · строки 160–175

```
162 Если (InMessageToken->GetType() == EMessageToken::Object)
164   Объявляет — const TSharedRef<FUObjectToken> ObjectToken = StaticCastSharedRef<FUObjectToken>(InMessageToken);
166   Если (UStateTreeState* State = Cast<UStateTreeState>(ObjectToken->GetObject().Get()))
168     Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
170       Вызывает StateTreeEditingSubsystem->FindOrAddViewModel(GetStateTree())->SetSelection(State)
```

<a id="sym-749946"></a>

## UStateTreeEditorMode::Exit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 177 · function

```
void UStateTreeEditorMode::Exit()
```

AST · строки 177–238

```
179 Если (Toolkit.IsValid())
181   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
182   Вызывает Toolkit.Reset()
185 Если (UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
187   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
189     Вызывает Context->EditorHostInterface->OnStateTreeChanged().RemoveAll(this)
191     Если (TSharedPtr<IMessageLogListing> MessageLogListing = GetMessageLogListing())
193       Вызывает MessageLogListing->OnMessageTokenClicked().RemoveAll(this)
196     Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
198       Вызывает DetailsView->OnFinishedChangingProperties().RemoveAll(this)
199       Вызывает DetailsView->SetExtensionHandler(nullptr)
200       Вызывает DetailsView->SetChildrenCustomizationHandler(nullptr)
203     Если (TSharedPtr<IDetailsView> AssetDetailsView = GetAssetDetailsView())
205       Вызывает AssetDetailsView->OnFinishedChangingProperties().RemoveAll(this)
206       Вызывает AssetDetailsView->SetExtensionHandler(nullptr)
207       Вызывает AssetDetailsView->SetChildrenCustomizationHandler(nullptr)
208       Записывает в bForceAssetDetailViewToRefresh значение true
213 Если (CachedStateTree.IsValid())
215   Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
217     Объявляет — TSharedRef<FStateTreeViewModel> ViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(CachedStateTree.Get());
219     Вызывает ViewModel->GetOnAssetChanged().RemoveAll(this)
220     Вызывает ViewModel->GetOnStateAdded().RemoveAll(this)
221     Вызывает ViewModel->GetOnStatesRemoved().RemoveAll(this)
222     Вызывает ViewModel->GetOnStatesMoved().RemoveAll(this)
223     Вызывает ViewModel->GetOnStateNodesChanged().RemoveAll(this)
224     Вызывает ViewModel->GetOnSelectionChanged().RemoveAll(this)
225     Вызывает ViewModel->GetOnBringNodeToFocus().RemoveAll(this)
226     Вызывает ViewModel->GetOnBringBindingPathToFocus().RemoveAll(this)
231 Вызывает UE::StateTree::Delegates::OnIdentifierChanged.RemoveAll(this)
232 Вызывает UE::StateTree::Delegates::OnSchemaChanged.RemoveAll(this)
233 Вызывает UE::StateTree::Delegates::OnParametersChanged.RemoveAll(this)
234 Вызывает UE::StateTree::Delegates::OnGlobalDataChanged.RemoveAll(this)
235 Вызывает UE::StateTree::Delegates::OnStateParametersChanged.RemoveAll(this)
236 Вызывает UE::StateTree::PropertyBinding::OnStateTreePropertyBindingChanged.RemoveAll(this)
237 Вызывает Super::Exit()
```

<a id="sym-749947"></a>

## UStateTreeEditorMode::CreateToolkit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 240 · function

```
void UStateTreeEditorMode::CreateToolkit()
```

AST · строки 240–243

```
242 Записывает в Toolkit значение MakeShareable(new FStateTreeEditorModeToolkit(this))
```

<a id="sym-749948"></a>

## UStateTreeEditorMode::OnStateTreeChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 245 · function

```
void UStateTreeEditorMode::OnStateTreeChanged()
```

AST · строки 245–301

```
247 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
248 Если (const UStateTreeEditorContext* Context = ContextStore->FindContext<UStateTreeEditorContext>())
250   Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
252     Если (CachedStateTree.IsValid())
254       Объявляет — TSharedRef<FStateTreeViewModel> OldViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(CachedStateTree.Get());
256       Вызывает OldViewModel->GetOnAssetChanged().RemoveAll(this)
257       Вызывает OldViewModel->GetOnStateAdded().RemoveAll(this)
258       Вызывает OldViewModel->GetOnStatesRemoved().RemoveAll(this)
259       Вызывает OldViewModel->GetOnStatesMoved().RemoveAll(this)
260       Вызывает OldViewModel->GetOnStateNodesChanged().RemoveAll(this)
261       Вызывает OldViewModel->GetOnSelectionChanged().RemoveAll(this)
262       Вызывает OldViewModel->GetOnBringNodeToFocus().RemoveAll(this)
263       Вызывает OldViewModel->GetOnBringBindingPathToFocus().RemoveAll(this)
268   Объявляет — UStateTree* StateTree = Context->EditorHostInterface->GetStateTree();
269   Записывает в CachedStateTree значение StateTree
270   Вызывает UpdateAsset()
272   Если (TSharedPtr<IDetailsView> AssetDetailsView = GetAssetDetailsView())
274     Вызывает AssetDetailsView->SetObject(StateTree ? StateTree->EditorData : nullptr, bForceAssetDetailViewToRefresh)
275     Записывает в bForceAssetDetailViewToRefresh значение false
278   Если (StateTree)
280     Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
282       Объявляет — TSharedRef<FStateTreeViewModel> NewViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(StateTree);
284       Вызывает NewViewModel->GetOnAssetChanged().AddUObject(this, &UStateTreeEditorMode::HandleModelAssetChanged)
285       Вызывает NewViewModel->GetOnStateAdded().AddUObject(this, &UStateTreeEditorMode::HandleStateAdded)
286       Вызывает NewViewModel->GetOnStatesRemoved().AddUObject(this, &UStateTreeEditorMode::HandleStatesRemoved)
287       Вызывает NewViewModel->GetOnStatesMoved().AddUObject(this, &UStateTreeEditorMode::HandleOnStatesMoved)
288       Вызывает NewViewModel->GetOnStateNodesChanged().AddUObject(this, &UStateTreeEditorMode::HandleOnStateNodesChanged)
289       Вызывает NewViewModel->GetOnSelectionChanged().AddUObject(this, &UStateTreeEditorMode::HandleModelSelectionChanged)
290       Вызывает NewViewModel->GetOnBringNodeToFocus().AddUObject(this, &UStateTreeEditorMode::HandleModelBringNodeToFocus)
291       Вызывает NewViewModel->GetOnBringBindingPathToFocus().AddUObject(this, &UStateTreeEditorMode::HandleModelBringBindingPathToFocus)
297 Если (Toolkit)
299   Вызывает StaticCastSharedPtr<FStateTreeEditorModeToolkit>(Toolkit)->OnStateTreeChanged()
```

<a id="sym-749949"></a>

## UE::StateTree::Editor::Internal::SetSaveOnCompileSetting

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 306 · function

```
void UE::StateTree::Editor::Internal::SetSaveOnCompileSetting(const EStateTreeSaveOnCompile NewSetting)
```

AST · строки 306–311

```
308 Объявляет — UStateTreeEditorSettings* Settings = GetMutableDefault<UStateTreeEditorSettings>();
309 Записывает в Settings->SaveOnCompile значение NewSetting
310 Вызывает Settings->SaveConfig()
```

<a id="sym-749950"></a>

## UE::StateTree::Editor::Internal::IsSaveOnCompileOptionSet

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 313 · function

```
bool UE::StateTree::Editor::Internal::IsSaveOnCompileOptionSet(const EStateTreeSaveOnCompile Option)
```

AST · строки 313–317

```
315 Объявляет — const UStateTreeEditorSettings* Settings = GetDefault<UStateTreeEditorSettings>();
316 Возвращает (Settings->SaveOnCompile == Option)
```

<a id="sym-749951"></a>

## UE::StateTree::Editor::Internal::GetLogCompilationResultCVar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 319 · function

```
IConsoleVariable * UE::StateTree::Editor::Internal::GetLogCompilationResultCVar()
```

AST · строки 319–323

```
321 Объявляет — static IConsoleVariable* FoundVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("StateTree.Compiler.LogResultOnCompilationCompleted"));
322 Возвращает FoundVariable
```

<a id="sym-749952"></a>

## UE::StateTree::Editor::Internal::ToggleLogCompilationResult

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 325 · function

```
void UE::StateTree::Editor::Internal::ToggleLogCompilationResult()
```

AST · строки 325–332

```
327 Объявляет — IConsoleVariable* LogResultCVar = GetLogCompilationResultCVar();
328 Если (ensure(LogResultCVar))
330   Вызывает LogResultCVar->Set(!LogResultCVar->GetBool(), ECVF_SetByConsole)
```

<a id="sym-749953"></a>

## UE::StateTree::Editor::Internal::IsLogCompilationResult

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 334 · function

```
bool UE::StateTree::Editor::Internal::IsLogCompilationResult()
```

AST · строки 334–338

```
336 Объявляет — IConsoleVariable* LogResultCVar = GetLogCompilationResultCVar();
337 Возвращает LogResultCVar ? LogResultCVar->GetBool() : false
```

<a id="sym-749954"></a>

## UE::StateTree::Editor::Internal::GetLogDependenciesCVar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 340 · function

```
IConsoleVariable * UE::StateTree::Editor::Internal::GetLogDependenciesCVar()
```

AST · строки 340–344

```
342 Объявляет — static IConsoleVariable* FoundVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("StateTree.Compiler.LogDependenciesOnCompilation"));
343 Возвращает FoundVariable
```

<a id="sym-749955"></a>

## UE::StateTree::Editor::Internal::ToggleLogDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 346 · function

```
void UE::StateTree::Editor::Internal::ToggleLogDependencies()
```

AST · строки 346–353

```
348 Объявляет — IConsoleVariable* LogResultCVar = GetLogDependenciesCVar();
349 Если (ensure(LogResultCVar))
351   Вызывает LogResultCVar->Set(!LogResultCVar->GetBool(), ECVF_SetByConsole)
```

<a id="sym-749956"></a>

## UE::StateTree::Editor::Internal::IsLogDependencies

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 355 · function

```
bool UE::StateTree::Editor::Internal::IsLogDependencies()
```

AST · строки 355–359

```
357 Объявляет — IConsoleVariable* LogResultCVar = GetLogDependenciesCVar();
358 Возвращает LogResultCVar ? LogResultCVar->GetBool() : false
```

<a id="sym-749957"></a>

## UStateTreeEditorMode::BindToolkitCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 362 · function

```
void UStateTreeEditorMode::BindToolkitCommands(const TSharedRef<FUICommandList> & ToolkitCommands)
```

AST · строки 362–407

```
364 Вызывает FStateTreeEditorCommands::Register()
365 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
367 Вызывает ToolkitCommands->MapAction( Commands.Compile, FExecuteAction::CreateUObject(this, &UStateTreeEditorMode::Compile), FCanExecuteAction::CreateUObject(this, &UStateTreeEditorMode::CanCompile), FIsActionChecked(), FIsActionButtonVisible::CreateUObject(this, &UStateTreeEditorMode::IsCompileVisible))
374 Вызывает ToolkitCommands->MapAction( FStateTreeEditorCommands::Get().SaveOnCompile_Never, FExecuteAction::CreateStatic(&UE::StateTree::Editor::Internal::SetSaveOnCompileSetting, EStateTreeSaveOnCompile::Never), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UE::StateTree::Editor::Internal::IsSaveOnCompileOptionSet, EStateTreeSaveOnCompile::Never), FIsActionButtonVisible::CreateUObject(this, &UStateTreeEditorMode::HasValidStateTree) )
381 Вызывает ToolkitCommands->MapAction( FStateTreeEditorCommands::Get().SaveOnCompile_SuccessOnly, FExecuteAction::CreateStatic(&UE::StateTree::Editor::Internal::SetSaveOnCompileSetting, EStateTreeSaveOnCompile::SuccessOnly), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UE::StateTree::Editor::Internal::IsSaveOnCompileOptionSet, EStateTreeSaveOnCompile::SuccessOnly), FIsActionButtonVisible::CreateUObject(this, &UStateTreeEditorMode::HasValidStateTree) )
388 Вызывает ToolkitCommands->MapAction( FStateTreeEditorCommands::Get().SaveOnCompile_Always, FExecuteAction::CreateStatic(&UE::StateTree::Editor::Internal::SetSaveOnCompileSetting, EStateTreeSaveOnCompile::Always), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UE::StateTree::Editor::Internal::IsSaveOnCompileOptionSet, EStateTreeSaveOnCompile::Always), FIsActionButtonVisible::CreateUObject(this, &UStateTreeEditorMode::HasValidStateTree) )
395 Вызывает ToolkitCommands->MapAction( FStateTreeEditorCommands::Get().LogCompilationResult, FExecuteAction::CreateStatic(&UE::StateTree::Editor::Internal::ToggleLogCompilationResult), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UE::StateTree::Editor::Internal::IsLogCompilationResult) )
401 Вызывает ToolkitCommands->MapAction( FStateTreeEditorCommands::Get().LogDependencies, FExecuteAction::CreateStatic(&UE::StateTree::Editor::Internal::ToggleLogDependencies), FCanExecuteAction(), FIsActionChecked::CreateStatic(&UE::StateTree::Editor::Internal::IsLogDependencies) )
```

<a id="sym-749958"></a>

## UStateTreeEditorMode::OnPropertyBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 409 · function

```
void UStateTreeEditorMode::OnPropertyBindingChanged(const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath)
```

Передаёт управление UpdateAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает UpdateAsset()
```

<a id="sym-749959"></a>

## UStateTreeEditorMode::BindCommands

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 414 · function

```
void UStateTreeEditorMode::BindCommands()
```

AST · строки 414–419

```
416 Вызывает UEdMode::BindCommands()
417 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
418 Вызывает BindToolkitCommands(CommandList)
```

<a id="sym-749960"></a>

## UStateTreeEditorMode::Compile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 421 · function

```
void UStateTreeEditorMode::Compile()
```

AST · строки 421–474

```
423 Объявляет — UStateTree* StateTree = GetStateTree();
425 Если (!StateTree)
427   Завершает вызов без значения
430 Вызывает UpdateAsset()
432 Если (TSharedPtr<IMessageLogListing> Listing = GetMessageLogListing())
434   Вызывает Listing->ClearMessages()
437 Объявляет — FStateTreeCompilerLog Log;
438 Объявляет — const bool bCompileSucceeded = UStateTreeEditingSubsystem::CompileStateTree(StateTree, Log);
440 Если (bCompileSucceeded)
446   Объявляет — const IConsoleVariable* CVarCheckOuters = IConsoleManager::Get().FindConsoleVariable(TEXT("StateTree.Compiler.bEnableCheckOutersOnCompilationSucceeded"));
447   Если (!CVarCheckOuters || !CVarCheckOuters->GetBool())
449     Вызывает FStateTreeCompiler::CheckCompiledStateTreeOuters(StateTree, Log)
453 Если (TSharedPtr<IMessageLogListing> Listing = GetMessageLogListing())
455   Вызывает Log.AppendToLog(Listing.Get())
457   Если (!bCompileSucceeded)
460     Вызывает ShowCompilerTab()
465 Объявляет — const UStateTreeEditorSettings* Settings = GetMutableDefault<UStateTreeEditorSettings>();
466 Объявляет — const bool bShouldSaveOnCompile = ((Settings->SaveOnCompile == EStateTreeSaveOnCompile::Always) || ((Settings->SaveOnCompile == EStateTreeSaveOnCompile::SuccessOnly) && bCompileSucceeded));
469 Если (bShouldSaveOnCompile)
471   Объявляет — const TArray<UPackage*> PackagesToSave { StateTree->GetOutermost() };
472   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, /*bCheckDirty =*/true, /*bPromptToSave =*/false)
```

<a id="sym-749961"></a>

## UStateTreeEditorMode::CanCompile

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 476 · function

```
bool UStateTreeEditorMode::CanCompile() const
```

AST · строки 476–490

```
478 Если (GetStateTree() == nullptr)
480   Возвращает false
484 Если (GEditor->IsPlaySessionInProgress())
486   Возвращает false
489 Возвращает true
```

<a id="sym-749962"></a>

## UStateTreeEditorMode::IsCompileVisible

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 492 · function

```
bool UStateTreeEditorMode::IsCompileVisible() const
```

AST · строки 492–509

```
494 Объявляет — const UInteractiveToolManager* ToolManager = GetToolManager();
495 Если (!HasValidStateTree() || ToolManager == nullptr)
497   Возвращает false
500 Если (const UContextObjectStore* ContextObjectStore = ToolManager->GetContextObjectStore())
502   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
504     Возвращает Context->EditorHostInterface->ShouldShowCompileButton()
508 Возвращает true
```

<a id="sym-749963"></a>

## UStateTreeEditorMode::HasValidStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 511 · function

```
bool UStateTreeEditorMode::HasValidStateTree() const
```

AST · строки 511–514

```
513 Возвращает GetStateTree() != nullptr
```

<a id="sym-749964"></a>

## UStateTreeEditorMode::HandleModelAssetChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 516 · function

```
void UStateTreeEditorMode::HandleModelAssetChanged()
```

Передаёт управление UpdateAsset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает UpdateAsset()
```

<a id="sym-749965"></a>

## UStateTreeEditorMode::HandleModelSelectionChanged

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 521 · function

```
void UStateTreeEditorMode::HandleModelSelectionChanged(const TArray<TWeakObjectPtr<UStateTreeState>> & InSelectedStates) const
```

AST · строки 521–536

```
523 Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
525   Объявляет — TArray<UObject*> Selected;
526   Вызывает Selected.Reserve(InSelectedStates.Num())
527   Перебор — for (const TWeakObjectPtr<UStateTreeState>& WeakState : InSelectedStates)
529     Если (UStateTreeState* State = WeakState.Get())
531       Вызывает Selected.Add(State)
534   Вызывает DetailsView->SetObjects(Selected)
```

<a id="sym-749966"></a>

## UStateTreeEditorMode::HandleModelBringNodeToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 538 · function

```
void UStateTreeEditorMode::HandleModelBringNodeToFocus(const UStateTreeState * State,const FGuid NodeID) const
```

AST · строки 538–542

```
540 Объявляет — const FPropertyBindingPath& BindingPathToNode = FPropertyBindingPath(NodeID);
541 Возвращает HandleModelBringBindingPathToFocus(State, BindingPathToNode)
```

<a id="sym-749967"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 544 · function

```
void UStateTreeEditorMode::HandleModelBringBindingPathToFocus(const UStateTreeState * State,const FPropertyBindingPath & InBindingPath) const
```

AST · строки 544–973

```
546 Объявляет — auto BringToFocus = [Self = this](const FPropertyPath& HighlightPath, TSharedPtr<IDetailsView> DetailsView) { if (Self->HighlightTimerHandle.IsValid()) { if (TSharedPtr<IDetailsView> AssetDetailsView = Self->GetAssetDetailsView()) { AssetDetailsView->HighlightProperty({}); } if (TSharedPtr<IDetailsView> StateDetailsView = Self->GetDetailsView()) { StateDetailsView->HighlightProperty({}); } GEditor->GetTimerManager()->ClearTimer(Self->HighlightTimerHandle); } constexpr bool bExpandProperty = true; DetailsView->ScrollPropertyIntoView(HighlightPath, bExpandProperty); DetailsView->HighlightProperty(HighlightPath); constexpr bool bLoop = false; GEditor->GetTimerManager()->SetTimer( Self->HighlightTimerHandle, FTimerDelegate::CreateLambda([WeakEditorMode = TWeakObjectPtr<const UStateTreeEditorMode>(Self), WeakSelectionDetailsView = DetailsView.ToWeakPtr()]() { if (TSharedPtr<IDetailsView> SelectionDetailsView = WeakSelectionDetailsView.Pin()) { SelectionDetailsView->HighlightProperty({}); } if (const UStateTreeEditorMode* EditorModePtr = WeakEditorMode.Get()) { EditorModePtr->HighlightTimerHandle.Invalidate(); } }), 1.0f, bLoop); };
586 Объявляет — auto MakeHighlightPathFromIndirections = [](FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath, int32 InStartIndex = 0) { check(InStartIndex >= 0); // We want it to be in sync with what we show constexpr bool bHandleRedirects = false; // We want to have partial path to find the most match one constexpr bool bResetIndirectionsIfFailed = false; TArray<FPropertyBindingPathIndirection> Indirections; InPropertyBindingPath.ResolveIndirectionsWithValue(InValue, Indirections, nullptr, bHandleRedirects, bResetIndirectionsIfFailed); for (int32 Idx = InStartIndex; Idx < Indirections.Num(); ++Idx) { const FPropertyBindingPathIndirection& Indirection = Indirections[Idx]; if (FProperty* Property = const_cast<FProperty*>(Indirection.GetProperty())) { OutHighlightPath.AddProperty(FPropertyInfo(Property, Indirection.GetArrayIndex())); } } };
607 Объявляет — auto MakeHighlightPathFromEvent = [&MakeHighlightPathFromIndirections](FProperty* InEventProperty, const FStateTreeBindableStructDesc& InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath) { // @todo: see UE-356039. We can only track up to RequiredEvent level because StateTree Event populates "fake" property row not associated with any PropertyNode. // Once the customization is moved to BindingExtension, StateTree Event should just use InstancedStruct to populate rows, and we will be able to track property paths. check(InDesc.DataSource == EStateTreeBindableStructSource::StateEvent || InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent); OutHighlightPath.AddProperty(FPropertyInfo(InEventProperty)); OutHighlightPath.AddProperty(FPropertyInfo(FStateTreeEventDesc::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeEventDesc, PayloadStruct)))); // Skip InstanceStruct constexpr int32 IndirectionStartIndex = 1; MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath, IndirectionStartIndex); };
622 Объявляет — auto MakeHighlightPathFromTransition = [&MakeHighlightPathFromEvent, &MakeHighlightPathFromIndirections](TNotNull<const UStateTreeState*> InState, const FStateTreeBindableStructDesc& InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath) { check(InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent || InDesc.DataSource == EStateTreeBindableStructSource::Transition); const FGuid& StructID = InDesc.ID; if (FArrayProperty* TransitionArrayProperty = CastFieldChecked<FArrayProperty>(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions)))) { const int32 Index = InState->Transitions.IndexOfByPredicate([&StructID, &InDesc](const FStateTreeTransition& Element) { if (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent) { return Element.GetEventID() == StructID; } return Element.ID == StructID; }); if (Index != INDEX_NONE) { OutHighlightPath.AddProperty(FPropertyInfo(TransitionArrayProperty)); OutHighlightPath.AddProperty(FPropertyInfo(TransitionArrayProperty->Inner, Index)); if (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent) { FProperty* RequiredEventProperty = FStateTreeTransition::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, RequiredEvent)); MakeHighlightPathFromEvent(RequiredEventProperty, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else { MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath); } } } };
658 Объявляет — auto MakeHighlightPathFromNode = [&MakeHighlightPathFromIndirections]<typename NodeOwnerType>( FName InNodePropertyName, const TConstArrayView<FStateTreeEditorNode> InNodes, const FStateTreeBindableStructDesc& InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath) requires (TIsDerivedFrom<NodeOwnerType, UStateTreeState>::Value || TIsDerivedFrom<NodeOwnerType, UStateTreeEditorData>::Value || TIsDerivedFrom<NodeOwnerType, FStateTreeTransition>::Value || TIsDerivedFrom<NodeOwnerType, FStateTreePropertyPathBinding>::Value) { const FGuid& StructID = InDesc.ID; const int32 Index = InNodes.IndexOfByPredicate([&StructID](const FStateTreeEditorNode& Element) { // Binding could be static or dynamic return Element.ID == StructID || Element.GetNodeID() == StructID; }); if (Index != INDEX_NONE) { // For Property Functions, we directly append the property function node instance to the bound property if constexpr (!TIsDerivedFrom<NodeOwnerType, FStateTreePropertyPathBinding>::Value) { FProperty* NodeProperty; if constexpr (TIsDerivedFrom<NodeOwnerType, UObject>::Value) { NodeProperty = NodeOwnerType::StaticClass()->FindPropertyByName(InNodePropertyName); } else { NodeProperty = NodeOwnerType::StaticStruct()->FindPropertyByName(InNodePropertyName); } OutHighlightPath.AddProperty(FPropertyInfo(NodeProperty)); if (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NodeProperty)) { OutHighlightPath.AddProperty(FPropertyInfo(ArrayProperty->Inner, Index)); } } check(InDesc.Struct); FName InnerPropertyName; if (InDesc.Struct->IsChildOf<UObject>()) { InnerPropertyName = GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, InstanceObject); } else if (InDesc.Struct->IsChildOf<FStateTreeNodeBase>()) { InnerPropertyName = GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Node); } else { InnerPropertyName = GET_MEMBER_NAME_CHECKED(FStateTreeEditorNode, Instance); } OutHighlightPath.AddProperty(FPropertyInfo(FStateTreeEditorNode::StaticStruct()->FindPropertyByName(InnerPropertyName))); MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath); } };
722 Объявляет — auto MakeHighlightPathFromParameters = [&MakeHighlightPathFromIndirections](const FStateTreeBindableStructDesc & InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath) { check(InDesc.DataSource == EStateTreeBindableStructSource::Parameter || InDesc.DataSource == EStateTreeBindableStructSource::StateParameter); if (InDesc.DataSource == EStateTreeBindableStructSource::Parameter) { // Properties are private, cant go through GET_MEMBER_NAME OutHighlightPath.AddProperty(FPropertyInfo(UStateTreeEditorData::StaticClass()->FindPropertyByName(TEXT("RootParameterPropertyBag")))); } else { OutHighlightPath.AddProperty(FPropertyInfo(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Parameters)))); OutHighlightPath.AddProperty(FPropertyInfo(FStateTreeStateParameters::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, Parameters)))); } OutHighlightPath.AddProperty(FPropertyInfo(FInstancedPropertyBag::StaticStruct()->FindPropertyByName(TEXT("Value")))); MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath); };
742 Объявляет — auto MakeHighlightPath = [State, &MakeHighlightPathFromNode, &MakeHighlightPathFromTransition, &MakeHighlightPathFromEvent, &MakeHighlightPathFromParameters]( auto&& Self, const FStateTreeBindableStructDesc& InDesc, const FPropertyBindingPath& InPropertyBindingPath, const FStateTreeDataView InValue, TNotNull<const UStateTreeEditorData*> InTreeData, FPropertyPath& OutHighlightPath) ->void { if (InDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction) { if (const FStateTreeEditorPropertyBindings* Bindings = InTreeData->GetPropertyEditorBindings()) { for (const FStateTreePropertyPathBinding& Binding : Bindings->GetBindings()) { if (Binding.GetSourcePath().GetStructID() == InDesc.ID) { InTreeData->VisitAllNodes([&Binding, &Self, InTreeData, &OutHighlightPath](const UStateTreeState* State, const FStateTreeBindableStructDesc& InTargetStructDesc, const FStateTreeDataView InTargetStructValue) { if (Binding.GetTargetPath().GetStructID() == InTargetStructDesc.ID) { Self(Self, InTargetStructDesc, Binding.GetTargetPath(), InTargetStructValue, InTreeData, OutHighlightPath); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; }); constexpr FName EmptyName; MakeHighlightPathFromNode.operator()<FStateTreePropertyPathBinding>( EmptyName, TConstArrayView<FStateTreeEditorNode>(Binding.GetPropertyFunctionNode().GetPtr<FStateTreeEditorNode>(), 1), InDesc, InValue, InPropertyBindingPath, OutHighlightPath ); break; } } } } else if (InDesc.DataSource == EStateTreeBindableStructSource::GlobalTask) { MakeHighlightPathFromNode.operator()<UStateTreeEditorData>( GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks), InTreeData->GlobalTasks, InDesc, InValue, InPropertyBindingPath, OutHighlightPath ); } else if (InDesc.DataSource == EStateTreeBindableStructSource::Evaluator) { MakeHighlightPathFromNode.operator()<UStateTreeEditorData>( GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators), InTreeData->Evaluators, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::Parameter) { MakeHighlightPathFromParameters(InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::Context) { // Do nothing. We cannot highlight a category node and there is no property nodes associated with context } else if (State) { if (InDesc.DataSource == EStateTreeBindableStructSource::StateParameter) { MakeHighlightPathFromParameters(InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::Task) { MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, Tasks), State->Tasks, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); if (!OutHighlightPath.IsValid()) { MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, SingleTask), TConstArrayView<FStateTreeEditorNode>(&State->SingleTask, 1), InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } } else if (InDesc.DataSource == EStateTreeBindableStructSource::Condition) { MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, EnterConditions), State->EnterConditions, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); if (!OutHighlightPath.IsValid()) { FPropertyPath TempHighlightPath; for (int32 Idx = 0; Idx < State->Transitions.Num(); ++Idx) { const FStateTreeTransition& Transition = State->Transitions[Idx]; MakeHighlightPathFromNode.operator()<FStateTreeTransition>( GET_MEMBER_NAME_CHECKED(FStateTreeTransition, Conditions), Transition.Conditions, InDesc, InValue, InPropertyBindingPath, TempHighlightPath); if (TempHighlightPath.IsValid()) { FArrayProperty* TransitionsProperty = CastFieldChecked<FArrayProperty>(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions))); check(TransitionsProperty); OutHighlightPath.AddProperty(FPropertyInfo(TransitionsProperty)); OutHighlightPath.AddProperty(FPropertyInfo(TransitionsProperty->Inner, Idx)); for (int32 PropertyInfoIdx = 0; PropertyInfoIdx < TempHighlightPath.GetNumProperties(); ++PropertyInfoIdx) { OutHighlightPath.AddProperty(TempHighlightPath.GetPropertyInfo(PropertyInfoIdx)); } break; } } } } else if (InDesc.DataSource == EStateTreeBindableStructSource::Consideration) { MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, Considerations), State->Considerations, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::Transition) { MakeHighlightPathFromTransition( State, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent) { MakeHighlightPathFromTransition( State, InDesc, InValue, InPropertyBindingPath, OutHighlightPath); } else if (InDesc.DataSource == EStateTreeBindableStructSource::StateEvent) { MakeHighlightPathFromEvent( UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter)), InDesc, InValue, InPropertyBindingPath, OutHighlightPath ); } } };
925 Объявляет — UStateTree* StateTree = GetStateTree();
926 Если (StateTree == nullptr)
928   Завершает вызов без значения
930 Объявляет — const UStateTreeEditorData* TreeData = Cast<UStateTreeEditorData>(StateTree->EditorData);
931 Если (TreeData == nullptr)
933   Завершает вызов без значения
936 Объявляет — TSharedPtr<IDetailsView> DetailsView = State ? GetDetailsView() : GetAssetDetailsView();
937 Если (!DetailsView.IsValid())
939   Завершает вызов без значения
942 Объявляет — const FGuid& StructID = InBindingPath.GetStructID();
944 Объявляет — FPropertyPath HighlightPath;
946 Если (State)
948   Вызывает TreeData->VisitStateNodes(*State, [&StructID, TreeData, &HighlightPath, &InBindingPath, &MakeHighlightPath](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == StructID) { MakeHighlightPath(MakeHighlightPath, Desc, InBindingPath, Value, TreeData, HighlightPath); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
958 Иначе
960   Вызывает TreeData->VisitGlobalNodes([&StructID, TreeData, &HighlightPath, &InBindingPath, &MakeHighlightPath](const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value) { if (Desc.ID == StructID) { MakeHighlightPath(MakeHighlightPath, Desc, InBindingPath, Value, TreeData, HighlightPath); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
972 Вызывает BringToFocus(HighlightPath, DetailsView)
```

<a id="sym-749968"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0202

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 547 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0202(const FPropertyPath& HighlightPath, TSharedPtr<IDetailsView> DetailsView)
```

Лямбда AST · строки 547–584

```
546 Захват лямбды — [Self = this]
548 Если (Self->HighlightTimerHandle.IsValid())
550   Если (TSharedPtr<IDetailsView> AssetDetailsView = Self->GetAssetDetailsView())
552     Вызывает AssetDetailsView->HighlightProperty({})
555   Если (TSharedPtr<IDetailsView> StateDetailsView = Self->GetDetailsView())
557     Вызывает StateDetailsView->HighlightProperty({})
560   Вызывает GEditor->GetTimerManager()->ClearTimer(Self->HighlightTimerHandle)
563 Объявляет — constexpr bool bExpandProperty = true;
564 Вызывает DetailsView->ScrollPropertyIntoView(HighlightPath, bExpandProperty)
565 Вызывает DetailsView->HighlightProperty(HighlightPath)
567 Объявляет — constexpr bool bLoop = false;
568 Вызывает GEditor->GetTimerManager()->SetTimer( Self->HighlightTimerHandle, FTimerDelegate::CreateLambda([WeakEditorMode = TWeakObjectPtr<const UStateTreeEditorMode>(Self), WeakSelectionDetailsView = DetailsView.ToWeakPtr()]() { if (TSharedPtr<IDetailsView> SelectionDetailsView = WeakSelectionDetailsView.Pin()) { SelectionDetailsView->HighlightProperty({}); } if (const UStateTreeEditorMode* EditorModePtr = WeakEditorMode.Get()) { EditorModePtr->HighlightTimerHandle.Invalidate(); } }), 1.0f, bLoop)
```

<a id="sym-749969"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0202::__anoncf395fee0302

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 571 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0202::__anoncf395fee0302()
```

Лямбда AST · строки 571–581

```
570 Захват лямбды — [WeakEditorMode = TWeakObjectPtr<const UStateTreeEditorMode>(Self), WeakSelectionDetailsView = DetailsView.ToWeakPtr()]
572 Если (TSharedPtr<IDetailsView> SelectionDetailsView = WeakSelectionDetailsView.Pin())
574   Вызывает SelectionDetailsView->HighlightProperty({})
577 Если (const UStateTreeEditorMode* EditorModePtr = WeakEditorMode.Get())
579   Вызывает EditorModePtr->HighlightTimerHandle.Invalidate()
```

<a id="sym-749970"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0402

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 587 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0402(FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath, int32 InStartIndex = 0)
```

Лямбда AST · строки 587–605

```
586 Захват лямбды — []
588 Вызывает check(InStartIndex >= 0)
591 Объявляет — constexpr bool bHandleRedirects = false;
593 Объявляет — constexpr bool bResetIndirectionsIfFailed = false;
594 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
596 Вызывает InPropertyBindingPath.ResolveIndirectionsWithValue(InValue, Indirections, nullptr, bHandleRedirects, bResetIndirectionsIfFailed)
597 Цикл — for (int32 Idx = InStartIndex; Idx < Indirections.Num(); ++Idx)
599   Объявляет — const FPropertyBindingPathIndirection& Indirection = Indirections[Idx];
600   Если (FProperty* Property = const_cast<FProperty*>(Indirection.GetProperty()))
602     Вызывает OutHighlightPath.AddProperty(FPropertyInfo(Property, Indirection.GetArrayIndex()))
```

<a id="sym-749971"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0502

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 608 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0502(FProperty* InEventProperty, const FStateTreeBindableStructDesc& InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath)
```

Лямбда AST · строки 608–620

```
607 Захват лямбды — [&MakeHighlightPathFromIndirections]
612 Вызывает check(InDesc.DataSource == EStateTreeBindableStructSource::StateEvent || InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent)
614 Вызывает OutHighlightPath.AddProperty(FPropertyInfo(InEventProperty))
615 Вызывает OutHighlightPath.AddProperty(FPropertyInfo(FStateTreeEventDesc::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeEventDesc, PayloadStruct))))
618 Объявляет — constexpr int32 IndirectionStartIndex = 1;
619 Вызывает MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath, IndirectionStartIndex)
```

<a id="sym-749972"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0602

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 623 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0602(TNotNull<const UStateTreeState*> InState, const FStateTreeBindableStructDesc& InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath)
```

Лямбда AST · строки 623–656

```
622 Захват лямбды — [&MakeHighlightPathFromEvent, &MakeHighlightPathFromIndirections]
624 Вызывает check(InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent || InDesc.DataSource == EStateTreeBindableStructSource::Transition)
626 Объявляет — const FGuid& StructID = InDesc.ID;
628 Если (FArrayProperty* TransitionArrayProperty = CastFieldChecked<FArrayProperty>(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions))))
630   Объявляет — const int32 Index = InState->Transitions.IndexOfByPredicate([&StructID, &InDesc](const FStateTreeTransition& Element) { if (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent) { return Element.GetEventID() == StructID; } return Element.ID == StructID; });
640   Если (Index != INDEX_NONE)
642     Вызывает OutHighlightPath.AddProperty(FPropertyInfo(TransitionArrayProperty))
643     Вызывает OutHighlightPath.AddProperty(FPropertyInfo(TransitionArrayProperty->Inner, Index))
645     Если (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent)
647       Объявляет — FProperty* RequiredEventProperty = FStateTreeTransition::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeTransition, RequiredEvent));
648       Вызывает MakeHighlightPathFromEvent(RequiredEventProperty, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
650     Иначе
652       Вызывает MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath)
```

<a id="sym-749973"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0602::__anoncf395fee0702

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 631 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0602::__anoncf395fee0702(const FStateTreeTransition& Element)
```

Лямбда AST · строки 631–638

```
630 Захват лямбды — [&StructID, &InDesc]
632 Если (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent)
634   Возвращает Element.GetEventID() == StructID
637 Возвращает Element.ID == StructID
```

<a id="sym-749974"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0802

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 673 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0802(const FStateTreeEditorNode& Element)
```

Лямбда AST · строки 673–676

```
672 Захват лямбды — [&StructID]
675 Возвращает Element.ID == StructID || Element.GetNodeID() == StructID
```

<a id="sym-749975"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0902

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 723 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0902(const FStateTreeBindableStructDesc & InDesc, FStateTreeDataView InValue, const FPropertyBindingPath& InPropertyBindingPath, FPropertyPath& OutHighlightPath)
```

Лямбда AST · строки 723–740

```
722 Захват лямбды — [&MakeHighlightPathFromIndirections]
724 Вызывает check(InDesc.DataSource == EStateTreeBindableStructSource::Parameter || InDesc.DataSource == EStateTreeBindableStructSource::StateParameter)
726 Если (InDesc.DataSource == EStateTreeBindableStructSource::Parameter)
729   Вызывает OutHighlightPath.AddProperty(FPropertyInfo(UStateTreeEditorData::StaticClass()->FindPropertyByName(TEXT("RootParameterPropertyBag"))))
731 Иначе
733   Вызывает OutHighlightPath.AddProperty(FPropertyInfo(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Parameters))))
734   Вызывает OutHighlightPath.AddProperty(FPropertyInfo(FStateTreeStateParameters::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStateTreeStateParameters, Parameters))))
737 Вызывает OutHighlightPath.AddProperty(FPropertyInfo(FInstancedPropertyBag::StaticStruct()->FindPropertyByName(TEXT("Value"))))
739 Вызывает MakeHighlightPathFromIndirections(InValue, InPropertyBindingPath, OutHighlightPath)
```

<a id="sym-749976"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0a02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 750 · function

```
void UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0a02( auto&& Self, const FStateTreeBindableStructDesc& InDesc, const FPropertyBindingPath& InPropertyBindingPath, const FStateTreeDataView InValue, TNotNull<const UStateTreeEditorData*> InTreeData, FPropertyPath& OutHighlightPath)
```

Лямбда AST · строки 750–923

```
742 Захват лямбды — [State, &MakeHighlightPathFromNode, &MakeHighlightPathFromTransition, &MakeHighlightPathFromEvent, &MakeHighlightPathFromParameters]
751 Если (InDesc.DataSource == EStateTreeBindableStructSource::PropertyFunction)
753   Если (const FStateTreeEditorPropertyBindings* Bindings = InTreeData->GetPropertyEditorBindings())
755     Перебор — for (const FStateTreePropertyPathBinding& Binding : Bindings->GetBindings())
757       Если (Binding.GetSourcePath().GetStructID() == InDesc.ID)
759         Вызывает InTreeData->VisitAllNodes([&Binding, &Self, InTreeData, &OutHighlightPath](const UStateTreeState* State, const FStateTreeBindableStructDesc& InTargetStructDesc, const FStateTreeDataView InTargetStructValue) { if (Binding.GetTargetPath().GetStructID() == InTargetStructDesc.ID) { Self(Self, InTargetStructDesc, Binding.GetTargetPath(), InTargetStructValue, InTreeData, OutHighlightPath); return EStateTreeVisitor::Break; } return EStateTreeVisitor::Continue; })
770         Объявляет — constexpr FName EmptyName;
771         Вызывает MakeHighlightPathFromNode.operator()<FStateTreePropertyPathBinding>( EmptyName, TConstArrayView<FStateTreeEditorNode>(Binding.GetPropertyFunctionNode().GetPtr<FStateTreeEditorNode>(), 1), InDesc, InValue, InPropertyBindingPath, OutHighlightPath )
780         Выходит из ближайшего цикла или switch — break;
785 Иначе
785   Если (InDesc.DataSource == EStateTreeBindableStructSource::GlobalTask)
787     Вызывает MakeHighlightPathFromNode.operator()<UStateTreeEditorData>( GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, GlobalTasks), InTreeData->GlobalTasks, InDesc, InValue, InPropertyBindingPath, OutHighlightPath )
796   Иначе
796     Если (InDesc.DataSource == EStateTreeBindableStructSource::Evaluator)
798       Вызывает MakeHighlightPathFromNode.operator()<UStateTreeEditorData>( GET_MEMBER_NAME_CHECKED(UStateTreeEditorData, Evaluators), InTreeData->Evaluators, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
806     Иначе
806       Если (InDesc.DataSource == EStateTreeBindableStructSource::Parameter)
808         Вызывает MakeHighlightPathFromParameters(InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
810       Иначе
810         Если (InDesc.DataSource == EStateTreeBindableStructSource::Context)
814         Иначе
814           Если (State)
816             Если (InDesc.DataSource == EStateTreeBindableStructSource::StateParameter)
818               Вызывает MakeHighlightPathFromParameters(InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
820             Иначе
820               Если (InDesc.DataSource == EStateTreeBindableStructSource::Task)
822                 Вызывает MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, Tasks), State->Tasks, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
829                 Если (!OutHighlightPath.IsValid())
831                   Вызывает MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, SingleTask), TConstArrayView<FStateTreeEditorNode>(&State->SingleTask, 1), InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
840               Иначе
840                 Если (InDesc.DataSource == EStateTreeBindableStructSource::Condition)
842                   Вызывает MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, EnterConditions), State->EnterConditions, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
850                   Если (!OutHighlightPath.IsValid())
852                     Объявляет — FPropertyPath TempHighlightPath;
853                     Цикл — for (int32 Idx = 0; Idx < State->Transitions.Num(); ++Idx)
855                       Объявляет — const FStateTreeTransition& Transition = State->Transitions[Idx];
857                       Вызывает MakeHighlightPathFromNode.operator()<FStateTreeTransition>( GET_MEMBER_NAME_CHECKED(FStateTreeTransition, Conditions), Transition.Conditions, InDesc, InValue, InPropertyBindingPath, TempHighlightPath)
865                       Если (TempHighlightPath.IsValid())
867                         Объявляет — FArrayProperty* TransitionsProperty = CastFieldChecked<FArrayProperty>(UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, Transitions)));
868                         Вызывает check(TransitionsProperty)
870                         Вызывает OutHighlightPath.AddProperty(FPropertyInfo(TransitionsProperty))
871                         Вызывает OutHighlightPath.AddProperty(FPropertyInfo(TransitionsProperty->Inner, Idx))
873                         Цикл — for (int32 PropertyInfoIdx = 0; PropertyInfoIdx < TempHighlightPath.GetNumProperties(); ++PropertyInfoIdx)
875                           Вызывает OutHighlightPath.AddProperty(TempHighlightPath.GetPropertyInfo(PropertyInfoIdx))
878                         Выходит из ближайшего цикла или switch — break;
883                 Иначе
883                   Если (InDesc.DataSource == EStateTreeBindableStructSource::Consideration)
885                     Вызывает MakeHighlightPathFromNode.operator()<UStateTreeState>( GET_MEMBER_NAME_CHECKED(UStateTreeState, Considerations), State->Considerations, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
893                   Иначе
893                     Если (InDesc.DataSource == EStateTreeBindableStructSource::Transition)
895                       Вызывает MakeHighlightPathFromTransition( State, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
902                     Иначе
902                       Если (InDesc.DataSource == EStateTreeBindableStructSource::TransitionEvent)
904                         Вызывает MakeHighlightPathFromTransition( State, InDesc, InValue, InPropertyBindingPath, OutHighlightPath)
911                       Иначе
911                         Если (InDesc.DataSource == EStateTreeBindableStructSource::StateEvent)
913                           Вызывает MakeHighlightPathFromEvent( UStateTreeState::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UStateTreeState, RequiredEventToEnter)), InDesc, InValue, InPropertyBindingPath, OutHighlightPath )
```

<a id="sym-749977"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0a02::__anoncf395fee0b02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 760 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0a02::__anoncf395fee0b02(const UStateTreeState* State, const FStateTreeBindableStructDesc& InTargetStructDesc, const FStateTreeDataView InTargetStructValue)
```

Лямбда AST · строки 760–768

```
759 Захват лямбды — [&Binding, &Self, InTreeData, &OutHighlightPath]
761 Если (Binding.GetTargetPath().GetStructID() == InTargetStructDesc.ID)
763   Вызывает Self(Self, InTargetStructDesc, Binding.GetTargetPath(), InTargetStructValue, InTreeData, OutHighlightPath)
764   Возвращает EStateTreeVisitor::Break
767 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749978"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0c02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 949 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0c02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 949–956

```
948 Захват лямбды — [&StructID, TreeData, &HighlightPath, &InBindingPath, &MakeHighlightPath]
950 Если (Desc.ID == StructID)
952   Вызывает MakeHighlightPath(MakeHighlightPath, Desc, InBindingPath, Value, TreeData, HighlightPath)
953   Возвращает EStateTreeVisitor::Break
955 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749979"></a>

## UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0d02

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 961 · function

```
UStateTreeEditorMode::HandleModelBringBindingPathToFocus::__anoncf395fee0d02(const UStateTreeState* State, const FStateTreeBindableStructDesc& Desc, const FStateTreeDataView Value)
```

Лямбда AST · строки 961–969

```
960 Захват лямбды — [&StructID, TreeData, &HighlightPath, &InBindingPath, &MakeHighlightPath]
962 Если (Desc.ID == StructID)
964   Вызывает MakeHighlightPath(MakeHighlightPath, Desc, InBindingPath, Value, TreeData, HighlightPath)
965   Возвращает EStateTreeVisitor::Break
968 Возвращает EStateTreeVisitor::Continue
```

<a id="sym-749980"></a>

## UStateTreeEditorMode::UpdateAsset

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 975 · function

```
void UStateTreeEditorMode::UpdateAsset()
```

AST · строки 975–989

```
977 Объявляет — UStateTree* StateTree = GetStateTree();
978 Если (!StateTree)
980   Завершает вызов без значения
983 Вызывает UStateTreeEditingSubsystem::ValidateStateTree(StateTree)
984 Объявляет — const uint32 CurrentEditorDataHash = UStateTreeEditingSubsystem::CalculateStateTreeHash(StateTree);
985 Если (CurrentEditorDataHash != StateTree->LastCompiledEditorDataHash)
987   Вызывает UStateTreeEditingSubsystem::MarkAsModified(StateTree)
```

<a id="sym-749981"></a>

## UStateTreeEditorMode::GetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 991 · function

```
TSharedPtr<IDetailsView> UStateTreeEditorMode::GetDetailsView() const
```

AST · строки 991–1002

```
993 Если (const UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
995   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
997     Возвращает Context->EditorHostInterface->GetDetailsView()
1001 Возвращает nullptr
```

<a id="sym-749982"></a>

## UStateTreeEditorMode::GetAssetDetailsView

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1004 · function

```
TSharedPtr<IDetailsView> UStateTreeEditorMode::GetAssetDetailsView() const
```

AST · строки 1004–1015

```
1006 Если (UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
1008   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
1010     Возвращает Context->EditorHostInterface->GetAssetDetailsView()
1014 Возвращает nullptr
```

<a id="sym-749983"></a>

## UStateTreeEditorMode::GetMessageLogListing

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1017 · function

```
TSharedPtr<IMessageLogListing> UStateTreeEditorMode::GetMessageLogListing() const
```

AST · строки 1017–1029

```
1019 Если (UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
1021   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
1023     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1024     Возвращает MessageLogModule.GetLogListing(Context->EditorHostInterface->GetCompilerLogName())
1028 Возвращает nullptr
```

<a id="sym-749984"></a>

## UStateTreeEditorMode::ShowCompilerTab

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1031 · function

```
void UStateTreeEditorMode::ShowCompilerTab() const
```

AST · строки 1031–1043

```
1033 Если (UContextObjectStore* ContextObjectStore = GetToolManager()->GetContextObjectStore())
1035   Если (const UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
1037     Если (TSharedPtr<FTabManager> TabManager = GetModeManager()->GetToolkitHost()->GetTabManager())
1039       Вызывает TabManager->TryInvokeTab(Context->EditorHostInterface->GetCompilerTabName())
```

<a id="sym-749985"></a>

## UStateTreeEditorMode::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1045 · function

```
UStateTree * UStateTreeEditorMode::GetStateTree() const
```

Возвращает результат CachedStateTree.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1045–1048

```
1047 Возвращает CachedStateTree.Get()
```

<a id="sym-749986"></a>

## UStateTreeEditorMode::OnAssetFinishedChangingProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1050 · function

```
void UStateTreeEditorMode::OnAssetFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 1050–1076

```
1053 Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
1055   Если (TSharedPtr<IDetailsView> AssetDetailsView = GetAssetDetailsView())
1059     Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = AssetDetailsView->GetSelectedObjects();
1060     Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : SelectedObjects)
1062       Если (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(WeakObject.Get()))
1064         Если (const UStateTree* StateTree = Cast<UStateTree>(EditorData->GetOuter()))
1066           Если (GetStateTree() == StateTree)
1068             Вызывает StateTreeEditingSubsystem->FindOrAddViewModel(GetStateTree())->NotifyAssetChangedExternally()
1069             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-749987"></a>

## UStateTreeEditorMode::OnSelectionFinishedChangingProperties

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorMode.cpp, строка 1078 · function

```
void UStateTreeEditorMode::OnSelectionFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1078–1105

```
1081 Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
1083   Если (TSharedPtr<IDetailsView> DetailsView = GetDetailsView())
1085     Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailsView->GetSelectedObjects();
1086     Объявляет — TSet<UStateTreeState*> ChangedStates;
1087     Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : SelectedObjects)
1089       Если (UObject* Object = WeakObject.Get())
1091         Если (UStateTreeState* State = Cast<UStateTreeState>(Object))
1093           Вызывает ChangedStates.Add(State)
1097     Если (ChangedStates.Num() > 0)
1099       Вызывает StateTreeEditingSubsystem->FindOrAddViewModel(GetStateTree())->NotifyStatesChangedExternally(ChangedStates, PropertyChangedEvent)
1100       Вызывает UpdateAsset()
1101       Вызывает UStateTreeEditingSubsystem::MarkAsModified(GetStateTree())
```

<a id="sym-749988"></a>

## FStateTreeEditorModeToolkit::FStateTreeEditorModeToolkit

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 38 · function

```
FStateTreeEditorModeToolkit::FStateTreeEditorModeToolkit(UStateTreeEditorMode * InEditorMode)
```

AST · строки 38–41

```
39 Инициализирует — : WeakEditorMode(InEditorMode)
40 Пустое тело функции.
```

<a id="sym-749989"></a>

## FStateTreeEditorModeToolkit::RequestModeUITabs

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 43 · function

```
void FStateTreeEditorModeToolkit::RequestModeUITabs()
```

AST · строки 43–85

```
45 Объявляет — using namespace UE::StateTreeEditor;
46 Объявляет — TSharedPtr<FWorkspaceTabHost> TabHost = EditorHost->GetTabHost();
47 Вызывает check(TabHost)
49 Если (EditorHost->CanToolkitSpawnWorkspaceTab())
51   Вызывает FModeToolkit::RequestModeUITabs()
54 Если (ModeUILayer.IsValid())
56   Если (EditorHost && EditorHost->CanToolkitSpawnWorkspaceTab())
58     Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
59     Объявляет — TSharedPtr<FWorkspaceItem> MenuGroup = ModeUILayerPtr->GetModeMenuCategory();
60     Если (!MenuGroup)
62       Завершает вызов без значения
65     Перебор — for (const FMinorWorkspaceTabConfig& Config : TabHost->GetTabConfigs())
67       Объявляет — FMinorTabConfig TabInfo;
68       Записывает в TabInfo.TabId значение Config.ID
69       Записывает в TabInfo.TabLabel значение Config.Label
70       Записывает в TabInfo.TabTooltip значение Config.Tooltip
71       Записывает в TabInfo.TabIcon значение Config.Icon
72       Записывает в TabInfo.WorkspaceGroup значение MenuGroup
73       Записывает в TabInfo.OnSpawnTab значение TabHost->CreateSpawnDelegate(Config.ID)
74       Вызывает ModeUILayerPtr->SetModePanelInfo(Config.UISystemID, TabInfo)
78   Перебор — for (const FSpawnedWorkspaceTab& SpawnedTab : TabHost->GetSpawnedTabs())
80     Вызывает HandleTabSpawned(SpawnedTab)
82   Вызывает TabHost->OnTabSpawned.AddSP(this, &FStateTreeEditorModeToolkit::HandleTabSpawned)
83   Вызывает TabHost->OnTabClosed.AddSP(this, &FStateTreeEditorModeToolkit::HandleTabClosed)
```

<a id="sym-749990"></a>

## FStateTreeEditorModeToolkit::Init

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 87 · function

```
void FStateTreeEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 87–98

```
89 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
91 Если (UContextObjectStore* ContextObjectStore = InOwningMode->GetToolManager()->GetContextObjectStore())
93   Если (UStateTreeEditorContext* Context = ContextObjectStore->FindContext<UStateTreeEditorContext>())
95     Записывает в EditorHost значение Context->EditorHostInterface
```

<a id="sym-749991"></a>

## FStateTreeEditorModeToolkit::InvokeUI

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 100 · function

```
void FStateTreeEditorModeToolkit::InvokeUI()
```

AST · строки 100–108

```
102 Если (ModeUILayer.IsValid() && EditorHost && EditorHost->CanToolkitSpawnWorkspaceTab())
104   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
105   Вызывает ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::TopLeftTabID)
106   Вызывает ModeUILayerPtr->GetTabManager()->TryInvokeTab(UAssetEditorUISubsystem::BottomRightTabID)
```

<a id="sym-749992"></a>

## FStateTreeEditorModeToolkit::HandleTabSpawned

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 110 · function

```
void FStateTreeEditorModeToolkit::HandleTabSpawned(UE::StateTreeEditor::FSpawnedWorkspaceTab SpawnedTab)
```

AST · строки 110–188

```
112 Если (SpawnedTab.TabID == UE::StateTreeEditor::FWorkspaceTabHost::BindingTabId)
114   Если (TSharedPtr<SDockTab> DockTab = SpawnedTab.DockTab.Pin())
116     Объявляет — const UStateTreeEditorData* EditorData = nullptr;
117     Если (UStateTreeEditorMode* EditorMode = WeakEditorMode.Get())
119       Если (UStateTree* StateTree = EditorMode->GetStateTree())
121         Если (UStateTreeEditingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
123           Записывает в EditorData значение Subsystem->FindOrAddViewModel(StateTree)->GetStateTreeEditorData()
128     Вызывает DockTab->SetContent( SNew(UE::PropertyBinding::SBindingView) .CollectionOwner(TScriptInterface<const IPropertyBindingBindingCollectionOwner>(EditorData)) .OnBindingClicked_Lambda([WeakEditorHost = EditorHost.ToWeakPtr()](bool bInIsStruct, const FPropertyBindingPath& InBindingPath) { if (const TSharedPtr<const IStateTreeEditorHost> EditorHost = WeakEditorHost.Pin()) { if (UStateTree* StateTree = EditorHost->GetStateTree()) { if (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>()) { // Make an empty binding path only containing struct ID if it is a struct const FPropertyBindingPath& BindingPath = bInIsStruct ? FPropertyBindingPath(InBindingPath.GetStructID()) : InBindingPath; const TSharedRef<FStateTreeViewModel> ViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(StateTree); ViewModel->BringBindingPathToFocus(BindingPath); } } } }) )
151 Иначе
151   Если (SpawnedTab.TabID == UE::StateTreeEditor::FWorkspaceTabHost::OutlinerTabId)
153     Записывает в WeakOutlinerTab значение SpawnedTab.DockTab
154     Вызывает UpdateStateTreeOutliner()
156   Иначе
156     Если (SpawnedTab.TabID == UE::StateTreeEditor::FWorkspaceTabHost::SearchTabId)
158       Если (TSharedPtr<SDockTab> DockTab = SpawnedTab.DockTab.Pin())
160         Вызывает DockTab->SetContent( SNew(UE::StateTreeEditor::SFindInAsset, EditorHost) .bShowSearchBar(true) )
166     Иначе
166       Если (SpawnedTab.TabID == UE::StateTreeEditor::FWorkspaceTabHost::StatisticsTabId)
168         Если (TSharedPtr<SDockTab> DockTab = SpawnedTab.DockTab.Pin())
170           Вызывает DockTab->SetContent( SNew(SMultiLineEditableTextBox) .Padding(10.0f) .Style(FAppStyle::Get(), "Log.TextBox") .Font(FCoreStyle::GetDefaultFontStyle("Mono", 9)) .ForegroundColor(FLinearColor::Gray) .IsReadOnly(true) .Text(this, &FStateTreeEditorModeToolkit::GetStatisticsText) )
181       Иначе
181         Если (SpawnedTab.TabID == UE::StateTreeEditor::FWorkspaceTabHost::DebuggerTabId)
183           Ветка препроцессора — #if WITH_STATETREE_TRACE_DEBUGGER
184             Записывает в WeakDebuggerTab значение SpawnedTab.DockTab
185             Вызывает UpdateDebuggerView()
```

<a id="sym-749993"></a>

## FStateTreeEditorModeToolkit::HandleTabSpawned::__anon68dd6f740102

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 132 · function

```
FStateTreeEditorModeToolkit::HandleTabSpawned::__anon68dd6f740102(bool bInIsStruct, const FPropertyBindingPath& InBindingPath)
```

Лямбда AST · строки 132–147

```
131 Захват лямбды — [WeakEditorHost = EditorHost.ToWeakPtr()]
133 Если (const TSharedPtr<const IStateTreeEditorHost> EditorHost = WeakEditorHost.Pin())
135   Если (UStateTree* StateTree = EditorHost->GetStateTree())
137     Если (UStateTreeEditingSubsystem* StateTreeEditingSubsystem = GEditor->GetEditorSubsystem<UStateTreeEditingSubsystem>())
140       Объявляет — const FPropertyBindingPath& BindingPath = bInIsStruct ? FPropertyBindingPath(InBindingPath.GetStructID()) : InBindingPath;
142       Объявляет — const TSharedRef<FStateTreeViewModel> ViewModel = StateTreeEditingSubsystem->FindOrAddViewModel(StateTree);
143       Вызывает ViewModel->BringBindingPathToFocus(BindingPath)
```

<a id="sym-749994"></a>

## FStateTreeEditorModeToolkit::HandleTabClosed

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 190 · function

```
void FStateTreeEditorModeToolkit::HandleTabClosed(UE::StateTreeEditor::FSpawnedWorkspaceTab SpawnedTab)
```

AST · строки 190–197

```
192 Если (TSharedPtr<SDockTab> DockTab = WeakDebuggerTab.Pin())
195   Вызывает DockTab->SetContent(SNullWidget::NullWidget)
```

<a id="sym-749995"></a>

## FStateTreeEditorModeToolkit::GetToolkitFName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 199 · function

```
FName FStateTreeEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "StateTreeMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FName("StateTreeMode")
```

<a id="sym-749996"></a>

## FStateTreeEditorModeToolkit::GetBaseToolkitName

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 204 · function

```
FText FStateTreeEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "State Tree Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LOCTEXT("ToolkitName", "State Tree Mode")
```

<a id="sym-749997"></a>

## FStateTreeEditorModeToolkit::GetCompileStatusImage

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 210 · function

```
FSlateIcon FStateTreeEditorModeToolkit::GetCompileStatusImage() const
```

AST · строки 210–236

```
212 Объявляет — static const FName CompileStatusBackground("Blueprint.CompileStatus.Background");
213 Объявляет — static const FName CompileStatusUnknown("Blueprint.CompileStatus.Overlay.Unknown");
214 Объявляет — static const FName CompileStatusError("Blueprint.CompileStatus.Overlay.Error");
215 Объявляет — static const FName CompileStatusGood("Blueprint.CompileStatus.Overlay.Good");
217 Если (UStateTreeEditorMode* EditorMode = WeakEditorMode.Get())
219   Объявляет — UStateTree* StateTree = EditorMode->GetStateTree();
220   Если (StateTree)
222     Если (StateTree->IsEditorDataDirty())
224       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
226     Иначе
226       Если (!StateTree->IsReadyToRun())
228         Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
231     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
235 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
```

<a id="sym-749998"></a>

## UE::StateTree::Editor::Internal::MakeSaveOnCompileSubMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 241 · function

```
void UE::StateTree::Editor::Internal::MakeSaveOnCompileSubMenu(UToolMenu * InMenu)
```

AST · строки 241–248

```
243 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
244 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
245 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Never)
246 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_SuccessOnly)
247 Вызывает Section.AddMenuEntry(Commands.SaveOnCompile_Always)
```

<a id="sym-749999"></a>

## UE::StateTree::Editor::Internal::GenerateCompileOptionsMenu

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 250 · function

```
void UE::StateTree::Editor::Internal::GenerateCompileOptionsMenu(UToolMenu * InMenu)
```

AST · строки 250–260

```
252 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
255 Вызывает Section.AddSubMenu( "SaveOnCompile", LOCTEXT("SaveOnCompileSubMenu", "Save on Compile"), LOCTEXT("SaveOnCompileSubMenu_ToolTip", "Determines how the StateTree is saved whenever you compile it."), FNewToolMenuDelegate::CreateStatic(&MakeSaveOnCompileSubMenu))
```

<a id="sym-750000"></a>

## FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/Private/StateTreeEditorModeToolkit.cpp, строка 263 · function

```
void FStateTreeEditorModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * ToolBar)
```

AST · строки 263–448

```
265 Вызывает ToolBar->Context.AppendCommandList(ToolkitCommands)
267 Объявляет — const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get();
268 Вызывает ensure(ToolBar->Context.GetActionForCommand(Commands.Compile))
270 Объявляет — static const FToolMenuInsert InsertLast(NAME_None, EToolMenuInsertType::Last);
272 Объявляет — FToolMenuSection& CompileSection = ToolBar->AddSection("Compile", FText(), InsertLast);
274 Объявляет — auto GetToolkitFromAssetEditorContext = [](const UAssetEditorToolkitMenuContext* InContext) -> TSharedPtr<FStateTreeEditorModeToolkit> { if (InContext) { if (TSharedPtr<FAssetEditorToolkit> SharedToolkit = InContext->Toolkit.Pin()) { if(UStateTreeEditorMode* Mode = Cast<UStateTreeEditorMode>(SharedToolkit->GetEditorModeManager().GetActiveScriptableMode(UStateTreeEditorMode::EM_StateTree))) { if (TSharedPtr<FModeToolkit> Toolkit = Mode->GetToolkit().Pin()) { return StaticCastSharedPtr<FStateTreeEditorModeToolkit>(Toolkit); } } } } return nullptr; };
293 Вызывает CompileSection.AddDynamicEntry("CompileCommands", FNewToolMenuSectionDelegate::CreateLambda([GetToolkitFromAssetEditorContext](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* ToolkitContextObject = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { const FStateTreeEditorCommands& Commands = FStateTreeEditorCommands::Get(); FToolMenuEntry& CompileButton = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Compile, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateLambda([GetToolkitFromAssetEditorContext, ToolkitContextObject]() -> FSlateIcon { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GetCompileStatusImage(); } return FSlateIcon(); })) ); CompileButton.Name = "StateTreeCompile"; CompileButton.StyleNameOverride = "CalloutToolbar"; FToolMenuEntry& CompileOptions = InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction(), FNewToolMenuDelegate::CreateStatic(&UE::StateTree::Editor::Internal::GenerateCompileOptionsMenu), LOCTEXT("CompileOptions_ToolbarTooltip", "Options to customize how State Trees compile") )); CompileOptions.StyleNameOverride = "CalloutToolbar"; CompileOptions.ToolBarData.bSimpleComboBox = true; } }))
326 Объявляет — static const FToolMenuInsert InsertAfterCompileSection("Compile", EToolMenuInsertType::After);
328 Объявляет — FToolMenuSection& CreateNewNodeSection = ToolBar->AddSection("CreateNewNodes", TAttribute<FText>(), InsertAfterCompileSection);
329 Вызывает CreateNewNodeSection.AddDynamicEntry("CreateNewNodes", FNewToolMenuSectionDelegate::CreateLambda([GetToolkitFromAssetEditorContext](FToolMenuSection& InSection) { if (UAssetEditorToolkitMenuContext* ToolkitContextObject = InSection.FindContext<UAssetEditorToolkitMenuContext>()) { InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewTaskComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeTaskBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateTaskBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewTask_Title", "New Task"), LOCTEXT("CreateNewTask_ToolbarTooltip", "Create a new Blueprint State Tree Task"), GetNewTaskButtonImage() )); InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewConditionComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeConditionBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateConditionBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewCondition_Title", "New Condition"), LOCTEXT("CreateNewCondition_ToolbarTooltip", "Create a new Blueprint State Tree Condition"), GetNewConditionButtonImage() )); InSection.AddEntry(FToolMenuEntry::InitComboButton( "CreateNewConsiderationComboButton", FUIAction(FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> bool { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { if(UStateTree* StateTree = SharedToolkit->EditorHost->GetStateTree()) { if (const UStateTreeEditorData* EditorData = Cast<UStateTreeEditorData>(StateTree->EditorData)) { if (const UStateTreeSchema* Schema = EditorData->Schema.Get()) { return Schema->IsClassAllowed(UStateTreeConsiderationBlueprintBase::StaticClass()); } } } } return false; })), FOnGetContent::CreateLambda([ToolkitContextObject, GetToolkitFromAssetEditorContext]() -> TSharedRef<SWidget> { if(TSharedPtr<FStateTreeEditorModeToolkit> SharedToolkit = GetToolkitFromAssetEditorContext(ToolkitContextObject)) { return SharedToolkit->GenerateConsiderationBPBaseClassesMenu(); } return SNullWidget::NullWidget; }), LOCTEXT("CreateNewConsideration_Title", "New Consideration"), LOCTEXT("CreateNewConsideration_ToolbarTooltip", "Create a new Blueprint State Tree Utility Consideration"), GetNewConsiderationButtonImage() )); } }))
440 Объявляет — const FName StateTreeEditModeProfile = TEXT("StateTreeEditModeDisabledProfile");
441 Объявляет — FToolMenuProfile* ToolbarProfile = UToolMenus::Get()->AddRuntimeMenuProfile(ToolBar->GetMenuName(), StateTreeEditModeProfile);
443 Вызывает ToolbarProfile->MenuPermissions.AddDenyListItem("CompileCommands", "StateTreeCompile")
444 Вызывает ToolbarProfile->MenuPermissions.AddDenyListItem("CreateNewNodes", "CreateNewTaskComboButton")
445 Вызывает ToolbarProfile->MenuPermissions.AddDenyListItem("CreateNewNodes", "CreateNewConditionComboButton")
446 Вызывает ToolbarProfile->MenuPermissions.AddDenyListItem("CreateNewNodes", "CreateNewConsiderationComboButton")
```


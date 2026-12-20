# Записи 1006001–1007000

[По модулям](README.md) · [Предыдущий том](symbols-1006.md) · [Следующий том](symbols-1008.md)

<a id="sym-1006001"></a>

## FFindInBTResult::GetNodeTypeText

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 118 · function

```
FString FFindInBTResult::GetNodeTypeText() const
```

AST · строки 118–135

```
120 Если (GraphNode.IsValid())
122   Объявляет — FString NodeClassName = GraphNode->GetClass()->GetName();
123   Объявляет — int32 Pos = NodeClassName.Find("_");
124   Если (Pos == INDEX_NONE)
126     Возвращает NodeClassName
128   Иначе
130     Возвращает NodeClassName.RightChop(Pos + 1)
134 Возвращает FString()
```

<a id="sym-1006002"></a>

## FFindInBTResult::GetCommentText

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 137 · function

```
FString FFindInBTResult::GetCommentText() const
```

AST · строки 137–145

```
139 Если (GraphNode.IsValid())
141   Возвращает GraphNode->NodeComment
144 Возвращает FString()
```

<a id="sym-1006003"></a>

## SFindInBT::Construct

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 149 · function

```
void SFindInBT::Construct(const FArguments & InArgs,TSharedPtr<FBehaviorTreeEditor> InBehaviorTreeEditor)
```

AST · строки 149–201

```
151 Записывает в BehaviorTreeEditorPtr значение InBehaviorTreeEditor
154 Вызывает SearchTypeComboBoxItems.Emplace(MakeShared<FString>(LOCTEXT("BTSearchType_Node", "Node").ToString()))
155 Вызывает SearchTypeComboBoxItems.Emplace(MakeShared<FString>(LOCTEXT("BTSearchType_BlackboardKey", "Blackboard Key").ToString()))
156 Вызывает SearchTypeComboBoxItems.Emplace(MakeShared<FString>(LOCTEXT("BTSearchType_GameplayTag", "GameplayTag").ToString()))
158 Объявляет — TSharedPtr<FString> CurrentlySelected = SearchTypeComboBoxItems[0];
160 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.25f) [ SNew(STextComboBox) .OptionsSource(&SearchTypeComboBoxItems) .InitiallySelectedItem(CurrentlySelected) .OnSelectionChanged(this, &SFindInBT::OnSearchTypeSelectedItemChanged) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] +SHorizontalBox::Slot() .FillWidth(0.75f) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("BehaviorTreeSearchHint", "Enter text to find nodes...")) .OnTextChanged(this, &SFindInBT::OnSearchTextChanged) .OnTextCommitted(this, &SFindInBT::OnSearchTextCommitted) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInBT::OnGenerateRow) .OnGetChildren(this, &SFindInBT::OnGetChildren) .OnSelectionChanged(this, &SFindInBT::OnTreeSelectionChanged) .SelectionMode(ESelectionMode::Multi) ] ] ]
```

<a id="sym-1006004"></a>

## SFindInBT::FocusForUse

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 203 · function

```
void SFindInBT::FocusForUse()
```

AST · строки 203–211

```
206 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
207 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
210 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-1006005"></a>

## SFindInBT::OnSearchTextChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 213 · function

```
void SFindInBT::OnSearchTextChanged(const FText & Text)
```

AST · строки 213–218

```
215 Записывает в SearchValue значение Text.ToString()
217 Вызывает InitiateSearch()
```

<a id="sym-1006006"></a>

## SFindInBT::OnSearchTextCommitted

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 220 · function

```
void SFindInBT::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

Передаёт управление OnSearchTextChanged с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает OnSearchTextChanged(Text)
```

<a id="sym-1006007"></a>

## SFindInBT::InitiateSearch

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 225 · function

```
void SFindInBT::InitiateSearch()
```

AST · строки 225–254

```
227 Объявляет — TArray<FString> Tokens;
228 Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
230 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
232   Вызывает (*It).Get()->SetNodeHighlight(false)
233   Вызывает TreeView->SetItemExpansion(*It, false)
235 Вызывает ItemsFound.Empty()
236 Если (Tokens.Num() > 0)
238   Записывает в HighlightText значение FText::FromString(SearchValue)
239   Вызывает MatchTokens(Tokens)
243 Если (ItemsFound.Num() == 0)
245   Вызывает ItemsFound.Add(FSearchResult(new FFindInBTResult(LOCTEXT("BehaviorTreeSearchNoResults", "No Results found").ToString())))
248 Вызывает TreeView->RequestTreeRefresh()
250 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
252   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-1006008"></a>

## SFindInBT::MatchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 256 · function

```
void SFindInBT::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 256–318

```
258 Вызывает RootSearchResult.Reset()
260 Объявляет — TWeakPtr<SGraphEditor> FocusedGraphEditor = BehaviorTreeEditorPtr.Pin()->GetFocusedGraphPtr();
261 Объявляет — UEdGraph* Graph = NULL;
262 Если (FocusedGraphEditor.IsValid())
264   Записывает в Graph значение FocusedGraphEditor.Pin()->GetCurrentGraph()
267 Если (Graph == NULL)
269   Завершает вызов без значения
272 Записывает в RootSearchResult значение FSearchResult(new FFindInBTResult(FString("BehaviorTreeRoot")))
274 Цикл — for (auto It(Graph->Nodes.CreateConstIterator()); It; ++It)
276   Объявляет — UEdGraphNode* Node = *It;
278   Объявляет — const FString NodeName = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
279   Объявляет — FSearchResult NodeResult(new FFindInBTResult(NodeName, RootSearchResult, Node));
281   Объявляет — FString NodeSearchString = NodeName + Node->GetClass()->GetName() + Node->NodeComment;
282   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
284   Объявляет — bool bNodeMatchesSearch = StringMatchesSearchTokens(Tokens, NodeSearchString);
286   Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(Node);
287   Если (BTNode)
290     Объявляет — FString OutExactFieldValueFound;
291     Если (NodePropertyMatchesSearchTokens(Tokens, BTNode, OutExactFieldValueFound))
293       Записывает в bNodeMatchesSearch значение true
294       Записывает в NodeResult->ExactFieldValueFound значение OutExactFieldValueFound
298     Цикл — for (auto DecoratorIt(BTNode->Decorators.CreateConstIterator()); DecoratorIt; ++DecoratorIt)
300       Объявляет — UBehaviorTreeGraphNode* Decorator = *DecoratorIt;
301       Вызывает MatchTokensInChild(Tokens, Decorator, NodeResult)
305     Цикл — for (auto ServiceIt(BTNode->Services.CreateConstIterator()); ServiceIt; ++ServiceIt)
307       Объявляет — UBehaviorTreeGraphNode* Service = *ServiceIt;
308       Вызывает MatchTokensInChild(Tokens, Service, NodeResult)
312   Если ((NodeResult->Children.Num() > 0) || bNodeMatchesSearch)
314     Вызывает NodeResult->SetNodeHighlight(true)
315     Вызывает ItemsFound.Add(NodeResult)
```

<a id="sym-1006009"></a>

## SFindInBT::MatchTokensInChild

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 320 · function

```
void SFindInBT::MatchTokensInChild(const TArray<FString> & Tokens,UBehaviorTreeGraphNode * Child,FSearchResult ParentNode)
```

AST · строки 320–338

```
322 Если (Child == NULL)
324   Завершает вызов без значения
327 Объявляет — FString OutExactFieldValueFound;
329 Объявляет — const FString ChildName = Child->GetNodeTitle(ENodeTitleType::ListView).ToString();
330 Объявляет — FString ChildSearchString = ChildName + Child->GetClass()->GetName() + Child->NodeComment + GetNameSafe(Child->NodeInstance ? Child->NodeInstance->GetClass() : nullptr);
331 Записывает в ChildSearchString значение ChildSearchString.Replace(TEXT(" "), TEXT(""))
332 Если (StringMatchesSearchTokens(Tokens, ChildSearchString) || NodePropertyMatchesSearchTokens(Tokens, Child, OutExactFieldValueFound))
334   Объявляет — FSearchResult DecoratorResult(new FFindInBTResult(ChildName, ParentNode, Child));
335   Записывает в DecoratorResult->ExactFieldValueFound значение OutExactFieldValueFound
336   Вызывает ParentNode->Children.Add(DecoratorResult)
```

<a id="sym-1006010"></a>

## SFindInBT::OnGenerateRow

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 340 · function

```
TSharedRef<ITableRow> SFindInBT::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 340–400

```
342 Возвращает SNew(STableRow< TSharedPtr<FFindInBTResult> >, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(450.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(InItem->Value)) .HighlightText(HighlightText) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(10.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetNodeTypeText())) .HighlightText(HighlightText) ] // Include exact field found in search results +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(10.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(InItem->ExactFieldValueFound)) .ColorAndOpacity(FLinearColor::Green) .HighlightText(HighlightText) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(5.f, 0.f) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetCommentText())) .ColorAndOpacity(FLinearColor::Yellow) .HighlightText(HighlightText) ] ]
```

<a id="sym-1006011"></a>

## SFindInBT::OnGetChildren

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 402 · function

```
void SFindInBT::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 402–405

```
404 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-1006012"></a>

## SFindInBT::OnTreeSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 407 · function

```
void SFindInBT::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type)
```

AST · строки 407–413

```
409 Если (Item.IsValid())
411   Вызывает Item->OnClick(BehaviorTreeEditorPtr, RootSearchResult)
```

<a id="sym-1006013"></a>

## SFindInBT::StringMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 415 · function

```
bool SFindInBT::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 415–430

```
417 Объявляет — bool bFoundAllTokens = true;
420 Цикл — for (auto TokIT(Tokens.CreateConstIterator()); TokIT; ++TokIT)
422   Объявляет — const FString& Token = *TokIT;
423   Если (!ComparisonString.Contains(Token))
425     Записывает в bFoundAllTokens значение false
426     Выходит из ближайшего цикла или switch — break;
429 Возвращает bFoundAllTokens
```

<a id="sym-1006014"></a>

## SFindInBT::NodePropertyMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 432 · function

```
bool SFindInBT::NodePropertyMatchesSearchTokens(const TArray<FString> & Tokens,UBehaviorTreeGraphNode * Node,FString & OutExactFieldValueFound) const
```

AST · строки 432–454

```
434 Если (Node->NodeInstance == nullptr)
436   Возвращает false
440 Если (SearchType == EFindInBTSearchType::Node)
442   Возвращает false
445 Цикл — for (FProperty* Property = Node->NodeInstance->GetClass()->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
448   Если (FieldPropertyMatchesSearchTokens(Tokens, Property, Node->NodeInstance, OutExactFieldValueFound))
450     Возвращает true
453 Возвращает false
```

<a id="sym-1006015"></a>

## SFindInBT::FieldPropertyMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 456 · function

```
bool SFindInBT::FieldPropertyMatchesSearchTokens(const TArray<FString> & Tokens,const FProperty * Property,void * PropertySource,FString & OutExactFieldValueFound) const
```

AST · строки 456–561

```
458 Если (Property == nullptr)
460   Возвращает false
463 Если (PropertySource == nullptr)
465   Возвращает false
468 Объявляет — const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property);
469 Если (ArrayProp && ArrayProp->Inner)
471   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(PropertySource));
472   Цикл — for (int32 i = 0; i < ArrayHelper.Num(); ++i)
474     Объявляет — void* ArrayData = ArrayHelper.GetRawPtr(i);
475     Если (FieldPropertyMatchesSearchTokens(Tokens, ArrayProp->Inner, ArrayData, OutExactFieldValueFound))
477       Возвращает true
482 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
483 Если (StructProp && StructProp->Struct)
485   Если (StructProp->Struct->IsChildOf(FBlackboardKeySelector::StaticStruct()))
487     Если (SearchType != EFindInBTSearchType::BlackboardKey)
489       Возвращает false
492     Объявляет — FBlackboardKeySelector* PropertyValue = Property->ContainerPtrToValuePtr<FBlackboardKeySelector>(PropertySource);
493     Если (PropertyValue == nullptr)
495       Возвращает false
498     Если (StringMatchesSearchTokens(Tokens, PropertyValue->SelectedKeyName.ToString()))
500       Записывает в OutExactFieldValueFound значение PropertyValue->SelectedKeyName.ToString()
501       Возвращает true
504   Иначе
504     Если (StructProp->Struct->IsChildOf(FGameplayTag::StaticStruct()))
506       Если (SearchType != EFindInBTSearchType::GameplayTag)
508         Возвращает false
511       Объявляет — FGameplayTag* PropertyValue = Property->ContainerPtrToValuePtr<FGameplayTag>(PropertySource);
512       Если (PropertyValue == nullptr)
514         Возвращает false
517       Если (StringMatchesSearchTokens(Tokens, PropertyValue->ToString()))
519         Записывает в OutExactFieldValueFound значение PropertyValue->ToString()
520         Возвращает true
523     Иначе
525       Цикл — for (TFieldIterator<FProperty> iter(StructProp->Struct); iter; ++iter)
527         Объявляет — void* StructAddressInValuePtr = StructProp->ContainerPtrToValuePtr<void>(PropertySource);
528         Если (StructAddressInValuePtr == nullptr)
530           Переходит к следующей итерации — continue;
533         Если (FieldPropertyMatchesSearchTokens(Tokens, *iter, StructAddressInValuePtr, OutExactFieldValueFound))
535           Возвращает true
540 Иначе
540   Если (const FNameProperty* NameProperty = CastField<FNameProperty>(Property))
542     Если (SearchType != EFindInBTSearchType::BlackboardKey)
544       Возвращает false
547     Объявляет — FName* PropertyValue = NameProperty->ContainerPtrToValuePtr<FName>(PropertySource);
548     Если (PropertyValue == nullptr)
550       Возвращает false
553     Если (StringMatchesSearchTokens(Tokens, PropertyValue->ToString()))
555       Записывает в OutExactFieldValueFound значение PropertyValue->ToString()
556       Возвращает true
560 Возвращает false
```

<a id="sym-1006016"></a>

## SFindInBT::OnSearchTypeSelectedItemChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 563 · function

```
void SFindInBT::OnSearchTypeSelectedItemChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 563–572

```
565 Объявляет — const int32 IndexOf = SearchTypeComboBoxItems.IndexOfByKey(NewValue);
566 Если (IndexOf != INDEX_NONE)
568   Записывает в SearchType значение static_cast<EFindInBTSearchType>(IndexOf)
570   Вызывает InitiateSearch()
```

<a id="sym-1006017"></a>

## FFindInBTResult::FFindInBTResult

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 49 · prototype

```
FFindInBTResult::FFindInBTResult(const FString & InValue)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005996)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-1006018"></a>

## FFindInBTResult::FFindInBTResult

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 52 · prototype

```
FFindInBTResult::FFindInBTResult(const FString & InValue,TSharedPtr<FFindInBTResult> & InParent,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005997)

Комментарий исходника

```
Create a BT node result
```

<a id="sym-1006019"></a>

## FFindInBTResult::OnClick

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 55 · prototype

```
FReply FFindInBTResult::OnClick(TWeakPtr<class FBehaviorTreeEditor> BehaviorTreeEditor,TSharedPtr<FFindInBTResult> Root)
```

[Разбор связанной реализации](symbols-1006.md#sym-1006000)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-1006020"></a>

## FFindInBTResult::CreateIcon

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 58 · prototype

```
TSharedRef<SWidget> FFindInBTResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005999)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-1006021"></a>

## FFindInBTResult::GetCommentText

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 61 · prototype

```
FString FFindInBTResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006002)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-1006022"></a>

## FFindInBTResult::GetNodeTypeText

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 64 · prototype

```
FString FFindInBTResult::GetNodeTypeText() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006001)

Комментарий исходника

```
Gets the node type
```

<a id="sym-1006023"></a>

## FFindInBTResult::SetNodeHighlight

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 67 · prototype

```
void FFindInBTResult::SetNodeHighlight(bool bHighlight)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005998)

Комментарий исходника

```
Highlights BT tree nodes
```

<a id="sym-1006024"></a>

## SFindInBT::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 89 · function

```
SFindInBT::SLATE_BEGIN_ARGS(SFindInBT)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1006025"></a>

## SFindInBT::SLATE_END_ARGS

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 90 · prototype

```
SFindInBT::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1006026"></a>

## SFindInBT::FocusForUse

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 95 · prototype

```
void SFindInBT::FocusForUse()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006004)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-1006027"></a>

## SFindInBT::OnSearchTextChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 102 · prototype

```
void SFindInBT::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006005)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-1006028"></a>

## SFindInBT::OnSearchTextCommitted

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 105 · prototype

```
void SFindInBT::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006006)

Комментарий исходника

```
Called when user commits text
```

<a id="sym-1006029"></a>

## SFindInBT::OnGetChildren

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 108 · prototype

```
void SFindInBT::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006011)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-1006030"></a>

## SFindInBT::OnTreeSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 111 · prototype

```
void SFindInBT::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006012)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-1006031"></a>

## SFindInBT::OnGenerateRow

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 114 · prototype

```
TSharedRef<ITableRow> SFindInBT::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006010)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1006032"></a>

## SFindInBT::InitiateSearch

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 117 · prototype

```
void SFindInBT::InitiateSearch()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006007)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-1006033"></a>

## SFindInBT::MatchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 120 · prototype

```
void SFindInBT::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006008)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-1006034"></a>

## SFindInBT::MatchTokensInChild

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 123 · prototype

```
void SFindInBT::MatchTokensInChild(const TArray<FString> & Tokens,UBehaviorTreeGraphNode * Child,FSearchResult ParentNode)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006009)

Комментарий исходника

```
Find if child contains all of the tokens and add a result accordingly
```

<a id="sym-1006035"></a>

## SFindInBT::StringMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 126 · prototype

```
bool SFindInBT::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006013)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-1006036"></a>

## SFindInBT::NodePropertyMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 129 · prototype

```
bool SFindInBT::NodePropertyMatchesSearchTokens(const TArray<FString> & Tokens,UBehaviorTreeGraphNode * Node,FString & OutExactFieldValueFound) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006014)

Комментарий исходника

```
Determines if a string matches a node property according to the SearchType
```

<a id="sym-1006037"></a>

## SFindInBT::FieldPropertyMatchesSearchTokens

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 132 · prototype

```
bool SFindInBT::FieldPropertyMatchesSearchTokens(const TArray<FString> & Tokens,const FProperty * Property,void * Data,FString & OutExactFieldValueFound) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006015)

Комментарий исходника

```
Determines if a string matches a field property according to the SearchType
```

<a id="sym-1006038"></a>

## SFindInBT::OnSearchTypeSelectedItemChanged

Source/Editor/BehaviorTreeEditor/Private/FindInBT.h, строка 135 · prototype

```
void SFindInBT::OnSearchTypeSelectedItemChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006016)

Комментарий исходника

```
Initiates search when SearchType changes
```

<a id="sym-1006039"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogBlackboardEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1006040"></a>

## SBehaviorTreeBlackboardEditor::Construct

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 51 · function

```
void SBehaviorTreeBlackboardEditor::Construct(const FArguments & InArgs,TSharedRef<FUICommandList> InCommandList,UBlackboardData * InBlackboardData)
```

AST · строки 51–107

```
53 Записывает в OnEntrySelected значение InArgs._OnEntrySelected
54 Записывает в OnGetDebugKeyValue значение InArgs._OnGetDebugKeyValue
55 Записывает в OnIsDebuggerReady значение InArgs._OnIsDebuggerReady
56 Записывает в OnIsDebuggerPaused значение InArgs._OnIsDebuggerPaused
57 Записывает в OnGetDebugTimeStamp значение InArgs._OnGetDebugTimeStamp
58 Записывает в OnGetDisplayCurrentState значение InArgs._OnGetDisplayCurrentState
59 Записывает в OnIsBlackboardModeActive значение InArgs._OnIsBlackboardModeActive
61 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShareable(new FUICommandList);
63 Вызывает CommandList->MapAction( FBTBlackboardCommands::Get().DeleteEntry, FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandleDeleteEntry), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanDeleteEntry) )
69 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandleCopyEntry), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanCopyEntry) )
75 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandlePasteEntry), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanPasteEntry) )
81 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandleDuplicateEntry), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanDuplicateEntry) )
87 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandleRenameEntry), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanRenameEntry) )
93 Вызывает InCommandList->Append(CommandList)
95 Вызывает SBehaviorTreeBlackboardView::Construct( SBehaviorTreeBlackboardView::FArguments() .OnEntrySelected(InArgs._OnEntrySelected) .OnGetDebugKeyValue(InArgs._OnGetDebugKeyValue) .OnGetDisplayCurrentState(InArgs._OnGetDisplayCurrentState) .OnIsDebuggerReady(InArgs._OnIsDebuggerReady) .OnIsDebuggerPaused(InArgs._OnIsDebuggerPaused) .OnGetDebugTimeStamp(InArgs._OnGetDebugTimeStamp) .IsReadOnly(false), CommandList, InBlackboardData )
```

<a id="sym-1006041"></a>

## SBehaviorTreeBlackboardEditor::FillContextMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 109 · function

```
void SBehaviorTreeBlackboardEditor::FillContextMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 109–119

```
111 Если (!IsDebuggerActive() && HasSelectedItems())
113   Вызывает MenuBuilder.AddMenuEntry(FBTBlackboardCommands::Get().DeleteEntry)
114   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, LOCTEXT("Copy", "Copy"), LOCTEXT("Copy_Tooltip", "Copies this blackboard entry.") )
115   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None, LOCTEXT("Paste", "Paste"), LOCTEXT("Paste_Tooltip", "Pastes this blackboard entry.") )
116   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate, NAME_None, LOCTEXT("Duplicate", "Duplicate"), LOCTEXT("Duplicate_Tooltip", "Duplicates this blackboard entry.") )
117   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("Rename", "Rename"), LOCTEXT("Rename_Tooltip", "Renames this blackboard entry.") )
```

<a id="sym-1006042"></a>

## SBehaviorTreeBlackboardEditor::FillToolbar

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 121 · function

```
void SBehaviorTreeBlackboardEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 121–133

```
123 Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardEditor::CanCreateNewEntry) ), FOnGetContent::CreateSP(this, &SBehaviorTreeBlackboardEditor::HandleCreateNewEntryMenu), LOCTEXT( "New_Label", "New Key" ), LOCTEXT( "New_ToolTip", "Create a new blackboard entry" ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Blackboard.NewEntry") )
```

<a id="sym-1006043"></a>

## SBehaviorTreeBlackboardEditor::GetToolbarExtender

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 135 · function

```
TSharedPtr<FExtender> SBehaviorTreeBlackboardEditor::GetToolbarExtender(TSharedRef<FUICommandList> ToolkitCommands) const
```

AST · строки 135–141

```
137 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
138 Вызывает ToolbarExtender->AddToolBarExtension("Debugging", EExtensionHook::Before, ToolkitCommands, FToolBarExtensionDelegate::CreateSP( this, &SBehaviorTreeBlackboardEditor::FillToolbar ))
140 Возвращает ToolbarExtender
```

<a id="sym-1006044"></a>

## SBehaviorTreeBlackboardEditor::HandleDeleteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 143 · function

```
void SBehaviorTreeBlackboardEditor::HandleDeleteEntry()
```

AST · строки 143–184

```
145 Объявляет — UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
146 Если (!BlackboardDataPtr)
148   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Trying to delete an entry from a blackboard while no Blackboard Asset is set!")
149   Завершает вызов без значения
152 Если (!IsDebuggerActive())
154   Объявляет — bool bIsInherited = false;
155   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
156   Если (BlackboardEntry != nullptr && !bIsInherited)
158     Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlackboardEntryDeleteTransaction", "Delete Blackboard Entry"));
159     Вызывает BlackboardDataPtr->SetFlags(RF_Transactional)
160     Вызывает BlackboardDataPtr->Modify()
162     Объявляет — FProperty* KeysProperty = FindFProperty<FProperty>(UBlackboardData::StaticClass(), GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys));
163     Вызывает BlackboardDataPtr->PreEditChange(KeysProperty)
165     Цикл — for (int32 ItemIndex = 0; ItemIndex < BlackboardDataPtr->Keys.Num(); ItemIndex++)
167       Если (BlackboardEntry == &BlackboardDataPtr->Keys[ItemIndex])
169         Вызывает BlackboardDataPtr->Keys.RemoveAt(ItemIndex)
170         Выходит из ближайшего цикла или switch — break;
174     Вызывает GraphActionMenu->RefreshAllActions(true)
175     Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Broadcast(*BlackboardDataPtr, /* FBlackboardEntry* */ nullptr)
178     Вызывает OnEntrySelected.ExecuteIfBound( /* FBlackboardEntry* */ nullptr, false)
180     Объявляет — FPropertyChangedEvent PropertyChangedEvent(KeysProperty, EPropertyChangeType::ArrayRemove);
181     Вызывает BlackboardDataPtr->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1006045"></a>

## BehaviorTreeBlackboardEditorHelper::GetUniqueName

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 190 · function

```
FName BehaviorTreeBlackboardEditorHelper::GetUniqueName(const UBlackboardData & BlackboardData,const FName & BaseName)
```

AST · строки 190–204

```
192 Если (BlackboardData.GetKeyID(BaseName) != FBlackboard::InvalidKey)
194   Объявляет — FString BaseNameString = BaseName.ToString();
195   Объявляет — FString UniqueName = BaseNameString + "Copy";
196   Объявляет — int32 index = 1;
197   Цикл с условием — while (BlackboardData.GetKeyID(FName(UniqueName)) != FBlackboard::InvalidKey)
199     Записывает в UniqueName значение BaseNameString + "Copy(" + FString::FromInt(index++) + ')'
201   Возвращает FName(UniqueName)
203 Возвращает BaseName
```

<a id="sym-1006046"></a>

## SBehaviorTreeBlackboardEditor::HandleCopyEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 207 · function

```
void SBehaviorTreeBlackboardEditor::HandleCopyEntry()
```

AST · строки 207–231

```
209 Если (IsDebuggerActive())
211   Завершает вызов без значения
214 Объявляет — UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
215 Если (!BlackboardDataPtr)
217   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Trying to copy an entry from a blackboard while no Blackboard Asset is set!")
218   Завершает вызов без значения
221 Объявляет — bool bIsInherited = false;
222 Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
223 Если (BlackboardEntry != nullptr && !BlackboardEntry->EntryName.IsNone())
225   Объявляет — FString BlackboardEntryString;
226   Объявляет — FBlackboardEntry DefaultValues;
227   Вызывает FBlackboardEntry::StaticStruct()->ExportText(BlackboardEntryString, BlackboardEntry, &DefaultValues, nullptr, PPF_SerializedAsImportText, nullptr)
229   Вызывает FPlatformApplicationMisc::ClipboardCopy(*(BehaviorTreeBlackboardEditorHelper::BlackboardEntryIdentifier + BlackboardEntryString))
```

<a id="sym-1006047"></a>

## SBehaviorTreeBlackboardEditor::HandlePasteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 233 · function

```
void SBehaviorTreeBlackboardEditor::HandlePasteEntry()
```

AST · строки 233–273

```
235 Объявляет — UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
236 Если (!BlackboardDataPtr)
238   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Trying to paste an entry from a blackboard while no Blackboard Asset is set!")
239   Завершает вызов без значения
242 Объявляет — FString ClipboardMessage;
243 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardMessage)
244 Если (!ClipboardMessage.RemoveFromStart(BehaviorTreeBlackboardEditorHelper::BlackboardEntryIdentifier))
246   Завершает вызов без значения
249 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlackboardEntryPasteTransaction", "Paste Blackboard Entry"));
250 Вызывает BlackboardDataPtr->SetFlags(RF_Transactional)
251 Вызывает BlackboardDataPtr->Modify()
253 Объявляет — FProperty* KeysProperty = FindFProperty<FProperty>(UBlackboardData::StaticClass(), GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys));
254 Вызывает BlackboardDataPtr->PreEditChange(KeysProperty)
256 Объявляет — FBlackboardEntry& NewEntry = BlackboardDataPtr->Keys.AddDefaulted_GetRef();
258 Если (FBlackboardEntry::StaticStruct()->ImportText(*ClipboardMessage, &NewEntry, BlackboardDataPtr, PPF_InstanceSubobjects, nullptr, FString()))
260   Записывает в NewEntry.EntryName значение BehaviorTreeBlackboardEditorHelper::GetUniqueName(*BlackboardDataPtr, NewEntry.EntryName)
261   Вызывает GraphActionMenu->RefreshAllActions(true)
262   Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Broadcast(*BlackboardDataPtr, &BlackboardDataPtr->Keys.Last())
264   Объявляет — FPropertyChangedEvent PropertyChangedEvent(KeysProperty, EPropertyChangeType::ArrayAdd);
265   Вызывает BlackboardDataPtr->PostEditChangeProperty(PropertyChangedEvent)
267   Вызывает SetSelectedEntry(NewEntry.EntryName)
269 Иначе
271   Вызывает BlackboardDataPtr->Keys.Pop()
```

<a id="sym-1006048"></a>

## SBehaviorTreeBlackboardEditor::HandleDuplicateEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 275 · function

```
void SBehaviorTreeBlackboardEditor::HandleDuplicateEntry()
```

AST · строки 275–314

```
277 Объявляет — UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
278 Если (!BlackboardDataPtr)
280   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Trying to duplicate an entry from a blackboard while no Blackboard Asset is set!")
281   Завершает вызов без значения
284 Если (!IsDebuggerActive())
286   Объявляет — bool bIsInherited = false;
287   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
288   Если (BlackboardEntry != nullptr)
290     Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlackboardEntryDuplicateTransaction", "Duplicate Blackboard Entry"));
291     Вызывает BlackboardDataPtr->SetFlags(RF_Transactional)
292     Вызывает BlackboardDataPtr->Modify()
294     Объявляет — FProperty* KeysProperty = FindFProperty<FProperty>(UBlackboardData::StaticClass(), GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys));
295     Вызывает BlackboardDataPtr->PreEditChange(KeysProperty)
297     Объявляет — FBlackboardEntry NewEntry = *BlackboardEntry;
298     Записывает в NewEntry.EntryName значение BehaviorTreeBlackboardEditorHelper::GetUniqueName(*BlackboardDataPtr, BlackboardEntry->EntryName)
299     Записывает в NewEntry.KeyType значение DuplicateObject<UBlackboardKeyType>(BlackboardEntry->KeyType, BlackboardDataPtr)
300     Вызывает BlackboardDataPtr->Keys.Add(NewEntry)
302     Вызывает GraphActionMenu->RefreshAllActions(true)
303     Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Broadcast(*BlackboardDataPtr, &BlackboardDataPtr->Keys.Last())
305     Объявляет — FPropertyChangedEvent PropertyChangedEvent(KeysProperty, EPropertyChangeType::ArrayAdd);
306     Вызывает BlackboardDataPtr->PostEditChangeProperty(PropertyChangedEvent)
308     Если (SetSelectedEntry(NewEntry.EntryName))
310       Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-1006049"></a>

## SBehaviorTreeBlackboardEditor::HandleRenameEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 316 · function

```
void SBehaviorTreeBlackboardEditor::HandleRenameEntry()
```

AST · строки 316–322

```
318 Если (!IsDebuggerActive())
320   Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-1006050"></a>

## SBehaviorTreeBlackboardEditor::CanDeleteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 324 · function

```
bool SBehaviorTreeBlackboardEditor::CanDeleteEntry() const
```

AST · строки 324–339

```
326 Объявляет — const bool bModeActive = OnIsBlackboardModeActive.IsBound() && OnIsBlackboardModeActive.Execute();
328 Если (!IsDebuggerActive() && bModeActive)
330   Объявляет — bool bIsInherited = false;
331   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
332   Если (BlackboardEntry != nullptr)
334     Возвращает !bIsInherited
338 Возвращает false
```

<a id="sym-1006051"></a>

## SBehaviorTreeBlackboardEditor::CanCopyEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 341 · function

```
bool SBehaviorTreeBlackboardEditor::CanCopyEntry() const
```

AST · строки 341–356

```
343 Объявляет — const bool bModeActive = OnIsBlackboardModeActive.IsBound() && OnIsBlackboardModeActive.Execute();
345 Если (!IsDebuggerActive() && bModeActive)
347   Объявляет — bool bIsInherited = false;
348   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
349   Если (BlackboardEntry != nullptr)
351     Возвращает true
355 Возвращает false
```

<a id="sym-1006052"></a>

## SBehaviorTreeBlackboardEditor::CanPasteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 358 · function

```
bool SBehaviorTreeBlackboardEditor::CanPasteEntry() const
```

AST · строки 358–370

```
360 Объявляет — const bool bModeActive = OnIsBlackboardModeActive.IsBound() && OnIsBlackboardModeActive.Execute();
362 Если (!IsDebuggerActive() && bModeActive)
364   Объявляет — FString ClipboardMessage;
365   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardMessage)
366   Возвращает ClipboardMessage.StartsWith(BehaviorTreeBlackboardEditorHelper::BlackboardEntryIdentifier)
369 Возвращает false
```

<a id="sym-1006053"></a>

## SBehaviorTreeBlackboardEditor::CanDuplicateEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 372 · function

```
bool SBehaviorTreeBlackboardEditor::CanDuplicateEntry() const
```

AST · строки 372–387

```
374 Объявляет — const bool bModeActive = OnIsBlackboardModeActive.IsBound() && OnIsBlackboardModeActive.Execute();
376 Если (!IsDebuggerActive() && bModeActive)
378   Объявляет — bool bIsInherited = false;
379   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
380   Если (BlackboardEntry != nullptr)
382     Возвращает true
386 Возвращает false
```

<a id="sym-1006054"></a>

## SBehaviorTreeBlackboardEditor::CanRenameEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 389 · function

```
bool SBehaviorTreeBlackboardEditor::CanRenameEntry() const
```

AST · строки 389–404

```
391 Объявляет — const bool bModeActive = OnIsBlackboardModeActive.IsBound() && OnIsBlackboardModeActive.Execute();
393 Если (!IsDebuggerActive() && bModeActive)
395   Объявляет — bool bIsInherited = false;
396   Объявляет — FBlackboardEntry* BlackboardEntry = GetSelectedEntry(bIsInherited);
397   Если (BlackboardEntry != nullptr)
399     Возвращает !bIsInherited
403 Возвращает false
```

<a id="sym-1006055"></a>

## FBlackboardEntryClassFilter::IsClassAllowed

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 410 · function

```
bool FBlackboardEntryClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 410–419

```
412 Если (InClass != nullptr)
414   Возвращает !InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown) && InClass->HasAnyClassFlags(CLASS_EditInlineNew) && InClass->IsChildOf(UBlackboardKeyType::StaticClass())
418 Возвращает false
```

<a id="sym-1006056"></a>

## FBlackboardEntryClassFilter::IsUnloadedClassAllowed

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 421 · function

```
bool FBlackboardEntryClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 421–424

```
423 Возвращает InUnloadedClassData->IsChildOf(UBlackboardKeyType::StaticClass())
```

<a id="sym-1006057"></a>

## SBehaviorTreeBlackboardEditor::HandleCreateNewEntryMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 428 · function

```
TSharedRef<SWidget> SBehaviorTreeBlackboardEditor::HandleCreateNewEntryMenu() const
```

AST · строки 428–449

```
430 Объявляет — FClassViewerInitializationOptions Options;
431 Записывает в Options.bShowUnloadedBlueprints значение true
432 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
433 Вызывает Options.ClassFilters.Add(MakeShareable( new FBlackboardEntryClassFilter ))
435 Объявляет — FOnClassPicked OnPicked( FOnClassPicked::CreateRaw( const_cast<SBehaviorTreeBlackboardEditor*>(this), &SBehaviorTreeBlackboardEditor::HandleKeyClassPicked ) );
439 Объявляет — TSharedRef<SEditableTextBox> FilterTextBox = GraphActionMenu->GetFilterTextBox();
440 Вызывает FilterTextBox->SetText(FText())
442 Возвращает SNew(SBox) .HeightOverride(240.0f) .WidthOverride(200.0f) [ FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked) ]
```

<a id="sym-1006058"></a>

## SBehaviorTreeBlackboardEditor::HandleKeyClassPicked

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 451 · function

```
void SBehaviorTreeBlackboardEditor::HandleKeyClassPicked(UClass * InClass)
```

AST · строки 451–526

```
453 Объявляет — UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
454 Если (BlackboardDataPtr == nullptr)
456   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Trying to delete an entry from a blackboard while no Blackboard Asset is set!")
457   Завершает вызов без значения
460 Вызывает FSlateApplication::Get().DismissAllMenus()
462 Вызывает check(InClass)
463 Вызывает check(InClass->IsChildOf(UBlackboardKeyType::StaticClass()))
465 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlackboardEntryAddTransaction", "Add Blackboard Entry"));
466 Вызывает BlackboardDataPtr->SetFlags(RF_Transactional)
467 Вызывает BlackboardDataPtr->Modify()
469 Объявляет — FProperty* KeysProperty = FindFProperty<FProperty>(UBlackboardData::StaticClass(), GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys));
470 Вызывает BlackboardDataPtr->PreEditChange(KeysProperty)
473 Объявляет — FString NewKeyName = InClass->GetDisplayNameText().ToString();
474 Записывает в NewKeyName значение NewKeyName.Replace(TEXT(" "), TEXT(""))
475 Обновляет NewKeyName операцией += с TEXT("Key")
477 Объявляет — int32 IndexSuffix = -1;
478 Объявляет — auto DuplicateFunction = [&](const FBlackboardEntry& Key) { if (Key.EntryName.ToString() == NewKeyName) { IndexSuffix = FMath::Max(0, IndexSuffix); } if (Key.EntryName.ToString().StartsWith(NewKeyName)) { const FString ExistingSuffix = Key.EntryName.ToString().RightChop(NewKeyName.Len()); if (ExistingSuffix.IsNumeric()) { IndexSuffix = FMath::Max(FCString::Atoi(*ExistingSuffix) + 1, IndexSuffix); } } };
495 Перебор — for (const auto& Key : BlackboardDataPtr->Keys)
495   Вызывает DuplicateFunction(Key)
495 Операция — ;
496 Перебор — for (const auto& Key : BlackboardDataPtr->ParentKeys)
496   Вызывает DuplicateFunction(Key)
496 Операция — ;
498 Если (IndexSuffix != -1)
500   Обновляет NewKeyName операцией += с FString::Printf(TEXT("%d"), IndexSuffix)
503 Объявляет — FBlackboardEntry Entry;
504 Записывает в Entry.EntryName значение FName(*NewKeyName)
505 Записывает в Entry.KeyType значение NewObject<UBlackboardKeyType>(BlackboardDataPtr, InClass)
507 Вызывает BlackboardDataPtr->Keys.Add(Entry)
509 Вызывает GraphActionMenu->RefreshAllActions(true)
510 Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Broadcast(*BlackboardDataPtr, &BlackboardDataPtr->Keys.Last())
512 Вызывает GraphActionMenu->SelectItemByName(Entry.EntryName, ESelectInfo::OnMouseClick)
515 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
516 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
517 Вызывает check(SelectedActions.Num() == 1)
518 Вызывает check(SelectedActions[0]->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
519 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(SelectedActions[0]);
520 Записывает в BlackboardEntryAction->bIsNew значение true
522 Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
524 Объявляет — FPropertyChangedEvent PropertyChangedEvent(KeysProperty, EPropertyChangeType::ArrayAdd);
525 Вызывает BlackboardDataPtr->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1006059"></a>

## SBehaviorTreeBlackboardEditor::HandleKeyClassPicked::__anon807e6e0b0102

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 479 · function

```
SBehaviorTreeBlackboardEditor::HandleKeyClassPicked::__anon807e6e0b0102(const FBlackboardEntry& Key)
```

Лямбда AST · строки 479–492

```
478 Захват лямбды — [&]
480 Если (Key.EntryName.ToString() == NewKeyName)
482   Записывает в IndexSuffix значение FMath::Max(0, IndexSuffix)
484 Если (Key.EntryName.ToString().StartsWith(NewKeyName))
486   Объявляет — const FString ExistingSuffix = Key.EntryName.ToString().RightChop(NewKeyName.Len());
487   Если (ExistingSuffix.IsNumeric())
489     Записывает в IndexSuffix значение FMath::Max(FCString::Atoi(*ExistingSuffix) + 1, IndexSuffix)
```

<a id="sym-1006060"></a>

## SBehaviorTreeBlackboardEditor::CanCreateNewEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.cpp, строка 528 · function

```
bool SBehaviorTreeBlackboardEditor::CanCreateNewEntry() const
```

AST · строки 528–536

```
530 Если (OnIsDebuggerReady.IsBound())
532   Возвращает !OnIsDebuggerReady.Execute()
535 Возвращает true
```

<a id="sym-1006061"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlackboardEditor,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1006062"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsBlackboardModeActive)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsBlackboardModeActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1006063"></a>

## SBehaviorTreeBlackboardEditor::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 29 · function

```
SBehaviorTreeBlackboardEditor::SLATE_BEGIN_ARGS(SBehaviorTreeBlackboardEditor)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1006064"></a>

## SBehaviorTreeBlackboardEditor::SLATE_EVENT

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 31 · prototype

```
SBehaviorTreeBlackboardEditor::SLATE_EVENT(FOnEntrySelected,OnEntrySelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1006065"></a>

## SBehaviorTreeBlackboardEditor::FillContextMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 45 · prototype

```
void SBehaviorTreeBlackboardEditor::FillContextMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006041)

Комментарий исходника

```
Fill the context menu with edit options
```

<a id="sym-1006066"></a>

## SBehaviorTreeBlackboardEditor::FillToolbar

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 48 · prototype

```
void SBehaviorTreeBlackboardEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006042)

Комментарий исходника

```
Fill the toolbar with edit options
```

<a id="sym-1006067"></a>

## SBehaviorTreeBlackboardEditor::GetToolbarExtender

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 51 · prototype

```
TSharedPtr<FExtender> SBehaviorTreeBlackboardEditor::GetToolbarExtender(TSharedRef<FUICommandList> ToolkitCommands) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006043)

Комментарий исходника

```
Extend the toolbar
```

<a id="sym-1006068"></a>

## SBehaviorTreeBlackboardEditor::HandleDeleteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 54 · prototype

```
void SBehaviorTreeBlackboardEditor::HandleDeleteEntry()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006044)

Комментарий исходника

```
Handle deleting the currently selected entry
```

<a id="sym-1006069"></a>

## SBehaviorTreeBlackboardEditor::HandleCopyEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 57 · prototype

```
void SBehaviorTreeBlackboardEditor::HandleCopyEntry()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006046)

Комментарий исходника

```
Handle copying the currently selected entry
```

<a id="sym-1006070"></a>

## SBehaviorTreeBlackboardEditor::HandlePasteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 60 · prototype

```
void SBehaviorTreeBlackboardEditor::HandlePasteEntry()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006047)

Комментарий исходника

```
Handle pasting the currently copied entry
```

<a id="sym-1006071"></a>

## SBehaviorTreeBlackboardEditor::HandleDuplicateEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 63 · prototype

```
void SBehaviorTreeBlackboardEditor::HandleDuplicateEntry()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006048)

Комментарий исходника

```
Handle duplicating the currently selected entry
```

<a id="sym-1006072"></a>

## SBehaviorTreeBlackboardEditor::HandleRenameEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 66 · prototype

```
void SBehaviorTreeBlackboardEditor::HandleRenameEntry()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006049)

Комментарий исходника

```
Handle renaming the currently selected entry
```

<a id="sym-1006073"></a>

## SBehaviorTreeBlackboardEditor::HandleCreateNewEntryMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 69 · prototype

```
TSharedRef<SWidget> SBehaviorTreeBlackboardEditor::HandleCreateNewEntryMenu() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006057)

Комментарий исходника

```
Create the menu used to create a new blackboard entry
```

<a id="sym-1006074"></a>

## SBehaviorTreeBlackboardEditor::HandleKeyClassPicked

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 72 · prototype

```
void SBehaviorTreeBlackboardEditor::HandleKeyClassPicked(UClass * InClass)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006058)

Комментарий исходника

```
Create a new blackboard entry when a class is picked
```

<a id="sym-1006075"></a>

## SBehaviorTreeBlackboardEditor::CanCreateNewEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 75 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanCreateNewEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006060)

Комментарий исходника

```
Delegate handler that disallows creating a new entry while the debugger is running
```

<a id="sym-1006076"></a>

## SBehaviorTreeBlackboardEditor::CanDeleteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 78 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanDeleteEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006050)

Комментарий исходника

```
Check whether the 'Delete' operation can be performed on the selected item
```

<a id="sym-1006077"></a>

## SBehaviorTreeBlackboardEditor::CanCopyEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 81 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanCopyEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006051)

Комментарий исходника

```
Check whether the 'Copy' operation can be performed on the selected item
```

<a id="sym-1006078"></a>

## SBehaviorTreeBlackboardEditor::CanPasteEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 84 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanPasteEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006052)

Комментарий исходника

```
Check whether the 'Paste' operation can be performed on the copied item
```

<a id="sym-1006079"></a>

## SBehaviorTreeBlackboardEditor::CanDuplicateEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 87 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanDuplicateEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006053)

Комментарий исходника

```
Check whether the 'Duplicate' operation can be performed on the selected item
```

<a id="sym-1006080"></a>

## SBehaviorTreeBlackboardEditor::CanRenameEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardEditor.h, строка 90 · prototype

```
bool SBehaviorTreeBlackboardEditor::CanRenameEntry() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006054)

Комментарий исходника

```
Check whether the 'Rename' operation can be performed on the selected item
```

<a id="sym-1006081"></a>

## FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 71 · function

```
FName FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId()
```

AST · строки 71–74

```
73 Объявляет — static FName Type("FEdGraphSchemaAction_BlackboardEntry");
73 Возвращает Type
```

<a id="sym-1006082"></a>

## FEdGraphSchemaAction_BlackboardEntry::GetTypeId

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 76 · function

```
FName FEdGraphSchemaAction_BlackboardEntry::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает StaticGetTypeId()
```

<a id="sym-1006083"></a>

## FEdGraphSchemaAction_BlackboardEntry::FEdGraphSchemaAction_BlackboardEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 81 · function

```
FEdGraphSchemaAction_BlackboardEntry::FEdGraphSchemaAction_BlackboardEntry(TWeakObjectPtr<UBlackboardData> InBlackboardData,FBlackboardEntry & InKey,bool bInIsInherited)
```

AST · строки 81–90

```
82 Инициализирует — : FEdGraphSchemaAction_Dummy() , BlackboardData(InBlackboardData) , Key(InKey) , bIsInherited(bInIsInherited) , bIsNew(false)
88 Вызывает check(BlackboardData.IsValid())
89 Вызывает Update()
```

<a id="sym-1006084"></a>

## FEdGraphSchemaAction_BlackboardEntry::Update

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 92 · function

```
void FEdGraphSchemaAction_BlackboardEntry::Update()
```

AST · строки 92–96

```
94 Вызывает UpdateSearchData(FText::FromName(Key.EntryName), FText::Format(LOCTEXT("BlackboardEntryFormat", "{0} '{1}'"), Key.KeyType ? Key.KeyType->GetClass()->GetDisplayNameText() : LOCTEXT("NullKeyDesc", "None"), FText::FromName(Key.EntryName)), (Key.EntryCategory.IsNone() ? FText() : FText::FromName(Key.EntryCategory)), FText())
95 Записывает в SectionID значение bIsInherited ? EBlackboardSectionTitles::InheritedKeys : EBlackboardSectionTitles::Keys
```

<a id="sym-1006085"></a>

## SBehaviorTreeBlackboardItem::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 100 · function

```
SBehaviorTreeBlackboardItem::SLATE_BEGIN_ARGS(SBehaviorTreeBlackboardItem)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1006086"></a>

## SBehaviorTreeBlackboardItem::SLATE_EVENT

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 102 · function

```
SBehaviorTreeBlackboardItem::SLATE_EVENT(FOnGetDebugKeyValue,OnGetDebugKeyValue)
```

Границы Ctags · строки 102–161

```
110 Записывает в OnGetDebugKeyValue значение InArgs._OnGetDebugKeyValue
111 Записывает в OnIsDebuggerReady значение InArgs._OnIsDebuggerReady
112 Записывает в OnGetDisplayCurrentState значение InArgs._OnGetDisplayCurrentState
114 Объявляет — const FSlateFontInfo NameFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
116 Вызывает check(InCreateData)
117 Вызывает check(InCreateData->Action.IsValid())
119 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
120 Вызывает check(GraphAction->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
121 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(GraphAction);
123 Записывает в ActionPtr значение InCreateData->Action
125 Объявляет — FSlateBrush const* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
126 Вызывает GetPaletteItemIcon(GraphAction, IconBrush)
128 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget( GraphAction->GetTooltipDescription(), IconBrush, FLinearColor::White );
129 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, BlackboardEntryAction->bIsInherited );
130 Объявляет — TSharedRef<SWidget> DebugSlotWidget = CreateDebugSlotWidget( NameFont );
133 Операция — this->ChildSlot [ SNew(SHorizontalBox) // Icon slot +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ IconWidget ] // Name slot +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3,0) [ NameSlotWidget ] // Debug info slot +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(3,0) [ DebugSlotWidget ] ]
```

<a id="sym-1006087"></a>

## SBehaviorTreeBlackboardItem::GetPaletteItemIcon

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 164 · function

```
void SBehaviorTreeBlackboardItem::GetPaletteItemIcon(TSharedPtr<FEdGraphSchemaAction> InGraphAction,FSlateBrush const * & OutIconBrush)
```

AST · строки 164–174

```
166 Вызывает check(InGraphAction.IsValid())
167 Вызывает check(InGraphAction->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
168 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(InGraphAction);
170 Если (BlackboardEntryAction->Key.KeyType)
172   Записывает в OutIconBrush значение FSlateIconFinder::FindIconBrushForClass(BlackboardEntryAction->Key.KeyType->GetClass())
```

<a id="sym-1006088"></a>

## SBehaviorTreeBlackboardItem::CreateTextSlotWidget

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 176 · function

```
TSharedRef<SWidget> SBehaviorTreeBlackboardItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bInIsReadOnly)
```

AST · строки 176–204

```
178 Вызывает check(InCreateData)
180 Объявляет — TSharedPtr< SWidget > DisplayWidget;
183 Если ( InCreateData->bHandleMouseButtonDown )
185   Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
189 Записывает в bIsReadOnly значение InCreateData->bIsReadOnly || bInIsReadOnly.Get()
191 Записывает в InlineRenameWidget значение SAssignNew(DisplayWidget, SInlineEditableTextBlock) .Text(this, &SBehaviorTreeBlackboardItem::GetDisplayText) .HighlightText(InCreateData->HighlightText) .ToolTipText(this, &SBehaviorTreeBlackboardItem::GetItemTooltip) .OnTextCommitted(this, &SBehaviorTreeBlackboardItem::OnNameTextCommitted) .OnVerifyTextChanged(this, &SBehaviorTreeBlackboardItem::OnNameTextVerifyChanged) .IsSelected( InCreateData->IsRowSelectedDelegate ) .IsReadOnly(this, &SBehaviorTreeBlackboardItem::IsReadOnly)
201 Вызывает InCreateData->OnRenameRequest->BindSP( InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode )
203 Возвращает DisplayWidget.ToSharedRef()
```

<a id="sym-1006089"></a>

## SBehaviorTreeBlackboardItem::GetItemTooltip

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 206 · function

```
FText SBehaviorTreeBlackboardItem::GetItemTooltip() const
```

AST · строки 206–209

```
208 Возвращает ActionPtr.Pin()->GetTooltipDescription()
```

<a id="sym-1006090"></a>

## SBehaviorTreeBlackboardItem::OnNameTextCommitted

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 211 · function

```
void SBehaviorTreeBlackboardItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 211–272

```
213 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
215 Объявляет — const FString AsString = *NewText.ToString();
217 Если (AsString.Len() >= NAME_SIZE)
219   Вызывает UE_LOGF(LogBlackboardEditor, Error, "%ls is not a valid Blackboard key name. Needs to be shorter than %d characters.", *NewText.ToString(), NAME_SIZE)
220   Завершает вызов без значения
223 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(ActionPtr.Pin());
225 Объявляет — FName OldName = BlackboardEntryAction->Key.EntryName;
226 Объявляет — FName NewName = FName(*AsString);
227 Если (NewName != OldName)
229   Объявляет — TArray<UObject*> ExternalBTAssetsWithKeyReferences;
230   Объявляет — UBlackboardData* BlackboardData = BlackboardEntryAction->BlackboardData.Get();
231   Если (BlackboardData)
233     Если (!BlackboardEntryAction->bIsNew)
238       Вызывает LoadReferencerBehaviorTrees(*(BlackboardData), ExternalBTAssetsWithKeyReferences)
241     Объявляет — const FScopedTransaction Transaction(LOCTEXT("BlackboardEntryRenameTransaction", "Rename Blackboard Entry"));
242     Вызывает BlackboardData->SetFlags(RF_Transactional)
243     Вызывает BlackboardData->Modify()
244     Записывает в BlackboardEntryAction->Key.EntryName значение NewName
246     Объявляет — FProperty* KeysArrayProperty = FindFProperty<FProperty>(UBlackboardData::StaticClass(), GET_MEMBER_NAME_CHECKED(UBlackboardData, Keys));
247     Объявляет — FProperty* NameProperty = FindFProperty<FProperty>(FBlackboardEntry::StaticStruct(), GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryName));
248     Объявляет — FEditPropertyChain PropertyChain;
249     Вызывает PropertyChain.AddHead(KeysArrayProperty)
250     Вызывает PropertyChain.AddTail(NameProperty)
251     Вызывает PropertyChain.SetActiveMemberPropertyNode(KeysArrayProperty)
252     Вызывает PropertyChain.SetActivePropertyNode(NameProperty)
254     Вызывает BlackboardData->PreEditChange(PropertyChain)
256     Вызывает BlackboardEntryAction->Update()
258     Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Broadcast(*BlackboardData, &BlackboardEntryAction->Key)
260     Если (!BlackboardEntryAction->bIsNew)
262       Вызывает UpdateExternalBlackboardKeyReferences(OldName, NewName, ExternalBTAssetsWithKeyReferences)
265     Объявляет — FPropertyChangedEvent PropertyChangedEvent(NameProperty, EPropertyChangeType::ValueSet);
266     Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
267     Вызывает BlackboardData->PostEditChangeChainProperty(PropertyChangedChainEvent)
271 Записывает в BlackboardEntryAction->bIsNew значение false
```

<a id="sym-1006091"></a>

## SBehaviorTreeBlackboardItem::GetBlackboardOwnerClasses

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 274 · function

```
void SBehaviorTreeBlackboardItem::GetBlackboardOwnerClasses(TArray<const UClass * > & BlackboardOwnerClasses)
```

AST · строки 274–284

```
276 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
278   Объявляет — class UClass* Class = *ClassIt;
279   Если (Class->ImplementsInterface(UBlackboardAssetProvider::StaticClass()))
281     Вызывает BlackboardOwnerClasses.Add(Class)
```

<a id="sym-1006092"></a>

## SBehaviorTreeBlackboardItem::LoadReferencerBehaviorTrees

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 286 · function

```
void SBehaviorTreeBlackboardItem::LoadReferencerBehaviorTrees(const UBlackboardData & InBlackboardData,TArray<UObject * > & OutExternalBTAssetsWithKeyReferences)
```

AST · строки 286–323

```
289 Объявляет — TArray<const UClass*> BlackboardOwnerClasses;
290 Вызывает GetBlackboardOwnerClasses(BlackboardOwnerClasses)
292 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
294 Объявляет — TArray<FName> ReferencerPackages;
295 Вызывает AssetRegistry.GetReferencers(InBlackboardData.GetOutermost()->GetFName(), ReferencerPackages, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)
297 Если (ReferencerPackages.Num())
299   Объявляет — FScopedSlowTask SlowTask((float)ReferencerPackages.Num(), LOCTEXT("UpdatingBehaviorTrees", "Updating behavior trees"));
300   Вызывает SlowTask.MakeDialog()
302   Перебор — for (const FName& ReferencerPackage : ReferencerPackages)
304     Объявляет — TArray<FAssetData> Assets;
305     Вызывает AssetRegistry.GetAssetsByPackageName(ReferencerPackage, Assets)
307     Перебор — for (const FAssetData& Asset : Assets)
309       Если (BlackboardOwnerClasses.Find(Asset.GetClass()) != INDEX_NONE)
311         Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(LOCTEXT("CheckingBehaviorTree", "Key renamed, loading {0}"), FText::FromName(Asset.AssetName)))
313         Объявляет — UObject* AssetObject = Asset.GetAsset();
314         Объявляет — const IBlackboardAssetProvider* BlackboardProvider = Cast<const IBlackboardAssetProvider>(AssetObject);
315         Если (BlackboardProvider && BlackboardProvider->GetBlackboardAsset() == &InBlackboardData)
317           Вызывает OutExternalBTAssetsWithKeyReferences.Add(AssetObject)
```

<a id="sym-1006093"></a>

## SBehaviorTreeBlackboardItem::UpdateExternalBlackboardKeyReferences

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 328 · function

```
void SBehaviorTreeBlackboardItem::UpdateExternalBlackboardKeyReferences(const FName & OldKey,const FName & NewKey,const TArray<UObject * > & InExternalBTAssetsWithKeyReferences) const
```

AST · строки 328–351

```
330 Перебор — for (const UObject* Asset : InExternalBTAssetsWithKeyReferences)
333   Объявляет — TArray<UObject*> Objects;
334   Вызывает GetObjectsWithOuter(Asset->GetOutermost(), Objects)
335   Перебор — for (const auto& SubObject : Objects)
337     Цикл — for (TFieldIterator<FStructProperty> It(SubObject->GetClass()); It; ++It)
339       Если (It->GetCPPType(NULL, CPPF_None).Contains(GET_STRUCT_NAME_CHECKED(FBlackboardKeySelector)))
341         Объявляет — FBlackboardKeySelector* PropertyValue = (FBlackboardKeySelector*)(It->ContainerPtrToValuePtr<uint8>(SubObject));
342         Если (PropertyValue && PropertyValue->SelectedKeyName == OldKey)
344           Вызывает SubObject->Modify()
345           Записывает в PropertyValue->SelectedKeyName значение NewKey
```

<a id="sym-1006094"></a>

## SBehaviorTreeBlackboardItem::OnNameTextVerifyChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 353 · function

```
bool SBehaviorTreeBlackboardItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 353–384

```
355 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
356 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(ActionPtr.Pin());
358 Объявляет — const FString NewTextAsString = InNewText.ToString();
361 Объявляет — const UBlackboardData* BlackboardData = BlackboardEntryAction->BlackboardData.Get();
362 Если (BlackboardData)
364   Перебор — for(const auto& Key : BlackboardData->Keys)
366     Если (&BlackboardEntryAction->Key != &Key && Key.EntryName.ToString() == NewTextAsString)
368       Записывает в OutErrorMessage значение LOCTEXT("DuplicateKeyWarning", "A key of this name already exists.")
369       Возвращает false
373   Перебор — for(const auto& Key : BlackboardData->ParentKeys)
375     Если (&BlackboardEntryAction->Key != &Key && Key.EntryName.ToString() == NewTextAsString)
377       Записывает в OutErrorMessage значение LOCTEXT("DuplicateParentKeyWarning", "An inherited key of this name already exists.")
378       Возвращает false
383 Возвращает true
```

<a id="sym-1006095"></a>

## SBehaviorTreeBlackboardItem::CreateDebugSlotWidget

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 387 · function

```
TSharedRef<SWidget> SBehaviorTreeBlackboardItem::CreateDebugSlotWidget(const FSlateFontInfo & InFontInfo)
```

AST · строки 387–395

```
389 Вызывает check(ActionPtr.Pin()->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
390 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntryAction = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(ActionPtr.Pin());
392 Возвращает SNew(STextBlock) .Text(this, &SBehaviorTreeBlackboardItem::GetDebugTextValue, BlackboardEntryAction) .Visibility(this, &SBehaviorTreeBlackboardItem::GetDebugTextVisibility)
```

<a id="sym-1006096"></a>

## SBehaviorTreeBlackboardItem::GetDebugTextValue

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 397 · function

```
FText SBehaviorTreeBlackboardItem::GetDebugTextValue(TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntry) const
```

AST · строки 397–406

```
399 Вызывает check(BlackboardEntry.IsValid())
400 Если (OnGetDebugKeyValue.IsBound() && OnGetDisplayCurrentState.IsBound())
402   Возвращает OnGetDebugKeyValue.Execute(BlackboardEntry->Key.EntryName, OnGetDisplayCurrentState.Execute())
405 Возвращает FText()
```

<a id="sym-1006097"></a>

## SBehaviorTreeBlackboardItem::GetDebugTextVisibility

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 408 · function

```
EVisibility SBehaviorTreeBlackboardItem::GetDebugTextVisibility() const
```

AST · строки 408–416

```
410 Если (OnIsDebuggerReady.IsBound())
412   Возвращает OnIsDebuggerReady.Execute() ? EVisibility::Visible : EVisibility::Collapsed
415 Возвращает EVisibility::Collapsed
```

<a id="sym-1006098"></a>

## SBehaviorTreeBlackboardItem::IsReadOnly

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 418 · function

```
bool SBehaviorTreeBlackboardItem::IsReadOnly() const
```

AST · строки 418–426

```
420 Если (OnIsDebuggerReady.IsBound())
422   Возвращает bIsReadOnly || OnIsDebuggerReady.Execute()
425 Возвращает bIsReadOnly
```

<a id="sym-1006099"></a>

## SBehaviorTreeBlackboardView::Construct

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 443 · function

```
void SBehaviorTreeBlackboardView::Construct(const FArguments & InArgs,TSharedRef<FUICommandList> InCommandList,UBlackboardData * InBlackboardData)
```

AST · строки 443–534

```
445 Записывает в OnEntrySelected значение InArgs._OnEntrySelected
446 Записывает в OnGetDebugKeyValue значение InArgs._OnGetDebugKeyValue
447 Записывает в OnIsDebuggerReady значение InArgs._OnIsDebuggerReady
448 Записывает в OnIsDebuggerPaused значение InArgs._OnIsDebuggerPaused
449 Записывает в OnGetDebugTimeStamp значение InArgs._OnGetDebugTimeStamp
450 Записывает в OnGetDisplayCurrentState значение InArgs._OnGetDisplayCurrentState
452 Записывает в OnBlackboardKeyChangedDelegateHandle значение UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.AddSP(this, &SBehaviorTreeBlackboardView::HandleBlackboardKeyChanged)
454 Записывает в BlackboardData значение InBlackboardData
456 Записывает в bShowCurrentState значение OnGetDisplayCurrentState.IsBound() ? OnGetDisplayCurrentState.Execute() : true
458 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShareable(new FUICommandList);
460 Вызывает CommandList->MapAction( FBTDebuggerCommands::Get().CurrentValues, FUIAction( FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardView::HandleUseCurrentValues), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardView::IsDebuggerPaused), FIsActionChecked::CreateSP(this, &SBehaviorTreeBlackboardView::IsUsingCurrentValues), FIsActionButtonVisible::CreateSP(this, &SBehaviorTreeBlackboardView::IsDebuggerActive) ) )
470 Вызывает CommandList->MapAction( FBTDebuggerCommands::Get().SavedValues, FUIAction( FExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardView::HandleUseSavedValues), FCanExecuteAction::CreateSP(this, &SBehaviorTreeBlackboardView::IsDebuggerPaused), FIsActionChecked::CreateSP(this, &SBehaviorTreeBlackboardView::IsUsingSavedValues), FIsActionButtonVisible::CreateSP(this, &SBehaviorTreeBlackboardView::IsDebuggerActive) ) )
480 Вызывает InCommandList->Append(CommandList)
483 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None, GetToolbarExtender(InCommandList));
485 Вызывает ToolbarBuilder.BeginSection(TEXT("Debugging"))
487 Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().CurrentValues)
488 Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().SavedValues)
490 Вызывает ToolbarBuilder.EndSection()
492 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolbarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SBehaviorTreeBlackboardView::GetDebugTimeStampText) .Visibility(this, &SBehaviorTreeBlackboardView::GetDebuggerToolbarVisibility) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(GraphActionMenu, SGraphActionMenu, InArgs._IsReadOnly) .OnCreateWidgetForAction(this, &SBehaviorTreeBlackboardView::HandleCreateWidgetForAction) .OnCollectAllActions(this, &SBehaviorTreeBlackboardView::HandleCollectAllActions) .OnGetSectionTitle(this, &SBehaviorTreeBlackboardView::HandleGetSectionTitle) .OnActionSelected(this, &SBehaviorTreeBlackboardView::HandleActionSelected) .OnContextMenuOpening(this, &SBehaviorTreeBlackboardView::HandleContextMenuOpening, InCommandList) .OnActionMatchesName(this, &SBehaviorTreeBlackboardView::HandleActionMatchesName) .AlphaSortItems(GetDefault<UEditorPerProjectUserSettings>()->bDisplayBlackboardKeysInAlphabeticalOrder) .DefaultRowExpanderBaseIndentLevel(1) .AutoExpandActionMenu(true) ] ] ]
```

<a id="sym-1006100"></a>

## SBehaviorTreeBlackboardView::~SBehaviorTreeBlackboardView

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 536 · function

```
SBehaviorTreeBlackboardView::~SBehaviorTreeBlackboardView()
```

Передаёт управление UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Remove с аргументами OnBlackboardKeyChangedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает UE::BehaviorTreeEditor::Delegates::OnBlackboardKeyChanged.Remove(OnBlackboardKeyChangedDelegateHandle)
```

<a id="sym-1006101"></a>

## SBehaviorTreeBlackboardView::HandleCreateWidgetForAction

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 541 · function

```
TSharedRef<SWidget> SBehaviorTreeBlackboardView::HandleCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 541–547

```
543 Возвращает SNew(SBehaviorTreeBlackboardItem, InCreateData) .OnIsDebuggerReady(OnIsDebuggerReady) .OnGetDebugKeyValue(OnGetDebugKeyValue) .OnGetDisplayCurrentState(this, &SBehaviorTreeBlackboardView::IsUsingCurrentValues)
```

<a id="sym-1006102"></a>

## SBehaviorTreeBlackboardView::HandleCollectAllActions

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 549 · function

```
void SBehaviorTreeBlackboardView::HandleCollectAllActions(FGraphActionListBuilderBase & GraphActionListBuilder)
```

AST · строки 549–563

```
551 Если (BlackboardData != nullptr)
553   Перебор — for(auto& ParentKey : BlackboardData->ParentKeys)
555     Вызывает GraphActionListBuilder.AddAction( MakeShareable(new FEdGraphSchemaAction_BlackboardEntry(BlackboardData, ParentKey, true)) )
558   Перебор — for(auto& Key : BlackboardData->Keys)
560     Вызывает GraphActionListBuilder.AddAction( MakeShareable(new FEdGraphSchemaAction_BlackboardEntry(BlackboardData, Key, false)) )
```

<a id="sym-1006103"></a>

## SBehaviorTreeBlackboardView::HandleGetSectionTitle

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 565 · function

```
FText SBehaviorTreeBlackboardView::HandleGetSectionTitle(int32 SectionID) const
```

AST · строки 565–576

```
567 Выбор ветви — switch(SectionID)
569   Ветка EBlackboardSectionTitles::InheritedKeys
570     Возвращает LOCTEXT("InheritedKeysSectionLabel", "Inherited Keys")
571   Ветка EBlackboardSectionTitles::Keys
572     Возвращает LOCTEXT("KeysSectionLabel", "Keys")
575 Возвращает FText()
```

<a id="sym-1006104"></a>

## SBehaviorTreeBlackboardView::HandleActionSelected

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 578 · function

```
void SBehaviorTreeBlackboardView::HandleActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

AST · строки 578–589

```
580 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
582   Если (SelectedActions.Num() > 0)
584     Вызывает check(SelectedActions[0]->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
585     Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> BlackboardEntry = StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(SelectedActions[0]);
586     Вызывает OnEntrySelected.ExecuteIfBound(&BlackboardEntry->Key, BlackboardEntry->bIsInherited)
```

<a id="sym-1006105"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntryInternal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 591 · function

```
TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> SBehaviorTreeBlackboardView::GetSelectedEntryInternal() const
```

AST · строки 591–603

```
593 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
594 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
596 Если (SelectedActions.Num() > 0)
598   Вызывает check(SelectedActions[0]->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
599   Возвращает StaticCastSharedPtr<FEdGraphSchemaAction_BlackboardEntry>(SelectedActions[0])
602 Возвращает TSharedPtr<FEdGraphSchemaAction_BlackboardEntry>()
```

<a id="sym-1006106"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntryIndex

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 605 · function

```
int32 SBehaviorTreeBlackboardView::GetSelectedEntryIndex(bool & bOutIsInherited) const
```

AST · строки 605–629

```
607 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> Entry = GetSelectedEntryInternal();
608 Если (Entry.IsValid())
610   Записывает в bOutIsInherited значение Entry->bIsInherited
611   Объявляет — FBlackboardEntry* BlackboardEntry = &Entry->Key;
614   Объявляет — const UBlackboardData* BlackboardDataPtr = BlackboardData.Get();
615   Если (BlackboardDataPtr)
617     Объявляет — const TArray<FBlackboardEntry>& EntryArray = bOutIsInherited ? BlackboardDataPtr->ParentKeys : BlackboardDataPtr->Keys;
618     Цикл — for (int32 Index = 0; Index < EntryArray.Num(); Index++)
620       Если (BlackboardEntry == &EntryArray[Index])
622         Возвращает Index
628 Возвращает INDEX_NONE
```

<a id="sym-1006107"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 631 · function

```
FBlackboardEntry * SBehaviorTreeBlackboardView::GetSelectedEntry(bool & bOutIsInherited) const
```

AST · строки 631–641

```
633 Объявляет — TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> Entry = GetSelectedEntryInternal();
634 Если (Entry.IsValid())
636   Записывает в bOutIsInherited значение Entry->bIsInherited
637   Возвращает &Entry->Key
640 Возвращает nullptr
```

<a id="sym-1006108"></a>

## SBehaviorTreeBlackboardView::SetSelectedEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 643 · function

```
bool SBehaviorTreeBlackboardView::SetSelectedEntry(const FName EntryName) const
```

Возвращает результат GraphActionMenu->SelectItemByName с аргументами EntryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает GraphActionMenu->SelectItemByName(EntryName)
```

<a id="sym-1006109"></a>

## SBehaviorTreeBlackboardView::SetObject

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 648 · function

```
void SBehaviorTreeBlackboardView::SetObject(UBlackboardData * InBlackboardData)
```

AST · строки 648–652

```
650 Записывает в BlackboardData значение InBlackboardData
651 Вызывает GraphActionMenu->RefreshAllActions(true)
```

<a id="sym-1006110"></a>

## SBehaviorTreeBlackboardView::HandleBlackboardKeyChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 654 · function

```
void SBehaviorTreeBlackboardView::HandleBlackboardKeyChanged(const UBlackboardData & InBlackboardData,FBlackboardEntry * const InKey)
```

AST · строки 654–661

```
657 Если (BlackboardData == &InBlackboardData)
659   Вызывает GraphActionMenu->RefreshAllActions(true)
```

<a id="sym-1006111"></a>

## SBehaviorTreeBlackboardView::HandleContextMenuOpening

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 663 · function

```
TSharedPtr<SWidget> SBehaviorTreeBlackboardView::HandleContextMenuOpening(TSharedRef<FUICommandList> ToolkitCommands) const
```

AST · строки 663–670

```
665 Объявляет — FMenuBuilder MenuBuilder(/* bInShouldCloseWindowAfterMenuSelection =*/true, ToolkitCommands);
667 Вызывает FillContextMenu(MenuBuilder)
669 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1006112"></a>

## SBehaviorTreeBlackboardView::FillContextMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 672 · function

```
void SBehaviorTreeBlackboardView::FillContextMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 672–675

```
673 Пустое тело функции.
```

<a id="sym-1006113"></a>

## SBehaviorTreeBlackboardView::GetToolbarExtender

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 677 · function

```
TSharedPtr<FExtender> SBehaviorTreeBlackboardView::GetToolbarExtender(TSharedRef<FUICommandList> ToolkitCommands) const
```

AST · строки 677–680

```
679 Возвращает TSharedPtr<FExtender>()
```

<a id="sym-1006114"></a>

## SBehaviorTreeBlackboardView::HandleUseCurrentValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 682 · function

```
void SBehaviorTreeBlackboardView::HandleUseCurrentValues()
```

Выполняет присваивание bShowCurrentState из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 682–685

```
684 Записывает в bShowCurrentState значение true
```

<a id="sym-1006115"></a>

## SBehaviorTreeBlackboardView::HandleUseSavedValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 687 · function

```
void SBehaviorTreeBlackboardView::HandleUseSavedValues()
```

Выполняет присваивание bShowCurrentState из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 687–690

```
689 Записывает в bShowCurrentState значение false
```

<a id="sym-1006116"></a>

## SBehaviorTreeBlackboardView::GetDebugTimeStampText

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 692 · function

```
FText SBehaviorTreeBlackboardView::GetDebugTimeStampText() const
```

AST · строки 692–702

```
694 Объявляет — FText TimeStampText;
696 Если (OnGetDebugTimeStamp.IsBound())
698   Записывает в TimeStampText значение FText::Format(LOCTEXT("ToolbarTimeStamp", "Time Stamp: {0}"), FText::AsNumber(OnGetDebugTimeStamp.Execute(IsUsingCurrentValues())))
701 Возвращает TimeStampText
```

<a id="sym-1006117"></a>

## SBehaviorTreeBlackboardView::GetDebuggerToolbarVisibility

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 704 · function

```
EVisibility SBehaviorTreeBlackboardView::GetDebuggerToolbarVisibility() const
```

AST · строки 704–712

```
706 Если (OnIsDebuggerReady.IsBound())
708   Возвращает OnIsDebuggerReady.Execute() ? EVisibility::Visible : EVisibility::Collapsed
711 Возвращает EVisibility::Collapsed
```

<a id="sym-1006118"></a>

## SBehaviorTreeBlackboardView::IsUsingCurrentValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 714 · function

```
bool SBehaviorTreeBlackboardView::IsUsingCurrentValues() const
```

AST · строки 714–722

```
716 Если (OnGetDisplayCurrentState.IsBound())
718   Возвращает OnGetDisplayCurrentState.Execute() || bShowCurrentState
721 Возвращает bShowCurrentState
```

<a id="sym-1006119"></a>

## SBehaviorTreeBlackboardView::IsUsingSavedValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 724 · function

```
bool SBehaviorTreeBlackboardView::IsUsingSavedValues() const
```

AST · строки 724–727

```
726 Возвращает !IsUsingCurrentValues()
```

<a id="sym-1006120"></a>

## SBehaviorTreeBlackboardView::HasSelectedItems

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 729 · function

```
bool SBehaviorTreeBlackboardView::HasSelectedItems() const
```

AST · строки 729–733

```
731 Объявляет — bool bIsInherited = false;
732 Возвращает GetSelectedEntry(bIsInherited) != nullptr
```

<a id="sym-1006121"></a>

## SBehaviorTreeBlackboardView::IsDebuggerActive

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 735 · function

```
bool SBehaviorTreeBlackboardView::IsDebuggerActive() const
```

AST · строки 735–743

```
737 Если (OnIsDebuggerReady.IsBound())
739   Возвращает OnIsDebuggerReady.Execute()
742 Возвращает true
```

<a id="sym-1006122"></a>

## SBehaviorTreeBlackboardView::IsDebuggerPaused

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 745 · function

```
bool SBehaviorTreeBlackboardView::IsDebuggerPaused() const
```

AST · строки 745–753

```
747 Если (OnIsDebuggerPaused.IsBound())
749   Возвращает OnIsDebuggerPaused.Execute()
752 Возвращает true
```

<a id="sym-1006123"></a>

## SBehaviorTreeBlackboardView::HandleActionMatchesName

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.cpp, строка 755 · function

```
bool SBehaviorTreeBlackboardView::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

AST · строки 755–760

```
757 Вызывает check(InAction->GetTypeId() == FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId())
758 Объявляет — FEdGraphSchemaAction_BlackboardEntry* BlackboardEntryAction = static_cast<FEdGraphSchemaAction_BlackboardEntry*>(InAction);
759 Возвращает BlackboardEntryAction->Key.EntryName == InName
```

<a id="sym-1006124"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 30 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnEntrySelected,const FBlackboardEntry *,bool)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEntrySelected,const FBlackboardEntry *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1006125"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 33 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnGetDebugKeyValue,const FName &,bool)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetDebugKeyValue,const FName &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1006126"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsDebuggerReady)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsDebuggerReady). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1006127"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 39 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsDebuggerPaused)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsDebuggerPaused). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1006128"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 42 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnGetDisplayCurrentState)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGetDisplayCurrentState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1006129"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 45 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(double,FOnGetDebugTimeStamp,bool)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (double,FOnGetDebugTimeStamp,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1006130"></a>

## FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 52 · prototype

```
FName FEdGraphSchemaAction_BlackboardEntry::StaticGetTypeId()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006081)

<a id="sym-1006131"></a>

## FEdGraphSchemaAction_BlackboardEntry::GetTypeId

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 53 · prototype

```
FName FEdGraphSchemaAction_BlackboardEntry::GetTypeId() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006082)

<a id="sym-1006132"></a>

## FEdGraphSchemaAction_BlackboardEntry::FEdGraphSchemaAction_BlackboardEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 55 · prototype

```
FEdGraphSchemaAction_BlackboardEntry::FEdGraphSchemaAction_BlackboardEntry(TWeakObjectPtr<UBlackboardData> InBlackboardData,FBlackboardEntry & InKey,bool bInIsInherited)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006083)

<a id="sym-1006133"></a>

## FEdGraphSchemaAction_BlackboardEntry::Update

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 57 · prototype

```
void FEdGraphSchemaAction_BlackboardEntry::Update()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006084)

<a id="sym-1006134"></a>

## FEdGraphSchemaAction_BlackboardEntry::CanBeRenamed

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 71 · function

```
bool FEdGraphSchemaAction_BlackboardEntry::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-1006135"></a>

## SBehaviorTreeBlackboardView::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 81 · function

```
SBehaviorTreeBlackboardView::SLATE_BEGIN_ARGS(SBehaviorTreeBlackboardView)
```

Выполняет присваивание _IsReadOnly из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в _IsReadOnly значение true
```

<a id="sym-1006136"></a>

## SBehaviorTreeBlackboardView::SLATE_EVENT

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 86 · prototype

```
SBehaviorTreeBlackboardView::SLATE_EVENT(FOnEntrySelected,OnEntrySelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1006137"></a>

## SBehaviorTreeBlackboardView::~SBehaviorTreeBlackboardView

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 97 · prototype

```
SBehaviorTreeBlackboardView::~SBehaviorTreeBlackboardView()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006100)

<a id="sym-1006138"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 104 · prototype

```
FBlackboardEntry * SBehaviorTreeBlackboardView::GetSelectedEntry(bool & bOutIsInherited) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006107)

Комментарий исходника

```
Retrieves the blackboard item currently selected by the user.
@param	bOutIsInherited		Whether the item's index is in the key or parent key array
@return A pointer to the currently selected entry (nullptr if a category is selected, or nothing at all)
```

<a id="sym-1006139"></a>

## SBehaviorTreeBlackboardView::SetSelectedEntry

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 111 · prototype

```
bool SBehaviorTreeBlackboardView::SetSelectedEntry(FName EntryName) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006108)

Комментарий исходника

```
Selects a blackboard item
@param	EntryName	The name of blackboard item to select
@return true if the item was selected
```

<a id="sym-1006140"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntryIndex

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 119 · prototype

```
int32 SBehaviorTreeBlackboardView::GetSelectedEntryIndex(bool & bOutIsInherited) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006106)

Комментарий исходника

```
Retrieves the blackboard item index currently selected by the user.
@param	bOutIsInherited		Whether the item's index is in the key or parent key array
@return The selected index (or INDEX_NONE if nothing is selected)
```

<a id="sym-1006141"></a>

## SBehaviorTreeBlackboardView::SetObject

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 122 · prototype

```
void SBehaviorTreeBlackboardView::SetObject(UBlackboardData * InBlackboardData)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006109)

Комментарий исходника

```
Set the object we are looking at
```

<a id="sym-1006142"></a>

## SBehaviorTreeBlackboardView::HandleBlackboardKeyChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 126 · prototype

```
void SBehaviorTreeBlackboardView::HandleBlackboardKeyChanged(const UBlackboardData & InBlackboardData,FBlackboardEntry * const InKey)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006110)

Комментарий исходника

```
Delegate handler for when a blackboard key changes (added, removed, renamed)
```

<a id="sym-1006143"></a>

## SBehaviorTreeBlackboardView::HandleCreateWidgetForAction

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 129 · prototype

```
TSharedRef<SWidget> SBehaviorTreeBlackboardView::HandleCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006101)

Комментарий исходника

```
Delegate handler used to generate a widget for an 'action' (key) in the list
```

<a id="sym-1006144"></a>

## SBehaviorTreeBlackboardView::HandleCollectAllActions

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 132 · prototype

```
void SBehaviorTreeBlackboardView::HandleCollectAllActions(FGraphActionListBuilderBase & GraphActionListBuilder)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006102)

Комментарий исходника

```
Delegate handler used to collect all 'actions' (keys) for display
```

<a id="sym-1006145"></a>

## SBehaviorTreeBlackboardView::HandleGetSectionTitle

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 135 · prototype

```
FText SBehaviorTreeBlackboardView::HandleGetSectionTitle(int32 SectionID) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006103)

Комментарий исходника

```
Get the title of the specified section ID
```

<a id="sym-1006146"></a>

## SBehaviorTreeBlackboardView::HandleActionSelected

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 138 · prototype

```
void SBehaviorTreeBlackboardView::HandleActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006104)

Комментарий исходника

```
Delegate handler used when an action is selected
```

<a id="sym-1006147"></a>

## SBehaviorTreeBlackboardView::HandleContextMenuOpening

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 141 · prototype

```
TSharedPtr<SWidget> SBehaviorTreeBlackboardView::HandleContextMenuOpening(TSharedRef<FUICommandList> ToolkitCommands) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006111)

Комментарий исходника

```
Delegate handler used to generate an action's context menu
```

<a id="sym-1006148"></a>

## SBehaviorTreeBlackboardView::FillContextMenu

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 144 · prototype

```
void SBehaviorTreeBlackboardView::FillContextMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006112)

Комментарий исходника

```
Add any context menu items
```

<a id="sym-1006149"></a>

## SBehaviorTreeBlackboardView::GetToolbarExtender

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 147 · prototype

```
TSharedPtr<FExtender> SBehaviorTreeBlackboardView::GetToolbarExtender(TSharedRef<FUICommandList> ToolkitCommands) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006113)

Комментарий исходника

```
Extend the toolbar
```

<a id="sym-1006150"></a>

## SBehaviorTreeBlackboardView::HandleUseCurrentValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 150 · prototype

```
void SBehaviorTreeBlackboardView::HandleUseCurrentValues()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006114)

Комментарий исходника

```
Delegate handler invoked when we want to use current values
```

<a id="sym-1006151"></a>

## SBehaviorTreeBlackboardView::HandleUseSavedValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 153 · prototype

```
void SBehaviorTreeBlackboardView::HandleUseSavedValues()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006115)

Комментарий исходника

```
Delegate handler invoked when we want to use saved values
```

<a id="sym-1006152"></a>

## SBehaviorTreeBlackboardView::GetDebugTimeStampText

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 156 · prototype

```
FText SBehaviorTreeBlackboardView::GetDebugTimeStampText() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006116)

Комментарий исходника

```
Delegate handler used by toolbar to get display text for timestamp
```

<a id="sym-1006153"></a>

## SBehaviorTreeBlackboardView::GetDebuggerToolbarVisibility

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 159 · prototype

```
EVisibility SBehaviorTreeBlackboardView::GetDebuggerToolbarVisibility() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006117)

Комментарий исходника

```
Get the visibility of the toolbar sections used when debugging
```

<a id="sym-1006154"></a>

## SBehaviorTreeBlackboardView::IsUsingCurrentValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 162 · prototype

```
bool SBehaviorTreeBlackboardView::IsUsingCurrentValues() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006118)

Комментарий исходника

```
Delegate handler used by toolbar to determine whether to display saved values
```

<a id="sym-1006155"></a>

## SBehaviorTreeBlackboardView::IsUsingSavedValues

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 165 · prototype

```
bool SBehaviorTreeBlackboardView::IsUsingSavedValues() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006119)

Комментарий исходника

```
Delegate handler used by toolbar to determine whether to display current values
```

<a id="sym-1006156"></a>

## SBehaviorTreeBlackboardView::HasSelectedItems

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 168 · prototype

```
bool SBehaviorTreeBlackboardView::HasSelectedItems() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006120)

Комментарий исходника

```
Check whether we have any items selected
```

<a id="sym-1006157"></a>

## SBehaviorTreeBlackboardView::GetSelectedEntryInternal

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 171 · prototype

```
TSharedPtr<FEdGraphSchemaAction_BlackboardEntry> SBehaviorTreeBlackboardView::GetSelectedEntryInternal() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006105)

Комментарий исходника

```
Helper function for GetSelectedEntry()
```

<a id="sym-1006158"></a>

## SBehaviorTreeBlackboardView::IsDebuggerActive

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 174 · prototype

```
bool SBehaviorTreeBlackboardView::IsDebuggerActive() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006121)

Комментарий исходника

```
Delegate handler that shows various controls when the debugger is active
```

<a id="sym-1006159"></a>

## SBehaviorTreeBlackboardView::IsDebuggerPaused

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 177 · prototype

```
bool SBehaviorTreeBlackboardView::IsDebuggerPaused() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006122)

Комментарий исходника

```
Delegate handler that enables various controls when the debugger is active and paused
```

<a id="sym-1006160"></a>

## SBehaviorTreeBlackboardView::HandleActionMatchesName

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeBlackboardView.h, строка 180 · prototype

```
bool SBehaviorTreeBlackboardView::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006123)

Комментарий исходника

```
Delegate handler used to match an FName to an action in the list, used for renaming keys
```

<a id="sym-1006161"></a>

## FTreeDiffResultItem::FTreeDiffResultItem

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 80 · function

```
FTreeDiffResultItem::FTreeDiffResultItem(const FDiffSingleResult & InResult)
```

AST · строки 80–80

```
80 Инициализирует — : Result(InResult)
80 Пустое тело функции.
```

<a id="sym-1006162"></a>

## FTreeDiffResultItem::GenerateWidget

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 86 · function

```
TSharedRef<SWidget> FTreeDiffResultItem::GenerateWidget() const
```

AST · строки 86–100

```
88 Объявляет — FText ToolTip = Result.ToolTip;
89 Объявляет — FSlateColor Color = Result.GetDisplayColor();
90 Объявляет — FText Text = Result.DisplayString;
91 Если (Text.IsEmpty())
93   Записывает в Text значение LOCTEXT("DIF_UnknownDiff", "Unknown Diff")
94   Записывает в ToolTip значение LOCTEXT("DIF_Confused", "There is an unspecified difference")
96 Возвращает SNew(STextBlock) .ToolTipText(ToolTip) .ColorAndOpacity(Color) .Text(Text)
```

<a id="sym-1006163"></a>

## FDiffListCommands::FDiffListCommands

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 114 · function

```
FDiffListCommands::FDiffListCommands()
```

AST · строки 114–117

```
115 Инициализирует — : TCommands<FDiffListCommands>("DiffList", LOCTEXT("Diff", "Behavior Tree Diff"), NAME_None, FAppStyle::GetAppStyleSetName())
116 Пустое тело функции.
```

<a id="sym-1006164"></a>

## FDiffListCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 120 · function

```
void FDiffListCommands::RegisterCommands()
```

AST · строки 120–124

```
122 Вызывает UI_COMMAND(Previous, "Prev", "Go to previous difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7, EModifierKey::Control))
123 Вызывает UI_COMMAND(Next, "Next", "Go to next difference", EUserInterfaceActionType::Button, FInputChord(EKeys::F7))
```

<a id="sym-1006165"></a>

## SBehaviorTreeDiff::Construct

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 137 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBehaviorTreeDiff::Construct(const FArguments & InArgs)
```

AST · строки 137–228

```
139 Записывает в LastPinTarget значение NULL
140 Записывает в LastOtherPinTarget значение NULL
141 Записывает в FoundDiffs значение MakeShared<TArray<FDiffSingleResult>>()
143 Вызывает FDiffListCommands::Register()
145 Записывает в PanelOld.BehaviorTree значение InArgs._BehaviorTreeOld
146 Записывает в PanelNew.BehaviorTree значение InArgs._BehaviorTreeNew
148 Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
149 Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
151 Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
152 Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
154 Записывает в OpenInDefaults значение InArgs._OpenInDefaults
156 Объявляет — TSharedRef<SHorizontalBox> DefaultEmptyPanel = SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BehaviorTreeDifGraphsToolTip", "Select Graph to Diff")) ];
165 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SNew(SSplitter) +SSplitter::Slot() .Value(0.2f) [ SNew(SBorder) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ //open in p4dif tool SNew(SButton) .OnClicked(this, &SBehaviorTreeDiff::OnOpenInDefaults) .Content() [ SNew(STextBlock) .Text(LOCTEXT("DifBehaviorTreeDefaults", "Default Diff")) ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ GenerateDiffListWidget() ] ] ] +SSplitter::Slot() .Value(0.8f) [ // Diff Window SNew(SSplitter) +SSplitter::Slot() .Value(0.5f) [ // Left Diff SAssignNew(PanelOld.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] +SSplitter::Slot() .Value(0.5f) [ // Right Diff SAssignNew(PanelNew.GraphEditorBorder, SBorder) .VAlign(VAlign_Fill) [ DefaultEmptyPanel ] ] ] ] ]
226 Вызывает PanelOld.GeneratePanel(PanelOld.BehaviorTree ? PanelOld.BehaviorTree->BTGraph : nullptr, FoundDiffs)
227 Вызывает PanelNew.GeneratePanel(PanelNew.BehaviorTree ? PanelNew.BehaviorTree->BTGraph : nullptr, FoundDiffs)
```

<a id="sym-1006166"></a>

## SBehaviorTreeDiff::OnOpenInDefaults

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 231 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SBehaviorTreeDiff::OnOpenInDefaults()
```

AST · строки 231–235

```
233 Вызывает OpenInDefaults.ExecuteIfBound(PanelOld.BehaviorTree, PanelNew.BehaviorTree)
234 Возвращает FReply::Handled()
```

<a id="sym-1006167"></a>

## SBehaviorTreeDiff::GenerateDiffListWidget

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 237 · function

```
TSharedRef<SWidget> SBehaviorTreeDiff::GenerateDiffListWidget()
```

AST · строки 237–298

```
239 Вызывает BuildDiffSourceArray()
240 Если (DiffListSource.Num() > 0)
242   Вызывает Algo::SortBy(DiffListSource, [](const FSharedDiffOnGraph& Data) { return Data->Result.Diff; })
245   Объявляет — const FDiffListCommands& Commands = FDiffListCommands::Get();
246   Записывает в KeyCommands значение MakeShareable(new FUICommandList )
248   Вызывает KeyCommands->MapAction(Commands.Previous, FExecuteAction::CreateSP(this, &SBehaviorTreeDiff::PrevDiff))
249   Вызывает KeyCommands->MapAction(Commands.Next, FExecuteAction::CreateSP(this, &SBehaviorTreeDiff::NextDiff))
251   Объявляет — FToolBarBuilder ToolbarBuilder(KeyCommands.ToSharedRef(), FMultiBoxCustomization::None);
252   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Previous, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff"))
253   Вызывает ToolbarBuilder.AddToolBarButton(Commands.Next, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff"))
255   Объявляет — TSharedRef<SHorizontalBox> Result = SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ ToolbarBuilder.MakeWidget() ] +SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("PropertyWindow.CategoryBackground")) .Padding(FMargin(2.0f)) .ForegroundColor(FAppStyle::GetColor("PropertyWindow.CategoryForeground")) .ToolTipText(LOCTEXT("BehvaiorTreeDifDifferencesToolTip", "List of differences found between revisions, click to select")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RevisionDifferences", "Revision Differences")) ] ] +SVerticalBox::Slot() .Padding(1.f) .FillHeight(1.f) [ SAssignNew(DiffList, SListViewType) .ListItemsSource(&DiffListSource) .OnGenerateRow(this, &SBehaviorTreeDiff::OnGenerateRow) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SBehaviorTreeDiff::OnSelectionChanged) ] ];
292   Возвращает Result
294 Иначе
296   Возвращает SNew(SBorder).Visibility(EVisibility::Hidden)
```

<a id="sym-1006168"></a>

## SBehaviorTreeDiff::GenerateDiffListWidget::__anonff4952b80102

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 242 · function

```
SBehaviorTreeDiff::GenerateDiffListWidget::__anonff4952b80102(const FSharedDiffOnGraph& Data)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — []
242 Возвращает Data->Result.Diff
```

<a id="sym-1006169"></a>

## SBehaviorTreeDiff::BuildDiffSourceArray

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 300 · function

```
void SBehaviorTreeDiff::BuildDiffSourceArray()
```

AST · строки 300–315

```
302 Вызывает FoundDiffs->Empty()
303 Вызывает DiffListSource.Empty()
304 Если (!PanelOld.BehaviorTree || !PanelNew.BehaviorTree)
306   Завершает вызов без значения
309 Вызывает FGraphDiffControl::DiffGraphs(PanelOld.BehaviorTree->BTGraph, PanelNew.BehaviorTree->BTGraph, *FoundDiffs)
311 Цикл — for (auto DiffIt(FoundDiffs->CreateConstIterator()); DiffIt; ++DiffIt)
313   Вызывает DiffListSource.Add(FSharedDiffOnGraph(new FTreeDiffResultItem(*DiffIt)))
```

<a id="sym-1006170"></a>

## SBehaviorTreeDiff::NextDiff

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 317 · function

```
void SBehaviorTreeDiff::NextDiff()
```

AST · строки 317–321

```
319 Объявляет — int32 Index = (GetCurrentDiffIndex() + 1) % DiffListSource.Num();
320 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-1006171"></a>

## SBehaviorTreeDiff::PrevDiff

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 323 · function

```
void SBehaviorTreeDiff::PrevDiff()
```

AST · строки 323–335

```
325 Объявляет — int32 Index = GetCurrentDiffIndex();
326 Если (Index == 0)
328   Записывает в Index значение DiffListSource.Num() - 1
330 Иначе
332   Записывает в Index значение (Index - 1) % DiffListSource.Num()
334 Вызывает DiffList->SetSelection(DiffListSource[Index])
```

<a id="sym-1006172"></a>

## SBehaviorTreeDiff::GetCurrentDiffIndex

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 337 · function

```
int32 SBehaviorTreeDiff::GetCurrentDiffIndex()
```

AST · строки 337–352

```
339 Объявляет — auto Selected = DiffList->GetSelectedItems();
340 Если (Selected.Num() == 1)
342   Объявляет — int32 Index = 0;
343   Цикл — for(auto It(DiffListSource.CreateIterator());It;++It,Index++)
345     Если (*It == Selected[0])
347       Возвращает Index
351 Возвращает 0
```

<a id="sym-1006173"></a>

## SBehaviorTreeDiff::OnGenerateRow

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 354 · function

```
TSharedRef<ITableRow> SBehaviorTreeDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 354–361

```
356 Возвращает SNew(STableRow< FSharedDiffOnGraph >, OwnerTable) .Content() [ Item->GenerateWidget() ]
```

<a id="sym-1006174"></a>

## SBehaviorTreeDiff::OnSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 363 · function

```
void SBehaviorTreeDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

AST · строки 363–434

```
365 Если (!Item.IsValid())
367   Завершает вызов без значения
371 Объявляет — FDiffSingleResult Result = Item->Result;
372 Если (Result.Pin1)
374   Вызывает PanelNew.GraphEditor.Pin()->ClearSelectionSet()
375   Вызывает PanelOld.GraphEditor.Pin()->ClearSelectionSet()
377   Объявляет — auto FocusPin = [this](UEdGraphPin* InPin) { if (InPin) { LastPinTarget = InPin; UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph(); SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph); NodeGraphEditor->JumpToPin(InPin); } };
389   Вызывает FocusPin(Result.Pin1)
390   Вызывает FocusPin(Result.Pin2)
392 Иначе
392   Если (Result.Node1)
394     Вызывает PanelNew.GraphEditor.Pin()->ClearSelectionSet()
395     Вызывает PanelOld.GraphEditor.Pin()->ClearSelectionSet()
397     Объявляет — auto FocusNode = [this](UEdGraphNode* InNode) { if (InNode) { UEdGraph* NodeGraph = InNode->GetGraph(); SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph); UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(InNode); if (BTNode && BTNode->bIsSubNode) { // This is a sub-node, we need to find our parent node in the graph // todo: work out why BTNode->ParentNode is always null TObjectPtr<UEdGraphNode>* ParentNodePtr = NodeGraph->Nodes.FindByPredicate([BTNode](UEdGraphNode* PotentialParentNode) -> bool { UBehaviorTreeGraphNode* BTPotentialParentNode = Cast<UBehaviorTreeGraphNode>(PotentialParentNode); return BTPotentialParentNode && (BTPotentialParentNode->Decorators.Contains(BTNode) || BTPotentialParentNode->Services.Contains(BTNode)); }); // We need to call JumpToNode on the parent node, and then SetNodeSelection on the sub-node // as JumpToNode doesn't work for sub-nodes if (ParentNodePtr) { check(InNode->GetGraph() == (*ParentNodePtr)->GetGraph()); NodeGraphEditor->JumpToNode(*ParentNodePtr, false, false); } NodeGraphEditor->SetNodeSelection(InNode, true); } else { NodeGraphEditor->JumpToNode(InNode, false); } } };
431     Вызывает FocusNode(Result.Node1)
432     Вызывает FocusNode(Result.Node2)
```

<a id="sym-1006175"></a>

## SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80202

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 378 · function

```
SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80202(UEdGraphPin* InPin)
```

Лямбда AST · строки 378–387

```
377 Захват лямбды — [this]
379 Если (InPin)
381   Записывает в LastPinTarget значение InPin
383   Объявляет — UEdGraph* NodeGraph = InPin->GetOwningNode()->GetGraph();
384   Объявляет — SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph);
385   Вызывает NodeGraphEditor->JumpToPin(InPin)
```

<a id="sym-1006176"></a>

## SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80302

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 398 · function

```
SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80302(UEdGraphNode* InNode)
```

Лямбда AST · строки 398–429

```
397 Захват лямбды — [this]
399 Если (InNode)
401   Объявляет — UEdGraph* NodeGraph = InNode->GetGraph();
402   Объявляет — SGraphEditor* NodeGraphEditor = GetGraphEditorForGraph(NodeGraph);
404   Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(InNode);
405   Если (BTNode && BTNode->bIsSubNode)
409     Объявляет — TObjectPtr<UEdGraphNode>* ParentNodePtr = NodeGraph->Nodes.FindByPredicate([BTNode](UEdGraphNode* PotentialParentNode) -> bool { UBehaviorTreeGraphNode* BTPotentialParentNode = Cast<UBehaviorTreeGraphNode>(PotentialParentNode); return BTPotentialParentNode && (BTPotentialParentNode->Decorators.Contains(BTNode) || BTPotentialParentNode->Services.Contains(BTNode)); });
417     Если (ParentNodePtr)
419       Вызывает check(InNode->GetGraph() == (*ParentNodePtr)->GetGraph())
420       Вызывает NodeGraphEditor->JumpToNode(*ParentNodePtr, false, false)
422     Вызывает NodeGraphEditor->SetNodeSelection(InNode, true)
424   Иначе
426     Вызывает NodeGraphEditor->JumpToNode(InNode, false)
```

<a id="sym-1006177"></a>

## SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80302::__anonff4952b80402

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 410 · function

```
bool SBehaviorTreeDiff::OnSelectionChanged::__anonff4952b80302::__anonff4952b80402(UEdGraphNode* PotentialParentNode)
```

Лямбда AST · строки 410–413

```
409 Захват лямбды — [BTNode]
411 Объявляет — UBehaviorTreeGraphNode* BTPotentialParentNode = Cast<UBehaviorTreeGraphNode>(PotentialParentNode);
412 Возвращает BTPotentialParentNode && (BTPotentialParentNode->Decorators.Contains(BTNode) || BTPotentialParentNode->Services.Contains(BTNode))
```

<a id="sym-1006178"></a>

## SBehaviorTreeDiff::GetGraphEditorForGraph

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 436 · function

```
SGraphEditor * SBehaviorTreeDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

AST · строки 436–448

```
438 Если (PanelOld.GraphEditor.Pin()->GetCurrentGraph() == Graph)
440   Возвращает PanelOld.GraphEditor.Pin().Get()
442 Иначе
442   Если (PanelNew.GraphEditor.Pin()->GetCurrentGraph() == Graph)
444     Возвращает PanelNew.GraphEditor.Pin().Get()
446 Вызывает checkNoEntry()
447 Возвращает NULL
```

<a id="sym-1006179"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::FBehaviorTreeDiffPanel

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 455 · function

```
SBehaviorTreeDiff::FBehaviorTreeDiffPanel::FBehaviorTreeDiffPanel()
```

Выполняет присваивание BehaviorTree из NULL. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 455–458

```
457 Записывает в BehaviorTree значение NULL
```

<a id="sym-1006180"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GeneratePanel

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 460 · function

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults)
```

Границы Ctags · строки 460–531

```
462 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( LOCTEXT("BTDifPanelNoGraphTip", "Graph does not exist in this revision")) ];
469 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
470 Объявляет — FDetailsViewArgs DetailsViewArgs;
471 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
472 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
473 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
474 Вызывает DetailsView->SetObject( NULL )
475 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateRaw(this, &SBehaviorTreeDiff::FBehaviorTreeDiffPanel::IsPropertyEditable))
477 Если (Graph)
479   Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
480   Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateRaw(this, &SBehaviorTreeDiff::FBehaviorTreeDiffPanel::OnSelectionChanged)
482   Объявляет — FGraphAppearanceInfo AppearanceInfo;
483   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_BehaviorDif", "DIFF")
485   Если (!GraphEditorCommands.IsValid())
487     Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList())
489     Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FBehaviorTreeDiffPanel::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FBehaviorTreeDiffPanel::CanCopyNodes))
494   Объявляет — auto Editor = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .GraphToEdit(Graph) .DiffResults(DiffResults) .IsEditable(false) .TitleBar(SNew(SBorder).HAlign(HAlign_Center) [ SNew(STextBlock).Text(GetTitle()) ]) .Appearance(AppearanceInfo) .GraphEvents(InEvents);
506   Объявляет — const FSlateBrush* ContentAreaBrush = FAppStyle::GetBrush( "Docking.Tab", ".ContentAreaBrush" );
508   Объявляет — auto NewWidget = SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.8f) [ Editor ] +SSplitter::Slot() .Value(0.2f) [ SNew( SBorder ) .Visibility( EVisibility::Visible ) .BorderImage( ContentAreaBrush ) [ DetailsView.ToSharedRef() ] ];
526   Записывает в GraphEditor значение Editor
527   Записывает в Widget значение NewWidget
530 Вызывает GraphEditorBorder->SetContent(Widget.ToSharedRef())
```

<a id="sym-1006181"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetTitle

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 533 · function

```
FText SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetTitle() const
```

Границы Ctags · строки 533–581

```
535 Объявляет — FText Title = LOCTEXT("CurrentRevision", "Current Revision");
538 Если (!RevisionInfo.Revision.IsEmpty())
541   Объявляет — const FText DateText = FText::AsDate(RevisionInfo.Date, EDateTimeStyle::Short);
542   Объявляет — const FText RevisionText = FText::FromString(RevisionInfo.Revision);
543   Объявляет — const FText ChangelistText = FText::AsNumber(RevisionInfo.Changelist, &FNumberFormattingOptions::DefaultNoGrouping());
545   Если (bShowAssetName && BehaviorTree)
547     Объявляет — FString AssetName = BehaviorTree->GetName();
548     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
550       Объявляет — FText LocalizedFormat = LOCTEXT("NamedRevisionDiffFmtUsesChangelists", "{0} - Revision {1}, CL {2}, {3}");
551       Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName), RevisionText, ChangelistText, DateText)
553     Иначе
555       Объявляет — FText LocalizedFormat = LOCTEXT("NamedRevisionDiffFmt", "{0} - Revision {1}, {2}");
556       Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName), RevisionText, DateText)
559   Иначе
561     Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
563       Объявляет — FText LocalizedFormat = LOCTEXT("PreviousRevisionDifFmtUsesChangelists", "Revision {0}, CL {1}, {2}");
564       Записывает в Title значение FText::Format(LocalizedFormat, RevisionText, ChangelistText, DateText)
566     Иначе
568       Объявляет — FText LocalizedFormat = LOCTEXT("PreviousRevisionDifFmt", "Revision {0}, {2}");
569       Записывает в Title значение FText::Format(LocalizedFormat, RevisionText, DateText)
573 Иначе
573   Если (bShowAssetName && BehaviorTree)
575     Объявляет — FString AssetName = BehaviorTree->GetName();
576     Объявляет — FText LocalizedFormat = LOCTEXT("NamedCurrentRevisionFmt", "{0} - Current Revision");
577     Записывает в Title значение FText::Format(LocalizedFormat, FText::FromString(AssetName))
580 Возвращает Title
```

<a id="sym-1006182"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetSelectedNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 583 · function

```
FGraphPanelSelectionSet SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetSelectedNodes() const
```

Границы Ctags · строки 583–592

```
585 Объявляет — FGraphPanelSelectionSet CurrentSelection;
586 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin();
587 Если (FocusedGraphEd.IsValid())
589   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
591 Возвращает CurrentSelection
```

<a id="sym-1006183"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CopySelectedNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 594 · function

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CopySelectedNodes()
```

Границы Ctags · строки 594–602

```
597 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
599 Объявляет — FString ExportedText;
600 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
601 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1006184"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CanCopyNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 604 · function

```
bool SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CanCopyNodes() const
```

Границы Ctags · строки 604–617

```
607 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
608 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
610   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
611   Если ((Node != NULL) && Node->CanDuplicateNode())
613     Возвращает true
616 Возвращает false
```

<a id="sym-1006185"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::OnSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 619 · function

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::OnSelectionChanged(const FGraphPanelSelectionSet & NewSelection)
```

Границы Ctags · строки 619–635

```
621 Объявляет — BehaviorTreeEditorUtils::FPropertySelectionInfo SelectionInfo;
622 Объявляет — TArray<UObject*> Selection = BehaviorTreeEditorUtils::GetSelectionForPropertyEditor(NewSelection, SelectionInfo);
624 Если (Selection.Num() == 1)
626   Если (DetailsView.IsValid())
628     Вызывает DetailsView->SetObjects(Selection)
631 Иначе
631   Если (DetailsView.IsValid())
633     Вызывает DetailsView->SetObject(NULL)
```

<a id="sym-1006186"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::IsPropertyEditable

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.cpp, строка 637 · function

```
bool SBehaviorTreeDiff::FBehaviorTreeDiffPanel::IsPropertyEditable()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 637–640

```
639 Возвращает false
```

<a id="sym-1006187"></a>

## SBehaviorTreeDiff::DECLARE_DELEGATE_TwoParams

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 32 · prototype

```
SBehaviorTreeDiff::DECLARE_DELEGATE_TwoParams(FOpenInDefaults,class UBehaviorTree *,class UBehaviorTree *)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOpenInDefaults,class UBehaviorTree *,class UBehaviorTree *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1006188"></a>

## SBehaviorTreeDiff::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 34 · function

```
SBehaviorTreeDiff::SLATE_BEGIN_ARGS(SBehaviorTreeDiff)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1006189"></a>

## SBehaviorTreeDiff::SLATE_ARGUMENT

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 35 · prototype

```
SBehaviorTreeDiff::SLATE_ARGUMENT(class UBehaviorTree *,BehaviorTreeOld)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1006190"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::FBehaviorTreeDiffPanel

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 51 · prototype

```
SBehaviorTreeDiff::FBehaviorTreeDiffPanel::FBehaviorTreeDiffPanel()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006179)

Комментарий исходника

```
Constructor
```

<a id="sym-1006191"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GeneratePanel

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 58 · prototype

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006180)

Комментарий исходника

```
Generate a panel that displays the Graph and reflects the items in the DiffResults
@param Graph        Graph Being Displayed
@param DiffResults  Attribute for obtaining the list of differences
```

<a id="sym-1006192"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetTitle

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 64 · prototype

```
FText SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetTitle() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006181)

Комментарий исходника

```
Returns title for this panel
@return The Title
```

<a id="sym-1006193"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CopySelectedNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 69 · prototype

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006183)

Комментарий исходника

```
Called when user hits keyboard shortcut to copy nodes
```

<a id="sym-1006194"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::OnSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 74 · prototype

```
void SBehaviorTreeDiff::FBehaviorTreeDiffPanel::OnSelectionChanged(const FGraphPanelSelectionSet & Selection)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006185)

Комментарий исходника

```
Called When graph node gains focus
```

<a id="sym-1006195"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::IsPropertyEditable

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 79 · prototype

```
bool SBehaviorTreeDiff::FBehaviorTreeDiffPanel::IsPropertyEditable()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006186)

Комментарий исходника

```
Delegate to say if a node property should be editable
```

<a id="sym-1006196"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetSelectedNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 85 · prototype

```
FGraphPanelSelectionSet SBehaviorTreeDiff::FBehaviorTreeDiffPanel::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006182)

Комментарий исходника

```
Gets whatever nodes are selected in the Graph Editor
@return Gets the selected nodes in the graph
```

<a id="sym-1006197"></a>

## SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CanCopyNodes

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 91 · prototype

```
bool SBehaviorTreeDiff::FBehaviorTreeDiffPanel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006184)

Комментарий исходника

```
Can user copy any of the selected nodes?
@return True if can copy
```

<a id="sym-1006198"></a>

## SBehaviorTreeDiff::OnOpenInDefaults

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 126 · prototype

```
FReply SBehaviorTreeDiff::OnOpenInDefaults()
```

Комментарий исходника

```
User clicks defaults view button to display defaults in remote diff tool
@return If its been handled
```

<a id="sym-1006199"></a>

## SBehaviorTreeDiff::GenerateDiffListWidget

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 132 · prototype

```
TSharedRef<SWidget> SBehaviorTreeDiff::GenerateDiffListWidget()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006167)

Комментарий исходника

```
Generate list of differences
@return The widget containing the Difference list
```

<a id="sym-1006200"></a>

## SBehaviorTreeDiff::BuildDiffSourceArray

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 137 · prototype

```
void SBehaviorTreeDiff::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006169)

Комментарий исходника

```
Build up the Diff Source Array
```

<a id="sym-1006201"></a>

## SBehaviorTreeDiff::NextDiff

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 142 · prototype

```
void SBehaviorTreeDiff::NextDiff()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006170)

Комментарий исходника

```
Go to Next Difference
```

<a id="sym-1006202"></a>

## SBehaviorTreeDiff::PrevDiff

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 147 · prototype

```
void SBehaviorTreeDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006171)

Комментарий исходника

```
Go to Previous Difference
```

<a id="sym-1006203"></a>

## SBehaviorTreeDiff::GetCurrentDiffIndex

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 153 · prototype

```
int32 SBehaviorTreeDiff::GetCurrentDiffIndex()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006172)

Комментарий исходника

```
Get current Index into the diff array
@return The Index
```

<a id="sym-1006204"></a>

## SBehaviorTreeDiff::OnSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 160 · prototype

```
void SBehaviorTreeDiff::OnSelectionChanged(FSharedDiffOnGraph Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006174)

Комментарий исходника

```
Called when difference selection is changed
@param Item The item that was selected
@param SelectionType The way it was selected
```

<a id="sym-1006205"></a>

## SBehaviorTreeDiff::OnGenerateRow

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 168 · prototype

```
TSharedRef<ITableRow> SBehaviorTreeDiff::OnGenerateRow(FSharedDiffOnGraph Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006173)

Комментарий исходника

```
Called when a new row is being generated
@param Item The item being generated
@param OwnerTable The table its going into
@return The Row that was inserted
```

<a id="sym-1006206"></a>

## SBehaviorTreeDiff::GetGraphEditorForGraph

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 175 · prototype

```
SGraphEditor * SBehaviorTreeDiff::GetGraphEditorForGraph(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006178)

Комментарий исходника

```
Get the Slate graph editor of the supplied Graph
@param Graph The graph we want the Editor from
@return The Graph Editor
```

<a id="sym-1006207"></a>

## SBehaviorTreeDiff::DisablePinDiffFocus

Source/Editor/BehaviorTreeEditor/Private/SBehaviorTreeDiff.h, строка 180 · prototype

```
void SBehaviorTreeDiff::DisablePinDiffFocus()
```

Комментарий исходника

```
Removes focus of the pin in the graph viewer
```

<a id="sym-1006208"></a>

## ShouldShowExecutionIndex

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 39 · function

```
bool ShouldShowExecutionIndex()
```

AST · строки 39–46

```
41 Ветка препроцессора — #ifdef ALWAYS_SHOW_BT_EXECUTION_INDEX
42   Возвращает true
43   Ветка препроцессора — #else
44     Возвращает GEditor && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != NULL)
```

<a id="sym-1006209"></a>

## SBehaviorTreePin::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 54 · function

```
SBehaviorTreePin::SLATE_BEGIN_ARGS(SBehaviorTreePin)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1006210"></a>

## SBehaviorTreePin::SLATE_END_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 55 · prototype

```
SBehaviorTreePin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1006211"></a>

## SBehaviorTreePin::GetPinColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 60 · prototype

```
FSlateColor SBehaviorTreePin::GetPinColor() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006213)

Комментарий исходника

```
@return The color that we should use to draw this pin
```

<a id="sym-1006212"></a>

## SBehaviorTreePin::Construct

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 63 · function

```
void SBehaviorTreePin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 63–66

```
65 Вызывает SGraphPinAI::Construct(SGraphPinAI::FArguments(), InPin)
```

<a id="sym-1006213"></a>

## SBehaviorTreePin::GetPinColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 68 · function

```
FSlateColor SBehaviorTreePin::GetPinColor() const
```

AST · строки 68–77

```
70 Возвращает bIsDiffHighlighted ? BehaviorTreeColors::Pin::Diff : IsHovered() ? BehaviorTreeColors::Pin::Hover : (GraphPinObj->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleComposite) ? BehaviorTreeColors::Pin::CompositeOnly : (GraphPinObj->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask) ? BehaviorTreeColors::Pin::TaskOnly : (GraphPinObj->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleNode) ? BehaviorTreeColors::Pin::SingleNode : BehaviorTreeColors::Pin::Default
```

<a id="sym-1006214"></a>

## SBehaviorTreeIndex::DECLARE_DELEGATE_OneParam

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 84 · prototype

```
SBehaviorTreeIndex::DECLARE_DELEGATE_OneParam(FOnHoverStateChanged,bool)
```

Явное объявление · строки 84–84

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHoverStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1006215"></a>

## SBehaviorTreeIndex::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 87 · prototype

```
SBehaviorTreeIndex::DECLARE_DELEGATE_RetVal_OneParam(FSlateColor,FOnGetIndexColor,bool)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FSlateColor,FOnGetIndexColor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1006216"></a>

## SBehaviorTreeIndex::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 89 · function

```
SBehaviorTreeIndex::SLATE_BEGIN_ARGS(SBehaviorTreeIndex)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1006217"></a>

## SBehaviorTreeIndex::SLATE_ATTRIBUTE

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 90 · function

```
SBehaviorTreeIndex::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 90–131

```
97 Записывает в OnHoverStateChangedEvent значение InArgs._OnHoverStateChanged
98 Записывает в OnGetIndexColorEvent значение InArgs._OnGetIndexColor
100 Объявляет — const FSlateBrush* IndexBrush = FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Index"));
102 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Add a dummy box here to make sure the widget doesnt get smaller than the brush SNew(SBox) .WidthOverride(IndexBrush->ImageSize.X) .HeightOverride(IndexBrush->ImageSize.Y) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(IndexBrush) .BorderBackgroundColor(this, &SBehaviorTreeIndex::GetColor) .Padding(FMargin(4.0f, 0.0f, 4.0f, 1.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(InArgs._Text) .Font(FAppStyle::GetFontStyle("BTEditor.Graph.BTNode.IndexText")) ] ] ]
```

<a id="sym-1006218"></a>

## SBehaviorTreeIndex::OnMouseEnter

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 133 · function

```
void SBehaviorTreeIndex::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 133–137

```
135 Вызывает OnHoverStateChangedEvent.ExecuteIfBound(true)
136 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1006219"></a>

## SBehaviorTreeIndex::OnMouseLeave

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 139 · function

```
void SBehaviorTreeIndex::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 139–143

```
141 Вызывает OnHoverStateChangedEvent.ExecuteIfBound(false)
142 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1006220"></a>

## SBehaviorTreeIndex::GetColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 146 · function

```
FSlateColor SBehaviorTreeIndex::GetColor() const
```

AST · строки 146–154

```
148 Если (OnGetIndexColorEvent.IsBound())
150   Возвращает OnGetIndexColorEvent.Execute(IsHovered())
153 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1006221"></a>

## SGraphNode_BehaviorTree::Construct

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 167 · function

```
void SGraphNode_BehaviorTree::Construct(const FArguments & InArgs,UBehaviorTreeGraphNode * InNode)
```

AST · строки 167–174

```
169 Записывает в DebuggerStateDuration значение 0.0f
170 Записывает в DebuggerStateCounter значение INDEX_NONE
171 Записывает в bSuppressDebuggerTriggers значение false
173 Вызывает SGraphNodeAI::Construct(SGraphNodeAI::FArguments(), InNode)
```

<a id="sym-1006222"></a>

## SGraphNode_BehaviorTree::AddDecorator

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 176 · function

```
void SGraphNode_BehaviorTree::AddDecorator(TSharedPtr<SGraphNode> DecoratorWidget)
```

AST · строки 176–185

```
178 Операция — DecoratorsBox->AddSlot().AutoHeight() [ DecoratorWidget.ToSharedRef() ]
183 Вызывает DecoratorWidgets.Add(DecoratorWidget)
184 Вызывает AddSubNode(DecoratorWidget)
```

<a id="sym-1006223"></a>

## SGraphNode_BehaviorTree::AddService

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 187 · function

```
void SGraphNode_BehaviorTree::AddService(TSharedPtr<SGraphNode> ServiceWidget)
```

AST · строки 187–195

```
189 Операция — ServicesBox->AddSlot().AutoHeight() [ ServiceWidget.ToSharedRef() ]
193 Вызывает ServicesWidgets.Add(ServiceWidget)
194 Вызывает AddSubNode(ServiceWidget)
```

<a id="sym-1006224"></a>

## SGraphNode_BehaviorTree::GetBorderBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 197 · function

```
FSlateColor SGraphNode_BehaviorTree::GetBorderBackgroundColor() const
```

AST · строки 197–239

```
199 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
200 Объявляет — UBehaviorTreeGraphNode* BTParentNode = BTGraphNode ? Cast<UBehaviorTreeGraphNode>(BTGraphNode->ParentNode) : nullptr;
201 Объявляет — const bool bIsInDebuggerActiveState = BTGraphNode && BTGraphNode->bDebuggerMarkCurrentlyActive;
202 Объявляет — const bool bIsInDebuggerPrevState = BTGraphNode && BTGraphNode->bDebuggerMarkPreviouslyActive;
203 Объявляет — const bool bSelectedSubNode = BTParentNode && GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode);
205 Объявляет — UBTNode* NodeInstance = BTGraphNode ? Cast<UBTNode>(BTGraphNode->NodeInstance) : NULL;
206 Объявляет — const bool bIsConnectedTreeRoot = BTGraphNode && BTGraphNode->IsA<UBehaviorTreeGraphNode_Root>() && BTGraphNode->Pins.IsValidIndex(0) && BTGraphNode->Pins[0]->LinkedTo.Num() > 0;
207 Объявляет — const bool bIsDisconnected = NodeInstance && NodeInstance->GetExecutionIndex() == MAX_uint16;
208 Объявляет — const bool bIsService = BTGraphNode && BTGraphNode->IsA(UBehaviorTreeGraphNode_Service::StaticClass());
209 Объявляет — const bool bIsRootDecorator = BTGraphNode && BTGraphNode->bRootLevel;
210 Объявляет — const bool bIsInjected = BTGraphNode && BTGraphNode->bInjectedNode;
211 Объявляет — const bool bIsBrokenWithParent = bIsService ? BTParentNode && BTParentNode->Services.Find(BTGraphNode) == INDEX_NONE ? true : false : BTParentNode && BTParentNode->Decorators.Find(BTGraphNode) == INDEX_NONE ? true : (BTGraphNode && BTGraphNode->NodeInstance != NULL && (Cast<UBTNode>(BTGraphNode->NodeInstance->GetOuter()) == NULL && Cast<UBehaviorTree>(BTGraphNode->NodeInstance->GetOuter()) == NULL)) ? true : false;
216 Если (FBehaviorTreeDebugger::IsPIENotSimulating() && BTGraphNode)
218   Если (BTGraphNode->bHighlightInAbortRange0)
220     Возвращает BehaviorTreeColors::NodeBorder::HighlightAbortRange0
222   Иначе
222     Если (BTGraphNode->bHighlightInAbortRange1)
224       Возвращает BehaviorTreeColors::NodeBorder::HighlightAbortRange1
226     Иначе
226       Если (BTGraphNode->bHighlightInSearchTree)
228         Возвращает BehaviorTreeColors::NodeBorder::QuickFind
232 Возвращает bSelectedSubNode ? BehaviorTreeColors::NodeBorder::Selected : !bIsRootDecorator && !bIsInjected && bIsBrokenWithParent ? BehaviorTreeColors::NodeBorder::BrokenWithParent : !bIsRootDecorator && !bIsInjected && bIsDisconnected ? BehaviorTreeColors::NodeBorder::Disconnected : bIsInDebuggerActiveState ? BehaviorTreeColors::NodeBorder::ActiveDebugging : bIsInDebuggerPrevState ? BehaviorTreeColors::NodeBorder::InactiveDebugging : bIsConnectedTreeRoot ? BehaviorTreeColors::NodeBorder::Root : BehaviorTreeColors::NodeBorder::Inactive
```

<a id="sym-1006225"></a>

## SGraphNode_BehaviorTree::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 241 · function

```
FSlateColor SGraphNode_BehaviorTree::GetBackgroundColor() const
```

AST · строки 241–259

```
243 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
244 Объявляет — const bool bIsActiveForDebugger = BTGraphNode ? !bSuppressDebuggerColor && (BTGraphNode->bDebuggerMarkCurrentlyActive || BTGraphNode->bDebuggerMarkPreviouslyActive) : false;
248 Объявляет — FLinearColor NodeColor = BehaviorTreeColors::NodeBody::Default;
249 Если (BTGraphNode && BTGraphNode->HasErrors())
251   Записывает в NodeColor значение BehaviorTreeColors::NodeBody::Error
253 Иначе
253   Если (BTGraphNode)
255     Записывает в NodeColor значение BTGraphNode->GetBackgroundColor(bIsActiveForDebugger)
258 Возвращает (FlashAlpha > 0.0f) ? FMath::Lerp(NodeColor, FlashColor, FlashAlpha) : NodeColor
```

<a id="sym-1006226"></a>

## SGraphNode_BehaviorTree::UpdateGraphNode

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 261 · function

```
void SGraphNode_BehaviorTree::UpdateGraphNode()
```

AST · строки 261–582

```
263 Записывает в bDragMarkerVisible значение false
264 Вызывает InputPins.Empty()
265 Вызывает OutputPins.Empty()
267 Если (DecoratorsBox.IsValid())
269   Вызывает DecoratorsBox->ClearChildren()
271 Иначе
273   Вызывает SAssignNew(DecoratorsBox,SVerticalBox)
276 Если (ServicesBox.IsValid())
278   Вызывает ServicesBox->ClearChildren()
280 Иначе
282   Вызывает SAssignNew(ServicesBox,SVerticalBox)
286 Вызывает RightNodeBox.Reset()
287 Вызывает LeftNodeBox.Reset()
288 Вызывает DecoratorWidgets.Reset()
289 Вызывает ServicesWidgets.Reset()
290 Вызывает SubNodes.Reset()
291 Вызывает OutputPinBox.Reset()
293 Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
295 Если (BTNode)
297   Цикл — for (int32 i = 0; i < BTNode->Decorators.Num(); i++)
299     Если (BTNode->Decorators[i])
301       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(BTNode->Decorators[i]);
302       Если (OwnerGraphPanelPtr.IsValid())
304         Вызывает NewNode->SetOwner(OwnerGraphPanelPtr.Pin().ToSharedRef())
305         Вызывает OwnerGraphPanelPtr.Pin()->AttachGraphEvents(NewNode)
307       Вызывает AddDecorator(NewNode)
308       Вызывает NewNode->UpdateGraphNode()
312   Цикл — for (int32 i = 0; i < BTNode->Services.Num(); i++)
314     Если (BTNode->Services[i])
316       Объявляет — TSharedPtr<SGraphNode> NewNode = FNodeFactory::CreateNodeWidget(BTNode->Services[i]);
317       Если (OwnerGraphPanelPtr.IsValid())
319         Вызывает NewNode->SetOwner(OwnerGraphPanelPtr.Pin().ToSharedRef())
320         Вызывает OwnerGraphPanelPtr.Pin()->AttachGraphEvents(NewNode)
322       Вызывает AddService(NewNode)
323       Вызывает NewNode->UpdateGraphNode()
328 Объявляет — TSharedPtr<SErrorText> ErrorText;
329 Объявляет — TSharedPtr<STextBlock> DescriptionText;
330 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
332 Объявляет — TWeakPtr<SNodeTitle> WeakNodeTitle = NodeTitle;
333 Объявляет — auto GetNodeTitlePlaceholderWidth = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f; return FMath::Max(75.0f, DesiredWidth); };
339 Объявляет — auto GetNodeTitlePlaceholderHeight = [WeakNodeTitle]() -> FOptionalSize { TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin(); const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f; return FMath::Max(22.0f, DesiredHeight); };
346 Объявляет — const FMargin NodePadding = (Cast<UBehaviorTreeGraphNode_Decorator>(GraphNode) || Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GraphNode) || Cast<UBehaviorTreeGraphNode_Service>(GraphNode)) ? FMargin(2.0f) : FMargin(8.0f);
350 Записывает в IndexOverlay значение SNew(SBehaviorTreeIndex) .ToolTipText(this, &SGraphNode_BehaviorTree::GetIndexTooltipText) .Visibility(this, &SGraphNode_BehaviorTree::GetIndexVisibility) .Text(this, &SGraphNode_BehaviorTree::GetIndexText) .OnHoverStateChanged(this, &SGraphNode_BehaviorTree::OnIndexHoverStateChanged) .OnGetIndexColor(this, &SGraphNode_BehaviorTree::GetIndexColor)
357 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.StateNode.Body" ) ) .Padding(0.0f) .BorderBackgroundColor( this, &SGraphNode_BehaviorTree::GetBorderBackgroundColor ) .OnMouseButtonDown(this, &SGraphNode_BehaviorTree::OnMouseDown) [ SNew(SOverlay) // Pins and node details +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // INPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Top) [ SAssignNew(LeftNodeBox, SVerticalBox) ] ] // STATE NAME AREA +SVerticalBox::Slot() .Padding(FMargin(NodePadding.Left, 0.0f, NodePadding.Right, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ DecoratorsBox.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(NodeBody, SBorder) .BorderImage( FAppStyle::GetBrush("BTEditor.Graph.BTNode.Body") ) .BorderBackgroundColor( this, &SGraphNode_BehaviorTree::GetBackgroundColor ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText ) .BackgroundColor( this, &SGraphNode_BehaviorTree::GetErrorColor ) .ToolTipText( this, &SGraphNode_BehaviorTree::GetErrorMsgToolTip ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SGraphNode_BehaviorTree::UseLowDetailNodeTitles) .LowDetail() [ SNew(SBox) .WidthOverride_Lambda(GetNodeTitlePlaceholderWidth) .HeightOverride_Lambda(GetNodeTitlePlaceholderHeight) ] .HighDetail() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SGraphNode_BehaviorTree::GetNameIcon) ] +SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.StateNode.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SGraphNode_BehaviorTree::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNode_BehaviorTree::OnNameTextCommited) .IsReadOnly( this, &SGraphNode_BehaviorTree::IsNameReadOnly ) .IsSelected(this, &SGraphNode_BehaviorTree::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ // DESCRIPTION MESSAGE SAssignNew(DescriptionText, STextBlock ) .Visibility(this, &SGraphNode_BehaviorTree::GetDescriptionVisibility) .Text(this, &SGraphNode_BehaviorTree::GetDescription) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Visibility(this, &SGraphNode_BehaviorTree::GetRuntimeDescriptionVisibility) .Text(this, &SGraphNode_BehaviorTree::GetRuntimeDescription) .TextStyle(FAppStyle::Get(), "SmallText") ] ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("BTEditor.Graph.BTNode.Body") ) .BorderBackgroundColor(BehaviorTreeColors::Debugger::SearchFailed) .Padding(FMargin(4.0f, 0.0f)) .Visibility(this, &SGraphNode_BehaviorTree::GetDebuggerSearchFailedMarkerVisibility) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(10.0f,0,0,0)) [ ServicesBox.ToSharedRef() ] ] // OUTPUT PIN AREA +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(NodePadding.Bottom) [ SAssignNew(RightNodeBox, SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(20.0f,0.0f) .FillHeight(1.0f) [ SAssignNew(OutputPinBox, SHorizontalBox) ] ] ] ] // Drag marker overlay +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderBackgroundColor(BehaviorTreeColors::Action::DragMarker) .ColorAndOpacity(BehaviorTreeColors::Action::DragMarker) .BorderImage(FAppStyle::GetBrush("BTEditor.Graph.BTNode.Body")) .Visibility(this, &SGraphNode_BehaviorTree::GetDragOverMarkerVisibility) [ SNew(SBox) .HeightOverride(4.f) ] ] // Blueprint indicator overlay +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Blueprint"))) .Visibility(this, &SGraphNode_BehaviorTree::GetBlueprintIconVisibility) ] ] ]
556 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
557 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
559 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
570 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
579 Записывает в ErrorReporting значение ErrorText
580 Вызывает ErrorReporting->SetError(ErrorMsg)
581 Вызывает CreatePinWidgets()
```

<a id="sym-1006227"></a>

## SGraphNode_BehaviorTree::UpdateGraphNode::__anon924086960102

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 334 · function

```
FOptionalSize SGraphNode_BehaviorTree::UpdateGraphNode::__anon924086960102()
```

Лямбда AST · строки 334–338

```
333 Захват лямбды — [WeakNodeTitle]
335 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
336 Объявляет — const float DesiredWidth = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().X : 0.0f;
337 Возвращает FMath::Max(75.0f, DesiredWidth)
```

<a id="sym-1006228"></a>

## SGraphNode_BehaviorTree::UpdateGraphNode::__anon924086960202

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 340 · function

```
FOptionalSize SGraphNode_BehaviorTree::UpdateGraphNode::__anon924086960202()
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [WeakNodeTitle]
341 Объявляет — TSharedPtr<SNodeTitle> NodeTitlePin = WeakNodeTitle.Pin();
342 Объявляет — const float DesiredHeight = (NodeTitlePin.IsValid()) ? NodeTitlePin->GetTitleSize().Y : 0.0f;
343 Возвращает FMath::Max(22.0f, DesiredHeight)
```

<a id="sym-1006229"></a>

## SGraphNode_BehaviorTree::GetDebuggerSearchFailedMarkerVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 584 · function

```
EVisibility SGraphNode_BehaviorTree::GetDebuggerSearchFailedMarkerVisibility() const
```

AST · строки 584–588

```
586 Объявляет — UBehaviorTreeGraphNode_Decorator* MyNode = Cast<UBehaviorTreeGraphNode_Decorator>(GraphNode);
587 Возвращает MyNode && MyNode->bDebuggerMarkSearchFailed ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1006230"></a>

## SGraphNode_BehaviorTree::PreChange

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 590 · function

```
void SGraphNode_BehaviorTree::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 590–593

```
591 Пустое тело функции.
```

<a id="sym-1006231"></a>

## SGraphNode_BehaviorTree::PostChange

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 595 · function

```
void SGraphNode_BehaviorTree::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 595–609

```
597 Если (const UBehaviorTreeGraphNode_Decorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(GraphNode))
599   Если (UBTDecorator_Blackboard* Decorator = Cast<UBTDecorator_Blackboard>(DecoratorNode->NodeInstance))
601     Вызывает Decorator->BuildDescription()
605 Если (UBehaviorTreeGraphNode_CompositeDecorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GraphNode))
607   Вызывает DecoratorNode->BuildDescription()
```

<a id="sym-1006232"></a>

## SGraphNode_BehaviorTree::Tick

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 611 · function

```
void SGraphNode_BehaviorTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 611–697

```
613 Вызывает SGraphNode::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
614 Записывает в CachedPosition значение AllottedGeometry.AbsolutePosition / AllottedGeometry.Scale
616 Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
617 Если (MyNode && MyNode->DebuggerUpdateCounter != DebuggerStateCounter)
619   Записывает в DebuggerStateCounter значение MyNode->DebuggerUpdateCounter
620   Записывает в DebuggerStateDuration значение 0.0f
621   Записывает в bSuppressDebuggerColor значение false
622   Записывает в bSuppressDebuggerTriggers значение false
625 Обновляет DebuggerStateDuration операцией += с InDeltaTime
627 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
628 Объявляет — float NewFlashAlpha = 0.0f;
629 Вызывает TriggerOffsets.Reset()
631 Если (BTGraphNode && FBehaviorTreeDebugger::IsPlaySessionPaused())
633   Объявляет — const float SearchPathDelay = 0.5f;
634   Объявляет — const float SearchPathBlink = 1.0f;
635   Объявляет — const float SearchPathBlinkFreq = 10.0f;
636   Объявляет — const float SearchPathKeepTime = 2.0f;
637   Объявляет — const float ActiveFlashDuration = 0.2f;
639   Объявляет — const bool bHasResult = BTGraphNode->bDebuggerMarkSearchSucceeded || BTGraphNode->bDebuggerMarkSearchFailed;
640   Объявляет — const bool bHasTriggers = !bSuppressDebuggerTriggers && (BTGraphNode->bDebuggerMarkSearchTrigger || BTGraphNode->bDebuggerMarkSearchFailedTrigger);
641   Если (bHasResult || bHasTriggers)
643     Объявляет — const float FlashStartTime = BTGraphNode->DebuggerSearchPathIndex * SearchPathDelay;
644     Объявляет — const float FlashStopTime = (BTGraphNode->DebuggerSearchPathSize * SearchPathDelay) + SearchPathKeepTime;
646     Объявляет — UBehaviorTreeGraphNode_Decorator* BTGraph_Decorator = Cast<UBehaviorTreeGraphNode_Decorator>(GraphNode);
647     Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* BTGraph_CompDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GraphNode);
649     Записывает в bSuppressDebuggerColor значение (DebuggerStateDuration < FlashStopTime)
650     Если (bSuppressDebuggerColor)
652       Если (bHasResult && (BTGraph_Decorator || BTGraph_CompDecorator))
654         Записывает в NewFlashAlpha значение (DebuggerStateDuration > FlashStartTime + SearchPathBlink) ? 1.0f : (FMath::TruncToInt(DebuggerStateDuration * SearchPathBlinkFreq) % 2) ? 1.0f : 0.0f
660     Записывает в FlashColor значение BTGraphNode->bDebuggerMarkSearchSucceeded ? BehaviorTreeColors::Debugger::SearchSucceeded : BehaviorTreeColors::Debugger::SearchFailed
664   Иначе
664     Если (BTGraphNode->bDebuggerMarkFlashActive)
666       Записывает в NewFlashAlpha значение (DebuggerStateDuration < ActiveFlashDuration) ? FMath::Square(1.0f - (DebuggerStateDuration / ActiveFlashDuration)) : 0.0f
670       Записывает в FlashColor значение BehaviorTreeColors::Debugger::TaskFlash
673   Если (bHasTriggers)
676     Цикл — for (int32 i = 0; i < DecoratorWidgets.Num(); i++)
678       Если (DecoratorWidgets[i].IsValid())
680         Объявляет — SGraphNode_BehaviorTree* TestSNode = (SGraphNode_BehaviorTree*)DecoratorWidgets[i].Get();
681         Объявляет — UBehaviorTreeGraphNode* ChildNode = Cast<UBehaviorTreeGraphNode>(TestSNode->GraphNode);
682         Если (ChildNode && (ChildNode->bDebuggerMarkSearchFailedTrigger || ChildNode->bDebuggerMarkSearchTrigger))
684           Вызывает TriggerOffsets.Add(FNodeBounds(TestSNode->GetCachedPosition() - CachedPosition, TestSNode->GetDesiredSize()))
690     Если (DecoratorWidgets.Num() == 0)
692       Вызывает TriggerOffsets.Add(FNodeBounds(FVector2f(0.f,0.f),GetDesiredSize()))
696 Записывает в FlashAlpha значение NewFlashAlpha
```

<a id="sym-1006233"></a>

## SGraphNode_BehaviorTree::OnMouseButtonDoubleClick

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 699 · function

```
FReply SGraphNode_BehaviorTree::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат SGraphNode::OnMouseButtonDoubleClick с аргументами InMyGeometry, InMouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает SGraphNode::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent )
```

<a id="sym-1006234"></a>

## SGraphNode_BehaviorTree::GetPinTooltip

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 704 · function

```
FText SGraphNode_BehaviorTree::GetPinTooltip(UEdGraphPin * GraphPinObj) const
```

AST · строки 704–721

```
706 Объявляет — FText HoverText = FText::GetEmpty();
708 Вызывает check(GraphPinObj != nullptr)
709 Объявляет — UEdGraphNode* OwningGraphNode = GraphPinObj->GetOwningNode();
710 Если (OwningGraphNode != nullptr)
712   Объявляет — FString HoverStr;
713   Вызывает OwningGraphNode->GetPinHoverText(*GraphPinObj, /*out*/HoverStr)
714   Если (!HoverStr.IsEmpty())
716     Записывает в HoverText значение FText::FromString(HoverStr)
720 Возвращает HoverText
```

<a id="sym-1006235"></a>

## SGraphNode_BehaviorTree::GetRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 723 · function

```
FText SGraphNode_BehaviorTree::GetRuntimeDescription() const
```

AST · строки 723–727

```
725 Объявляет — const UBehaviorTreeGraphNode* MyNode = CastChecked<UBehaviorTreeGraphNode>(GraphNode);
726 Возвращает MyNode ? FText::FromString(MyNode->DebuggerRuntimeDescription) : FText::GetEmpty()
```

<a id="sym-1006236"></a>

## SGraphNode_BehaviorTree::GetRuntimeDescriptionVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 729 · function

```
EVisibility SGraphNode_BehaviorTree::GetRuntimeDescriptionVisibility() const
```

AST · строки 729–736

```
731 Объявляет — const UBehaviorTreeGraphNode* MyNode = CastChecked<UBehaviorTreeGraphNode>(GraphNode);
733 Возвращает GetDescriptionVisibility().IsVisible() && !MyNode->DebuggerRuntimeDescription.IsEmpty() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1006237"></a>

## SGraphNode_BehaviorTree::CreatePinWidgets

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 738 · function

```
void SGraphNode_BehaviorTree::CreatePinWidgets()
```

AST · строки 738–753

```
740 Объявляет — UBehaviorTreeGraphNode* StateNode = CastChecked<UBehaviorTreeGraphNode>(GraphNode);
742 Цикл — for (int32 PinIdx = 0; PinIdx < StateNode->Pins.Num(); PinIdx++)
744   Объявляет — UEdGraphPin* MyPin = StateNode->Pins[PinIdx];
745   Если (!MyPin->bHidden)
747     Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SBehaviorTreePin, MyPin) .ToolTipText( this, &SGraphNode_BehaviorTree::GetPinTooltip, MyPin);
750     Вызывает AddPin(NewPin.ToSharedRef())
```

<a id="sym-1006238"></a>

## SGraphNode_BehaviorTree::AddPin

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 755 · function

```
void SGraphNode_BehaviorTree::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 755–804

```
757 Вызывает PinToAdd->SetOwner( SharedThis(this) )
759 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
760 Объявляет — const bool bAdvancedParameter = PinObj && PinObj->bAdvancedView;
761 Если (bAdvancedParameter)
763   Вызывает PinToAdd->SetVisibility( TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced) )
766 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
768   Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(20.0f,0.0f) [ PinToAdd ]
776   Вызывает InputPins.Add(PinToAdd)
778 Иначе
780   Объявляет — const bool bIsSingleTaskPin = PinObj && (PinObj->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask);
781   Если (bIsSingleTaskPin)
783     Операция — OutputPinBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(0.4f) .Padding(0,0,20.0f,0) [ PinToAdd ]
792   Иначе
794     Операция — OutputPinBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.0f) [ PinToAdd ]
802   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1006239"></a>

## SGraphNode_BehaviorTree::GetComplexTooltip

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 806 · function

```
TSharedPtr<SToolTip> SGraphNode_BehaviorTree::GetComplexTooltip()
```

AST · строки 806–867

```
808 Объявляет — const UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
809 Объявляет — const bool bHasErrors = BTGraphNode && BTGraphNode->HasErrors();
811 Если (!bHasErrors)
813   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GraphNode);
814   Если (DecoratorNode && DecoratorNode->GetBoundGraph())
816     Возвращает SNew(SToolTip) [ SNew(SOverlay) +SOverlay::Slot() [ // Create the tooltip graph preview, make sure to disable state overlays to // prevent the PIE / read-only borders from obscuring the graph SNew(SGraphPreviewer, DecoratorNode->GetBoundGraph()) .CornerOverlayText(LOCTEXT("CompositeDecoratorOverlayText", "Composite Decorator")) .ShowGraphStateOverlay(false) ] +SOverlay::Slot() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("CompositeDecoratorTooltip", "Double-click to Open")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
837   Объявляет — UBehaviorTreeGraphNode_Task* TaskNode = Cast<UBehaviorTreeGraphNode_Task>(GraphNode);
838   Если (TaskNode && TaskNode->NodeInstance)
840     Объявляет — UBTTask_RunBehavior* RunBehavior = Cast<UBTTask_RunBehavior>(TaskNode->NodeInstance);
841     Если (RunBehavior && RunBehavior->GetSubtreeAsset() && RunBehavior->GetSubtreeAsset()->BTGraph)
843       Возвращает SNew(SToolTip) [ SNew(SOverlay) +SOverlay::Slot() [ // Create the tooltip graph preview, make sure to disable state overlays to // prevent the PIE / read-only borders from obscuring the graph SNew(SGraphPreviewer, RunBehavior->GetSubtreeAsset()->BTGraph) .CornerOverlayText(LOCTEXT("RunBehaviorOverlayText", "Run Behavior")) .ShowGraphStateOverlay(false) ] +SOverlay::Slot() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("RunBehaviorTooltip", "Double-click to Open")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
866 Возвращает IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SGraphNode::GetNodeTooltip), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName())
```

<a id="sym-1006240"></a>

## SGraphNode_BehaviorTree::GetNameIcon

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 869 · function

```
const FSlateBrush * SGraphNode_BehaviorTree::GetNameIcon() const
```

AST · строки 869–878

```
871 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
872 Если (BTGraphNode != nullptr)
874   Возвращает BTGraphNode->GetNameIconStyleSet().GetBrush(BTGraphNode->GetNameIcon())
877 Возвращает FAppStyle::GetBrush(TEXT("BTEditor.Graph.BTNode.Icon"))
```

<a id="sym-1006241"></a>

## GetParentNode

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 880 · function

```
UBehaviorTreeGraphNode * GetParentNode(UEdGraphNode * GraphNode)
```

AST · строки 880–903

```
882 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
883 Если (BTGraphNode->ParentNode != nullptr)
885   Записывает в BTGraphNode значение Cast<UBehaviorTreeGraphNode>(BTGraphNode->ParentNode)
888 Объявляет — UEdGraphPin* MyInputPin = BTGraphNode->GetInputPin();
889 Объявляет — UEdGraphPin* MyParentOutputPin = nullptr;
890 Если (MyInputPin != nullptr && MyInputPin->LinkedTo.Num() > 0)
892   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
893   Если (MyParentOutputPin != nullptr)
895     Если (MyParentOutputPin->GetOwningNode() != nullptr)
897       Возвращает CastChecked<UBehaviorTreeGraphNode>(MyParentOutputPin->GetOwningNode())
902 Возвращает nullptr
```

<a id="sym-1006242"></a>

## SGraphNode_BehaviorTree::OnIndexHoverStateChanged

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 905 · function

```
void SGraphNode_BehaviorTree::OnIndexHoverStateChanged(bool bHovered)
```

AST · строки 905–912

```
907 Объявляет — UBehaviorTreeGraphNode* ParentNode = GetParentNode(GraphNode);
908 Если (ParentNode != nullptr)
910   Записывает в ParentNode->bHighlightChildNodeIndices значение bHovered
```

<a id="sym-1006243"></a>

## SGraphNode_BehaviorTree::GetIndexColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 914 · function

```
FSlateColor SGraphNode_BehaviorTree::GetIndexColor(bool bHovered) const
```

AST · строки 914–923

```
916 Объявляет — UBehaviorTreeGraphNode* ParentNode = GetParentNode(GraphNode);
917 Объявляет — const bool bHighlightHover = bHovered || (ParentNode && ParentNode->bHighlightChildNodeIndices);
919 Объявляет — static const FName HoveredColor("BTEditor.Graph.BTNode.Index.HoveredColor");
920 Объявляет — static const FName DefaultColor("BTEditor.Graph.BTNode.Index.Color");
922 Возвращает bHighlightHover ? FAppStyle::Get().GetSlateColor(HoveredColor) : FAppStyle::Get().GetSlateColor(DefaultColor)
```

<a id="sym-1006244"></a>

## SGraphNode_BehaviorTree::GetIndexVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 925 · function

```
EVisibility SGraphNode_BehaviorTree::GetIndexVisibility() const
```

AST · строки 925–947

```
928 Если (GraphNode->IsA(UBehaviorTreeGraphNode_Root::StaticClass()))
930   Возвращает EVisibility::Collapsed
933 Объявляет — UBehaviorTreeGraphNode* StateNode = CastChecked<UBehaviorTreeGraphNode>(GraphNode);
934 Объявляет — UEdGraphPin* MyInputPin = StateNode->GetInputPin();
935 Объявляет — UEdGraphPin* MyParentOutputPin = NULL;
936 Если (MyInputPin != NULL && MyInputPin->LinkedTo.Num() > 0)
938   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
942 Объявляет — const bool bCanShowIndex = ShouldShowExecutionIndex() || (MyParentOutputPin && MyParentOutputPin->LinkedTo.Num() > 1);
945 Объявляет — TSharedPtr<SGraphPanel> MyOwnerPanel = GetOwnerPanel();
946 Возвращает (bCanShowIndex && (!MyOwnerPanel.IsValid() || MyOwnerPanel->GetCurrentLOD() > EGraphRenderingLOD::LowDetail)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1006245"></a>

## SGraphNode_BehaviorTree::GetIndexText

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 949 · function

```
FText SGraphNode_BehaviorTree::GetIndexText() const
```

AST · строки 949–990

```
951 Объявляет — UBehaviorTreeGraphNode* StateNode = CastChecked<UBehaviorTreeGraphNode>(GraphNode);
952 Объявляет — UEdGraphPin* MyInputPin = StateNode->GetInputPin();
953 Объявляет — UEdGraphPin* MyParentOutputPin = NULL;
954 Если (MyInputPin != NULL && MyInputPin->LinkedTo.Num() > 0)
956   Записывает в MyParentOutputPin значение MyInputPin->LinkedTo[0]
959 Объявляет — int32 Index = 0;
961 Если (ShouldShowExecutionIndex())
964   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GraphNode);
965   Если (CompDecorator && CompDecorator->FirstExecutionIndex != CompDecorator->LastExecutionIndex)
967     Возвращает FText::Format(LOCTEXT("CompositeDecoratorFormat", "{0}..{1}"), FText::AsNumber(CompDecorator->FirstExecutionIndex), FText::AsNumber(CompDecorator->LastExecutionIndex))
971   Объявляет — UBTNode* BTNode = Cast<UBTNode>(StateNode->NodeInstance);
972   Записывает в Index значение (BTNode && BTNode->GetExecutionIndex() < 0xffff) ? BTNode->GetExecutionIndex() : -1
974 Иначе
977   Если (MyParentOutputPin != NULL)
979     Цикл — for (Index = 0; Index < MyParentOutputPin->LinkedTo.Num(); ++Index)
981       Если (MyParentOutputPin->LinkedTo[Index] == MyInputPin)
983         Выходит из ближайшего цикла или switch — break;
989 Возвращает FText::AsNumber(Index)
```

<a id="sym-1006246"></a>

## SGraphNode_BehaviorTree::GetIndexTooltipText

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 992 · function

```
FText SGraphNode_BehaviorTree::GetIndexTooltipText() const
```

AST · строки 992–1002

```
994 Если (ShouldShowExecutionIndex())
996   Возвращает LOCTEXT("ExecutionIndexTooltip", "Execution index: this shows the order in which nodes are executed.")
998 Иначе
1000   Возвращает LOCTEXT("ChildIndexTooltip", "Child index: this shows the order in which child nodes are executed.")
```

<a id="sym-1006247"></a>

## SGraphNode_BehaviorTree::GetBlueprintIconVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 1004 · function

```
EVisibility SGraphNode_BehaviorTree::GetBlueprintIconVisibility() const
```

AST · строки 1004–1012

```
1006 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
1007 Объявляет — const bool bCanShowIcon = (BTGraphNode != nullptr && BTGraphNode->UsesBlueprint());
1010 Объявляет — TSharedPtr<SGraphPanel> MyOwnerPanel = GetOwnerPanel();
1011 Возвращает (bCanShowIcon && (!MyOwnerPanel.IsValid() || MyOwnerPanel->GetCurrentLOD() > EGraphRenderingLOD::LowDetail)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1006248"></a>

## SGraphNode_BehaviorTree::GetOverlayBrushes

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 1014 · function

```
void SGraphNode_BehaviorTree::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 1014–1077

```
1016 Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
1017 Если (BTNode == NULL)
1019   Завершает вызов без значения
1022 Если (BTNode->bHasBreakpoint)
1024   Объявляет — FOverlayBrushInfo BreakpointOverlayInfo;
1025   Записывает в BreakpointOverlayInfo.Brush значение BTNode->bIsBreakpointEnabled ? FAppStyle::GetBrush(TEXT("BTEditor.DebuggerOverlay.Breakpoint.Enabled")) : FAppStyle::GetBrush(TEXT("BTEditor.DebuggerOverlay.Breakpoint.Disabled"))
1029   Если (BreakpointOverlayInfo.Brush)
1031     Обновляет BreakpointOverlayInfo.OverlayOffset операцией -= с BreakpointOverlayInfo.Brush->ImageSize / 2.f
1034   Вызывает Brushes.Add(BreakpointOverlayInfo)
1037 Если (FBehaviorTreeDebugger::IsPlaySessionPaused())
1039   Если (BTNode->bDebuggerMarkBreakpointTrigger || (BTNode->bDebuggerMarkCurrentlyActive && BTNode->IsA(UBehaviorTreeGraphNode_Task::StaticClass())))
1041     Объявляет — FOverlayBrushInfo IPOverlayInfo;
1043     Записывает в IPOverlayInfo.Brush значение BTNode->bDebuggerMarkBreakpointTrigger ? FAppStyle::GetBrush(TEXT("BTEditor.DebuggerOverlay.BreakOnBreakpointPointer")) : FAppStyle::GetBrush(TEXT("BTEditor.DebuggerOverlay.ActiveNodePointer"))
1045     Если (IPOverlayInfo.Brush)
1047       Объявляет — float Overlap = 10.f;
1048       Записывает в IPOverlayInfo.OverlayOffset.X значение (WidgetSize.X/2.f) - (IPOverlayInfo.Brush->ImageSize.X/2.f)
1049       Записывает в IPOverlayInfo.OverlayOffset.Y значение (Overlap - IPOverlayInfo.Brush->ImageSize.Y)
1052     Записывает в IPOverlayInfo.AnimationEnvelope значение FVector2f(0.f, 10.f)
1053     Вызывает Brushes.Add(IPOverlayInfo)
1056   Если (TriggerOffsets.Num())
1058     Объявляет — FOverlayBrushInfo IPOverlayInfo;
1060     Записывает в IPOverlayInfo.Brush значение FAppStyle::GetBrush(BTNode->bDebuggerMarkSearchTrigger ? TEXT("BTEditor.DebuggerOverlay.SearchTriggerPointer") : TEXT("BTEditor.DebuggerOverlay.FailedTriggerPointer") )
1064     Если (IPOverlayInfo.Brush)
1066       Цикл — for (int32 i = 0; i < TriggerOffsets.Num(); i++)
1068         Записывает в IPOverlayInfo.OverlayOffset.X значение -IPOverlayInfo.Brush->ImageSize.X
1069         Записывает в IPOverlayInfo.OverlayOffset.Y значение TriggerOffsets[i].Position.Y + TriggerOffsets[i].Size.Y / 2.f - IPOverlayInfo.Brush->ImageSize.Y / 2.f
1071         Записывает в IPOverlayInfo.AnimationEnvelope значение FVector2f(10.f, 0.f)
1072         Вызывает Brushes.Add(IPOverlayInfo)
```

<a id="sym-1006249"></a>

## SGraphNode_BehaviorTree::GetOverlayWidgets

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 1079 · function

```
TArray<FOverlayWidgetInfo> SGraphNode_BehaviorTree::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 1079–1119

```
1081 Объявляет — TArray<FOverlayWidgetInfo> Widgets;
1083 Вызывает check(NodeBody.IsValid())
1084 Вызывает check(IndexOverlay.IsValid())
1086 Объявляет — FVector2f Origin(0.0f, 0.0f);
1089 Перебор — for(const auto& DecoratorWidget : DecoratorWidgets)
1091   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = DecoratorWidget->GetOverlayWidgets(bSelected, WidgetSize);
1092   Перебор — for(auto& OverlayWidget : OverlayWidgets)
1094     Обновляет OverlayWidget.OverlayOffset.Y операцией += с Origin.Y
1096   Вызывает Widgets.Append(OverlayWidgets)
1097   Обновляет Origin.Y операцией += с DecoratorWidget->GetDesiredSize().Y
1100 Объявляет — FOverlayWidgetInfo Overlay(IndexOverlay);
1101 Записывает в Overlay.OverlayOffset значение FVector2f(WidgetSize.X - (IndexOverlay->GetDesiredSize().X * 0.5f), Origin.Y)
1102 Вызывает Widgets.Add(Overlay)
1104 Обновляет Origin.Y операцией += с NodeBody->GetDesiredSize().Y
1107 Перебор — for(const auto& ServiceWidget : ServicesWidgets)
1109   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = ServiceWidget->GetOverlayWidgets(bSelected, WidgetSize);
1110   Перебор — for(auto& OverlayWidget : OverlayWidgets)
1112     Обновляет OverlayWidget.OverlayOffset.Y операцией += с Origin.Y
1114   Вызывает Widgets.Append(OverlayWidgets)
1115   Обновляет Origin.Y операцией += с ServiceWidget->GetDesiredSize().Y
1118 Возвращает Widgets
```

<a id="sym-1006250"></a>

## SGraphNode_BehaviorTree::GetNodeUnderMouse

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 1121 · function

```
TSharedRef<SGraphNode> SGraphNode_BehaviorTree::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1121–1125

```
1123 Объявляет — TSharedPtr<SGraphNode> SubNode = GetSubNodeUnderCursor(MyGeometry, MouseEvent);
1124 Возвращает SubNode.IsValid() ? SubNode.ToSharedRef() : StaticCastSharedRef<SGraphNode>(AsShared())
```

<a id="sym-1006251"></a>

## SGraphNode_BehaviorTree::MoveTo

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.cpp, строка 1127 · function

```
void SGraphNode_BehaviorTree::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 1127–1153

```
1129 Вызывает SGraphNodeAI::MoveTo(NewPosition, NodeFilter, bMarkDirty)
1133 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(GraphNode);
1134 Если (BTGraphNode && !BTGraphNode->IsSubNode())
1136   Объявляет — UBehaviorTreeGraph* BTGraph = BTGraphNode->GetOwnerBehaviorTreeGraph();
1137   Если (BTGraph)
1139     Цикл — for (int32 Idx = 0; Idx < BTGraphNode->Pins.Num(); Idx++)
1141       Объявляет — UEdGraphPin* Pin = BTGraphNode->Pins[Idx];
1142       Если (Pin && Pin->Direction == EGPD_Input && Pin->LinkedTo.Num() == 1)
1144         Объявляет — UEdGraphPin* ParentPin = Pin->LinkedTo[0];
1145         Если (ParentPin)
1147           Вызывает BTGraph->RebuildChildOrder(ParentPin->GetOwningNode())
```

<a id="sym-1006252"></a>

## SGraphNode_BehaviorTree::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 38 · function

```
SGraphNode_BehaviorTree::SLATE_BEGIN_ARGS(SGraphNode_BehaviorTree)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1006253"></a>

## SGraphNode_BehaviorTree::SLATE_END_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 39 · prototype

```
SGraphNode_BehaviorTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1006254"></a>

## SGraphNode_BehaviorTree::UpdateGraphNode

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 44 · prototype

```
void SGraphNode_BehaviorTree::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006226)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1006255"></a>

## SGraphNode_BehaviorTree::CreatePinWidgets

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 45 · prototype

```
void SGraphNode_BehaviorTree::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006237)

<a id="sym-1006256"></a>

## SGraphNode_BehaviorTree::AddPin

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 46 · prototype

```
void SGraphNode_BehaviorTree::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006238)

<a id="sym-1006257"></a>

## SGraphNode_BehaviorTree::GetComplexTooltip

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 47 · prototype

```
TSharedPtr<SToolTip> SGraphNode_BehaviorTree::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006239)

<a id="sym-1006258"></a>

## SGraphNode_BehaviorTree::GetOverlayBrushes

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 48 · prototype

```
void SGraphNode_BehaviorTree::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006248)

<a id="sym-1006259"></a>

## SGraphNode_BehaviorTree::GetOverlayWidgets

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 49 · prototype

```
TArray<FOverlayWidgetInfo> SGraphNode_BehaviorTree::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006249)

<a id="sym-1006260"></a>

## SGraphNode_BehaviorTree::GetNodeUnderMouse

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 50 · prototype

```
TSharedRef<SGraphNode> SGraphNode_BehaviorTree::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006250)

<a id="sym-1006261"></a>

## SGraphNode_BehaviorTree::MoveTo

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 51 · prototype

```
void SGraphNode_BehaviorTree::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006251)

<a id="sym-1006262"></a>

## SGraphNode_BehaviorTree::OnMouseButtonDoubleClick

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 55 · prototype

```
FReply SGraphNode_BehaviorTree::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006233)

Комментарий исходника

```
handle double click
```

<a id="sym-1006263"></a>

## SGraphNode_BehaviorTree::Tick

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 64 · prototype

```
void SGraphNode_BehaviorTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006232)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-1006264"></a>

## SGraphNode_BehaviorTree::AddDecorator

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 67 · prototype

```
void SGraphNode_BehaviorTree::AddDecorator(TSharedPtr<SGraphNode> DecoratorWidget)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006222)

Комментарий исходника

```
adds decorator widget inside current node
```

<a id="sym-1006265"></a>

## SGraphNode_BehaviorTree::AddService

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 70 · prototype

```
void SGraphNode_BehaviorTree::AddService(TSharedPtr<SGraphNode> ServiceWidget)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006223)

Комментарий исходника

```
adds service widget inside current node
```

<a id="sym-1006266"></a>

## SGraphNode_BehaviorTree::GetDebuggerSearchFailedMarkerVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 73 · prototype

```
EVisibility SGraphNode_BehaviorTree::GetDebuggerSearchFailedMarkerVisibility() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006229)

Комментарий исходника

```
shows red marker when search failed
```

<a id="sym-1006267"></a>

## SGraphNode_BehaviorTree::GetCachedPosition

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 75 · function

```
FVector2f SGraphNode_BehaviorTree::GetCachedPosition() const
```

AST · строки 75–75

```
75 Возвращает CachedPosition
```

<a id="sym-1006268"></a>

## SGraphNode_BehaviorTree::PreChange

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 79 · prototype

```
void SGraphNode_BehaviorTree::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006230)

Комментарий исходника

```
INotifyOnEnumChanged interface
```

<a id="sym-1006269"></a>

## SGraphNode_BehaviorTree::PostChange

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 80 · prototype

```
void SGraphNode_BehaviorTree::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006231)

<a id="sym-1006270"></a>

## SGraphNode_BehaviorTree::GetBorderBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 113 · prototype

```
FSlateColor SGraphNode_BehaviorTree::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006224)

<a id="sym-1006271"></a>

## SGraphNode_BehaviorTree::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 114 · prototype

```
FSlateColor SGraphNode_BehaviorTree::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006225)

<a id="sym-1006272"></a>

## SGraphNode_BehaviorTree::GetNameIcon

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 116 · prototype

```
const FSlateBrush * SGraphNode_BehaviorTree::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006240)

<a id="sym-1006273"></a>

## SGraphNode_BehaviorTree::GetBlueprintIconVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 117 · prototype

```
EVisibility SGraphNode_BehaviorTree::GetBlueprintIconVisibility() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006247)

<a id="sym-1006274"></a>

## SGraphNode_BehaviorTree::GetRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 119 · prototype

```
FText SGraphNode_BehaviorTree::GetRuntimeDescription() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006235)

<a id="sym-1006275"></a>

## SGraphNode_BehaviorTree::GetRuntimeDescriptionVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 120 · prototype

```
EVisibility SGraphNode_BehaviorTree::GetRuntimeDescriptionVisibility() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006236)

<a id="sym-1006276"></a>

## SGraphNode_BehaviorTree::GetIndexVisibility

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 123 · prototype

```
EVisibility SGraphNode_BehaviorTree::GetIndexVisibility() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006244)

Комментарий исходника

```
Get the visibility of the index overlay
```

<a id="sym-1006277"></a>

## SGraphNode_BehaviorTree::GetIndexText

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 126 · prototype

```
FText SGraphNode_BehaviorTree::GetIndexText() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006245)

Комментарий исходника

```
Get the text to display in the index overlay
```

<a id="sym-1006278"></a>

## SGraphNode_BehaviorTree::GetIndexTooltipText

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 129 · prototype

```
FText SGraphNode_BehaviorTree::GetIndexTooltipText() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006246)

Комментарий исходника

```
Get the tooltip for the index overlay
```

<a id="sym-1006279"></a>

## SGraphNode_BehaviorTree::GetIndexColor

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 132 · prototype

```
FSlateColor SGraphNode_BehaviorTree::GetIndexColor(bool bHovered) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006243)

Комментарий исходника

```
Get the color to display for the index overlay. This changes on hover state of sibling nodes
```

<a id="sym-1006280"></a>

## SGraphNode_BehaviorTree::OnIndexHoverStateChanged

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 135 · prototype

```
void SGraphNode_BehaviorTree::OnIndexHoverStateChanged(bool bHovered)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006242)

Комментарий исходника

```
Handle hover state changing for the index widget - we use this to highlight sibling nodes
```

<a id="sym-1006281"></a>

## SGraphNode_BehaviorTree::GetPinTooltip

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_BehaviorTree.h, строка 137 · prototype

```
FText SGraphNode_BehaviorTree::GetPinTooltip(UEdGraphPin * GraphPinObj) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006234)

<a id="sym-1006282"></a>

## SGraphNode_Decorator::Construct

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_Decorator.cpp, строка 12 · function

```
void SGraphNode_Decorator::Construct(const FArguments & InArgs,UBehaviorTreeDecoratorGraphNode_Decorator * InNode)
```

AST · строки 12–19

```
14 Записывает в this->GraphNode значение InNode
16 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
18 Вызывает this->UpdateGraphNode()
```

<a id="sym-1006283"></a>

## SGraphNode_Decorator::GetNodeComment

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_Decorator.cpp, строка 21 · function

```
FString SGraphNode_Decorator::GetNodeComment() const
```

AST · строки 21–32

```
23 Объявляет — const UBehaviorTreeDecoratorGraphNode_Decorator* MyGraphNode = Cast<const UBehaviorTreeDecoratorGraphNode_Decorator>(GetNodeObj());
24 Объявляет — const UBTDecorator* MyBTNode = MyGraphNode ? Cast<const UBTDecorator>(MyGraphNode->NodeInstance) : NULL;
26 Если (MyBTNode)
28   Возвращает MyBTNode->GetNodeName()
31 Возвращает SGraphNode::GetNodeComment()
```

<a id="sym-1006284"></a>

## SGraphNode_Decorator::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_Decorator.h, строка 14 · function

```
SGraphNode_Decorator::SLATE_BEGIN_ARGS(SGraphNode_Decorator)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1006285"></a>

## SGraphNode_Decorator::SLATE_END_ARGS

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_Decorator.h, строка 15 · prototype

```
SGraphNode_Decorator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1006286"></a>

## SGraphNode_Decorator::GetNodeComment

Source/Editor/BehaviorTreeEditor/Private/SGraphNode_Decorator.h, строка 19 · prototype

```
FString SGraphNode_Decorator::GetNodeComment() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006283)

<a id="sym-1006287"></a>

## UAssetDefinition_BehaviorTree::GetAssetDisplayName

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 19 · prototype

```
UE_API FText UAssetDefinition_BehaviorTree::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005216)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1006288"></a>

## UAssetDefinition_BehaviorTree::GetAssetColor

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 20 · prototype

```
UE_API FLinearColor UAssetDefinition_BehaviorTree::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005217)

<a id="sym-1006289"></a>

## UAssetDefinition_BehaviorTree::GetAssetClass

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 21 · prototype

```
UE_API TSoftClassPtr<UObject> UAssetDefinition_BehaviorTree::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1006290"></a>

## UAssetDefinition_BehaviorTree::GetAssetCategories

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 22 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_BehaviorTree::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005219)

<a id="sym-1006291"></a>

## UAssetDefinition_BehaviorTree::OpenAssets

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 23 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_BehaviorTree::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005220)

<a id="sym-1006292"></a>

## UAssetDefinition_BehaviorTree::PerformAssetDiff

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 24 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_BehaviorTree::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005221)

<a id="sym-1006293"></a>

## UAssetDefinition_BehaviorTree::OpenInDefaults

Source/Editor/BehaviorTreeEditor/Public/AssetDefinition_BehaviorTree.h, строка 30 · prototype

```
UE_API void UAssetDefinition_BehaviorTree::OpenInDefaults(class UBehaviorTree * OldBehaviorTree,class UBehaviorTree * NewBehaviorTree) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005222)

Комментарий исходника

```
Called to open the Behavior Tree defaults view, this opens whatever text diff tool the user has
```

<a id="sym-1006294"></a>

## FBehaviorTreeEditor::FBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 45 · prototype

```
UE_API FBehaviorTreeEditor::FBehaviorTreeEditor()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005433)

<a id="sym-1006295"></a>

## FBehaviorTreeEditor::~FBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 47 · prototype

```
UE_API FBehaviorTreeEditor::~FBehaviorTreeEditor()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005434)

Комментарий исходника

```
Destructor
```

<a id="sym-1006296"></a>

## FBehaviorTreeEditor::RegisterTabSpawners

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 49 · prototype

```
UE_API void FBehaviorTreeEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005439)

<a id="sym-1006297"></a>

## FBehaviorTreeEditor::InitBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 51 · prototype

```
UE_API void FBehaviorTreeEditor::InitBehaviorTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * InObject)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005441)

<a id="sym-1006298"></a>

## FBehaviorTreeEditor::GetToolkitFName

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 54 · prototype

```
UE_API FName FBehaviorTreeEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005461)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-1006299"></a>

## FBehaviorTreeEditor::GetBaseToolkitName

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 55 · prototype

```
UE_API FText FBehaviorTreeEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005462)

<a id="sym-1006300"></a>

## FBehaviorTreeEditor::GetWorldCentricTabPrefix

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 56 · prototype

```
UE_API FString FBehaviorTreeEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005463)

<a id="sym-1006301"></a>

## FBehaviorTreeEditor::GetWorldCentricTabColorScale

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 57 · prototype

```
UE_API FLinearColor FBehaviorTreeEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005464)

<a id="sym-1006302"></a>

## FBehaviorTreeEditor::GetToolkitName

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 58 · prototype

```
UE_API FText FBehaviorTreeEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005524)

<a id="sym-1006303"></a>

## FBehaviorTreeEditor::GetToolkitToolTipText

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 59 · prototype

```
UE_API FText FBehaviorTreeEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005525)

<a id="sym-1006304"></a>

## FBehaviorTreeEditor::InitializeDebuggerState

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 63 · prototype

```
UE_API void FBehaviorTreeEditor::InitializeDebuggerState(class FBehaviorTreeDebugger * ParentDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005521)

Комментарий исходника

```
~ Begin IBehaviorTreeEditor Interface
```

<a id="sym-1006305"></a>

## FBehaviorTreeEditor::FindInjectedNode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 64 · prototype

```
UE_API UEdGraphNode * FBehaviorTreeEditor::FindInjectedNode(int32 Index) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005515)

<a id="sym-1006306"></a>

## FBehaviorTreeEditor::DoubleClickNode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 65 · prototype

```
UE_API void FBehaviorTreeEditor::DoubleClickNode(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005516)

<a id="sym-1006307"></a>

## FBehaviorTreeEditor::FocusAttentionOnNode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 66 · prototype

```
UE_API void FBehaviorTreeEditor::FocusAttentionOnNode(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005517)

<a id="sym-1006308"></a>

## FBehaviorTreeEditor::FocusWindow

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 67 · prototype

```
UE_API void FBehaviorTreeEditor::FocusWindow(UObject * ObjectToFocusOn=NULL)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005518)

<a id="sym-1006309"></a>

## FBehaviorTreeEditor::IncludeAssetInRestoreOpenAssetsPrompt

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 71 · prototype

```
UE_API bool FBehaviorTreeEditor::IncludeAssetInRestoreOpenAssetsPrompt(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005519)

Комментарий исходника

```
~ Begin IAssetEditorInstance Interface
```

<a id="sym-1006310"></a>

## FBehaviorTreeEditor::PostUndo

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 75 · prototype

```
UE_API void FBehaviorTreeEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005436)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1006311"></a>

## FBehaviorTreeEditor::PostRedo

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 76 · prototype

```
UE_API void FBehaviorTreeEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005437)

<a id="sym-1006312"></a>

## FBehaviorTreeEditor::NotifyPostChange

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 80 · prototype

```
UE_API void FBehaviorTreeEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005438)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-1006313"></a>

## FBehaviorTreeEditor::OnNodeDoubleClicked

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 84 · prototype

```
UE_API void FBehaviorTreeEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005492)

Комментарий исходника

```
Delegates
```

<a id="sym-1006314"></a>

## FBehaviorTreeEditor::OnGraphEditorFocused

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 85 · prototype

```
UE_API void FBehaviorTreeEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005497)

<a id="sym-1006315"></a>

## FBehaviorTreeEditor::OnNodeTitleCommitted

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 86 · prototype

```
UE_API void FBehaviorTreeEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005520)

<a id="sym-1006316"></a>

## FBehaviorTreeEditor::OnAddInputPin

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 88 · prototype

```
UE_API void FBehaviorTreeEditor::OnAddInputPin()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005493)

<a id="sym-1006317"></a>

## FBehaviorTreeEditor::CanAddInputPin

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 89 · prototype

```
UE_API bool FBehaviorTreeEditor::CanAddInputPin() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005494)

<a id="sym-1006318"></a>

## FBehaviorTreeEditor::OnRemoveInputPin

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 90 · prototype

```
UE_API void FBehaviorTreeEditor::OnRemoveInputPin()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005495)

<a id="sym-1006319"></a>

## FBehaviorTreeEditor::CanRemoveInputPin

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 91 · prototype

```
UE_API bool FBehaviorTreeEditor::CanRemoveInputPin() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005496)

<a id="sym-1006320"></a>

## FBehaviorTreeEditor::OnEnableBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 93 · prototype

```
UE_API void FBehaviorTreeEditor::OnEnableBreakpoint()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005500)

<a id="sym-1006321"></a>

## FBehaviorTreeEditor::CanEnableBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 94 · prototype

```
UE_API bool FBehaviorTreeEditor::CanEnableBreakpoint() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005501)

<a id="sym-1006322"></a>

## FBehaviorTreeEditor::OnToggleBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 95 · prototype

```
UE_API void FBehaviorTreeEditor::OnToggleBreakpoint()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005508)

<a id="sym-1006323"></a>

## FBehaviorTreeEditor::CanToggleBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 96 · prototype

```
UE_API bool FBehaviorTreeEditor::CanToggleBreakpoint() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005509)

<a id="sym-1006324"></a>

## FBehaviorTreeEditor::OnDisableBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 97 · prototype

```
UE_API void FBehaviorTreeEditor::OnDisableBreakpoint()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005502)

<a id="sym-1006325"></a>

## FBehaviorTreeEditor::CanDisableBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 98 · prototype

```
UE_API bool FBehaviorTreeEditor::CanDisableBreakpoint() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005503)

<a id="sym-1006326"></a>

## FBehaviorTreeEditor::OnAddBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 99 · prototype

```
UE_API void FBehaviorTreeEditor::OnAddBreakpoint()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005504)

<a id="sym-1006327"></a>

## FBehaviorTreeEditor::CanAddBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 100 · prototype

```
UE_API bool FBehaviorTreeEditor::CanAddBreakpoint() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005505)

<a id="sym-1006328"></a>

## FBehaviorTreeEditor::OnRemoveBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 101 · prototype

```
UE_API void FBehaviorTreeEditor::OnRemoveBreakpoint()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005506)

<a id="sym-1006329"></a>

## FBehaviorTreeEditor::CanRemoveBreakpoint

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 102 · prototype

```
UE_API bool FBehaviorTreeEditor::CanRemoveBreakpoint() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005507)

<a id="sym-1006330"></a>

## FBehaviorTreeEditor::SearchTree

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 104 · prototype

```
UE_API void FBehaviorTreeEditor::SearchTree()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005482)

<a id="sym-1006331"></a>

## FBehaviorTreeEditor::CanSearchTree

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 105 · prototype

```
UE_API bool FBehaviorTreeEditor::CanSearchTree() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005483)

<a id="sym-1006332"></a>

## FBehaviorTreeEditor::JumpToNode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 107 · prototype

```
UE_API void FBehaviorTreeEditor::JumpToNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005510)

<a id="sym-1006333"></a>

## FBehaviorTreeEditor::IsPropertyEditable

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 109 · prototype

```
UE_API bool FBehaviorTreeEditor::IsPropertyEditable() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005488)

<a id="sym-1006334"></a>

## FBehaviorTreeEditor::OnPackageSaved

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 110 · prototype

```
UE_API void FBehaviorTreeEditor::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005490)

<a id="sym-1006335"></a>

## FBehaviorTreeEditor::OnFinishedChangingProperties

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 111 · prototype

```
UE_API void FBehaviorTreeEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005489)

<a id="sym-1006336"></a>

## FBehaviorTreeEditor::OnClassListUpdated

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 112 · prototype

```
UE_API void FBehaviorTreeEditor::OnClassListUpdated()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005491)

<a id="sym-1006337"></a>

## FBehaviorTreeEditor::UpdateToolbar

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 114 · prototype

```
UE_API void FBehaviorTreeEditor::UpdateToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1006338"></a>

## FBehaviorTreeEditor::IsDebuggerReady

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 115 · prototype

```
UE_API bool FBehaviorTreeEditor::IsDebuggerReady() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005452)

<a id="sym-1006339"></a>

## FBehaviorTreeEditor::IsDebuggerPaused

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 118 · prototype

```
UE_API bool FBehaviorTreeEditor::IsDebuggerPaused() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005453)

Комментарий исходника

```
Get whether the debugger is currently running and the PIE session is paused
```

<a id="sym-1006340"></a>

## FBehaviorTreeEditor::CanEditWithDebuggerActive

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 121 · prototype

```
UE_API bool FBehaviorTreeEditor::CanEditWithDebuggerActive() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005454)

Комментарий исходника

```
Get whether we can edit the tree/blackboard with the debugger active
```

<a id="sym-1006341"></a>

## FBehaviorTreeEditor::OnGetDebuggerActorsMenu

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 123 · prototype

```
UE_API TSharedRef<class SWidget> FBehaviorTreeEditor::OnGetDebuggerActorsMenu()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005484)

<a id="sym-1006342"></a>

## FBehaviorTreeEditor::OnDebuggerActorSelected

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 124 · prototype

```
UE_API void FBehaviorTreeEditor::OnDebuggerActorSelected(TWeakObjectPtr<UBehaviorTreeComponent> InstanceToDebug)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005485)

<a id="sym-1006343"></a>

## FBehaviorTreeEditor::GetDebuggerActorDesc

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 125 · prototype

```
UE_API FText FBehaviorTreeEditor::GetDebuggerActorDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005486)

<a id="sym-1006344"></a>

## FBehaviorTreeEditor::GetGraphAppearance

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 126 · prototype

```
UE_API FGraphAppearanceInfo FBehaviorTreeEditor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005460)

<a id="sym-1006345"></a>

## FBehaviorTreeEditor::InEditingMode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 127 · prototype

```
UE_API bool FBehaviorTreeEditor::InEditingMode(bool bGraphIsEditable) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005466)

<a id="sym-1006346"></a>

## FBehaviorTreeEditor::DebuggerSwitchAsset

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 129 · prototype

```
UE_API void FBehaviorTreeEditor::DebuggerSwitchAsset(UBehaviorTree * NewAsset)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005522)

<a id="sym-1006347"></a>

## FBehaviorTreeEditor::DebuggerUpdateGraph

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 130 · prototype

```
UE_API void FBehaviorTreeEditor::DebuggerUpdateGraph()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005523)

<a id="sym-1006348"></a>

## FBehaviorTreeEditor::GetDebuggerDetailsVisibility

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 132 · prototype

```
UE_API EVisibility FBehaviorTreeEditor::GetDebuggerDetailsVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005455)

<a id="sym-1006349"></a>

## FBehaviorTreeEditor::GetRangeLowerVisibility

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 133 · prototype

```
UE_API EVisibility FBehaviorTreeEditor::GetRangeLowerVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005456)

<a id="sym-1006350"></a>

## FBehaviorTreeEditor::GetRangeSelfVisibility

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 134 · prototype

```
UE_API EVisibility FBehaviorTreeEditor::GetRangeSelfVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005457)

<a id="sym-1006351"></a>

## FBehaviorTreeEditor::GetInjectedNodeVisibility

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 135 · prototype

```
UE_API EVisibility FBehaviorTreeEditor::GetInjectedNodeVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005458)

<a id="sym-1006352"></a>

## FBehaviorTreeEditor::GetRootLevelNodeVisibility

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 136 · prototype

```
UE_API EVisibility FBehaviorTreeEditor::GetRootLevelNodeVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005459)

<a id="sym-1006353"></a>

## FBehaviorTreeEditor::GetFocusedGraphPtr

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 138 · prototype

```
UE_API TWeakPtr<SGraphEditor> FBehaviorTreeEditor::GetFocusedGraphPtr() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005511)

<a id="sym-1006354"></a>

## FBehaviorTreeEditor::CanAccessBehaviorTreeMode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 141 · prototype

```
UE_API bool FBehaviorTreeEditor::CanAccessBehaviorTreeMode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005513)

Комментарий исходника

```
Check whether the behavior tree mode can be accessed (i.e whether we have a valid tree to edit)
```

<a id="sym-1006355"></a>

## FBehaviorTreeEditor::CanAccessBlackboardMode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 144 · prototype

```
UE_API bool FBehaviorTreeEditor::CanAccessBlackboardMode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005512)

Комментарий исходника

```
Check whether the blackboard mode can be accessed (i.e whether we have a valid blackboard to edit)
```

<a id="sym-1006356"></a>

## FBehaviorTreeEditor::GetLocalizedMode

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 151 · prototype

```
UE_API FText FBehaviorTreeEditor::GetLocalizedMode(FName InMode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005514)

Комментарий исходника

```
Get the localized text to display for the specified mode 
@param	InMode	The mode to display
@return the localized text representation of the mode
```

<a id="sym-1006357"></a>

## FBehaviorTreeEditor::GetToolbarBuilder

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 154 · function

```
TSharedPtr<class FBehaviorTreeEditorToolbar> FBehaviorTreeEditor::GetToolbarBuilder()
```

AST · строки 154–154

```
154 Возвращает ToolbarBuilder
```

<a id="sym-1006358"></a>

## FBehaviorTreeEditor::GetBehaviorTree

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 157 · prototype

```
UE_API UBehaviorTree * FBehaviorTreeEditor::GetBehaviorTree() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005526)

Комментарий исходника

```
Get the behavior tree we are editing (if any)
```

<a id="sym-1006359"></a>

## FBehaviorTreeEditor::GetBlackboardData

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 160 · prototype

```
UE_API UBlackboardData * FBehaviorTreeEditor::GetBlackboardData() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005527)

Комментарий исходника

```
Get the blackboard we are editing (if any)
```

<a id="sym-1006360"></a>

## FBehaviorTreeEditor::SpawnProperties

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 163 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::SpawnProperties()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005468)

Комментарий исходника

```
Spawns the tab with the update graph inside
```

<a id="sym-1006361"></a>

## FBehaviorTreeEditor::SpawnSearch

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 166 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::SpawnSearch()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005467)

Комментарий исходника

```
Spawns the search tab
```

<a id="sym-1006362"></a>

## FBehaviorTreeEditor::SpawnBlackboardDetails

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 169 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardDetails()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005471)

Комментарий исходника

```
Spawn blackboard details tab
```

<a id="sym-1006363"></a>

## FBehaviorTreeEditor::SpawnBlackboardView

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 172 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardView()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005469)

Комментарий исходника

```
Spawn blackboard view tab
```

<a id="sym-1006364"></a>

## FBehaviorTreeEditor::SpawnBlackboardEditor

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 175 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardEditor()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005470)

Комментарий исходника

```
Spawn blackboard editor tab
```

<a id="sym-1006365"></a>

## FBehaviorTreeEditor::RegisterToolbarTab

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 178 · prototype

```
UE_API void FBehaviorTreeEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005440)

Комментарий исходника

```
@todo This is a hack for now until we reconcile the default toolbar with application modes [duplicated from counterpart in Blueprint Editor]
```

<a id="sym-1006366"></a>

## FBehaviorTreeEditor::RestoreBehaviorTree

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 181 · prototype

```
UE_API void FBehaviorTreeEditor::RestoreBehaviorTree()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005442)

Комментарий исходника

```
Restores the behavior tree graph we were editing or creates a new one if none is available
```

<a id="sym-1006367"></a>

## FBehaviorTreeEditor::SaveEditedObjectState

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 184 · prototype

```
UE_API void FBehaviorTreeEditor::SaveEditedObjectState()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005443)

Комментарий исходника

```
Save the graph state for later editing
```

<a id="sym-1006368"></a>

## FBehaviorTreeEditor::HandleBlackboardEntrySelected

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 187 · prototype

```
UE_API void FBehaviorTreeEditor::HandleBlackboardEntrySelected(const FBlackboardEntry * BlackboardEntry,bool bIsInherited)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005444)

Комментарий исходника

```
Delegate handler for selection in the blackboard entry list
```

<a id="sym-1006369"></a>

## FBehaviorTreeEditor::HandleGetSelectedBlackboardItemIndex

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 190 · prototype

```
UE_API int32 FBehaviorTreeEditor::HandleGetSelectedBlackboardItemIndex(bool & bOutIsInherited)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005445)

Комментарий исходника

```
Delegate handler used to retrieve current blackboard selection
```

<a id="sym-1006370"></a>

## FBehaviorTreeEditor::HandleGetDebugKeyValue

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 193 · prototype

```
UE_API FText FBehaviorTreeEditor::HandleGetDebugKeyValue(const FName & InKeyName,bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005446)

Комментарий исходника

```
Delegate handler for displaying debugger values
```

<a id="sym-1006371"></a>

## FBehaviorTreeEditor::HandleGetDebugTimeStamp

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 196 · prototype

```
UE_API double FBehaviorTreeEditor::HandleGetDebugTimeStamp(bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005447)

Комментарий исходника

```
Delegate handler for retrieving timestamp to display
```

<a id="sym-1006372"></a>

## FBehaviorTreeEditor::HandleDebuggedBlackboardChanged

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 199 · prototype

```
UE_API void FBehaviorTreeEditor::HandleDebuggedBlackboardChanged(UBlackboardData * InObject)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005448)

Комментарий исходника

```
Delegate handler for when the debugged blackboard changes
```

<a id="sym-1006373"></a>

## FBehaviorTreeEditor::HandleGetDisplayCurrentState

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 202 · prototype

```
UE_API bool FBehaviorTreeEditor::HandleGetDisplayCurrentState() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005449)

Комментарий исходника

```
Delegate handler for determining whether to display the current state
```

<a id="sym-1006374"></a>

## FBehaviorTreeEditor::HandleIsBlackboardModeActive

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 205 · prototype

```
UE_API bool FBehaviorTreeEditor::HandleIsBlackboardModeActive() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005450)

Комментарий исходника

```
Check whether blackboard mode is current
```

<a id="sym-1006375"></a>

## FBehaviorTreeEditor::GetBlackboardSelectionInfo

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 208 · prototype

```
UE_API void FBehaviorTreeEditor::GetBlackboardSelectionInfo(int32 & OutSelectionIndex,bool & bOutIsInherited) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005451)

Комментарий исходника

```
Get the currently selected blackboard entry
```

<a id="sym-1006376"></a>

## FBehaviorTreeEditor::CanCreateNewTask

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 211 · prototype

```
UE_API bool FBehaviorTreeEditor::CanCreateNewTask() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005529)

Комментарий исходника

```
Check to see if we can create a new task node
```

<a id="sym-1006377"></a>

## FBehaviorTreeEditor::CanCreateNewDecorator

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 214 · prototype

```
UE_API bool FBehaviorTreeEditor::CanCreateNewDecorator() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005530)

Комментарий исходника

```
Check to see if we can create a new decorator node
```

<a id="sym-1006378"></a>

## FBehaviorTreeEditor::CanCreateNewService

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 217 · prototype

```
UE_API bool FBehaviorTreeEditor::CanCreateNewService() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005531)

Комментарий исходника

```
Check to see if we can create a new service node
```

<a id="sym-1006379"></a>

## FBehaviorTreeEditor::HandleCreateNewTaskMenu

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 220 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewTaskMenu() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005534)

Комментарий исходника

```
Create the menu used to make a new task node
```

<a id="sym-1006380"></a>

## FBehaviorTreeEditor::HandleCreateNewDecoratorMenu

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 223 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewDecoratorMenu() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005535)

Комментарий исходника

```
Create the menu used to make a new decorator
```

<a id="sym-1006381"></a>

## FBehaviorTreeEditor::HandleCreateNewServiceMenu

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 226 · prototype

```
UE_API TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewServiceMenu() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005536)

Комментарий исходника

```
Create the menu used to make a new service
```

<a id="sym-1006382"></a>

## FBehaviorTreeEditor::HandleNewNodeClassPicked

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 229 · prototype

```
UE_API void FBehaviorTreeEditor::HandleNewNodeClassPicked(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005537)

Комментарий исходника

```
Handler for when a node class is picked
```

<a id="sym-1006383"></a>

## FBehaviorTreeEditor::CreateNewTask

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 232 · prototype

```
UE_API void FBehaviorTreeEditor::CreateNewTask() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005538)

Комментарий исходника

```
Create a new task from UBTTask_BlueprintBase
```

<a id="sym-1006384"></a>

## FBehaviorTreeEditor::IsNewTaskButtonVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 235 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewTaskButtonVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005539)

Комментарий исходника

```
Whether the single button to create a new Blueprint-based task is visible
```

<a id="sym-1006385"></a>

## FBehaviorTreeEditor::IsNewTaskComboVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 238 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewTaskComboVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005540)

Комментарий исходника

```
Whether the combo button to create a new Blueprint-based task from all available base classes is visible
```

<a id="sym-1006386"></a>

## FBehaviorTreeEditor::CreateNewDecorator

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 241 · prototype

```
UE_API void FBehaviorTreeEditor::CreateNewDecorator() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005541)

Комментарий исходника

```
Create a new decorator from UBTDecorator_BlueprintBase
```

<a id="sym-1006387"></a>

## FBehaviorTreeEditor::IsNewDecoratorButtonVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 244 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewDecoratorButtonVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005542)

Комментарий исходника

```
Whether the single button to create a new Blueprint-based decorator is visible
```

<a id="sym-1006388"></a>

## FBehaviorTreeEditor::IsNewDecoratorComboVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 247 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewDecoratorComboVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005543)

Комментарий исходника

```
Whether the combo button to create a new Blueprint-based decorator from all available base classes is visible
```

<a id="sym-1006389"></a>

## FBehaviorTreeEditor::CreateNewService

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 250 · prototype

```
UE_API void FBehaviorTreeEditor::CreateNewService() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005544)

Комментарий исходника

```
Create a new service from UBTService_BlueprintBase
```

<a id="sym-1006390"></a>

## FBehaviorTreeEditor::IsNewServiceButtonVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 253 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewServiceButtonVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005545)

Комментарий исходника

```
Whether the single button to create a new Blueprint-based service is visible
```

<a id="sym-1006391"></a>

## FBehaviorTreeEditor::IsNewServiceComboVisible

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 256 · prototype

```
UE_API bool FBehaviorTreeEditor::IsNewServiceComboVisible() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005546)

Комментарий исходника

```
Whether the combo button to create a new Blueprint-based service from all available base classes is visible
```

<a id="sym-1006392"></a>

## FBehaviorTreeEditor::CreateNewBlackboard

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 259 · prototype

```
UE_API void FBehaviorTreeEditor::CreateNewBlackboard()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005547)

Комментарий исходника

```
Create a new Blackboard alongside the currently-edited behavior tree
```

<a id="sym-1006393"></a>

## FBehaviorTreeEditor::CanCreateNewBlackboard

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 262 · prototype

```
UE_API bool FBehaviorTreeEditor::CanCreateNewBlackboard() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005548)

Комментарий исходника

```
Whether we can currently create a new Blackboard
```

<a id="sym-1006394"></a>

## FBehaviorTreeEditor::SaveAsset_Execute

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 266 · prototype

```
UE_API void FBehaviorTreeEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005498)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-1006395"></a>

## FBehaviorTreeEditor::SetToolbarCreateActionsEnabled

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 268 · prototype

```
UE_API void FBehaviorTreeEditor::SetToolbarCreateActionsEnabled(bool bActionsEnabled)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005499)

<a id="sym-1006396"></a>

## FBehaviorTreeEditor::CreateGraphEditorWidget

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 278 · prototype

```
UE_API TSharedRef<class SGraphEditor> FBehaviorTreeEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005465)

Комментарий исходника

```
Create widget for graph editing
```

<a id="sym-1006397"></a>

## FBehaviorTreeEditor::CreateInternalWidgets

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 281 · prototype

```
UE_API void FBehaviorTreeEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005478)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1006398"></a>

## FBehaviorTreeEditor::ExtendMenu

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 284 · prototype

```
UE_API void FBehaviorTreeEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005479)

Комментарий исходника

```
Add custom menu options
```

<a id="sym-1006399"></a>

## FBehaviorTreeEditor::BindCommonCommands

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 287 · prototype

```
UE_API void FBehaviorTreeEditor::BindCommonCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005481)

Комментарий исходника

```
Setup common commands
```

<a id="sym-1006400"></a>

## FBehaviorTreeEditor::BindDebuggerToolbarCommands

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 290 · prototype

```
UE_API void FBehaviorTreeEditor::BindDebuggerToolbarCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005487)

Комментарий исходника

```
Setup commands
```

<a id="sym-1006401"></a>

## FBehaviorTreeEditor::OnSelectedNodesChanged

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 293 · prototype

```
UE_API void FBehaviorTreeEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005472)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1006402"></a>

## FBehaviorTreeEditor::GetAbortModePreview

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 296 · prototype

```
UE_API void FBehaviorTreeEditor::GetAbortModePreview(const class UBehaviorTreeGraphNode_CompositeDecorator * Node,struct FAbortDrawHelper & Mode0,struct FAbortDrawHelper & Mode1)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005476)

Комментарий исходника

```
prepare range of nodes that can be aborted by this decorator
```

<a id="sym-1006403"></a>

## FBehaviorTreeEditor::GetAbortModePreview

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 299 · prototype

```
UE_API void FBehaviorTreeEditor::GetAbortModePreview(const class UBTDecorator * DecoratorOb,struct FAbortDrawHelper & Mode0,struct FAbortDrawHelper & Mode1)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005477)

Комментарий исходника

```
prepare range of nodes that can be aborted by this decorator
```

<a id="sym-1006404"></a>

## FBehaviorTreeEditor::RefreshDebugger

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 302 · prototype

```
UE_API void FBehaviorTreeEditor::RefreshDebugger()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005528)

Комментарий исходника

```
Refresh the debugger's display
```

<a id="sym-1006405"></a>

## FBehaviorTreeEditor::RefreshBlackboardViewsAssociatedObject

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditor.h, строка 305 · prototype

```
UE_API void FBehaviorTreeEditor::RefreshBlackboardViewsAssociatedObject()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005435)

Комментарий исходника

```
Push new associated Blackboard data to Blackboard views
```

<a id="sym-1006406"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBehaviorTreeEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1006407"></a>

## FBehaviorTreeEditorModule::StartupModule

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 21 · prototype

```
void FBehaviorTreeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005579)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1006408"></a>

## FBehaviorTreeEditorModule::ShutdownModule

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 22 · prototype

```
void FBehaviorTreeEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005580)

<a id="sym-1006409"></a>

## FBehaviorTreeEditorModule::CreateBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 25 · prototype

```
TSharedRef<IBehaviorTreeEditor> FBehaviorTreeEditorModule::CreateBehaviorTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * Object)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005581)

Комментарий исходника

```
Creates an instance of Behavior Tree editor.  Only virtual so that it can be called across the DLL boundary.
```

<a id="sym-1006410"></a>

## FBehaviorTreeEditorModule::GetMenuExtensibilityManager

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 28 · function

```
TSharedPtr<FExtensibilityManager> FBehaviorTreeEditorModule::GetMenuExtensibilityManager()
```

AST · строки 28–28

```
28 Возвращает MenuExtensibilityManager
```

<a id="sym-1006411"></a>

## FBehaviorTreeEditorModule::GetToolBarExtensibilityManager

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 29 · function

```
TSharedPtr<FExtensibilityManager> FBehaviorTreeEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 29–29

```
29 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1006412"></a>

## FBehaviorTreeEditorModule::GetClassCache

Source/Editor/BehaviorTreeEditor/Public/BehaviorTreeEditorModule.h, строка 31 · function

```
TSharedPtr<FGraphNodeClassHelper> FBehaviorTreeEditorModule::GetClassCache() const
```

AST · строки 31–31

```
31 Возвращает ClassCache
```

<a id="sym-1006413"></a>

## IBehaviorTreeEditor::InitializeDebuggerState

Source/Editor/BehaviorTreeEditor/Public/IBehaviorTreeEditor.h, строка 16 · prototype

```
void IBehaviorTreeEditor::InitializeDebuggerState(class FBehaviorTreeDebugger * ParentDebugger) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006414"></a>

## IBehaviorTreeEditor::FindInjectedNode

Source/Editor/BehaviorTreeEditor/Public/IBehaviorTreeEditor.h, строка 17 · prototype

```
UEdGraphNode * IBehaviorTreeEditor::FindInjectedNode(int32 Index) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006415"></a>

## IBehaviorTreeEditor::DoubleClickNode

Source/Editor/BehaviorTreeEditor/Public/IBehaviorTreeEditor.h, строка 18 · prototype

```
void IBehaviorTreeEditor::DoubleClickNode(class UEdGraphNode * Node)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006416"></a>

## IBehaviorTreeEditor::FocusAttentionOnNode

Source/Editor/BehaviorTreeEditor/Public/IBehaviorTreeEditor.h, строка 19 · prototype

```
void IBehaviorTreeEditor::FocusAttentionOnNode(UEdGraphNode * Node)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006417"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 67 · prototype

```
DEFINE_LOG_CATEGORY(LogBlueprintEditorLib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1006418"></a>

## InternalBlueprintEditorLibrary::ReplaceOldNodeWithNew

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 81 · function

```
bool InternalBlueprintEditorLibrary::ReplaceOldNodeWithNew(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

AST · строки 81–116

```
83 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
85 Объявляет — bool bSuccess = false;
87 Если (Schema && OldNode && NewNode)
89   Объявляет — TMap<FName, FName> OldToNewPinMap;
90   Перебор — for (UEdGraphPin* Pin : OldNode->Pins)
92     Если (Pin->ParentPin != nullptr)
95       Переходит к следующей итерации — continue;
97     Иначе
97       Если (Pin->PinName == UEdGraphSchema_K2::PN_Self)
100         Вызывает OldToNewPinMap.Add(Pin->PinName, NAME_None)
102       Иначе
105         Вызывает OldToNewPinMap.Add(Pin->PinName, Pin->PinName)
109   Записывает в bSuccess значение Schema->ReplaceOldNodeWithNew(OldNode, NewNode, OldToNewPinMap)
112   Вызывает NewNode->ReconstructNode()
115 Возвращает bSuccess
```

<a id="sym-1006419"></a>

## InternalBlueprintEditorLibrary::NodeHasAnyConnections

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 126 · function

```
bool InternalBlueprintEditorLibrary::NodeHasAnyConnections(const UEdGraphNode * Node)
```

AST · строки 126–140

```
128 Если (Node)
130   Перебор — for (const UEdGraphPin* Pin : Node->Pins)
132     Если (Pin && Pin->LinkedTo.Num() > 0)
134       Возвращает true
139 Возвращает false
```

<a id="sym-1006420"></a>

## InternalBlueprintEditorLibrary::CloseOpenEditors

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 148 · function

```
void InternalBlueprintEditorLibrary::CloseOpenEditors(UBlueprint * Blueprint)
```

AST · строки 148–155

```
150 Объявляет — UAssetEditorSubsystem* AssetSubsystem = GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr;
151 Если (AssetSubsystem && Blueprint)
153   Вызывает AssetSubsystem->CloseAllEditorsForAsset(Blueprint)
```

<a id="sym-1006421"></a>

## InternalBlueprintEditorLibrary::ConvertSaveVersionComparison

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 160 · function

```
EAssetSaveVersionComparisonResults InternalBlueprintEditorLibrary::ConvertSaveVersionComparison(const EVersionComparison RawVersionCompare)
```

AST · строки 160–178

```
162 Объявляет — EAssetSaveVersionComparisonResults Result = EAssetSaveVersionComparisonResults::InvalidComparison;
164 Выбор ветви — switch (RawVersionCompare)
166   Ветка EVersionComparison::Neither
167     Записывает в Result значение EAssetSaveVersionComparisonResults::Identical
168     Выходит из ближайшего цикла или switch — break;
169   Ветка EVersionComparison::First
170     Записывает в Result значение EAssetSaveVersionComparisonResults::Newer
171     Выходит из ближайшего цикла или switch — break;
172   Ветка EVersionComparison::Second
173     Записывает в Result значение EAssetSaveVersionComparisonResults::Older
174     Выходит из ближайшего цикла или switch — break;
177 Возвращает Result
```

<a id="sym-1006422"></a>

## InternalBlueprintEditorLibrary::ForEachInheritedVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 181 · prototype

```
void InternalBlueprintEditorLibrary::ForEachInheritedVariable(const UBlueprint * BP,TFunctionRef<bool (const UClass *,const FProperty *,const FBPVariableDescription *)> Ftor)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006426)

Комментарий исходника

```
Iterator helper for walking a class hierarchy's member variables, whether they are native or not - return false to break the loop:
```

<a id="sym-1006423"></a>

## InternalBlueprintEditorLibrary::GetVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 182 · prototype

```
bool InternalBlueprintEditorLibrary::GetVariableType(const FProperty * P,const FBPVariableDescription * D,FEdGraphPinType & OutType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006427)

<a id="sym-1006424"></a>

## InternalBlueprintEditorLibrary::GetVariableFullName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 183 · prototype

```
FString InternalBlueprintEditorLibrary::GetVariableFullName(const UClass * C,const FProperty * P,const FBPVariableDescription * D)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006428)

<a id="sym-1006425"></a>

## InternalBlueprintEditorLibrary::GetVariableShortName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 184 · prototype

```
FString InternalBlueprintEditorLibrary::GetVariableShortName(const FProperty * P,const FBPVariableDescription * D)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006429)

<a id="sym-1006426"></a>

## InternalBlueprintEditorLibrary::ForEachInheritedVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 187 · function

```
void InternalBlueprintEditorLibrary::ForEachInheritedVariable(const UBlueprint * BP,TFunctionRef<bool (const UClass *,const FProperty *,const FBPVariableDescription *)> Ftor)
```

AST · строки 187–217

```
189 Вызывает check(BP)
190 Объявляет — UClass* Class = BP->ParentClass;
191 Цикл с условием — while(Class)
193   Объявляет — const FString ClassPath = Class->GetPathName();
194   Если (const UBlueprint* ParentBP = Cast<UBlueprint>(Class->ClassGeneratedBy))
196     Перебор — for (const FBPVariableDescription& VarDesc : ParentBP->NewVariables)
198       Если (!Ftor(Class, nullptr, &VarDesc))
200         Завершает вызов без значения
203     Записывает в Class значение ParentBP->ParentClass
205   Иначе
207     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
209       Если (!Ftor(Class, *PropertyIt, nullptr))
211         Завершает вызов без значения
214     Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-1006427"></a>

## InternalBlueprintEditorLibrary::GetVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 219 · function

```
bool InternalBlueprintEditorLibrary::GetVariableType(const FProperty * P,const FBPVariableDescription * D,FEdGraphPinType & OutPinType)
```

AST · строки 219–231

```
221 Вызывает check(P || D)
222 Если (D)
224   Записывает в OutPinType значение D->VarType
225   Возвращает true
228 Объявляет — FEdGraphPinType PinType;
229 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
230 Возвращает Schema->ConvertPropertyToPinType(P, OutPinType)
```

<a id="sym-1006428"></a>

## InternalBlueprintEditorLibrary::GetVariableFullName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 233 · function

```
FString InternalBlueprintEditorLibrary::GetVariableFullName(const UClass * C,const FProperty * P,const FBPVariableDescription * D)
```

AST · строки 233–244

```
235 Вызывает check(C)
236 Вызывает check(P || D)
237 Объявляет — const FString ClassPath = C->GetPathName();
238 Если (D)
240   Возвращает FString::Printf(TEXT("%s.%s"), *ClassPath, *D->VarName.ToString())
243 Возвращает FString::Printf(TEXT("%s.%s"), *ClassPath, *P->GetName())
```

<a id="sym-1006429"></a>

## InternalBlueprintEditorLibrary::GetVariableShortName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 246 · function

```
FString InternalBlueprintEditorLibrary::GetVariableShortName(const FProperty * P,const FBPVariableDescription * D)
```

AST · строки 246–254

```
248 Вызывает check(P || D)
249 Если (D)
251   Возвращает D->VarName.ToString()
253 Возвращает P->GetName()
```

<a id="sym-1006430"></a>

## UBlueprintEditorLibrary::UBlueprintEditorLibrary

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 259 · function

```
UBlueprintEditorLibrary::UBlueprintEditorLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 259–262

```
260 Инициализирует — : Super(ObjectInitializer)
261 Пустое тело функции.
```

<a id="sym-1006431"></a>

## UBlueprintEditorLibrary::ReplaceVariableReferences

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 264 · function

```
void UBlueprintEditorLibrary::ReplaceVariableReferences(UBlueprint * Blueprint,const FName OldVarName,const FName NewVarName)
```

AST · строки 264–272

```
266 Если (!Blueprint || OldVarName.IsNone() || NewVarName.IsNone())
268   Завершает вызов без значения
271 Вызывает FBlueprintEditorUtils::RenameVariableReferences(Blueprint, Blueprint->GeneratedClass, OldVarName, NewVarName)
```

<a id="sym-1006432"></a>

## UBlueprintEditorLibrary::FindEventGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 274 · function

```
UEdGraph * UBlueprintEditorLibrary::FindEventGraph(UBlueprint * Blueprint)
```

AST · строки 274–277

```
276 Возвращает Blueprint ? FBlueprintEditorUtils::FindEventGraph(Blueprint) : nullptr
```

<a id="sym-1006433"></a>

## UBlueprintEditorLibrary::CompareAssetSaveVersionTo

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 279 · function

```
void UBlueprintEditorLibrary::CompareAssetSaveVersionTo(const UObject * Asset,const FString & VersionToCheckString,EAssetSaveVersionComparisonResults & Result)
```

AST с фрагментами · строки 279–311

```
281 Записывает в Result значение EAssetSaveVersionComparisonResults::InvalidComparison
283 Если (!Asset)
285   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] 'Asset' is null! Cannot compare to engine version '%ls'", __func__, *VersionToCheckString)
286   Завершает вызов без значения
289 Объявляет — FEngineVersion VersionToCheck = {};
290 Объявляет — const bool bSuccessfulParse = FEngineVersion::Parse(VersionToCheckString, OUT VersionToCheck);
291 Если (!bSuccessfulParse)
293   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] 'VersionToCheckString' value of '%ls' is not a valid FEngineVersion!", __func__, *VersionToCheckString)
294   Завершает вызов без значения
298 Объявляет — FLinkerLoad* Linker = Asset->GetLinker();
299 Если (!Linker)
301   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] Failed to find the linker for asset '%ls'", __func__, *GetNameSafe(Asset))
302   Завершает вызов без значения
305 Объявляет — const FEngineVersion& AssetVersion = Linker->Summary.SavedByEngineVersion;
307 Объявляет — EVersionComponent* DifferingComponent = nullptr;
308 Объявляет — const EVersionComparison Comparison = FEngineVersionBase::GetNewest(AssetVersion, VersionToCheck, DifferingComponent);
310 Записывает в Result значение InternalBlueprintEditorLibrary::ConvertSaveVersionComparison(Comparison)
```

<a id="sym-1006434"></a>

## UBlueprintEditorLibrary::CompareSoftObjectSaveVersionTo

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 313 · function

```
void UBlueprintEditorLibrary::CompareSoftObjectSaveVersionTo(const TSoftObjectPtr<UObject> ObjectToCheck,const FString & VersionToCheckString,EAssetSaveVersionComparisonResults & Result)
```

AST с фрагментами · строки 313–369

```
315 Записывает в Result значение EAssetSaveVersionComparisonResults::InvalidComparison
317 Если (!ObjectToCheck.IsValid())
319   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] An invalid ObjectToCheck has been provided, cannot compare save versions.", __func__)
320   Завершает вызов без значения
323 Объявляет — FString AbsolutePackageFilePath;
324 Объявляет — const bool bSuccessfulyFoundFile = FPackageName::DoesPackageExist(ObjectToCheck.GetLongPackageName(), OUT &AbsolutePackageFilePath);
325 Если (!bSuccessfulyFoundFile)
327   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] Failed to find package on disk for soft object '%ls'", __func__, *ObjectToCheck.ToString())
328   Завершает вызов без значения
332 Если (!ensure(FPackageName::IsPackageFilename(AbsolutePackageFilePath)))
334   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] '%ls' is not a package file path! (FPackageName::IsPackageFilename returned false)", __func__, *AbsolutePackageFilePath)
335   Завершает вызов без значения
339 Объявляет — FEngineVersion VersionToCheck = {};
340 Объявляет — const bool bSuccessfulParse = FEngineVersion::Parse(VersionToCheckString, OUT VersionToCheck);
341 Если (!bSuccessfulParse)
343   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] 'VersionToCheckString' value of '%ls' is not a valid FEngineVersion!", __func__, *VersionToCheckString)
344   Завершает вызов без значения
348 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*AbsolutePackageFilePath));
349 Если (!FileReader.IsValid())
351   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] Failed to open file reader for path '%ls'", __func__, *AbsolutePackageFilePath)
352   Завершает вызов без значения
355 Объявляет — FPackageFileSummary FileSummary;
356 Операция — (*FileReader) << FileSummary
359 Если (FileSummary.Tag == PACKAGE_FILE_TAG)
361   Объявляет — EVersionComponent* DifferingComponent = nullptr;
362   Объявляет — const EVersionComparison Comparison = FEngineVersionBase::GetNewest(FileSummary.SavedByEngineVersion, VersionToCheck, DifferingComponent);
363   Записывает в Result значение InternalBlueprintEditorLibrary::ConvertSaveVersionComparison(Comparison)
367 Вызывает FileReader->Close()
368 Вызывает FileReader.Reset()
```

<a id="sym-1006435"></a>

## UBlueprintEditorLibrary::GetSavedByEngineVersion

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 371 · function

```
FString UBlueprintEditorLibrary::GetSavedByEngineVersion(const UObject * Asset)
```

AST · строки 371–391

```
373 Объявляет — static const FString InvalidVersion = TEXT("INVALID");
374 Если (!Asset)
376   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] 'Asset' is null! Cannot get the 'saved by' engine version", __func__)
377   Возвращает InvalidVersion
381 Объявляет — FLinkerLoad* Linker = Asset->GetLinker();
382 Если (!Linker)
384   Вызывает UE_LOGF(LogBlueprintEditorLib, Error, "[%s] Failed to find the linker for asset '%ls'", __func__, *GetNameSafe(Asset))
385   Возвращает InvalidVersion
388 Объявляет — const FEngineVersion& AssetSavedVersion = Linker->Summary.SavedByEngineVersion;
390 Возвращает AssetSavedVersion.ToString()
```

<a id="sym-1006436"></a>

## UBlueprintEditorLibrary::GetCurrentEngineVersion

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 393 · function

```
FString UBlueprintEditorLibrary::GetCurrentEngineVersion()
```

AST · строки 393–396

```
395 Возвращает FEngineVersion::Current().ToString()
```

<a id="sym-1006437"></a>

## UBlueprintEditorLibrary::FindGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 398 · function

```
UEdGraph * UBlueprintEditorLibrary::FindGraph(UBlueprint * Blueprint,FName GraphName)
```

AST · строки 398–415

```
400 Если (Blueprint && !GraphName.IsNone())
402   Объявляет — TArray<UEdGraph*> AllGraphs;
403   Вызывает Blueprint->GetAllGraphs(AllGraphs)
405   Перебор — for (UEdGraph* CurrentGraph : AllGraphs)
407     Если (CurrentGraph->GetFName() == GraphName)
409       Возвращает CurrentGraph
414 Возвращает nullptr
```

<a id="sym-1006438"></a>

## UBlueprintEditorLibrary::ListGraphs

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 417 · function

```
TArray<UEdGraph * > UBlueprintEditorLibrary::ListGraphs(UBlueprint * Blueprint)
```

AST · строки 417–435

```
419 Объявляет — TArray<UEdGraph*> Graphs;
420 Если (Blueprint)
422   Объявляет — TArray<UEdGraph*> AllGraphs;
423   Вызывает Blueprint->GetAllGraphs(AllGraphs)
425   Перебор — for (UEdGraph* Graph : AllGraphs)
427     Если (!IsValid(Graph) || Graph->HasAnyFlags(RF_Transient))
429       Переходит к следующей итерации — continue;
431     Вызывает Graphs.Add(Graph)
434 Возвращает Graphs
```

<a id="sym-1006439"></a>

## CreateOpNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 437 · function

```
UK2Node_PromotableOperator * CreateOpNode(const FName OpName,UEdGraph * Graph,const int32 AdditionalPins)
```

AST · строки 437–463

```
439 Если (!Graph)
441   Возвращает nullptr
445 Если (UBlueprintFunctionNodeSpawner* Spawner = FTypePromotion::GetOperatorSpawner(OpName))
448   Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
449   Объявляет — FVector2D SpawnLoc{};
450   Объявляет — UK2Node_PromotableOperator* NewOpNode = Cast<UK2Node_PromotableOperator>(Spawner->Invoke(Graph, Bindings, SpawnLoc));
451   Вызывает check(NewOpNode)
454   Цикл — for (int32 i = 0; i < AdditionalPins; ++i)
456     Вызывает NewOpNode->AddInputPin()
459   Возвращает NewOpNode
462 Возвращает nullptr
```

<a id="sym-1006440"></a>

## UBlueprintEditorLibrary::UpgradeOperatorNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 465 · function

```
void UBlueprintEditorLibrary::UpgradeOperatorNodes(UBlueprint * Blueprint)
```

AST · строки 465–592

```
467 Если (!Blueprint)
469   Завершает вызов без значения
472 Если (!TypePromoDebug::IsTypePromoEnabled())
474   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Type Promotion is not enabled! Cannot upgrade operator nodes. Set 'BP.TypePromo.IsEnabled' to true and try again.")
475   Завершает вызов без значения
478 Объявляет — TArray<UEdGraph*> AllGraphs;
479 Вызывает Blueprint->GetAllGraphs(AllGraphs)
480 Вызывает Blueprint->Modify()
486 Операция — struct FRestoreDefaultsHelper { FEdGraphPinType PinType {}; FString DefaultValue = TEXT(""); TObjectPtr<UObject> DefaultObject = nullptr; FText DefaultTextValue = FText::GetEmpty(); }
497 Объявляет — TMap<FName, FRestoreDefaultsHelper> PinTypeMap;
499 Перебор — for (UEdGraph* Graph : AllGraphs)
501   Вызывает check(Graph)
503   Вызывает Graph->Modify()
505   Цикл — for (int32 i = Graph->Nodes.Num() - 1; i >= 0; --i)
507     Вызывает PinTypeMap.Reset()
511     Если (UK2Node_CallFunction* OldOpNode = Cast<UK2Node_CallFunction>(Graph->Nodes[i]))
513       Объявляет — UFunction* Func = OldOpNode->GetTargetFunction();
514       Объявляет — UEdGraph* OwningGraph = OldOpNode->GetGraph();
515       Объявляет — const bool bHadAnyConnections = InternalBlueprintEditorLibrary::NodeHasAnyConnections(OldOpNode);
518       Вызывает ensure(OwningGraph == Graph)
521       Если (!FTypePromotion::IsFunctionPromotionReady(Func) || OldOpNode->IsA<UK2Node_PromotableOperator>())
523         Переходит к следующей итерации — continue;
527       Перебор — for (UEdGraphPin* Pin : OldOpNode->Pins)
529         Если (Pin->Direction == EGPD_Input && Pin->LinkedTo.IsEmpty())
531           Объявляет — FRestoreDefaultsHelper RestoreData;
532           Записывает в RestoreData.PinType значение Pin->PinType
533           Записывает в RestoreData.DefaultValue значение Pin->DefaultValue
534           Записывает в RestoreData.DefaultObject значение Pin->DefaultObject
535           Записывает в RestoreData.DefaultTextValue значение Pin->DefaultTextValue
537           Вызывает PinTypeMap.Add(Pin->GetFName(), RestoreData)
541       Объявляет — FName OpName = FTypePromotion::GetOpNameFromFunction(Func);
543       Объявляет — UK2Node_CommutativeAssociativeBinaryOperator* BinaryOpNode = Cast<UK2Node_CommutativeAssociativeBinaryOperator>(OldOpNode);
546       Объявляет — UK2Node_PromotableOperator* NewOpNode = CreateOpNode( OpName, OwningGraph, BinaryOpNode ? BinaryOpNode->GetNumberOfAdditionalInputs() : 0 );
554       Если (!NewOpNode)
556         Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Failed to spawn new operator node!")
557         Переходит к следующей итерации — continue;
560       Записывает в NewOpNode->NodePosX значение OldOpNode->NodePosX
561       Записывает в NewOpNode->NodePosY значение OldOpNode->NodePosY
563       Вызывает InternalBlueprintEditorLibrary::ReplaceOldNodeWithNew(OldOpNode, NewOpNode)
565       Перебор — for (const TPair<FName, FRestoreDefaultsHelper>& Pair : PinTypeMap)
567         Объявляет — const FRestoreDefaultsHelper& OldPinData = Pair.Value;
569         Если (UEdGraphPin* Pin = NewOpNode->FindPin(Pair.Key))
571           Если (NewOpNode->CanConvertPinType(Pin))
573             Вызывает NewOpNode->ConvertPinType(Pin, OldPinData.PinType)
574             Записывает в Pin->DefaultValue значение OldPinData.DefaultValue
575             Записывает в Pin->DefaultObject значение OldPinData.DefaultObject
576             Записывает в Pin->DefaultTextValue значение OldPinData.DefaultTextValue
585       Если (!bHadAnyConnections)
587         Вызывает NewOpNode->ResetNodeToWildcard()
```

<a id="sym-1006441"></a>

## UBlueprintEditorLibrary::CompileBlueprint

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 594 · function

```
bool UBlueprintEditorLibrary::CompileBlueprint(UBlueprint * Blueprint)
```

AST · строки 594–604

```
596 Если (!Blueprint)
598   Возвращает false
601 Объявляет — EBlueprintCompileOptions Flags = EBlueprintCompileOptions::SkipSave;
602 Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint, Flags)
603 Возвращает Blueprint->Status != BS_Error
```

<a id="sym-1006442"></a>

## UBlueprintEditorLibrary::AddFunctionGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 606 · function

```
UEdGraph * UBlueprintEditorLibrary::AddFunctionGraph(UBlueprint * Blueprint,const FString & FuncName)
```

AST · строки 606–638

```
608 Если (!Blueprint)
610   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Failed to add function graph, ensure that blueprint is not null!")
611   Возвращает nullptr
615 Объявляет — FName GraphName;
617 Если (FKismetNameValidator(Blueprint).IsValid(FuncName) == EValidatorResult::Ok)
619   Записывает в GraphName значение FName(*FuncName)
621 Иначе
623   Объявляет — static const FString NewFunctionString = TEXT("NewFunction");
624   Записывает в GraphName значение FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, !FuncName.IsEmpty() ? FuncName : NewFunctionString)
627 Вызывает Blueprint->Modify()
628 Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph( Blueprint, GraphName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass() );
635 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UFunction>(Blueprint, NewGraph, /* bIsUserCreated = */ true, /* SignatureFromObject = */ nullptr)
637 Возвращает NewGraph
```

<a id="sym-1006443"></a>

## UE::BlueprintEditorLibrary::Private::HasEventNodeFor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 645 · function

```
bool UE::BlueprintEditorLibrary::Private::HasEventNodeFor(UBlueprint * Blueprint,FName EventName)
```

AST · строки 645–671

```
647 Объявляет — TArray<UEdGraph*> AllGraphs;
648 Вызывает Blueprint->GetAllGraphs(AllGraphs)
649 Перебор — for (UEdGraph* Graph : AllGraphs)
651   Если (!Graph)
653     Переходит к следующей итерации — continue;
655   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
657     Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(Node))
659       Если (EventNode->CustomFunctionName == EventName)
661         Возвращает true
663       Если (EventNode->bOverrideFunction && EventNode->EventReference.GetMemberName() == EventName)
665         Возвращает true
670 Возвращает false
```

<a id="sym-1006444"></a>

## UE::BlueprintEditorLibrary::Private::CollectFunctionInfos

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 677 · function

```
TArray<FBlueprintFunctionInfo> UE::BlueprintEditorLibrary::Private::CollectFunctionInfos(UBlueprint * Blueprint,bool bWantEvents)
```

AST · строки 677–824

```
679 Объявляет — TArray<FBlueprintFunctionInfo> Result;
680 Если (!Blueprint || !Blueprint->ParentClass)
682   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint or missing parent class!")
683   Возвращает Result
688 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(Blueprint)
690 Объявляет — TSet<FName> Seen;
692 Объявляет — auto AddInherited = [&Result, &Seen, bWantEvents, Blueprint](UFunction* Function) { if (UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(Function) != bWantEvents) { return; } const FName FuncName = Function->GetFName(); if (Seen.Contains(FuncName)) { return; } Seen.Add(FuncName); FBlueprintFunctionInfo Info; Info.Name = FuncName; Info.Description = Function->GetToolTipText(); Info.bIsImplemented = bWantEvents ? HasEventNodeFor(Blueprint, FuncName) : (FindObject<UEdGraph>(Blueprint, *FuncName.ToString()) != nullptr); Result.Add(MoveTemp(Info)); };
715 Если (bWantEvents)
717   Объявляет — TArray<UEdGraph*> AllGraphs;
718   Вызывает Blueprint->GetAllGraphs(AllGraphs)
719   Перебор — for (UEdGraph* Graph : AllGraphs)
721     Если (!Graph)
723       Переходит к следующей итерации — continue;
725     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
727       Если (UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Node))
729         Объявляет — const FName Name = CustomEvent->CustomFunctionName;
730         Если (Name == NAME_None || Seen.Contains(Name))
732           Переходит к следующей итерации — continue;
734         Вызывает Seen.Add(Name)
736         Объявляет — FBlueprintFunctionInfo Info;
737         Записывает в Info.Name значение Name
738         Записывает в Info.Description значение CustomEvent->GetTooltipText()
739         Записывает в Info.bIsImplemented значение true
740         Вызывает Result.Add(MoveTemp(Info))
745 Иначе
747   Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
749     Если (!Graph)
751       Переходит к следующей итерации — continue;
753     Объявляет — const FName Name = Graph->GetFName();
754     Если (Seen.Contains(Name))
756       Переходит к следующей итерации — continue;
758     Вызывает Seen.Add(Name)
760     Объявляет — FBlueprintFunctionInfo Info;
761     Записывает в Info.Name значение Name
763     Записывает в Info.bIsImplemented значение true
764     Вызывает Result.Add(MoveTemp(Info))
768 Объявляет — UClass* const ParentClass = Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass->GetSuperClass() : *Blueprint->ParentClass;
773 Цикл — for (TFieldIterator<UFunction> FuncIt(ParentClass, EFieldIteratorFlags::IncludeSuper); FuncIt; ++FuncIt)
775   Объявляет — UFunction* Function = *FuncIt;
776   Если (UEdGraphSchema_K2::CanKismetOverrideFunction(Function) && !FObjectEditorUtils::IsFunctionHiddenFromClass(Function, ParentClass) && Blueprint->AllowFunctionOverride(Function))
780     Вызывает AddInherited(Function)
785 Перебор — for (const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
787   Объявляет — UClass* InterfaceClass = InterfaceDesc.Interface.Get();
788   Если (!InterfaceClass)
790     Переходит к следующей итерации — continue;
792   Цикл — for (TFieldIterator<UFunction> FuncIt(InterfaceClass, EFieldIteratorFlags::IncludeSuper); FuncIt; ++FuncIt)
794     Объявляет — UFunction* Function = *FuncIt;
795     Если (Function->GetFName() == UEdGraphSchema_K2::FN_ExecuteUbergraphBase)
797       Переходит к следующей итерации — continue;
799     Вызывает AddInherited(Function)
804 Цикл — for (UClass* TempClass = Blueprint->ParentClass; TempClass; TempClass = TempClass->GetSuperClass())
806   Перебор — for (const FImplementedInterface& Interface : TempClass->Interfaces)
808     Если (!Interface.Class)
810       Переходит к следующей итерации — continue;
812     Цикл — for (TFieldIterator<UFunction> FuncIt(Interface.Class, EFieldIteratorFlags::IncludeSuper); FuncIt; ++FuncIt)
814       Объявляет — UFunction* Function = *FuncIt;
815       Если (UEdGraphSchema_K2::CanKismetOverrideFunction(Function))
817         Вызывает AddInherited(Function)
823 Возвращает Result
```

<a id="sym-1006445"></a>

## UE::BlueprintEditorLibrary::Private::CollectFunctionInfos::__anon1bad36e70102

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 693 · function

```
UE::BlueprintEditorLibrary::Private::CollectFunctionInfos::__anon1bad36e70102(UFunction* Function)
```

Лямбда AST · строки 693–712

```
692 Захват лямбды — [&Result, &Seen, bWantEvents, Blueprint]
694 Если (UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(Function) != bWantEvents)
696   Завершает вызов без значения
698 Объявляет — const FName FuncName = Function->GetFName();
699 Если (Seen.Contains(FuncName))
701   Завершает вызов без значения
703 Вызывает Seen.Add(FuncName)
705 Объявляет — FBlueprintFunctionInfo Info;
706 Записывает в Info.Name значение FuncName
707 Записывает в Info.Description значение Function->GetToolTipText()
708 Записывает в Info.bIsImplemented значение bWantEvents ? HasEventNodeFor(Blueprint, FuncName) : (FindObject<UEdGraph>(Blueprint, *FuncName.ToString()) != nullptr)
711 Вызывает Result.Add(MoveTemp(Info))
```

<a id="sym-1006446"></a>

## UBlueprintEditorLibrary::ListFunctions

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 827 · function

```
TArray<FBlueprintFunctionInfo> UBlueprintEditorLibrary::ListFunctions(UBlueprint * Blueprint)
```

Возвращает результат UE::BlueprintEditorLibrary::Private::CollectFunctionInfos с аргументами Blueprint, /* bWantEvents = */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает UE::BlueprintEditorLibrary::Private::CollectFunctionInfos(Blueprint, /* bWantEvents = */ false)
```

<a id="sym-1006447"></a>

## UBlueprintEditorLibrary::ListEvents

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 832 · function

```
TArray<FBlueprintFunctionInfo> UBlueprintEditorLibrary::ListEvents(UBlueprint * Blueprint)
```

Возвращает результат UE::BlueprintEditorLibrary::Private::CollectFunctionInfos с аргументами Blueprint, /* bWantEvents = */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает UE::BlueprintEditorLibrary::Private::CollectFunctionInfos(Blueprint, /* bWantEvents = */ true)
```

<a id="sym-1006448"></a>

## UBlueprintEditorLibrary::AddFunctionOverride

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 837 · function

```
UEdGraph * UBlueprintEditorLibrary::AddFunctionOverride(UBlueprint * Blueprint,FName FunctionName)
```

AST · строки 837–885

```
839 Если (!Blueprint)
841   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
842   Возвращает nullptr
844 Если (FunctionName == NAME_None)
846   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid function name!")
847   Возвращает nullptr
850 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(Blueprint)
852 Объявляет — UFunction* OverrideFunc = nullptr;
853 Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(Blueprint, FunctionName, &OverrideFunc);
854 Если (!OverrideFuncClass || !OverrideFunc)
856   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Function '%ls' is not overridable on this Blueprint.", *FunctionName.ToString())
857   Возвращает nullptr
860 Если (UEdGraph* ExistingGraph = FindObject<UEdGraph>(Blueprint, *FunctionName.ToString()))
862   Возвращает ExistingGraph
867 Если (FBlueprintEditorUtils::FindOverrideForFunction(Blueprint, OverrideFuncClass, FunctionName))
869   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Function '%ls' is already overridden as an event node on this Blueprint. Remove the existing event node first.", *FunctionName.ToString())
872   Возвращает nullptr
875 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateOverrideFunctionGraph", "Create Override Function Graph"));
876 Вызывает Blueprint->Modify()
878 Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, FunctionName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
882 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(Blueprint, NewGraph, /*bIsUserCreated=*/false, OverrideFuncClass)
883 Вызывает NewGraph->Modify()
884 Возвращает NewGraph
```

<a id="sym-1006449"></a>

## UBlueprintEditorLibrary::AddEventOverride

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 887 · function

```
UK2Node_Event * UBlueprintEditorLibrary::AddEventOverride(UBlueprint * Blueprint,FName EventName,FIntPoint Position)
```

AST · строки 887–941

```
889 Если (!Blueprint)
891   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
892   Возвращает nullptr
894 Если (EventName == NAME_None)
896   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid event name!")
897   Возвращает nullptr
900 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(Blueprint)
902 Объявляет — UFunction* OverrideFunc = nullptr;
903 Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(Blueprint, EventName, &OverrideFunc);
904 Если (!OverrideFuncClass || !OverrideFunc)
906   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Event '%ls' is not overridable on this Blueprint.", *EventName.ToString())
907   Возвращает nullptr
909 Если (!UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(OverrideFunc))
911   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Function '%ls' is not event-shape and cannot be placed as an event node.", *EventName.ToString())
913   Возвращает nullptr
916 Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(Blueprint);
917 Если (!EventGraph)
919   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Blueprint '%ls' has no event graph.", *Blueprint->GetFriendlyName())
920   Возвращает nullptr
923 Если (UK2Node_Event* Existing = FBlueprintEditorUtils::FindOverrideForFunction(Blueprint, OverrideFuncClass, EventName))
925   Возвращает Existing
928 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateEventOverride", "Implement Event"));
929 Вызывает Blueprint->Modify()
931 Возвращает FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Event>( EventGraph, FVector2D(Position.X, Position.Y), EK2NewNodeFlags::SelectNewNode, [EventName, OverrideFuncClass](UK2Node_Event* NewInstance) { NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass); NewInstance->bOverrideFunction = true; } )
```

<a id="sym-1006450"></a>

## UBlueprintEditorLibrary::AddEventOverride::__anon1bad36e70202

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 936 · function

```
UBlueprintEditorLibrary::AddEventOverride::__anon1bad36e70202(UK2Node_Event* NewInstance)
```

Лямбда AST · строки 936–939

```
935 Захват лямбды — [EventName, OverrideFuncClass]
937 Вызывает NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass)
938 Записывает в NewInstance->bOverrideFunction значение true
```

<a id="sym-1006451"></a>

## UBlueprintEditorLibrary::RemoveFunctionGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 943 · function

```
void UBlueprintEditorLibrary::RemoveFunctionGraph(UBlueprint * Blueprint,FName FuncName)
```

AST · строки 943–972

```
945 Если (!Blueprint)
947   Завершает вызов без значения
951 Объявляет — UEdGraph* FunctionGraph = nullptr;
952 Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
954   Если (Graph->GetFName() == FuncName)
956     Записывает в FunctionGraph значение Graph
957     Выходит из ближайшего цикла или switch — break;
962 Если (FunctionGraph && FunctionGraph->bAllowDeletion)
964   Вызывает Blueprint->Modify()
965   Вызывает InternalBlueprintEditorLibrary::CloseOpenEditors(Blueprint)
966   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, FunctionGraph, EGraphRemoveFlags::MarkTransient)
968 Иначе
970   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Failed to remove function '%ls' on blueprint '%ls'!", *FuncName.ToString(), *Blueprint->GetFriendlyName())
```

<a id="sym-1006452"></a>

## UBlueprintEditorLibrary::RemoveUnusedNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 974 · function

```
void UBlueprintEditorLibrary::RemoveUnusedNodes(UBlueprint * Blueprint)
```

AST · строки 974–1022

```
976 Если (!Blueprint)
978   Завершает вызов без значения
981 Объявляет — TArray<UEdGraph*> AllGraphs;
982 Вызывает Blueprint->GetAllGraphs(AllGraphs)
983 Вызывает Blueprint->Modify()
985 Перебор — for (UEdGraph* Graph : AllGraphs)
988   Если (!Graph || FBlueprintEditorUtils::IsGraphReadOnly(Graph))
990     Переходит к следующей итерации — continue;
993   Вызывает Graph->Modify()
994   Объявляет — int32 NumNodesRemoved = 0;
996   Цикл — for (int32 i = Graph->Nodes.Num() - 1; i >= 0; --i)
998     Объявляет — UEdGraphNode* Node = Graph->Nodes[i];
1003     Если (Node->CanUserDeleteNode() && !Node->IsA<UAnimGraphNode_Base>() && !Node->IsA<UEdGraphNode_Comment>() && !InternalBlueprintEditorLibrary::NodeHasAnyConnections(Node))
1008       Вызывает Node->BreakAllNodeLinks()
1009       Вызывает Graph->RemoveNode(Node)
1010       Операция — ++NumNodesRemoved
1015   Если (NumNodesRemoved > 0)
1017     Вызывает Graph->NotifyGraphChanged()
1021 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1006453"></a>

## UBlueprintEditorLibrary::RemoveGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1024 · function

```
void UBlueprintEditorLibrary::RemoveGraph(UBlueprint * Blueprint,UEdGraph * Graph)
```

AST · строки 1024–1033

```
1026 Если (!Blueprint || !Graph)
1028   Завершает вызов без значения
1031 Вызывает InternalBlueprintEditorLibrary::CloseOpenEditors(Blueprint)
1032 Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, Graph, EGraphRemoveFlags::MarkTransient)
```

<a id="sym-1006454"></a>

## UBlueprintEditorLibrary::RenameGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1035 · function

```
void UBlueprintEditorLibrary::RenameGraph(UEdGraph * Graph,const FString & NewNameStr)
```

AST · строки 1035–1064

```
1037 Если (!Graph)
1039   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid graph given, failed to rename!")
1040   Завершает вызов без значения
1044 Объявляет — UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForGraph(Graph);
1045 Если (!BP)
1047   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Failed to find blueprint for graph!")
1048   Завершает вызов без значения
1051 Объявляет — FString ValidatedNewName;
1053 Если (FKismetNameValidator(BP).IsValid(NewNameStr) == EValidatorResult::Ok)
1055   Записывает в ValidatedNewName значение NewNameStr
1057 Иначе
1059   Объявляет — static const FString RenamedGraphString = TEXT("NewGraph");
1060   Записывает в ValidatedNewName значение FBlueprintEditorUtils::FindUniqueKismetName(BP, !NewNameStr.IsEmpty() ? NewNameStr : RenamedGraphString).ToString()
1063 Вызывает FBlueprintEditorUtils::RenameGraph(Graph, ValidatedNewName)
```

<a id="sym-1006455"></a>

## UBlueprintEditorLibrary::GetBlueprintAsset

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1066 · function

```
UBlueprint * UBlueprintEditorLibrary::GetBlueprintAsset(UObject * Object)
```

AST · строки 1066–1115

```
1068 Если (Object == nullptr)
1070   Возвращает nullptr
1073 Если (UBlueprint* BP = Cast<UBlueprint>(Object))
1075   Возвращает BP
1077 Иначе
1077   Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(Object))
1079     Возвращает Cast<UBlueprint>(Class->ClassGeneratedBy)
1082 Объявляет — UPackage* Package = nullptr;
1083 Если (Object->IsAsset() && Object->GetExternalPackage() == nullptr)
1085   Записывает в Package значение Object->GetPackage()
1087 Иначе
1089   Записывает в Package значение Cast<UPackage>(Object)
1092 Если (Package)
1095   Объявляет — TArray<UObject*> RootObjects;
1096   Вызывает GetObjectsWithOuter(Package, RootObjects, EGetObjectsFlags::None, RF_Transient, EInternalObjectFlags::Garbage)
1097   Перебор — for(UObject* Obj : RootObjects)
1099     Если (!Obj->HasAnyFlags(RF_Public))
1101       Переходит к следующей итерации — continue;
1104     Если (UBlueprint* InnerBP = Cast<UBlueprint>(Obj))
1106       Возвращает InnerBP
1108     Иначе
1108       Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(Obj))
1110         Возвращает Cast<UBlueprint>(Class->ClassGeneratedBy)
1114 Возвращает nullptr
```

<a id="sym-1006456"></a>

## UBlueprintEditorLibrary::GetBlueprintForClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1117 · function

```
UBlueprint * UBlueprintEditorLibrary::GetBlueprintForClass(UClass * Class,bool & bDoesClassHaveBlueprint)
```

AST · строки 1117–1131

```
1119 Записывает в bDoesClassHaveBlueprint значение false
1120 Если (!Class)
1122   Возвращает nullptr
1125 Если (UBlueprint* Result = Cast<UBlueprint>(Class->ClassGeneratedBy))
1127   Записывает в bDoesClassHaveBlueprint значение true
1128   Возвращает Result
1130 Возвращает nullptr
```

<a id="sym-1006457"></a>

## UBlueprintEditorLibrary::RefreshOpenEditorsForBlueprint

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1133 · function

```
void UBlueprintEditorLibrary::RefreshOpenEditorsForBlueprint(const UBlueprint * BP)
```

AST · строки 1133–1147

```
1136 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
1137 Перебор — for (TSharedRef<IBlueprintEditor>& Editor : BlueprintEditorModule.GetBlueprintEditors())
1139   Если (TSharedPtr<FBlueprintEditor> BPEditor = StaticCastSharedPtr<FBlueprintEditor>(Editor.ToSharedPtr()))
1141     Если (BPEditor->GetBlueprintObj() == BP)
1143       Вызывает BPEditor->RefreshEditors()
```

<a id="sym-1006458"></a>

## UBlueprintEditorLibrary::RefreshAllOpenBlueprintEditors

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1149 · function

```
void UBlueprintEditorLibrary::RefreshAllOpenBlueprintEditors()
```

AST · строки 1149–1156

```
1151 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
1152 Перебор — for (TSharedRef<IBlueprintEditor>& Editor : BlueprintEditorModule.GetBlueprintEditors())
1154   Вызывает Editor->RefreshEditors()
```

<a id="sym-1006459"></a>

## UBlueprintEditorLibrary::GetBlueprintParentClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1158 · function

```
UClass * UBlueprintEditorLibrary::GetBlueprintParentClass(const UBlueprint * Blueprint)
```

Выбирает возвращаемое выражение по условию Blueprint. При истинном условии вычисляется Blueprint->ParentClass, при ложном — nullptr.

AST · строки 1158–1161

```
1160 Возвращает Blueprint ? Blueprint->ParentClass : nullptr
```

<a id="sym-1006460"></a>

## UBlueprintEditorLibrary::ReparentBlueprint

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1163 · function

```
void UBlueprintEditorLibrary::ReparentBlueprint(UBlueprint * Blueprint,UClass * NewParentClass)
```

AST · строки 1163–1208

```
1165 Если (!Blueprint || !NewParentClass)
1167   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Failed to reparent blueprint!")
1168   Завершает вызов без значения
1171 Если (NewParentClass == Blueprint->ParentClass)
1173   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "'%ls' is already parented to class '%ls'!", *Blueprint->GetFriendlyName(), *NewParentClass->GetName())
1174   Завершает вызов без значения
1178 Если (!Blueprint->ParentClass || !NewParentClass->GetDefaultObject()->IsA(Blueprint->ParentClass))
1180   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "'%ls' class hierarchy is changing, there could be possible data loss!", *Blueprint->GetFriendlyName())
1183 Записывает в Blueprint->ParentClass значение NewParentClass
1185 Если (Blueprint->SimpleConstructionScript != nullptr)
1187   Вызывает Blueprint->SimpleConstructionScript->ValidateSceneRootNodes()
1190 Вызывает FBlueprintEditorUtils::RefreshAllNodes(Blueprint)
1191 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
1193 Объявляет — EBlueprintCompileOptions CompileOptions { EBlueprintCompileOptions::SkipSave | EBlueprintCompileOptions::UseDeltaSerializationDuringReinstancing | EBlueprintCompileOptions::SkipNewVariableDefaultsDetection };
1202 Если (GEditor && GEditor->PlayWorld != nullptr)
1204   Обновляет CompileOptions операцией |= с EBlueprintCompileOptions::IncludeCDOInReferenceReplacement
1207 Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint, CompileOptions)
```

<a id="sym-1006461"></a>

## UBlueprintEditorLibrary::GatherUnusedVariables

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1210 · function

```
bool UBlueprintEditorLibrary::GatherUnusedVariables(const UBlueprint * Blueprint,TArray<FProperty * > & OutProperties)
```

AST · строки 1210–1246

```
1212 Если (!Blueprint)
1214   Возвращает false
1217 Объявляет — bool bHasAtLeastOneVariableToCheck = false;
1219 Цикл — for (TFieldIterator<FProperty> PropertyIt(Blueprint->SkeletonGeneratedClass, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
1221   Объявляет — FProperty* Property = *PropertyIt;
1223   Объявляет — const bool bDelegateProp = Property->IsA(FDelegateProperty::StaticClass()) || Property->IsA(FMulticastDelegateProperty::StaticClass());
1224   Объявляет — const bool bShouldShowProp = (!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintVisible) && !bDelegateProp);
1226   Если (bShouldShowProp)
1228     Записывает в bHasAtLeastOneVariableToCheck значение true
1229     Объявляет — FName VarName = Property->GetFName();
1231     Объявляет — const int32 VarInfoIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VarName);
1232     Объявляет — const bool bHasVarInfo = (VarInfoIndex != INDEX_NONE);
1234     Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property);
1235     Объявляет — bool bIsTimeline = ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(UTimelineComponent::StaticClass());
1238     Если (!bIsTimeline && bHasVarInfo && !FBlueprintEditorUtils::IsVariableUsed(Blueprint, VarName))
1240       Вызывает OutProperties.Add(Property)
1245 Возвращает bHasAtLeastOneVariableToCheck
```

<a id="sym-1006462"></a>

## UBlueprintEditorLibrary::RemoveUnusedVariables

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1248 · function

```
int32 UBlueprintEditorLibrary::RemoveUnusedVariables(UBlueprint * Blueprint)
```

AST · строки 1248–1288

```
1250 Если (!Blueprint)
1252   Возвращает 0
1256 Объявляет — TArray<FProperty*> VariableProperties;
1257 Вызывает UBlueprintEditorLibrary::GatherUnusedVariables(Blueprint, VariableProperties)
1260 Если (VariableProperties.Num() == 0)
1262   Возвращает 0
1266 Объявляет — TArray<FName> VariableNames;
1267 Объявляет — FString PropertyList;
1268 Вызывает VariableNames.Reserve(VariableProperties.Num())
1269 Цикл — for (int32 Index = 0; Index < VariableProperties.Num(); ++Index)
1271   Вызывает VariableNames.Add(VariableProperties[Index]->GetFName())
1272   Если (PropertyList.IsEmpty())
1274     Записывает в PropertyList значение UEditorEngine::GetFriendlyName(VariableProperties[Index])
1276   Иначе
1278     Обновляет PropertyList операцией += с FString::Printf(TEXT(", %s"), *UEditorEngine::GetFriendlyName(VariableProperties[Index]))
1282 Объявляет — const int32 NumRemovedVars = VariableNames.Num();
1284 Вызывает FBlueprintEditorUtils::BulkRemoveMemberVariables(Blueprint, VariableNames)
1286 Вызывает UE_LOGF(LogBlueprintEditorLib, Log, "The following variable(s) were deleted successfully: %ls.", *PropertyList)
1287 Возвращает NumRemovedVars
```

<a id="sym-1006463"></a>

## UBlueprintEditorLibrary::GeneratedClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1290 · function

```
UClass * UBlueprintEditorLibrary::GeneratedClass(UBlueprint * BlueprintObj)
```

AST · строки 1290–1302

```
1292 Если (BlueprintObj)
1294   Если (BlueprintObj->GeneratedClass == nullptr)
1296     Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Blueprint %ls does not have a generated class - consider compiling it", *BlueprintObj->GetPathName())
1297     Возвращает nullptr
1299   Возвращает BlueprintObj->GeneratedClass->GetAuthoritativeClass()
1301 Возвращает nullptr
```

<a id="sym-1006464"></a>

## UBlueprintEditorLibrary::ChangeMemberVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1304 · function

```
void UBlueprintEditorLibrary::ChangeMemberVariableType(UBlueprint * Blueprint,const FName & VariableName,const FEdGraphPinType & NewType)
```

AST · строки 1304–1403

```
1306 Если (!Blueprint)
1308   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1309   Завершает вызов без значения
1312 Если (VariableName == NAME_None)
1314   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1315   Завершает вызов без значения
1318 Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VariableName);
1319 Если (VarIndex == INDEX_NONE)
1321   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Could not find variable: {VariableName}", VariableName)
1322   Завершает вызов без значения
1325 Если (NewType == FEdGraphPinType())
1327   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Cannot change variable {VariableName} to unspecfied type", VariableName)
1328   Завершает вызов без значения
1331 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1332 Объявляет — FBPVariableDescription& Variable = Blueprint->NewVariables[VarIndex];
1335 Если (Variable.VarType == NewType)
1337   Вызывает UE_LOGFMT( LogBlueprintEditorLib, Warning, "Variable {VariableName} is already of type {VariableType} - no action performed", VariableName, UBlueprintEditorLibrary::PinTypeToJsonSchema(Variable.VarType, Blueprint->GeneratedClass))
1341   Завершает вызов без значения
1344 Вызывает Blueprint->Modify()
1345 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1347 Если ((NewType.PinCategory == UEdGraphSchema_K2::PC_Object) || (NewType.PinCategory == UEdGraphSchema_K2::PC_Interface))
1351   Если (NewType.PinSubCategoryObject.IsValid())
1353     Объявляет — const UClass* ClassObject = Cast<UClass>(NewType.PinSubCategoryObject.Get());
1354     Вызывает check(ClassObject != nullptr)
1356     Если (ClassObject->IsChildOf(AActor::StaticClass()))
1360       Обновляет Variable.PropertyFlags операцией |= с CPF_DisableEditOnTemplate
1362     Иначе
1366       Обновляет Variable.PropertyFlags операцией &= с ~(CPF_DisableEditOnTemplate)
1370 Иначе
1374   Обновляет Variable.PropertyFlags операцией &= с ~(CPF_DisableEditOnTemplate)
1377 Объявляет — const bool bBecameBoolean = Variable.VarType.PinCategory != UEdGraphSchema_K2::PC_Boolean && NewType.PinCategory == UEdGraphSchema_K2::PC_Boolean;
1379 Объявляет — const bool bBecameNotBoolean = Variable.VarType.PinCategory == UEdGraphSchema_K2::PC_Boolean && NewType.PinCategory != UEdGraphSchema_K2::PC_Boolean;
1381 Если (bBecameBoolean || bBecameNotBoolean)
1383   Записывает в Variable.FriendlyName значение FName::NameToDisplayString(Variable.VarName.ToString(), bBecameBoolean)
1386 Записывает в Variable.VarType значение NewType
1390 Если ((Variable.VarType.IsSet() || Variable.VarType.IsMap()) && (Variable.RepNotifyFunc != NAME_None || Variable.PropertyFlags & CPF_Net || Variable.PropertyFlags & CPF_RepNotify))
1393   Вызывает UE_LOGFMT( LogBlueprintEditorLib, Warning, "Maps and sets cannot be replicated - {0} has had its replication settings cleared", VariableName)
1398   Обновляет Variable.PropertyFlags операцией &= с ~CPF_Net
1399   Обновляет Variable.PropertyFlags операцией &= с ~CPF_RepNotify
1400   Записывает в Variable.RepNotifyFunc значение NAME_None
1401   Записывает в Variable.ReplicationCondition значение COND_None
```

<a id="sym-1006465"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableExposeOnSpawn

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1405 · function

```
void UBlueprintEditorLibrary::SetBlueprintVariableExposeOnSpawn(UBlueprint * Blueprint,const FName & VariableName,bool bExposeOnSpawn)
```

AST · строки 1405–1427

```
1407 Если (!Blueprint)
1409   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1410   Завершает вызов без значения
1413 Если (VariableName == NAME_None)
1415   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1416   Завершает вызов без значения
1419 Если (bExposeOnSpawn)
1421   Вызывает FBlueprintEditorUtils::SetBlueprintVariableMetaData(Blueprint, VariableName, NULL, FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true"))
1423 Иначе
1425   Вызывает FBlueprintEditorUtils::RemoveBlueprintVariableMetaData(Blueprint, VariableName, NULL, FBlueprintMetadata::MD_ExposeOnSpawn)
```

<a id="sym-1006466"></a>

## UBlueprintEditorLibrary::CreateBlueprintAssetWithParent

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1429 · function

```
UBlueprint * UBlueprintEditorLibrary::CreateBlueprintAssetWithParent(const FString & AssetPath,UClass * ParentClass)
```

AST · строки 1429–1500

```
1431 Если (!ParentClass)
1433   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Cannot create a blueprint asset with null parent class")
1434   Возвращает nullptr
1439 Объявляет — const bool bIsFunctionLibrary = ParentClass->IsChildOf(UBlueprintFunctionLibrary::StaticClass());
1440 Объявляет — const bool bIsValidFunctionLibrary = bIsFunctionLibrary && (ParentClass->Children == nullptr && ParentClass->HasAnyClassFlags(CLASS_Native));
1441 Если (bIsFunctionLibrary && !bIsValidFunctionLibrary)
1443   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Cannot create a blueprint asset from a function library: {ClassPath}", ParentClass->GetPathName())
1444   Возвращает nullptr
1448 Если (!bIsValidFunctionLibrary && !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass))
1450   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Not allowed to create blueprint for class: {ClassPath} - is it Blueprintable or IsBlueprintBase?", ParentClass->GetPathName())
1451   Возвращает nullptr
1455 Если (ParentClass->HasAnyClassFlags(CLASS_Interface))
1457   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Cannot create a blueprint asset from an interface: {ClassPath}", ParentClass->GetPathName())
1458   Возвращает nullptr
1461 Объявляет — const FString PackageName = UPackageTools::SanitizePackageName(AssetPath);
1462 Объявляет — UPackage* Existing = FindObject<UPackage>(nullptr, *PackageName);
1463 Если (Existing)
1465   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Cannot create a blueprint asset because an asset with this name already exists: {PackageName}", PackageName)
1466   Возвращает nullptr
1469 Объявляет — UPackage* Pkg = CreatePackage(*PackageName);
1470 Если (!Pkg)
1472   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Create Package Failed: {PackageName}", PackageName)
1473   Возвращает nullptr
1476 Объявляет — FName BPName = FPackageName::GetShortFName(PackageName);
1478 Объявляет — UClass* BlueprintClass = nullptr;
1479 Объявляет — UClass* BlueprintGeneratedClass = nullptr;
1480 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
1481 Вызывает KismetCompilerModule.GetBlueprintTypesForClass(ParentClass, BlueprintClass, BlueprintGeneratedClass)
1483 Объявляет — UBlueprint* BP = FKismetEditorUtilities::CreateBlueprint( ParentClass, Pkg, BPName, bIsFunctionLibrary ? BPTYPE_FunctionLibrary : BPTYPE_Normal, BlueprintClass, BlueprintGeneratedClass);
1490 Вызывает ensure(BP)
1492 Вызывает Pkg->SetAssetAccessSpecifier(EAssetAccessSpecifier::Public)
1495 Вызывает FAssetRegistryModule::AssetCreated(BP)
1498 Вызывает Pkg->MarkPackageDirty()
1499 Возвращает BP
```

<a id="sym-1006467"></a>

## UBlueprintEditorLibrary::ListGraphNames

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1502 · function

```
void UBlueprintEditorLibrary::ListGraphNames(const UBlueprint * Blueprint,TArray<FName> & OutGraphNames)
```

AST · строки 1502–1520

```
1504 Если (!IsValid(Blueprint))
1506   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Invalid blueprint has no graphs")
1507   Завершает вызов без значения
1510 Объявляет — TArray<UEdGraph*> Graphs;
1511 Вызывает Blueprint->GetAllGraphs(Graphs)
1512 Перебор — for(UEdGraph* Graph : Graphs)
1514   Если (!IsValid(Graph) || Graph->HasAnyFlags(RF_Transient))
1516     Переходит к следующей итерации — continue;
1518   Вызывает OutGraphNames.Add(Graph->GetFName())
```

<a id="sym-1006468"></a>

## UBlueprintEditorLibrary::ListMemberVariableNames

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1522 · function

```
void UBlueprintEditorLibrary::ListMemberVariableNames(const UBlueprint * Blueprint,TArray<FString> & OutMemberVariableNames,bool bIncludeInheritedMembers)
```

AST · строки 1522–1544

```
1524 Если (!IsValid(Blueprint))
1526   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Invalid blueprint has no member variables")
1527   Завершает вызов без значения
1531 Перебор — for (const FBPVariableDescription& VarDesc : Blueprint->NewVariables)
1533   Вызывает OutMemberVariableNames.Add(VarDesc.VarName.ToString())
1536 Если (bIncludeInheritedMembers)
1538   Вызывает InternalBlueprintEditorLibrary::ForEachInheritedVariable(Blueprint, [&OutMemberVariableNames](const UClass* Class, const FProperty* P, const FBPVariableDescription* D) { OutMemberVariableNames.Add(InternalBlueprintEditorLibrary::GetVariableFullName(Class, P, D)); return true; // we want all variables })
```

<a id="sym-1006469"></a>

## UBlueprintEditorLibrary::ListMemberVariableNames::__anon1bad36e70302

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1539 · function

```
UBlueprintEditorLibrary::ListMemberVariableNames::__anon1bad36e70302(const UClass* Class, const FProperty* P, const FBPVariableDescription* D)
```

Лямбда AST · строки 1539–1542

```
1538 Захват лямбды — [&OutMemberVariableNames]
1540 Вызывает OutMemberVariableNames.Add(InternalBlueprintEditorLibrary::GetVariableFullName(Class, P, D))
1541 Возвращает true
```

<a id="sym-1006470"></a>

## UBlueprintEditorLibrary::GetMemberVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1546 · function

```
TOptional<FEdGraphPinType> UBlueprintEditorLibrary::GetMemberVariableType(const UBlueprint * Blueprint,const FString & MemberVariableName)
```

AST · строки 1546–1623

```
1548 Если (!IsValid(Blueprint))
1550   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Invalid blueprint has no member variables")
1551   Возвращает {}
1555 Перебор — for (const FBPVariableDescription& VarDesc : Blueprint->NewVariables)
1557   Если (VarDesc.VarName.ToString().Equals(MemberVariableName))
1559     Возвращает VarDesc.VarType
1564 Объявляет — TOptional<FEdGraphPinType> Result;
1565 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1566 Вызывает InternalBlueprintEditorLibrary::ForEachInheritedVariable(Blueprint, [&Result, &MemberVariableName, Schema](const UClass* Class, const FProperty* P, const FBPVariableDescription* D) { const FString MemberPath = InternalBlueprintEditorLibrary::GetVariableFullName(Class, P, D); if(MemberPath.Equals(MemberVariableName)) { FEdGraphPinType PinType; if(InternalBlueprintEditorLibrary::GetVariableType(P, D, PinType)) { Result = PinType; return false; // done, matched } } return true; // keep searching })
1580 Если (Result.IsSet())
1582   Возвращает Result
1585 Перебор — for (const FBPVariableDescription& VarDesc : Blueprint->NewVariables)
1587   Если (VarDesc.VarName.ToString().Equals(MemberVariableName, ESearchCase::IgnoreCase))
1589     Возвращает VarDesc.VarType
1592 Если (Result.IsSet())
1594   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Case ignored to match member name - use a fully qualifed name to find inherited values unambiguously: {MemberName}", MemberVariableName)
1595   Возвращает Result
1600 Вызывает InternalBlueprintEditorLibrary::ForEachInheritedVariable(Blueprint, [&Result, &MemberVariableName, Schema](const UClass* Class, const FProperty* P, const FBPVariableDescription* D) { FString MemberName = InternalBlueprintEditorLibrary::GetVariableShortName(P, D); if(MemberName.Equals( MemberVariableName, ESearchCase::IgnoreCase)) { FEdGraphPinType PinType; if(InternalBlueprintEditorLibrary::GetVariableType(P, D, PinType)) { Result = PinType; return false; // done, matched } } return true; // keep searching })
1614 Если (Result.IsSet())
1616   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Short name matched inherited variable - consider fully qualifying the name: {MemberVariableName}", MemberVariableName)
1617   Возвращает Result
1621 Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Could not find a match for: {MemberVariableName}", MemberVariableName)
1622 Возвращает {}
```

<a id="sym-1006471"></a>

## UBlueprintEditorLibrary::GetMemberVariableType::__anon1bad36e70402

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1567 · function

```
UBlueprintEditorLibrary::GetMemberVariableType::__anon1bad36e70402(const UClass* Class, const FProperty* P, const FBPVariableDescription* D)
```

Лямбда AST · строки 1567–1579

```
1566 Захват лямбды — [&Result, &MemberVariableName, Schema]
1568 Объявляет — const FString MemberPath = InternalBlueprintEditorLibrary::GetVariableFullName(Class, P, D);
1569 Если (MemberPath.Equals(MemberVariableName))
1571   Объявляет — FEdGraphPinType PinType;
1572   Если (InternalBlueprintEditorLibrary::GetVariableType(P, D, PinType))
1574     Записывает в Result значение PinType
1575     Возвращает false
1578 Возвращает true
```

<a id="sym-1006472"></a>

## UBlueprintEditorLibrary::GetMemberVariableType::__anon1bad36e70502

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1601 · function

```
UBlueprintEditorLibrary::GetMemberVariableType::__anon1bad36e70502(const UClass* Class, const FProperty* P, const FBPVariableDescription* D)
```

Лямбда AST · строки 1601–1613

```
1600 Захват лямбды — [&Result, &MemberVariableName, Schema]
1602 Объявляет — FString MemberName = InternalBlueprintEditorLibrary::GetVariableShortName(P, D);
1603 Если (MemberName.Equals( MemberVariableName, ESearchCase::IgnoreCase))
1605   Объявляет — FEdGraphPinType PinType;
1606   Если (InternalBlueprintEditorLibrary::GetVariableType(P, D, PinType))
1608     Записывает в Result значение PinType
1609     Возвращает false
1612 Возвращает true
```

<a id="sym-1006473"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableExposeToCinematics

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1625 · function

```
void UBlueprintEditorLibrary::SetBlueprintVariableExposeToCinematics(UBlueprint * Blueprint,const FName & VariableName,bool bExposeToCinematics)
```

AST · строки 1625–1640

```
1627 Если (!Blueprint)
1629   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1630   Завершает вызов без значения
1633 Если (VariableName == NAME_None)
1635   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1636   Завершает вызов без значения
1639 Вызывает FBlueprintEditorUtils::SetInterpFlag(Blueprint, VariableName, bExposeToCinematics)
```

<a id="sym-1006474"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableInstanceEditable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1642 · function

```
void UBlueprintEditorLibrary::SetBlueprintVariableInstanceEditable(UBlueprint * Blueprint,const FName & VariableName,bool bInstanceEditable)
```

AST · строки 1642–1657

```
1644 Если (!Blueprint)
1646   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1647   Завершает вызов без значения
1650 Если (VariableName == NAME_None)
1652   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1653   Завершает вызов без значения
1656 Вызывает FBlueprintEditorUtils::SetBlueprintOnlyEditableFlag(Blueprint, VariableName, !bInstanceEditable)
```

<a id="sym-1006475"></a>

## UBlueprintEditorLibrary::GetBlueprintVariableReplication

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1659 · function

```
EBlueprintVariableReplication UBlueprintEditorLibrary::GetBlueprintVariableReplication(UBlueprint * Blueprint,const FName & VariableName)
```

AST · строки 1659–1690

```
1662 Если (!Blueprint)
1664   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1665   Возвращает EBlueprintVariableReplication::None
1668 Если (VariableName == NAME_None)
1670   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1671   Возвращает EBlueprintVariableReplication::None
1674 Объявляет — const uint64* PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(Blueprint, VariableName);
1675 Если (!PropFlagPtr)
1677   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Variable '%ls' not found in Blueprint.", *VariableName.ToString())
1678   Возвращает EBlueprintVariableReplication::None
1681 Если (!(*PropFlagPtr & CPF_Net))
1683   Возвращает EBlueprintVariableReplication::None
1686 Объявляет — const FName RepNotifyFunc = FBlueprintEditorUtils::GetBlueprintVariableRepNotifyFunc(Blueprint, VariableName);
1687 Возвращает (RepNotifyFunc != NAME_None) ? EBlueprintVariableReplication::RepNotify : EBlueprintVariableReplication::Replicated
```

<a id="sym-1006476"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableReplication

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1692 · function

```
void UBlueprintEditorLibrary::SetBlueprintVariableReplication(UBlueprint * Blueprint,const FName & VariableName,EBlueprintVariableReplication Replication)
```

AST · строки 1692–1756

```
1695 Если (!Blueprint)
1697   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1698   Завершает вызов без значения
1701 Если (VariableName == NAME_None)
1703   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1704   Завершает вызов без значения
1707 Объявляет — uint64* PropFlagPtr = FBlueprintEditorUtils::GetBlueprintVariablePropertyFlags(Blueprint, VariableName);
1708 Если (!PropFlagPtr)
1710   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Variable '%ls' not found in Blueprint.", *VariableName.ToString())
1711   Завершает вызов без значения
1714 Выбор ветви — switch (Replication)
1716   Ветка EBlueprintVariableReplication::None
1717     Обновляет *PropFlagPtr операцией &= с ~CPF_Net
1718     Обновляет *PropFlagPtr операцией &= с ~CPF_RepNotify
1719     Вызывает FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc(Blueprint, VariableName, NAME_None)
1721     Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, VariableName);
1722     Если (VarIndex != INDEX_NONE)
1724       Записывает в Blueprint->NewVariables[VarIndex].ReplicationCondition значение COND_None
1727     Выходит из ближайшего цикла или switch — break;
1729   Ветка EBlueprintVariableReplication::Replicated
1730     Обновляет *PropFlagPtr операцией |= с CPF_Net
1731     Обновляет *PropFlagPtr операцией &= с ~CPF_RepNotify
1732     Вызывает FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc(Blueprint, VariableName, NAME_None)
1733     Выходит из ближайшего цикла или switch — break;
1735   Ветка EBlueprintVariableReplication::RepNotify
1737     Обновляет *PropFlagPtr операцией |= с CPF_Net
1738     Объявляет — const FString NewFuncName = FString::Printf(TEXT("OnRep_%s"), *VariableName.ToString());
1739     Объявляет — UEdGraph* FuncGraph = FindObject<UEdGraph>(Blueprint, *NewFuncName);
1740     Если (!FuncGraph)
1742       Записывает в FuncGraph значение FBlueprintEditorUtils::CreateNewGraph( Blueprint, FName(*NewFuncName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
1744       Вызывает FBlueprintEditorUtils::AddFunctionGraph<UClass>(Blueprint, FuncGraph, false, nullptr)
1746     Если (FuncGraph)
1748       Вызывает FBlueprintEditorUtils::SetBlueprintVariableRepNotifyFunc(Blueprint, VariableName, FName(*NewFuncName))
1749       Обновляет *PropFlagPtr операцией |= с CPF_RepNotify
1752     Выходит из ближайшего цикла или switch — break;
1755 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-1006477"></a>

## UBlueprintEditorLibrary::GetBlueprintVariableCategory

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1758 · function

```
FText UBlueprintEditorLibrary::GetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VariableName)
```

AST · строки 1758–1773

```
1760 Если (!Blueprint)
1762   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1763   Возвращает FText::GetEmpty()
1766 Если (VariableName == NAME_None)
1768   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1769   Возвращает FText::GetEmpty()
1772 Возвращает FBlueprintEditorUtils::GetBlueprintVariableCategory(Blueprint, VariableName, nullptr)
```

<a id="sym-1006478"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableCategory

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1775 · function

```
void UBlueprintEditorLibrary::SetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VariableName,const FText & NewCategory)
```

AST · строки 1775–1790

```
1777 Если (!Blueprint)
1779   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid Blueprint!")
1780   Завершает вызов без значения
1783 Если (VariableName == NAME_None)
1785   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Invalid variable name!")
1786   Завершает вызов без значения
1789 Вызывает FBlueprintEditorUtils::SetBlueprintVariableCategory(Blueprint, VariableName, nullptr, NewCategory)
```

<a id="sym-1006479"></a>

## UBlueprintEditorLibrary::GetCommentText

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1792 · function

```
FString UBlueprintEditorLibrary::GetCommentText(const UEdGraphNode_Comment * CommentNode)
```

AST · строки 1792–1796

```
1794 Если (!CommentNode)
1794   Возвращает FString()
1795 Возвращает CommentNode->NodeComment
```

<a id="sym-1006480"></a>

## UBlueprintEditorLibrary::SetCommentText

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1798 · function

```
void UBlueprintEditorLibrary::SetCommentText(UEdGraphNode_Comment * CommentNode,const FString & NewText)
```

AST · строки 1798–1807

```
1800 Если (!CommentNode)
1800   Завершает вызов без значения
1801 Вызывает CommentNode->Modify()
1802 Записывает в CommentNode->NodeComment значение NewText
1803 Если (UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForNode(CommentNode))
1805   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-1006481"></a>

## UBlueprintEditorLibrary::GetCommentColor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1809 · function

```
FLinearColor UBlueprintEditorLibrary::GetCommentColor(const UEdGraphNode_Comment * CommentNode)
```

AST · строки 1809–1813

```
1811 Если (!CommentNode)
1811   Возвращает FLinearColor::White
1812 Возвращает CommentNode->CommentColor
```

<a id="sym-1006482"></a>

## UBlueprintEditorLibrary::SetCommentColor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1815 · function

```
void UBlueprintEditorLibrary::SetCommentColor(UEdGraphNode_Comment * CommentNode,FLinearColor Color)
```

AST · строки 1815–1824

```
1817 Если (!CommentNode)
1817   Завершает вызов без значения
1818 Вызывает CommentNode->Modify()
1819 Записывает в CommentNode->CommentColor значение Color
1820 Если (UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForNode(CommentNode))
1822   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-1006483"></a>

## UBlueprintEditorLibrary::GetNodesInComment

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1826 · function

```
TArray<UK2Node * > UBlueprintEditorLibrary::GetNodesInComment(const UEdGraphNode_Comment * CommentNode)
```

AST · строки 1826–1835

```
1828 Объявляет — TArray<UK2Node*> Result;
1829 Если (!CommentNode)
1829   Возвращает Result
1830 Перебор — for (UObject* Obj : CommentNode->GetNodesUnderComment())
1832   Если (UK2Node* K2Node = Cast<UK2Node>(Obj))
1832     Вызывает Result.Add(K2Node)
1834 Возвращает Result
```

<a id="sym-1006484"></a>

## UBlueprintEditorLibrary::GetNodeSize

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1837 · function

```
FVector2D UBlueprintEditorLibrary::GetNodeSize(const UEdGraphNode * Node)
```

AST · строки 1837–1843

```
1839 Если (!Node)
1839   Возвращает FVector2D::ZeroVector
1840 Объявляет — const float W = Node->NodeWidth > 0 ? Node->NodeWidth : UEdGraphSchema_K2::EstimateNodeWidth(Node);
1841 Объявляет — const float H = Node->NodeHeight > 0 ? Node->NodeHeight : UEdGraphSchema_K2::EstimateNodeHeight(const_cast<UEdGraphNode*>(Node));
1842 Возвращает FVector2D(W, H)
```

<a id="sym-1006485"></a>

## UBlueprintEditorLibrary::Generic_AddMemberVariableWithValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1845 · function

```
bool UBlueprintEditorLibrary::Generic_AddMemberVariableWithValue(UBlueprint * Blueprint,FName MemberName,const uint8 * DefaultValuePtr,const FProperty * DefaultValueProp)
```

AST · строки 1845–1871

```
1847 Если (!Blueprint)
1849   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Attempted to add member variable to null blueprint")
1850   Возвращает false
1853 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1854 Объявляет — FEdGraphPinType PinType;
1855 Если ( !Schema->ConvertPropertyToPinType(DefaultValueProp, PinType) )
1857   Возвращает false
1860 Объявляет — FString ValueAsString;
1861 Объявляет — bool bGotDefaultValue = DefaultValueProp->ExportText_Direct(ValueAsString, DefaultValuePtr, DefaultValuePtr, nullptr, PPF_None);
1862 Если (!bGotDefaultValue)
1864   Вызывает UE_LOGFMT(LogBlueprintEditorLib, Warning, "Could not export the provided default value, variable {0} added to {1} will have incorrect default", MemberName, Blueprint->GetPathName())
1869 Объявляет — FName VarName = FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, MemberName.ToString(), Blueprint->SkeletonGeneratedClass);
1870 Возвращает FBlueprintEditorUtils::AddMemberVariable(Blueprint, VarName, PinType, ValueAsString)
```

<a id="sym-1006486"></a>

## DEFINE_FUNCTION

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1873 · function

```
DEFINE_FUNCTION(UBlueprintEditorLibrary::execAddMemberVariableWithValue)
```

AST · строки 1873–1893

```
1875 Вызывает P_GET_OBJECT(UBlueprint, Blueprint)
1876 Вызывает P_GET_PROPERTY(FNameProperty, MemberName)
1878 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
1879 Объявляет — const FProperty* DefaultValueProp = Stack.MostRecentProperty;
1880 Объявляет — const uint8* DefaultValuePtr = Stack.MostRecentPropertyAddress;
1881 Операция — P_FINISH
1883 Если (!DefaultValueProp || !DefaultValuePtr)
1885   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("AddMemberVariable_MissingValue", "Failed to resolve default value and property type from AddMemberVariable.") );
1889   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
1892 Записывает в *(bool*)RESULT_PARAM значение P_THIS->Generic_AddMemberVariableWithValue(Blueprint, MemberName, DefaultValuePtr, DefaultValueProp)
```

<a id="sym-1006487"></a>

## UBlueprintEditorLibrary::AddMemberVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1895 · function

```
bool UBlueprintEditorLibrary::AddMemberVariable(UBlueprint * Blueprint,FName MemberName,const FEdGraphPinType & VariableType)
```

AST · строки 1895–1907

```
1897 Если (!Blueprint)
1899   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Attempted to add member variable to null blueprint")
1900   Возвращает false
1903 Возвращает FBlueprintEditorUtils::AddMemberVariable( Blueprint, FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, MemberName.ToString(), Blueprint->SkeletonGeneratedClass), VariableType)
```

<a id="sym-1006488"></a>

## UBlueprintEditorLibrary::AddEventDispatcher

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1909 · function

```
bool UBlueprintEditorLibrary::AddEventDispatcher(UBlueprint * Blueprint,FName Name)
```

AST · строки 1909–1957

```
1911 Если (!::IsValid(Blueprint) || Name == NAME_None)
1913   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcher: invalid Blueprint or empty name")
1914   Возвращает false
1917 Если (FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, Name) != INDEX_NONE)
1919   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcher: name '%ls' is already in use on '%ls'", *Name.ToString(), *Blueprint->GetPathName())
1922   Возвращает false
1925 Вызывает Blueprint->Modify()
1927 Объявляет — FEdGraphPinType DelegateType;
1928 Записывает в DelegateType.PinCategory значение UEdGraphSchema_K2::PC_MCDelegate
1929 Если (!FBlueprintEditorUtils::AddMemberVariable(Blueprint, Name, DelegateType))
1931   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcher: AddMemberVariable failed for '%ls' on '%ls'", *Name.ToString(), *Blueprint->GetPathName())
1934   Возвращает false
1937 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
1938 Объявляет — UEdGraph* SignatureGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, Name, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
1939 Если (!SignatureGraph)
1941   Вызывает FBlueprintEditorUtils::RemoveMemberVariable(Blueprint, Name)
1942   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcher: failed to create signature graph for '%ls'", *Name.ToString())
1944   Возвращает false
1947 Записывает в SignatureGraph->bEditable значение false
1948 Вызывает K2Schema->CreateDefaultNodesForGraph(*SignatureGraph)
1949 Вызывает K2Schema->CreateFunctionGraphTerminators(*SignatureGraph, (UClass*)nullptr)
1950 Вызывает K2Schema->AddExtraFunctionFlags(SignatureGraph, FUNC_BlueprintCallable | FUNC_BlueprintEvent | FUNC_Public)
1951 Вызывает K2Schema->MarkFunctionEntryAsEditable(SignatureGraph, true)
1953 Вызывает Blueprint->DelegateSignatureGraphs.Add(SignatureGraph)
1954 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1956 Возвращает true
```

<a id="sym-1006489"></a>

## UBlueprintEditorLibrary::RemoveEventDispatcher

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1959 · function

```
bool UBlueprintEditorLibrary::RemoveEventDispatcher(UBlueprint * Blueprint,FName Name)
```

AST · строки 1959–1997

```
1961 Если (!::IsValid(Blueprint) || Name == NAME_None)
1963   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcher: invalid Blueprint or empty name")
1964   Возвращает false
1967 Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, Name);
1968 Если (VarIndex == INDEX_NONE)
1970   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcher: no dispatcher named '%ls' on '%ls'", *Name.ToString(), *Blueprint->GetPathName())
1973   Возвращает false
1976 Если (Blueprint->NewVariables[VarIndex].VarType.PinCategory != UEdGraphSchema_K2::PC_MCDelegate)
1978   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcher: '%ls' is not an event dispatcher", *Name.ToString())
1980   Возвращает false
1983 Вызывает Blueprint->Modify()
1986 Вызывает FBlueprintEditorUtils::RemoveMemberVariable(Blueprint, Name)
1989 Объявляет — UEdGraph* SignatureGraph = FBlueprintEditorUtils::GetDelegateSignatureGraphByName(Blueprint, Name);
1990 Если (SignatureGraph)
1992   Вызывает Blueprint->DelegateSignatureGraphs.Remove(SignatureGraph)
1993   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, SignatureGraph)
1996 Возвращает true
```

<a id="sym-1006490"></a>

## UBlueprintEditorLibrary::ListEventDispatchers

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 1999 · function

```
TArray<FName> UBlueprintEditorLibrary::ListEventDispatchers(const UBlueprint * Blueprint)
```

AST · строки 1999–2015

```
2001 Объявляет — TArray<FName> Result;
2002 Если (!::IsValid(Blueprint))
2004   Возвращает Result
2007 Перебор — for (const FBPVariableDescription& Var : Blueprint->NewVariables)
2009   Если (Var.VarType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate)
2011     Вызывает Result.Add(Var.VarName)
2014 Возвращает Result
```

<a id="sym-1006491"></a>

## UBlueprintEditorLibrary::AddEventDispatcherParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2017 · function

```
bool UBlueprintEditorLibrary::AddEventDispatcherParameter(UBlueprint * Blueprint,FName DispatcherName,FName ParamName,const FEdGraphPinType & ParamType)
```

AST · строки 2017–2059

```
2020 Если (!::IsValid(Blueprint) || DispatcherName == NAME_None || ParamName == NAME_None)
2022   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcherParameter: invalid arguments")
2023   Возвращает false
2026 Объявляет — UEdGraph* SignatureGraph = FBlueprintEditorUtils::GetDelegateSignatureGraphByName(Blueprint, DispatcherName);
2027 Если (!SignatureGraph)
2029   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcherParameter: no dispatcher named '%ls' on '%ls'", *DispatcherName.ToString(), *Blueprint->GetPathName())
2032   Возвращает false
2035 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
2036 Вызывает SignatureGraph->GetNodesOfClass(EntryNodes)
2037 Если (EntryNodes.Num() == 0)
2039   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcherParameter: signature graph for '%ls' has no entry node", *DispatcherName.ToString())
2042   Возвращает false
2045 Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
2046 Если (EntryNode->FindPin(ParamName, EGPD_Output))
2048   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "AddEventDispatcherParameter: parameter '%ls' already exists on '%ls'", *ParamName.ToString(), *DispatcherName.ToString())
2051   Возвращает false
2054 Вызывает EntryNode->Modify()
2055 Вызывает EntryNode->CreateUserDefinedPin(ParamName, ParamType, EGPD_Output)
2056 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
2058 Возвращает true
```

<a id="sym-1006492"></a>

## UBlueprintEditorLibrary::RemoveEventDispatcherParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2061 · function

```
bool UBlueprintEditorLibrary::RemoveEventDispatcherParameter(UBlueprint * Blueprint,FName DispatcherName,FName ParamName)
```

AST · строки 2061–2103

```
2064 Если (!::IsValid(Blueprint) || DispatcherName == NAME_None || ParamName == NAME_None)
2066   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcherParameter: invalid arguments")
2067   Возвращает false
2070 Объявляет — UEdGraph* SignatureGraph = FBlueprintEditorUtils::GetDelegateSignatureGraphByName(Blueprint, DispatcherName);
2071 Если (!SignatureGraph)
2073   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcherParameter: no dispatcher named '%ls' on '%ls'", *DispatcherName.ToString(), *Blueprint->GetPathName())
2076   Возвращает false
2079 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
2080 Вызывает SignatureGraph->GetNodesOfClass(EntryNodes)
2081 Если (EntryNodes.Num() == 0)
2083   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcherParameter: signature graph for '%ls' has no entry node", *DispatcherName.ToString())
2086   Возвращает false
2089 Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
2090 Если (!EntryNode->FindPin(ParamName, EGPD_Output))
2092   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "RemoveEventDispatcherParameter: no parameter '%ls' on dispatcher '%ls'", *ParamName.ToString(), *DispatcherName.ToString())
2095   Возвращает false
2098 Вызывает EntryNode->Modify()
2099 Вызывает EntryNode->RemoveUserDefinedPinByName(ParamName)
2100 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
2102 Возвращает true
```

<a id="sym-1006493"></a>

## UBlueprintEditorLibrary::GetBasicTypeByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2105 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetBasicTypeByName(FName TypeName)
```

AST · строки 2105–2129

```
2107 Объявляет — FEdGraphPinType Result;
2108 Объявляет — const TSet<FName> PrimitiveTypes = { UEdGraphSchema_K2::PC_Boolean, UEdGraphSchema_K2::PC_Byte, UEdGraphSchema_K2::PC_Int, UEdGraphSchema_K2::PC_Int64, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Name, UEdGraphSchema_K2::PC_String, UEdGraphSchema_K2::PC_Text, };
2118 Если (!PrimitiveTypes.Contains(TypeName))
2120   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Primitive type: %ls not recognized, defaulting to int", *TypeName.ToString())
2121   Записывает в TypeName значение UEdGraphSchema_K2::PC_Int
2123 Записывает в Result.PinCategory значение TypeName
2124 Если (TypeName == UEdGraphSchema_K2::PC_Real)
2126   Записывает в Result.PinSubCategory значение UEdGraphSchema_K2::PC_Double
2128 Возвращает Result
```

<a id="sym-1006494"></a>

## UBlueprintEditorLibrary::GetStructType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2131 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetStructType(const UScriptStruct * StructType)
```

AST · строки 2131–2145

```
2133 Если ( StructType == nullptr || !UEdGraphSchema_K2::IsAllowableBlueprintVariableType(StructType))
2136   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Struct type: %ls not allowed, defaulting to int", StructType ? *StructType->GetPathName() : TEXT("null"))
2137   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2140 Объявляет — FEdGraphPinType Result;
2141 Записывает в Result.PinCategory значение UEdGraphSchema_K2::PC_Struct
2143 Записывает в Result.PinSubCategoryObject значение const_cast<UScriptStruct*>(StructType)
2144 Возвращает Result
```

<a id="sym-1006495"></a>

## UBlueprintEditorLibrary::GetClassReferenceType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2147 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetClassReferenceType(const UClass * ClassType)
```

AST · строки 2147–2161

```
2149 Если ( ClassType == nullptr || !UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ClassType))
2152   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Class type: %ls not allowed, defaulting to int", ClassType ? *ClassType->GetPathName() : TEXT("null"))
2153   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2156 Объявляет — FEdGraphPinType Result;
2157 Записывает в Result.PinCategory значение UEdGraphSchema_K2::PC_Class
2159 Записывает в Result.PinSubCategoryObject значение const_cast<UClass*>(ClassType)
2160 Возвращает Result
```

<a id="sym-1006496"></a>

## UBlueprintEditorLibrary::GetObjectReferenceType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2163 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetObjectReferenceType(const UClass * ObjectType)
```

AST · строки 2163–2177

```
2165 Если ( ObjectType == nullptr || !UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ObjectType))
2168   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Object reference type: %ls not allowed, defaulting to int", ObjectType ? *ObjectType->GetPathName() : TEXT("null"))
2169   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2172 Объявляет — FEdGraphPinType Result;
2173 Записывает в Result.PinCategory значение UEdGraphSchema_K2::PC_Object
2175 Записывает в Result.PinSubCategoryObject значение const_cast<UClass*>(ObjectType)
2176 Возвращает Result
```

<a id="sym-1006497"></a>

## UBlueprintEditorLibrary::GetArrayType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2179 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetArrayType(const FEdGraphPinType & ContainedType)
```

AST · строки 2179–2190

```
2181 Если (ContainedType.IsContainer())
2183   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Containers cannot be nested directly, an intermediate struct type must be created. Defaulting to int")
2184   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2187 Объявляет — FEdGraphPinType Result = ContainedType;
2188 Записывает в Result.ContainerType значение EPinContainerType::Array
2189 Возвращает Result
```

<a id="sym-1006498"></a>

## UBlueprintEditorLibrary::GetSetType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2192 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetSetType(const FEdGraphPinType & ContainedType)
```

AST · строки 2192–2209

```
2194 Если (ContainedType.IsContainer())
2196   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Containers cannot be nested directly, an intermediate struct type must be created. Defaulting to int")
2197   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2200 Если (!FBlueprintEditorUtils::HasGetTypeHash(ContainedType))
2202   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Key type must be hashable. Defaulting to int")
2203   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2206 Объявляет — FEdGraphPinType Result= ContainedType;
2207 Записывает в Result.ContainerType значение EPinContainerType::Set
2208 Возвращает Result
```

<a id="sym-1006499"></a>

## UBlueprintEditorLibrary::GetMapType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2211 · function

```
FEdGraphPinType UBlueprintEditorLibrary::GetMapType(const FEdGraphPinType & KeyType,const FEdGraphPinType & ValueType)
```

AST · строки 2211–2235

```
2213 Если (KeyType.IsContainer())
2215   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Containers cannot be used as a key type, an intermediate struct type must be created. Defaulting to int")
2216   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2219 Если (ValueType.IsContainer())
2221   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Containers cannot be as a value type, an intermediate struct type must be created. Defaulting to int")
2222   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2225 Если (!FBlueprintEditorUtils::HasGetTypeHash(KeyType))
2227   Вызывает UE_LOGF(LogBlueprintEditorLib, Warning, "Key type must be hashable. Defaulting to int")
2228   Возвращает GetBasicTypeByName(UEdGraphSchema_K2::PC_Int)
2231 Объявляет — FEdGraphPinType Result = KeyType;
2232 Записывает в Result.ContainerType значение EPinContainerType::Map
2233 Записывает в Result.PinValueType значение FEdGraphTerminalType::FromPinType(ValueType)
2234 Возвращает Result
```

<a id="sym-1006500"></a>

## UBlueprintEditorLibrary::PinTypeToJsonSchema

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2237 · function

```
FString UBlueprintEditorLibrary::PinTypeToJsonSchema(const FEdGraphPinType & PinType,const UClass * SelfContext)
```

AST · строки 2237–2270

```
2239 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
2241   Возвращает TEXT("{\n    \"type\": \"exec\"\n}")
2244 Объявляет — FCompilerResultsLog Discard;
2247 Объявляет — UStruct* Scope = NewObject<UScriptStruct>();
2248 Объявляет — const FProperty* Property = FKismetCompilerUtilities::CreatePropertyOnScope( Scope, TEXT("TestProperty"), PinType, const_cast<UClass*>(SelfContext), CPF_BlueprintVisible|CPF_BlueprintReadOnly, GetDefault<UEdGraphSchema_K2>(), Discard);
2256 Если (!Property)
2258   Возвращает TEXT("")
2261 Объявляет — TSharedPtr<FJsonObject> PinSchema = FJsonSchemaGenerator::FPropertyToJsonSchemaObject(Property);
2262 Объявляет — FString OutString;
2263 Если (PinSchema)
2265   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutString);
2266   Вызывает FJsonSerializer::Serialize(PinSchema, JsonWriter)
2267   Вызывает JsonWriter->Close()
2269 Возвращает OutString
```

<a id="sym-1006501"></a>

## UE::Private::ForEachVisiblePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2274 · function

```
void UE::Private::ForEachVisiblePin(const UK2Node * Node,TFunctionRef<bool (UEdGraphPin *)> Ftor)
```

AST · строки 2274–2288

```
2276 Перебор — for(UEdGraphPin* Pin : Node->Pins)
2278   Если (Pin->bHidden)
2280     Переходит к следующей итерации — continue;
2283   Если (!Ftor(Pin))
2285     Завершает вызов без значения
```

<a id="sym-1006502"></a>

## UE::Private::ForEachVisibleInputPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2290 · function

```
void UE::Private::ForEachVisibleInputPin(const UK2Node * Node,TFunctionRef<bool (UEdGraphPin *)> Ftor)
```

AST · строки 2290–2300

```
2292 Вызывает ForEachVisiblePin(Node, [&Ftor](UEdGraphPin* Pin) { if(Pin->Direction == EGPD_Input) { return Ftor(Pin); } return true; })
```

<a id="sym-1006503"></a>

## UE::Private::ForEachVisibleInputPin::__anon1bad36e70602

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2293 · function

```
UE::Private::ForEachVisibleInputPin::__anon1bad36e70602(UEdGraphPin* Pin)
```

Лямбда AST · строки 2293–2299

```
2292 Захват лямбды — [&Ftor]
2294 Если (Pin->Direction == EGPD_Input)
2296   Возвращает Ftor(Pin)
2298 Возвращает true
```

<a id="sym-1006504"></a>

## UE::Private::ForEachVisibleOutputPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2302 · function

```
void UE::Private::ForEachVisibleOutputPin(const UK2Node * Node,TFunctionRef<bool (UEdGraphPin *)> Ftor)
```

AST · строки 2302–2312

```
2304 Вызывает ForEachVisiblePin(Node, [&Ftor](UEdGraphPin* Pin) { if(Pin->Direction == EGPD_Output) { return Ftor(Pin); } return true; })
```

<a id="sym-1006505"></a>

## UE::Private::ForEachVisibleOutputPin::__anon1bad36e70702

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2305 · function

```
UE::Private::ForEachVisibleOutputPin::__anon1bad36e70702(UEdGraphPin* Pin)
```

Лямбда AST · строки 2305–2311

```
2304 Захват лямбды — [&Ftor]
2306 Если (Pin->Direction == EGPD_Output)
2308   Возвращает Ftor(Pin)
2310 Возвращает true
```

<a id="sym-1006506"></a>

## UE::Private::GetIfTypeMatches

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2314 · function

```
UEdGraphPin * UE::Private::GetIfTypeMatches(const UClass * Class,UEdGraphPin * Pin,const FEdGraphPinType & Type)
```

AST · строки 2314–2326

```
2316 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2317 Если (Type == FEdGraphPinType())
2319   Возвращает Pin
2321 Иначе
2321   Если (K2Schema->ArePinTypesCompatible(Type, Pin->PinType, Class))
2323     Возвращает Pin
2325 Возвращает nullptr
```

<a id="sym-1006507"></a>

## UBlueprintEditorLibrary::ListAllPins

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2329 · function

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListAllPins(const UK2Node * Node,TEnumAsByte<EEdGraphPinDirection> InDirection)
```

AST · строки 2329–2356

```
2331 Если (!::IsValid(Node))
2333   Возвращает {}
2336 Объявляет — TArray<FBlueprintGraphPin> Result;
2338 Если (InDirection == EGPD_MAX || InDirection == EGPD_Input)
2340   Вызывает UE::Private::ForEachVisibleInputPin(Node, [&Result](UEdGraphPin* Pin) { Result.Add(UBlueprintGraphPinLibrary::FromNativePin(Pin)); return true; })
2347 Если (InDirection == EGPD_MAX || InDirection == EGPD_Output)
2349   Вызывает UE::Private::ForEachVisibleOutputPin(Node, [&Result](UEdGraphPin* Pin) { Result.Add(UBlueprintGraphPinLibrary::FromNativePin(Pin)); return true; })
2355 Возвращает Result
```

<a id="sym-1006508"></a>

## UBlueprintEditorLibrary::ListAllPins::__anon1bad36e70802

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2341 · function

```
UBlueprintEditorLibrary::ListAllPins::__anon1bad36e70802(UEdGraphPin* Pin)
```

Лямбда AST · строки 2341–2344

```
2340 Захват лямбды — [&Result]
2342 Вызывает Result.Add(UBlueprintGraphPinLibrary::FromNativePin(Pin))
2343 Возвращает true
```

<a id="sym-1006509"></a>

## UBlueprintEditorLibrary::ListAllPins::__anon1bad36e70902

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2350 · function

```
UBlueprintEditorLibrary::ListAllPins::__anon1bad36e70902(UEdGraphPin* Pin)
```

Лямбда AST · строки 2350–2353

```
2349 Захват лямбды — [&Result]
2351 Вызывает Result.Add(UBlueprintGraphPinLibrary::FromNativePin(Pin))
2352 Возвращает true
```

<a id="sym-1006510"></a>

## UBlueprintEditorLibrary::ListInputPins

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2358 · function

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListInputPins(const UK2Node * Node)
```

Возвращает результат ListAllPins с аргументами Node, EGPD_Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2358–2361

```
2360 Возвращает ListAllPins(Node, EGPD_Input)
```

<a id="sym-1006511"></a>

## UBlueprintEditorLibrary::ListOutputPins

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2363 · function

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListOutputPins(const UK2Node * Node)
```

Возвращает результат ListAllPins с аргументами Node, EGPD_Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2363–2366

```
2365 Возвращает ListAllPins(Node, EGPD_Output)
```

<a id="sym-1006512"></a>

## UBlueprintEditorLibrary::FindInputPinByIndex

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2368 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindInputPinByIndex(const UK2Node * Node,int32 Index,const FEdGraphPinType & Type)
```

AST · строки 2368–2404

```
2370 Если (!::IsValid(Node))
2372   Возвращает FBlueprintGraphPin{}
2375 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2376 Объявляет — FBlueprintGraphPin Result;
2377 Объявляет — int32 Iter = 0;
2378 Объявляет — const UClass* Class = Node->GetBlueprintClassFromNode();
2379 Вызывает UE::Private::ForEachVisibleInputPin(Node, [&Iter, Class, Node, Index, &Type, K2Schema, &Result](UEdGraphPin* Pin) { if(Iter != Index) { ++Iter; return true; // wrong index, keep searching } Result = UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type)); if(!::IsValid(Result.Node)) { UE_LOGFMT(LogBlueprint, Warning, "Type on input pin {pin_index} named {pin_name} on {node} did not match {request_type}", Index, Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) ); } return false; // index matched, all done })
2399 Если (!::IsValid(Result.Node))
2401   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Missing input pin at: {pin_index}, Pin count: {iter}, on node {node}", Index, Iter, Node->GetPathName())
2403 Возвращает Result
```

<a id="sym-1006513"></a>

## UBlueprintEditorLibrary::FindInputPinByIndex::__anon1bad36e70a02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2379 · function

```
UBlueprintEditorLibrary::FindInputPinByIndex::__anon1bad36e70a02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2379–2397

```
2379 Захват лямбды — [&Iter, Class, Node, Index, &Type, K2Schema, &Result]
2380 Если (Iter != Index)
2382   Операция — ++Iter
2383   Возвращает true
2386 Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type))
2387 Если (!::IsValid(Result.Node))
2389   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Type on input pin {pin_index} named {pin_name} on {node} did not match {request_type}", Index, Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) )
2396 Возвращает false
```

<a id="sym-1006514"></a>

## UBlueprintEditorLibrary::FindInputPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2406 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindInputPin(const UK2Node * Node,FName PinName,const FEdGraphPinType & Type)
```

AST · строки 2406–2439

```
2408 Если (!::IsValid(Node))
2410   Возвращает FBlueprintGraphPin{}
2413 Объявляет — FBlueprintGraphPin Result;
2414 Объявляет — const UClass* Class = Node->GetBlueprintClassFromNode();
2415 Вызывает UE::Private::ForEachVisibleInputPin(Node, [PinName, Class, Node, &Type, &Result](UEdGraphPin* Pin) { if(Pin->PinName != PinName) { return true; } Result = UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type)); if(!::IsValid(Result.Node)) { UE_LOGFMT(LogBlueprint, Warning, "Type of input pin {pin_name} on {node} did not match {request_type}", Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) ); } return false; })
2434 Если (!::IsValid(Result.Node))
2436   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Missing input pin named: {pin_name}, on node {node}", PinName, Node->GetPathName())
2438 Возвращает Result
```

<a id="sym-1006515"></a>

## UBlueprintEditorLibrary::FindInputPin::__anon1bad36e70b02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2416 · function

```
UBlueprintEditorLibrary::FindInputPin::__anon1bad36e70b02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2416–2432

```
2415 Захват лямбды — [PinName, Class, Node, &Type, &Result]
2417 Если (Pin->PinName != PinName)
2419   Возвращает true
2422 Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type))
2423 Если (!::IsValid(Result.Node))
2425   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Type of input pin {pin_name} on {node} did not match {request_type}", Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) )
2431 Возвращает false
```

<a id="sym-1006516"></a>

## UBlueprintEditorLibrary::FindOutputPinByIndex

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2441 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindOutputPinByIndex(const UK2Node * Node,int32 Index,const FEdGraphPinType & Type)
```

AST · строки 2441–2478

```
2443 Если (!::IsValid(Node))
2445   Возвращает FBlueprintGraphPin{}
2448 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2449 Объявляет — FBlueprintGraphPin Result;
2450 Объявляет — int32 Iter = 0;
2451 Объявляет — const UClass* Class = Node->GetBlueprintClassFromNode();
2452 Вызывает UE::Private::ForEachVisibleOutputPin(Node, [&Iter, Class, Node, Index, &Type, K2Schema, &Result](UEdGraphPin* Pin) { if(Iter != Index) { ++Iter; return true; // wrong index, keep searching } Result = UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type)); if(!::IsValid(Result.Node)) { UE_LOGFMT(LogBlueprint, Warning, "Type on output pin {pin_index} named {pin_name} on {node} did not match {request_type}", Index, Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) ); } return false; // index matched, all done })
2473 Если (!::IsValid(Result.Node))
2475   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Missing output pin at: {pin_index}, Pin count: {iter}, on node {node}", Index, Iter, Node->GetPathName())
2477 Возвращает Result
```

<a id="sym-1006517"></a>

## UBlueprintEditorLibrary::FindOutputPinByIndex::__anon1bad36e70c02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2453 · function

```
UBlueprintEditorLibrary::FindOutputPinByIndex::__anon1bad36e70c02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2453–2471

```
2452 Захват лямбды — [&Iter, Class, Node, Index, &Type, K2Schema, &Result]
2454 Если (Iter != Index)
2456   Операция — ++Iter
2457   Возвращает true
2460 Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type))
2461 Если (!::IsValid(Result.Node))
2463   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Type on output pin {pin_index} named {pin_name} on {node} did not match {request_type}", Index, Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) )
2470 Возвращает false
```

<a id="sym-1006518"></a>

## UBlueprintEditorLibrary::FindOutputPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2480 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindOutputPin(const UK2Node * Node,FName PinName,const FEdGraphPinType & Type)
```

AST · строки 2480–2513

```
2482 Если (!::IsValid(Node))
2484   Возвращает FBlueprintGraphPin{}
2487 Объявляет — FBlueprintGraphPin Result;
2488 Объявляет — const UClass* Class = Node->GetBlueprintClassFromNode();
2489 Вызывает UE::Private::ForEachVisibleOutputPin(Node, [Class, Node, PinName, &Type, &Result](UEdGraphPin* Pin) { if(Pin->PinName != PinName) { return true; } Result = UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type)); if(!::IsValid(Result.Node)) { UE_LOGFMT(LogBlueprint, Warning, "Type of output pin {pin_name} on {node} did not match {request_type}", Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) ); } return false; })
2508 Если (!::IsValid(Result.Node))
2510   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Missing output pin named: {pin_name}, on node {node}", PinName, Node->GetPathName())
2512 Возвращает Result
```

<a id="sym-1006519"></a>

## UBlueprintEditorLibrary::FindOutputPin::__anon1bad36e70d02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2490 · function

```
UBlueprintEditorLibrary::FindOutputPin::__anon1bad36e70d02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2490–2506

```
2489 Захват лямбды — [Class, Node, PinName, &Type, &Result]
2491 Если (Pin->PinName != PinName)
2493   Возвращает true
2496 Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(UE::Private::GetIfTypeMatches(Class, Pin, Type))
2497 Если (!::IsValid(Result.Node))
2499   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Type of output pin {pin_name} on {node} did not match {request_type}", Pin->PinName, Node->GetPathName(), PinTypeToJsonSchema(Type, Class) )
2505 Возвращает false
```

<a id="sym-1006520"></a>

## UBlueprintEditorLibrary::FindExecutePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2515 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindExecutePin(const UK2Node * Node)
```

AST · строки 2515–2537

```
2517 Если (!::IsValid(Node))
2519   Возвращает FBlueprintGraphPin{}
2522 Объявляет — FBlueprintGraphPin Result;
2523 Вызывает UE::Private::ForEachVisibleInputPin(Node, [&Result](UEdGraphPin* Pin) { if(UEdGraphSchema_K2::IsExecPin(*Pin) && Pin->PinName == UEdGraphSchema_K2::PN_Execute) { Result = UBlueprintGraphPinLibrary::FromNativePin(Pin); return false; } return true; })
2532 Если (!::IsValid(Result.Node))
2534   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No execute pin found on node {node}", Node->GetPathName())
2536 Возвращает Result
```

<a id="sym-1006521"></a>

## UBlueprintEditorLibrary::FindExecutePin::__anon1bad36e70e02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2524 · function

```
UBlueprintEditorLibrary::FindExecutePin::__anon1bad36e70e02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2524–2531

```
2523 Захват лямбды — [&Result]
2525 Если (UEdGraphSchema_K2::IsExecPin(*Pin) && Pin->PinName == UEdGraphSchema_K2::PN_Execute)
2527   Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(Pin)
2528   Возвращает false
2530 Возвращает true
```

<a id="sym-1006522"></a>

## UBlueprintEditorLibrary::FindThenPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2539 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindThenPin(const UK2Node * Node)
```

AST · строки 2539–2561

```
2541 Если (!::IsValid(Node))
2543   Возвращает FBlueprintGraphPin{}
2546 Объявляет — FBlueprintGraphPin Result;
2547 Вызывает UE::Private::ForEachVisibleOutputPin(Node, [&Result](UEdGraphPin* Pin) { if(UEdGraphSchema_K2::IsExecPin(*Pin) && Pin->PinName == UEdGraphSchema_K2::PN_Then) { Result = UBlueprintGraphPinLibrary::FromNativePin(Pin); return false; } return true; })
2556 Если (!::IsValid(Result.Node))
2558   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No then pin found on node {node}", Node->GetPathName())
2560 Возвращает Result
```

<a id="sym-1006523"></a>

## UBlueprintEditorLibrary::FindThenPin::__anon1bad36e70f02

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2548 · function

```
UBlueprintEditorLibrary::FindThenPin::__anon1bad36e70f02(UEdGraphPin* Pin)
```

Лямбда AST · строки 2548–2555

```
2547 Захват лямбды — [&Result]
2549 Если (UEdGraphSchema_K2::IsExecPin(*Pin) && Pin->PinName == UEdGraphSchema_K2::PN_Then)
2551   Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(Pin)
2552   Возвращает false
2554 Возвращает true
```

<a id="sym-1006524"></a>

## UBlueprintEditorLibrary::FindSelfPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2563 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindSelfPin(const UK2Node * Node)
```

AST · строки 2563–2586

```
2565 Если (!::IsValid(Node))
2567   Возвращает FBlueprintGraphPin{}
2570 Объявляет — FBlueprintGraphPin Result;
2571 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2572 Вызывает UE::Private::ForEachVisibleInputPin(Node, [&Result, K2Schema](UEdGraphPin* Pin) { if(K2Schema->IsSelfPin(*Pin)) { Result = UBlueprintGraphPinLibrary::FromNativePin(Pin); return false; } return true; })
2581 Если (!::IsValid(Result.Node))
2583   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No self pin found on node {node}", Node->GetPathName())
2585 Возвращает Result
```

<a id="sym-1006525"></a>

## UBlueprintEditorLibrary::FindSelfPin::__anon1bad36e71002

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2573 · function

```
UBlueprintEditorLibrary::FindSelfPin::__anon1bad36e71002(UEdGraphPin* Pin)
```

Лямбда AST · строки 2573–2580

```
2572 Захват лямбды — [&Result, K2Schema]
2574 Если (K2Schema->IsSelfPin(*Pin))
2576   Записывает в Result значение UBlueprintGraphPinLibrary::FromNativePin(Pin)
2577   Возвращает false
2579 Возвращает true
```

<a id="sym-1006526"></a>

## UBlueprintEditorLibrary::FindResultPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2588 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindResultPin(const UK2Node * Node)
```

AST · строки 2588–2619

```
2590 Если (!::IsValid(Node))
2592   Возвращает FBlueprintGraphPin{}
2595 Объявляет — UEdGraphPin* Result = nullptr;
2596 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2597 Объявляет — bool bDidWarn = false;
2598 Вызывает UE::Private::ForEachVisibleOutputPin(Node, [&Result, Node, &bDidWarn, K2Schema](UEdGraphPin* Pin) { if(UEdGraphSchema_K2::IsExecPin(*Pin)) { return true; } if(Result) { Result = nullptr; // multiple outputs found, return empty UE_LOGFMT(LogBlueprint, Warning, "Multiple result pins found on node {node}", Node->GetPathName()); bDidWarn = true; return false; } Result = Pin; return true; })
2614 Если (!Result && !bDidWarn)
2616   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No result pin found on node {node}", Node->GetPathName())
2618 Возвращает UBlueprintGraphPinLibrary::FromNativePin(Result)
```

<a id="sym-1006527"></a>

## UBlueprintEditorLibrary::FindResultPin::__anon1bad36e71102

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2599 · function

```
UBlueprintEditorLibrary::FindResultPin::__anon1bad36e71102(UEdGraphPin* Pin)
```

Лямбда AST · строки 2599–2613

```
2598 Захват лямбды — [&Result, Node, &bDidWarn, K2Schema]
2600 Если (UEdGraphSchema_K2::IsExecPin(*Pin))
2602   Возвращает true
2604 Если (Result)
2606   Записывает в Result значение nullptr
2607   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Multiple result pins found on node {node}", Node->GetPathName())
2608   Записывает в bDidWarn значение true
2609   Возвращает false
2611 Записывает в Result значение Pin
2612 Возвращает true
```

<a id="sym-1006528"></a>

## UBlueprintEditorLibrary::FindDataInputPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2621 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindDataInputPin(const UK2Node * Node)
```

AST · строки 2621–2652

```
2623 Если (!::IsValid(Node))
2625   Возвращает FBlueprintGraphPin{}
2628 Объявляет — UEdGraphPin* Result = nullptr;
2629 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
2630 Объявляет — bool bDidWarn = false;
2631 Вызывает UE::Private::ForEachVisibleInputPin(Node, [&Result, &bDidWarn, Node, K2Schema](UEdGraphPin* Pin) { if(UEdGraphSchema_K2::IsExecPin(*Pin)) { return true; } if(Result) { Result = nullptr; // multiple inputs found, return empty UE_LOGFMT(LogBlueprint, Warning, "Multiple input data pins found on node {node}", Node->GetPathName()); bDidWarn = true; return false; } Result = Pin; return true; })
2647 Если (!Result && !bDidWarn)
2649   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No data input pin found on node {node}", Node->GetPathName())
2651 Возвращает UBlueprintGraphPinLibrary::FromNativePin(Result)
```

<a id="sym-1006529"></a>

## UBlueprintEditorLibrary::FindDataInputPin::__anon1bad36e71202

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2632 · function

```
UBlueprintEditorLibrary::FindDataInputPin::__anon1bad36e71202(UEdGraphPin* Pin)
```

Лямбда AST · строки 2632–2646

```
2631 Захват лямбды — [&Result, &bDidWarn, Node, K2Schema]
2633 Если (UEdGraphSchema_K2::IsExecPin(*Pin))
2635   Возвращает true
2637 Если (Result)
2639   Записывает в Result значение nullptr
2640   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Multiple input data pins found on node {node}", Node->GetPathName())
2641   Записывает в bDidWarn значение true
2642   Возвращает false
2644 Записывает в Result значение Pin
2645 Возвращает true
```

<a id="sym-1006530"></a>

## UBlueprintEditorLibrary::SetNodePos

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2654 · function

```
void UBlueprintEditorLibrary::SetNodePos(UK2Node * Node,FIntPoint Pos)
```

AST · строки 2654–2665

```
2656 Если (!::IsValid(Node))
2658   Завершает вызов без значения
2661 Вызывает Node->Modify()
2663 Записывает в Node->NodePosX значение Pos.X
2664 Записывает в Node->NodePosY значение Pos.Y
```

<a id="sym-1006531"></a>

## UBlueprintEditorLibrary::GetNodePos

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2667 · function

```
FIntPoint UBlueprintEditorLibrary::GetNodePos(const UK2Node * Node)
```

AST · строки 2667–2675

```
2669 Если (!::IsValid(Node))
2671   Возвращает {0, 0}
2674 Возвращает {Node->NodePosX, Node->NodePosY}
```

<a id="sym-1006532"></a>

## UBlueprintEditorLibrary::GetNodeTitle

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2677 · function

```
FString UBlueprintEditorLibrary::GetNodeTitle(const UK2Node * Node)
```

AST · строки 2677–2685

```
2679 Если (!::IsValid(Node))
2681   Возвращает TEXT("")
2684 Возвращает Node->GetNodeTitle(ENodeTitleType::ListView).ToString()
```

<a id="sym-1006533"></a>

## UBlueprintEditorLibrary::GetNodeCategory

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2687 · function

```
FString UBlueprintEditorLibrary::GetNodeCategory(const UK2Node * Node)
```

AST · строки 2687–2695

```
2689 Если (!::IsValid(Node))
2691   Возвращает TEXT("")
2694 Возвращает Node->GetMenuCategory().ToString()
```

<a id="sym-1006534"></a>

## UBlueprintEditorLibrary::FindElsePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2697 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindElsePin(const UK2Node_IfThenElse * Node)
```

AST · строки 2697–2705

```
2699 Если (!::IsValid(Node))
2701   Возвращает FBlueprintGraphPin{}
2704 Возвращает UBlueprintGraphPinLibrary::FromNativePin(Node->GetElsePin())
```

<a id="sym-1006535"></a>

## UBlueprintEditorLibrary::FindConditionPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2707 · function

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindConditionPin(const UK2Node_IfThenElse * Node)
```

AST · строки 2707–2715

```
2709 Если (!::IsValid(Node))
2711   Возвращает FBlueprintGraphPin{}
2714 Возвращает UBlueprintGraphPinLibrary::FromNativePin(Node->GetConditionPin())
```

<a id="sym-1006536"></a>

## UBlueprintEditorLibrary::SetCreateDelegateFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2717 · function

```
void UBlueprintEditorLibrary::SetCreateDelegateFunction(UK2Node_CreateDelegate * Node,FName FunctionName)
```

AST · строки 2717–2729

```
2719 Если (!::IsValid(Node))
2721   Завершает вызов без значения
2723 Вызывает Node->Modify()
2724 Вызывает Node->SetFunction(FunctionName)
2725 Если (UBlueprint* Blueprint = Node->GetBlueprint())
2727   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1006537"></a>

## UBlueprintEditorLibrary::GetCreateDelegateFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2731 · function

```
FName UBlueprintEditorLibrary::GetCreateDelegateFunction(const UK2Node_CreateDelegate * Node)
```

AST · строки 2731–2738

```
2733 Если (!::IsValid(Node))
2735   Возвращает NAME_None
2737 Возвращает Node->GetFunctionName()
```

<a id="sym-1006538"></a>

## UBlueprintEditorLibrary::ListCompatibleFunctionsForDelegate

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary.cpp, строка 2740 · function

```
TArray<FName> UBlueprintEditorLibrary::ListCompatibleFunctionsForDelegate(const UK2Node_CreateDelegate * Node)
```

AST · строки 2740–2770

```
2742 Объявляет — TArray<FName> Result;
2743 Если (!::IsValid(Node))
2745   Возвращает Result
2748 Объявляет — const UFunction* Signature = Node->GetDelegateSignature();
2749 Если (!Signature)
2751   Возвращает Result
2754 Объявляет — UClass* ScopeClass = Node->GetScopeClass();
2755 Если (!ScopeClass)
2757   Возвращает Result
2760 Цикл — for (TFieldIterator<UFunction> FuncIt(ScopeClass); FuncIt; ++FuncIt)
2762   Объявляет — UFunction* Func = *FuncIt;
2763   Если (Signature->IsSignatureCompatibleWith(Func) && UEdGraphSchema_K2::FunctionCanBeUsedInDelegate(Func))
2766     Вызывает Result.Add(Func->GetFName())
2769 Возвращает Result
```

<a id="sym-1006539"></a>

## __anon6e53f5440111::MarkBlueprintForPinChange

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 56 · function

```
void __anon6e53f5440111::MarkBlueprintForPinChange(UK2Node * Node,UBlueprint * Blueprint)
```

AST · строки 56–68

```
58 Вызывает check(Node)
59 Вызывает check(Blueprint)
60 Если (Node->NodeCausesStructuralBlueprintChange())
62   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
64 Иначе
66   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1006540"></a>

## UBlueprintGraphEditor::UBlueprintGraphEditor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 71 · function

```
UBlueprintGraphEditor::UBlueprintGraphEditor()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1006541"></a>

## UBlueprintGraphEditor::CreateAndEditFunctionGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 75 · function

```
UBlueprintGraphEditor * UBlueprintGraphEditor::CreateAndEditFunctionGraph(UBlueprint * InBlueprint,const FString & FuncName)
```

AST · строки 75–100

```
77 Если (!InBlueprint)
79   Возвращает nullptr
82 Объявляет — UEdGraph* InGraph = UBlueprintEditorLibrary::AddFunctionGraph(InBlueprint, FuncName);
83 Если (!InGraph)
85   Возвращает nullptr
88 Объявляет — UBlueprintGraphEditor* GraphEditor = NewObject<UBlueprintGraphEditor>();
89 Записывает в GraphEditor->Blueprint значение InBlueprint
90 Записывает в GraphEditor->Graph значение InGraph
91 Если (InGraph->Nodes.Num() > 0 )
93   Объявляет — UEdGraphNode* Node = InGraph->Nodes[0];
94   Если (Node)
96     Записывает в GraphEditor->SpawnLocation значение FVector2D(Node->NodePosX, Node->NodePosY)
99 Возвращает GraphEditor
```

<a id="sym-1006542"></a>

## UBlueprintGraphEditor::GetGraphEditorByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 102 · function

```
UBlueprintGraphEditor * UBlueprintGraphEditor::GetGraphEditorByName(UBlueprint * InBlueprint,FName GraphName)
```

AST · строки 102–129

```
104 Объявляет — const auto FindGraphByName = [](const TArray<UEdGraph*>& GraphList, FName Name) { return Algo::FindByPredicate(GraphList, [Name](UEdGraph* Graph) { return Graph && Graph->GetFName() == Name; } ); };
111 Если (!InBlueprint)
113   Возвращает nullptr
116 Объявляет — TArray<UEdGraph*> AllGraphs;
117 Вызывает InBlueprint->GetAllGraphs(AllGraphs)
118 Объявляет — UEdGraph *const* FoundGraph = FindGraphByName(AllGraphs, GraphName);
119 Если (!FoundGraph)
121   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find graph named {GraphName} for editing in {Blueprint}", GraphName, InBlueprint->GetPathName())
122   Возвращает nullptr
125 Объявляет — UBlueprintGraphEditor* GraphEditor = NewObject<UBlueprintGraphEditor>();
126 Записывает в GraphEditor->Blueprint значение InBlueprint
127 Записывает в GraphEditor->Graph значение *FoundGraph
128 Возвращает GraphEditor
```

<a id="sym-1006543"></a>

## UBlueprintGraphEditor::GetGraphEditorByName::__anon6e53f5440202

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 105 · function

```
UBlueprintGraphEditor::GetGraphEditorByName::__anon6e53f5440202(const TArray<UEdGraph*>& GraphList, FName Name)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — []
106 Возвращает Algo::FindByPredicate(GraphList, [Name](UEdGraph* Graph) { return Graph && Graph->GetFName() == Name; } )
```

<a id="sym-1006544"></a>

## UBlueprintGraphEditor::GetGraphEditorByName::__anon6e53f5440202::__anon6e53f5440302

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 107 · function

```
UBlueprintGraphEditor::GetGraphEditorByName::__anon6e53f5440202::__anon6e53f5440302(UEdGraph* Graph)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [Name]
108 Возвращает Graph && Graph->GetFName() == Name
```

<a id="sym-1006545"></a>

## UBlueprintGraphEditor::GetGraphEditor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 131 · function

```
UBlueprintGraphEditor * UBlueprintGraphEditor::GetGraphEditor(UEdGraph * InGraph)
```

AST · строки 131–149

```
133 Если (!InGraph)
135   Вызывает UE_LOGFMT(LogBlueprint, Error, "Cannot make a graph editor for a null graph")
136   Возвращает nullptr
139 Объявляет — UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForGraph(InGraph);
140 Если (!BP)
142   Вызывает UE_LOGFMT(LogBlueprint, Error, "Provided graph is not part of a blueprint: {GraphName}", InGraph->GetPathName())
145 Объявляет — UBlueprintGraphEditor* GraphEditor = NewObject<UBlueprintGraphEditor>();
146 Записывает в GraphEditor->Blueprint значение BP
147 Записывает в GraphEditor->Graph значение InGraph
148 Возвращает GraphEditor
```

<a id="sym-1006546"></a>

## UBlueprintGraphEditor::ListAllNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 151 · function

```
void UBlueprintGraphEditor::ListAllNodes(TArray<UK2Node * > & OutNodes)
```

AST · строки 151–159

```
153 Если (!IsValid())
155   Завершает вызов без значения
158 Вызывает Graph->GetNodesOfClass(OutNodes)
```

<a id="sym-1006547"></a>

## UBlueprintGraphEditor::ListNodesOfClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 161 · function

```
void UBlueprintGraphEditor::ListNodesOfClass(TArray<UK2Node * > & OutNodes,TSubclassOf<UK2Node> Class)
```

AST · строки 161–175

```
163 Если (!IsValid() || !Class)
165   Завершает вызов без значения
168 Перебор — for(UEdGraphNode* Node : Graph->Nodes)
170   Если (Node->IsA(Class))
172     Вызывает OutNodes.Add(CastChecked<UK2Node>(Node))
```

<a id="sym-1006548"></a>

## UBlueprintGraphEditor::ListNodesWithErrors

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 177 · function

```
void UBlueprintGraphEditor::ListNodesWithErrors(TArray<UK2Node * > & OutNodes)
```

AST · строки 177–194

```
179 Если (!IsValid())
181   Завершает вызов без значения
184 Перебор — for(UEdGraphNode* Node : Graph->Nodes)
186   Если (UK2Node* K2Node = Cast<UK2Node>(Node))
188     Если (K2Node->bHasCompilerMessage && !Node->ErrorMsg.IsEmpty() && Node->ErrorType == EMessageSeverity::Error)
190       Вызывает OutNodes.Add(K2Node)
```

<a id="sym-1006549"></a>

## UBlueprintGraphEditor::ListNodesWithWarnings

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 196 · function

```
void UBlueprintGraphEditor::ListNodesWithWarnings(TArray<UK2Node * > & OutNodes)
```

AST · строки 196–213

```
198 Если (!IsValid())
200   Завершает вызов без значения
203 Перебор — for(UEdGraphNode* Node : Graph->Nodes)
205   Если (UK2Node* K2Node = Cast<UK2Node>(Node))
207     Если (K2Node->bHasCompilerMessage && !Node->ErrorMsg.IsEmpty() && Node->ErrorType == EMessageSeverity::Warning)
209       Вызывает OutNodes.Add(K2Node)
```

<a id="sym-1006550"></a>

## UBlueprintGraphEditor::ListNodesWithNotes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 215 · function

```
void UBlueprintGraphEditor::ListNodesWithNotes(TArray<UK2Node * > & OutNodes)
```

AST · строки 215–232

```
217 Если (!IsValid())
219   Завершает вызов без значения
222 Перебор — for(UEdGraphNode* Node : Graph->Nodes)
224   Если (UK2Node* K2Node = Cast<UK2Node>(Node))
226     Если (K2Node->bHasCompilerMessage && !Node->ErrorMsg.IsEmpty() && Node->ErrorType == EMessageSeverity::Info)
228       Вызывает OutNodes.Add(K2Node)
```

<a id="sym-1006551"></a>

## UBlueprintGraphEditor::RemoveGraphInputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 234 · function

```
bool UBlueprintGraphEditor::RemoveGraphInputParameter(FName InputName)
```

AST · строки 234–253

```
236 Если (!IsValid())
238   Возвращает false
241 Объявляет — UK2Node_FunctionEntry* Entry = GetFunctionEntryNode();
242 Если (!Entry)
244   Возвращает false
246 Вызывает Entry->Modify()
247 Объявляет — const bool bHasPin = Entry->FindPin(InputName, EGPD_Output) != nullptr;
248 Если (bHasPin)
250   Вызывает Entry->RemoveUserDefinedPinByName(InputName)
252 Возвращает bHasPin
```

<a id="sym-1006552"></a>

## UBlueprintGraphEditor::FindGraphEntryPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 255 · function

```
FBlueprintGraphPin UBlueprintGraphEditor::FindGraphEntryPin() const
```

AST · строки 255–263

```
257 Объявляет — UK2Node_FunctionEntry* Entry = GetFunctionEntryNode();
258 Если (!Entry)
260   Возвращает FBlueprintGraphPin{}
262 Возвращает UBlueprintEditorLibrary::FindThenPin(Entry)
```

<a id="sym-1006553"></a>

## UBlueprintGraphEditor::FindEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 265 · function

```
UK2Node_Event * UBlueprintGraphEditor::FindEventNode(FName EventName) const
```

AST · строки 265–303

```
267 Если (!IsValid())
269   Возвращает nullptr
272 Если (!FBlueprintEditorUtils::IsEventGraph(Graph))
274   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Non event graph {Graph} does not allow event editing", Graph->GetPathName())
275   Возвращает nullptr
278 Объявляет — TArray<UK2Node_Event*> EventNodes;
279 Вызывает Graph->GetNodesOfClass(EventNodes)
281 Объявляет — UK2Node_Event* Result = nullptr;
282 Перебор — for(UK2Node_Event* EventNode : EventNodes)
284   Если (EventNode->GetFunctionName() == EventName)
286     Если (!Result)
288       Записывает в Result значение EventNode
290     Иначе
292       Вызывает UE_LOGFMT(LogBlueprint, Warning, "Found ambiguous event node {EventName} for editing in {Graph}", EventName, Graph->GetPathName())
297 Если (Result == nullptr)
299   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No event node {EventName} for in {Graph}", EventName, Graph->GetPathName())
302 Возвращает Result
```

<a id="sym-1006554"></a>

## UBlueprintGraphEditor::AddGraphOutputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 305 · function

```
UK2Node_FunctionResult * UBlueprintGraphEditor::AddGraphOutputParameter(FName OutputName,const FEdGraphPinType & PinType)
```

AST · строки 305–338

```
307 Если (!IsValid())
309   Возвращает nullptr
312 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
313 Объявляет — TArray<UK2Node_FunctionResult*> ResultNodes;
314 Вызывает Graph->GetNodesOfClass(ResultNodes)
315 Если (ResultNodes.Num() == 0)
317   Если (UK2Node_FunctionResult* Result = AddReturnNode())
319     Вызывает ResultNodes.Add(Result)
321   Иначе
323     Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to create a result node in order to create an output parameter")
324     Возвращает nullptr
328 Перебор — for(UK2Node_FunctionResult* Result : ResultNodes)
330   Вызывает Result->Modify()
331   Объявляет — UEdGraphPin* Pin = Result->CreateUserDefinedPin(OutputName, PinType != FEdGraphPinType() ? PinType : UBlueprintEditorLibrary::GetBasicTypeByName(UEdGraphSchema_K2::PC_Boolean), EGPD_Input);
335 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
337 Возвращает ResultNodes[0]
```

<a id="sym-1006555"></a>

## UBlueprintGraphEditor::RemoveGraphOutputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 341 · function

```
bool UBlueprintGraphEditor::RemoveGraphOutputParameter(FName OutputName)
```

AST · строки 341–387

```
343 Если (!IsValid())
345   Возвращает false
348 Объявляет — TArray<UK2Node_FunctionResult*> TargetNodes;
349 Вызывает Graph->GetNodesOfClass(TargetNodes)
351 Объявляет — bool bDoesAnyResultNodeHavePin = false;
352 Перебор — for (UK2Node_EditablePinBase* TargetNode : TargetNodes)
354   Если (TargetNode->UserDefinedPinExists(OutputName))
356     Записывает в bDoesAnyResultNodeHavePin значение true
357     Выходит из ближайшего цикла или switch — break;
360 Если (!bDoesAnyResultNodeHavePin)
362   Возвращает false
365 Перебор — for (UK2Node_EditablePinBase* TargetNode : TargetNodes)
367   Вызывает TargetNode->Modify()
370 Перебор — for (UK2Node_EditablePinBase* TargetNode : TargetNodes)
372   Вызывает TargetNode->RemoveUserDefinedPinByName(OutputName)
375 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
377 Перебор — for (UK2Node_EditablePinBase* TargetNode : TargetNodes)
379   Объявляет — const bool bCurDisableOrphanSaving = TargetNode->bDisableOrphanPinSaving;
380   Записывает в TargetNode->bDisableOrphanPinSaving значение true
381   Вызывает TargetNode->ReconstructNode()
382   Записывает в TargetNode->bDisableOrphanPinSaving значение bCurDisableOrphanSaving
384   Вызывает K2Schema->HandleParameterDefaultValueChanged(TargetNode)
386 Возвращает true
```

<a id="sym-1006556"></a>

## UBlueprintGraphEditor::ListLocalVariableNames

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 389 · function

```
void UBlueprintGraphEditor::ListLocalVariableNames(TArray<FString> & OutLocalVariableNames) const
```

AST · строки 389–417

```
391 Если (!IsValid())
393   Завершает вызов без значения
396 Если (!FBlueprintEditorUtils::DoesSupportLocalVariables(Graph))
398   Вызывает UE_LOGFMT(LogBlueprint, Error, "Graph does not support locals {GraphName}", Graph->GetPathName())
399   Завершает вызов без значения
402 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
403 Вызывает Graph->GetNodesOfClass(EntryNodes)
406 Если (EntryNodes.Num() == 0)
408   Вызывает UE_LOGFMT(LogBlueprint, Error, "Function graph is malformed - has no entry nodes {GraphName}", Graph->GetPathName())
409   Завершает вызов без значения
412 Объявляет — UK2Node_FunctionEntry* FuncEntry = EntryNodes[0];
413 Перебор — for (const FBPVariableDescription& LocalVar : FuncEntry->LocalVariables)
415   Вызывает OutLocalVariableNames.Add(LocalVar.VarName.ToString())
```

<a id="sym-1006557"></a>

## UBlueprintGraphEditor::GetLocalVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 419 · function

```
TOptional<FEdGraphPinType> UBlueprintGraphEditor::GetLocalVariableType(const FString & LocalVariableName) const
```

AST · строки 419–440

```
421 Если (!IsValid())
423   Возвращает {}
426 Если (!FBlueprintEditorUtils::DoesSupportLocalVariables(Graph))
428   Вызывает UE_LOGFMT(LogBlueprint, Error, "Graph does not support locals {GraphName}", Graph->GetPathName())
429   Возвращает {}
432 Объявляет — const FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, Graph, FName(*LocalVariableName));
433 Если (!VariableDescription)
435   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No local {LocalName} found in {GraphName}", LocalVariableName, Graph->GetPathName())
436   Возвращает {}
439 Возвращает VariableDescription->VarType
```

<a id="sym-1006558"></a>

## UBlueprintGraphEditor::GetLocalVariableDefaultValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 442 · function

```
TOptional<FString> UBlueprintGraphEditor::GetLocalVariableDefaultValue(const FString & LocalVariableName) const
```

AST · строки 442–463

```
444 Если (!IsValid())
446   Возвращает {}
449 Если (!FBlueprintEditorUtils::DoesSupportLocalVariables(Graph))
451   Вызывает UE_LOGFMT(LogBlueprint, Error, "Graph does not support locals {GraphName}", Graph->GetPathName())
452   Возвращает {}
455 Объявляет — const FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, Graph, FName(*LocalVariableName));
456 Если (!VariableDescription)
458   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No local {LocalName} found in {GraphName}", LocalVariableName, Graph->GetPathName())
459   Возвращает {}
462 Возвращает VariableDescription->DefaultValue
```

<a id="sym-1006559"></a>

## UBlueprintGraphEditor::SetLocalVariableDefaultValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 465 · function

```
bool UBlueprintGraphEditor::SetLocalVariableDefaultValue(const FString & LocalVariableName,const FString & NewDefaultValue)
```

AST с фрагментами · строки 465–510

```
467 Если (!IsValid())
469   Возвращает false
472 Если (!FBlueprintEditorUtils::DoesSupportLocalVariables(Graph))
474   Вызывает UE_LOGFMT(LogBlueprint, Error, "Graph does not support locals {GraphName}", Graph->GetPathName())
475   Возвращает false
478 Объявляет — FName PropertyAsName(*LocalVariableName);
479 Объявляет — FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, Graph, PropertyAsName);
480 Если (!VariableDescription)
482   Вызывает UE_LOGFMT(LogBlueprint, Warning, "No local {LocalName} found in {GraphName}", LocalVariableName, Graph->GetPathName())
483   Возвращает false
487 Объявляет — const FProperty* VariableProperty = FindLocalByName(PropertyAsName);
488 Если (!VariableProperty)
490   Вызывает UE_LOGFMT(LogBlueprint, Error, "No backign property found for {LocalName} found in {GraphName} - possibly missing skeleton compile", LocalVariableName, Graph->GetPathName())
491   Возвращает false
494 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
495 Объявляет — void* PropertyOnScope = VariableProperty->AllocateAndInitializeValue();
496 Операция — ON_SCOPE_EXIT { VariableProperty->DestroyAndFreeValue(PropertyOnScope); }
500 Объявляет — constexpr EPropertyPortFlags ImportTextPortFlags = EPropertyPortFlags::PPF_SerializedAsImportText;
501 Объявляет — const TCHAR* Result = VariableProperty->ImportText_Direct(*NewDefaultValue, PropertyOnScope, nullptr, ImportTextPortFlags, GLog);
502 Если (Result == nullptr)
504   Возвращает false
508 Записывает в VariableDescription->DefaultValue значение NewDefaultValue
509 Возвращает true
```

<a id="sym-1006560"></a>

## UBlueprintGraphEditor::AddLocalVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 512 · function

```
bool UBlueprintGraphEditor::AddLocalVariable(FName LocalName,const FEdGraphPinType & PinType,const FString & Value)
```

AST · строки 512–528

```
514 Если (!IsValid())
516   Возвращает false
519 Объявляет — FName VarName = FBlueprintEditorUtils::FindUniqueKismetName( Blueprint, LocalName.ToString(), FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, Graph->GetFName()));
521 Возвращает FBlueprintEditorUtils::AddLocalVariable( Blueprint, Graph, VarName, PinType != FEdGraphPinType() ? PinType : UBlueprintEditorLibrary::GetBasicTypeByName(UEdGraphSchema_K2::PC_Boolean), Value)
```

<a id="sym-1006561"></a>

## UBlueprintGraphEditor::RemoveLocalVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 530 · function

```
bool UBlueprintGraphEditor::RemoveLocalVariable(FName LocalName)
```

AST · строки 530–550

```
532 Если (!IsValid())
534   Возвращает false
537 Объявляет — UStruct* Function = FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, Graph->GetFName());
538 Если (!Function)
540   Возвращает false
542 Если (FBlueprintEditorUtils::FindLocalVariable(Blueprint, Function, LocalName) == nullptr)
545   Возвращает false
548 Вызывает FBlueprintEditorUtils::RemoveLocalVariable(Blueprint, Function, LocalName)
549 Возвращает true
```

<a id="sym-1006562"></a>

## UBlueprintGraphEditor::AddMemberVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 552 · function

```
bool UBlueprintGraphEditor::AddMemberVariable(FName MemberName,const FEdGraphPinType & PinType,const FString & Value)
```

AST · строки 552–567

```
554 Если (!IsValid())
556   Возвращает false
559 Объявляет — FName VarName = FBlueprintEditorUtils::FindUniqueKismetName( Blueprint, MemberName.ToString(), FindUField<UFunction>(Blueprint->SkeletonGeneratedClass, Graph->GetFName()));
561 Возвращает FBlueprintEditorUtils::AddMemberVariable( Blueprint, VarName, PinType != FEdGraphPinType() ? PinType : UBlueprintEditorLibrary::GetBasicTypeByName(UEdGraphSchema_K2::PC_Boolean), Value)
```

<a id="sym-1006563"></a>

## UBlueprintGraphEditor::RemoveMemberVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 569 · function

```
bool UBlueprintGraphEditor::RemoveMemberVariable(FName MemberName)
```

AST · строки 569–584

```
571 Если (!IsValid())
573   Возвращает false
576 Объявляет — const int32 VarIndex = FBlueprintEditorUtils::FindNewVariableIndex(Blueprint, MemberName);
577 Если (VarIndex == INDEX_NONE)
579   Возвращает false
582 Вызывает FBlueprintEditorUtils::RemoveMemberVariable(Blueprint, MemberName)
583 Возвращает true
```

<a id="sym-1006564"></a>

## UBlueprintGraphEditor::SetIsPureFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 586 · function

```
void UBlueprintGraphEditor::SetIsPureFunction(bool bIsPure)
```

AST · строки 586–601

```
588 Если (!IsValid())
590   Завершает вызов без значения
593 Объявляет — UFunction* Function = GetSkeletonFunction();
594 Если (!Function)
596   Завершает вызов без значения
599 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
600 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_BlueprintPure, bIsPure)
```

<a id="sym-1006565"></a>

## UBlueprintGraphEditor::SetIsCallInEditorFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 603 · function

```
void UBlueprintGraphEditor::SetIsCallInEditorFunction(bool bCallInEditor)
```

AST · строки 603–616

```
605 Если (!IsValid())
607   Завершает вызов без значения
610 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
611 Если (EntryNode)
613   Вызывает EntryNode->Modify()
614   Записывает в EntryNode->MetaData.bCallInEditor значение bCallInEditor
```

<a id="sym-1006566"></a>

## UBlueprintGraphEditor::SetFunctionIsPublic

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 618 · function

```
void UBlueprintGraphEditor::SetFunctionIsPublic()
```

AST · строки 618–635

```
620 Если (!IsValid())
622   Завершает вызов без значения
625 Объявляет — UFunction* Function = GetSkeletonFunction();
626 Если (!Function)
628   Завершает вызов без значения
631 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
632 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Private, false)
633 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Protected, false)
634 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Public, true)
```

<a id="sym-1006567"></a>

## UBlueprintGraphEditor::SetFunctionIsProtected

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 637 · function

```
void UBlueprintGraphEditor::SetFunctionIsProtected()
```

AST · строки 637–654

```
639 Если (!IsValid())
641   Завершает вызов без значения
644 Объявляет — UFunction* Function = GetSkeletonFunction();
645 Если (!Function)
647   Завершает вызов без значения
650 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
651 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Private, false)
652 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Protected, true)
653 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Public, false)
```

<a id="sym-1006568"></a>

## UBlueprintGraphEditor::SetFunctionIsPrivate

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 656 · function

```
void UBlueprintGraphEditor::SetFunctionIsPrivate()
```

AST · строки 656–673

```
658 Если (!IsValid())
660   Завершает вызов без значения
663 Объявляет — UFunction* Function = GetSkeletonFunction();
664 Если (!Function)
666   Завершает вызов без значения
669 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
670 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Private, true)
671 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Protected, false)
672 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Public, false)
```

<a id="sym-1006569"></a>

## UBlueprintGraphEditor::SetIsConstFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 675 · function

```
void UBlueprintGraphEditor::SetIsConstFunction(bool bIsConst)
```

AST · строки 675–690

```
677 Если (!IsValid())
679   Завершает вызов без значения
682 Объявляет — UFunction* Function = GetSkeletonFunction();
683 Если (!Function)
685   Завершает вызов без значения
688 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
689 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Const, bIsConst)
```

<a id="sym-1006570"></a>

## UBlueprintGraphEditor::SetIsExecFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 692 · function

```
void UBlueprintGraphEditor::SetIsExecFunction(bool bIsExec)
```

AST · строки 692–707

```
694 Если (!IsValid())
696   Завершает вызов без значения
699 Объявляет — UFunction* Function = GetSkeletonFunction();
700 Если (!Function)
702   Завершает вызов без значения
705 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
706 Вызывает SetFunctionFlagImpl(Function, EntryNode, FUNC_Exec, bIsExec)
```

<a id="sym-1006571"></a>

## UBlueprintGraphEditor::SetIsThreadSafeFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 709 · function

```
void UBlueprintGraphEditor::SetIsThreadSafeFunction(bool bIsThreadSafe)
```

AST · строки 709–722

```
711 Если (!IsValid())
713   Завершает вызов без значения
716 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
717 Если (EntryNode)
719   Вызывает EntryNode->Modify()
720   Записывает в EntryNode->MetaData.bThreadSafe значение bIsThreadSafe
```

<a id="sym-1006572"></a>

## UBlueprintGraphEditor::SetIsUnsafeDuringActorConstructionFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 724 · function

```
void UBlueprintGraphEditor::SetIsUnsafeDuringActorConstructionFunction(bool bIsUnsafeDuringActorConstruction)
```

AST · строки 724–737

```
726 Если (!IsValid())
728   Завершает вызов без значения
731 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
732 Если (EntryNode)
734   Вызывает EntryNode->Modify()
735   Записывает в EntryNode->MetaData.bIsUnsafeDuringActorConstruction значение bIsUnsafeDuringActorConstruction
```

<a id="sym-1006573"></a>

## UBlueprintGraphEditor::SetIsDeprecatedFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 739 · function

```
void UBlueprintGraphEditor::SetIsDeprecatedFunction(bool bIsDeprecated)
```

AST · строки 739–752

```
741 Если (!IsValid())
743   Завершает вызов без значения
746 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
747 Если (EntryNode)
749   Вызывает EntryNode->Modify()
750   Записывает в EntryNode->MetaData.bIsDeprecated значение bIsDeprecated
```

<a id="sym-1006574"></a>

## UBlueprintGraphEditor::SetDeprecationMessageOnFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 754 · function

```
void UBlueprintGraphEditor::SetDeprecationMessageOnFunction(FText Message)
```

AST · строки 754–767

```
756 Если (!IsValid())
758   Завершает вызов без значения
761 Объявляет — UK2Node_FunctionEntry* EntryNode = GetFunctionEntryNode();
762 Если (EntryNode)
764   Вызывает EntryNode->Modify()
765   Записывает в EntryNode->MetaData.DeprecationMessage значение Message.ToString()
```

<a id="sym-1006575"></a>

## UBlueprintGraphEditor::AddCallFunctionNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 770 · function

```
UK2Node_CallFunction * UBlueprintGraphEditor::AddCallFunctionNode(const FString & FunctionPath)
```

AST · строки 770–799

```
772 Если (!IsValid())
774   Возвращает nullptr
777 Объявляет — TSoftObjectPtr<UFunction> FunctionSoftPtr = TSoftObjectPtr<UFunction>(FSoftObjectPath(FunctionPath));
778 Объявляет — const UFunction* Function = FunctionSoftPtr.LoadSynchronous();
779 Если (!Function && Blueprint->SkeletonGeneratedClass)
782   Записывает в Function значение Blueprint->SkeletonGeneratedClass->FindFunctionByName(*FunctionPath)
785 Если (!Function)
787   Возвращает nullptr
790 Объявляет — UBlueprintFunctionNodeSpawner* Spawner = UBlueprintFunctionNodeSpawner::Create(Function);
791 Объявляет — UK2Node_CallFunction* Result = CastChecked<UK2Node_CallFunction>(Spawner->Invoke(Graph, {}, GetNodeLocation()));
792 Если (!Result)
794   Возвращает nullptr
797 Вызывает HandleNodeSpawned(Result)
798 Возвращает Result
```

<a id="sym-1006576"></a>

## UBlueprintGraphEditor::AddMacroNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 801 · function

```
UK2Node_MacroInstance * UBlueprintGraphEditor::AddMacroNode(const FString & MacroPath)
```

AST · строки 801–834

```
803 Если (!IsValid())
805   Возвращает nullptr
808 Объявляет — TSoftObjectPtr<UEdGraph> GraphSoftPtr = TSoftObjectPtr<UEdGraph>(FSoftObjectPath(MacroPath));
809 Объявляет — UEdGraph* MacroGraph = GraphSoftPtr.LoadSynchronous();
810 Если (!MacroGraph)
812   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find macro graph named {MacroPath}", MacroPath)
813   Возвращает nullptr
816 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_MacroInstance::StaticClass());
817 Вызывает check(NodeSpawner != nullptr)
819 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda( [MacroGraph](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_MacroInstance* MacroNode = CastChecked<UK2Node_MacroInstance>(NewNode); MacroNode->SetMacroGraph(MacroGraph); } )
826 Объявляет — UK2Node_MacroInstance* Result = CastChecked<UK2Node_MacroInstance>(NodeSpawner->Invoke(Graph, {}, GetNodeLocation()));
827 Если (!Result)
829   Возвращает nullptr
832 Вызывает HandleNodeSpawned(Result)
833 Возвращает Result
```

<a id="sym-1006577"></a>

## UBlueprintGraphEditor::AddMacroNode::__anon6e53f5440402

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 821 · function

```
UBlueprintGraphEditor::AddMacroNode::__anon6e53f5440402(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 821–824

```
820 Захват лямбды — [MacroGraph]
822 Объявляет — UK2Node_MacroInstance* MacroNode = CastChecked<UK2Node_MacroInstance>(NewNode);
823 Вызывает MacroNode->SetMacroGraph(MacroGraph)
```

<a id="sym-1006578"></a>

## UBlueprintGraphEditor::AddBranchNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 836 · function

```
UK2Node_IfThenElse * UBlueprintGraphEditor::AddBranchNode()
```

AST · строки 836–852

```
838 Если (!IsValid())
840   Возвращает nullptr
843 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_IfThenElse::StaticClass());
844 Объявляет — UK2Node_IfThenElse* Result = CastChecked<UK2Node_IfThenElse>(NodeSpawner->Invoke(Graph, {}, GetNodeLocation()));
845 Если (!Result)
847   Возвращает nullptr
850 Вызывает HandleNodeSpawned(Result)
851 Возвращает Result
```

<a id="sym-1006579"></a>

## UBlueprintGraphEditor::AddReturnNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 854 · function

```
UK2Node_FunctionResult * UBlueprintGraphEditor::AddReturnNode()
```

AST · строки 854–870

```
856 Если (!IsValid())
858   Возвращает nullptr
861 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(UK2Node_FunctionResult::StaticClass());
862 Объявляет — UK2Node_FunctionResult* Result = CastChecked<UK2Node_FunctionResult>(NodeSpawner->Invoke(Graph, {}, GetNodeLocation()));
863 Если (!Result)
865   Возвращает nullptr
868 Вызывает HandleNodeSpawned(Result)
869 Возвращает Result
```

<a id="sym-1006580"></a>

## UBlueprintGraphEditor::AddGetMemberVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 872 · function

```
UK2Node_VariableGet * UBlueprintGraphEditor::AddGetMemberVariableNode(FName MemberName,const FString & ClassPath)
```

AST · строки 872–913

```
874 Если (!IsValid())
876   Возвращает nullptr
879 Объявляет — const UClass* Scope = Blueprint->SkeletonGeneratedClass;
880 Если (!ClassPath.IsEmpty())
882   Записывает в Scope значение GetClassFromPath(ClassPath)
884   Если (!Scope)
886     Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find class {ClassPath}", ClassPath)
887     Возвращает nullptr
891 Если (!Scope)
893   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to resolve scope")
894   Возвращает nullptr
897 Объявляет — const FProperty* Property = Scope->FindPropertyByName(MemberName);
898 Если (!Property)
900   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find member named {MemberName}", MemberName)
901   Возвращает nullptr
904 Объявляет — UBlueprintVariableNodeSpawner* Spawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Property);
905 Объявляет — UK2Node_VariableGet* Result = CastChecked<UK2Node_VariableGet>(Spawner->Invoke(Graph, {}, GetNodeLocation()));
906 Если (!Result)
908   Возвращает nullptr
911 Вызывает HandleNodeSpawned(Result)
912 Возвращает Result
```

<a id="sym-1006581"></a>

## UBlueprintGraphEditor::AddSetMemberVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 915 · function

```
UK2Node_VariableSet * UBlueprintGraphEditor::AddSetMemberVariableNode(FName MemberName,const FString & ClassPath)
```

AST · строки 915–950

```
917 Если (!IsValid())
919   Возвращает nullptr
922 Объявляет — const UClass* Scope = Blueprint->SkeletonGeneratedClass;
923 Если (!ClassPath.IsEmpty())
925   Записывает в Scope значение GetClassFromPath(ClassPath)
928 Если (!::IsValid(Scope))
930   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find Class for AddSetMemberVariableNode: {ClassPath}", ClassPath)
931   Возвращает nullptr
934 Объявляет — const FProperty* Property = Scope->FindPropertyByName(MemberName);
935 Если (!Property)
937   Вызывает UE_LOGFMT(LogBlueprint, Error, "Failed to find member for AddSetMemberVariableNode: {MemberName}", MemberName)
938   Возвращает nullptr
941 Объявляет — UBlueprintVariableNodeSpawner* Spawner = UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableSet::StaticClass(), Property);
942 Объявляет — UK2Node_VariableSet* Result = CastChecked<UK2Node_VariableSet>(Spawner->Invoke(Graph, {}, GetNodeLocation()));
943 Если (!Result)
945   Возвращает nullptr
948 Вызывает HandleNodeSpawned(Result)
949 Возвращает Result
```

<a id="sym-1006582"></a>

## UBlueprintGraphEditor::AddGetLocalVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 952 · function

```
UK2Node_VariableGet * UBlueprintGraphEditor::AddGetLocalVariableNode(FName LocalName)
```

AST · строки 952–988

```
954 Если (!IsValid())
956   Возвращает nullptr
959 Объявляет — UBlueprintVariableNodeSpawner* Spawner = nullptr;
960 Объявляет — FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, Graph, LocalName);
961 Если (VariableDescription)
964   Объявляет — FMemberReference Reference;
965   Вызывает Reference.SetLocalMember(LocalName, Graph->GetName(), VariableDescription->VarGuid)
966   Записывает в Spawner значение UBlueprintVariableNodeSpawner::CreateFromLocal( UK2Node_VariableGet::StaticClass(), Graph, *VariableDescription, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass))
969 Иначе
969   Если (const FProperty* Input = FindParameterByName(LocalName))
972     Записывает в Spawner значение UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(UK2Node_VariableGet::StaticClass(), Input, Graph)
975 Если (!Spawner)
977   Возвращает nullptr
980 Объявляет — UK2Node_VariableGet* Result = CastChecked<UK2Node_VariableGet>(Spawner->Invoke(Graph, {}, GetNodeLocation()));
981 Если (!Result)
983   Возвращает nullptr
986 Вызывает HandleNodeSpawned(Result)
987 Возвращает Result
```

<a id="sym-1006583"></a>

## UBlueprintGraphEditor::AddSetLocalVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 990 · function

```
UK2Node_VariableSet * UBlueprintGraphEditor::AddSetLocalVariableNode(FName LocalName)
```

AST · строки 990–1015

```
992 Если (!IsValid())
994   Возвращает nullptr
997 Объявляет — FBPVariableDescription* VariableDescription = FBlueprintEditorUtils::FindLocalVariable(Blueprint, Graph, LocalName);
998 Если (!VariableDescription)
1000   Возвращает nullptr
1003 Объявляет — FMemberReference Reference;
1004 Вызывает Reference.SetLocalMember(LocalName, Graph->GetName(), VariableDescription->VarGuid)
1005 Объявляет — UBlueprintVariableNodeSpawner* Spawner = UBlueprintVariableNodeSpawner::CreateFromLocal( UK2Node_VariableSet::StaticClass(), Graph, *VariableDescription, Reference.ResolveMember<FProperty>(Blueprint->SkeletonGeneratedClass));
1007 Объявляет — UK2Node_VariableSet* Result = CastChecked<UK2Node_VariableSet>(Spawner->Invoke(Graph, {}, GetNodeLocation()));
1008 Если (!Result)
1010   Возвращает nullptr
1013 Вызывает HandleNodeSpawned(Result)
1014 Возвращает Result
```

<a id="sym-1006584"></a>

## UBlueprintGraphEditor::AddCustomEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1017 · function

```
UK2Node_CustomEvent * UBlueprintGraphEditor::AddCustomEventNode(const FString & EventName)
```

AST · строки 1017–1067

```
1019 Если (!IsValid())
1021   Возвращает nullptr
1024 Если (!FBlueprintEditorUtils::IsEventGraph(Graph))
1026   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Cannot add custom event to {Graph} - it is not an event graph", Graph->GetPathName())
1027   Возвращает nullptr
1030 Объявляет — UK2Node_CustomEvent* NewNode = NewObject<UK2Node_CustomEvent>(Graph);
1031 Вызывает check(NewNode != nullptr)
1032 Вызывает NewNode->CreateNewGuid()
1036 Объявляет — const FVector2D Location = GetNodeLocation();
1037 Записывает в NewNode->NodePosX значение static_cast<int32>(Location.X)
1038 Записывает в NewNode->NodePosY значение static_cast<int32>(Location.Y)
1040 Записывает в NewNode->CustomFunctionName значение FBlueprintEditorUtils::FindUniqueCustomEventName(Blueprint)
1041 Записывает в NewNode->bIsEditable значение true
1042 Вызывает NewNode->SetFlags(RF_Transactional)
1043 Вызывает NewNode->AllocateDefaultPins()
1044 Вызывает NewNode->PostPlacedNewNode()
1046 Вызывает Graph->Modify()
1048 Вызывает Graph->AddNode(NewNode, /*bFromUI =*/true, /*bSelectNewNode =*/false)
1052 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = NewNode->MakeNameValidator();
1053 Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(EventName);
1054 Если (ValidatorResult != EValidatorResult::Ok)
1056   Вызывает UE_LOGFMT(LogBlueprint, Warning, "User provided name was invalid {ErrorMessage} - node named {FallbackName}", INameValidatorInterface::GetErrorText(EventName, ValidatorResult).ToString(), NewNode->CustomFunctionName)
1059 Иначе
1061   Записывает в NewNode->CustomFunctionName значение FName(*EventName)
1064 Вызывает HandleNodeSpawned(NewNode)
1066 Возвращает NewNode
```

<a id="sym-1006585"></a>

## UBlueprintGraphEditor::AddDispatcherEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1069 · function

```
UK2Node_Event * UBlueprintGraphEditor::AddDispatcherEventNode(FName DispatcherName,UClass * DeclaringClass)
```

AST · строки 1069–1130

```
1071 Если (!IsValid())
1073   Возвращает nullptr
1076 Если (!FBlueprintEditorUtils::IsEventGraph(Graph))
1078   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Cannot add dispatcher event node to {Graph} - it is not an event graph", Graph->GetPathName())
1081   Возвращает nullptr
1084 Если (!Blueprint->SkeletonGeneratedClass)
1086   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Cannot add dispatcher event node - {Blueprint} has no skeleton class", Blueprint->GetName())
1089   Возвращает nullptr
1092 Объявляет — FMulticastDelegateProperty* DelegateProperty = FindFProperty<FMulticastDelegateProperty>( Blueprint->SkeletonGeneratedClass, DispatcherName);
1094 Если (!DelegateProperty || !DelegateProperty->SignatureFunction)
1096   Вызывает UE_LOGFMT(LogBlueprint, Warning, "AddDispatcherEventNode: no dispatcher '{Name}' found on skeleton class", DispatcherName)
1099   Возвращает nullptr
1101 Если (DeclaringClass)
1103   Объявляет — UClass* EffectiveDeclaringClass = FBlueprintEditorUtils::GetSkeletonClass(DeclaringClass);
1104   Если (!EffectiveDeclaringClass)
1106     Записывает в EffectiveDeclaringClass значение DeclaringClass
1108   Если (DelegateProperty->GetOwnerClass() != EffectiveDeclaringClass)
1110     Вызывает UE_LOGFMT(LogBlueprint, Warning, "AddDispatcherEventNode: dispatcher '{Name}' is not declared on '{Class}' (declared on '{Owner}')", DispatcherName, *EffectiveDeclaringClass->GetName(), *DelegateProperty->GetOwnerClass()->GetName())
1113     Возвращает nullptr
1116 Объявляет — const UFunction* SignatureFunction = DelegateProperty->SignatureFunction;
1120 Объявляет — FName EventName = FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, DispatcherName.ToString());
1121 Объявляет — UK2Node_CustomEvent* NewNode = UK2Node_CustomEvent::CreateFromFunction( GetNodeLocation(), Graph, EventName.ToString(), SignatureFunction);
1123 Если (!NewNode)
1125   Возвращает nullptr
1128 Вызывает HandleNodeSpawned(NewNode)
1129 Возвращает NewNode
```

<a id="sym-1006586"></a>

## UBlueprintGraphEditor::RetargetNodeClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1132 · function

```
bool UBlueprintGraphEditor::RetargetNodeClass(UEdGraphNode * Node,UClass * OldClass,UClass * NewClass)
```

AST · строки 1132–1207

```
1134 Если (!Node || !OldClass || !NewClass)
1136   Возвращает false
1139 Если (UK2Node_DynamicCast* CastNode = Cast<UK2Node_DynamicCast>(Node))
1141   Объявляет — const UClass* CurrentClass = CastNode->TargetType;
1142   Если (CurrentClass == NewClass)
1144     Возвращает true
1146   Если (CurrentClass != OldClass)
1148     Возвращает false
1150   Записывает в CastNode->TargetType значение NewClass
1151   Вызывает CastNode->ReconstructNode()
1152   Возвращает true
1155 Если (UK2Node_CallFunction* CallNode = Cast<UK2Node_CallFunction>(Node))
1157   Объявляет — const UClass* CurrentClass = CallNode->FunctionReference.GetMemberParentClass();
1158   Если (CurrentClass == NewClass)
1160     Возвращает true
1162   Если (CurrentClass != OldClass)
1164     Возвращает false
1166   Вызывает CallNode->FunctionReference.SetExternalMember( CallNode->FunctionReference.GetMemberName(), NewClass)
1168   Вызывает CallNode->ReconstructNode()
1169   Возвращает true
1172 Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(Node))
1174   Объявляет — const UClass* CurrentClass = EventNode->EventReference.GetMemberParentClass();
1175   Если (CurrentClass == NewClass)
1177     Возвращает true
1179   Если (CurrentClass != OldClass)
1181     Возвращает false
1183   Вызывает EventNode->EventReference.SetExternalMember( EventNode->EventReference.GetMemberName(), NewClass)
1185   Вызывает EventNode->ReconstructNode()
1186   Возвращает true
1189 Если (UK2Node_BaseMCDelegate* DelegateNode = Cast<UK2Node_BaseMCDelegate>(Node))
1191   Объявляет — const UClass* CurrentClass = DelegateNode->DelegateReference.GetMemberParentClass();
1192   Если (CurrentClass == NewClass)
1194     Возвращает true
1196   Если (CurrentClass != OldClass)
1198     Возвращает false
1200   Вызывает DelegateNode->DelegateReference.SetExternalMember( DelegateNode->DelegateReference.GetMemberName(), NewClass)
1202   Вызывает DelegateNode->ReconstructNode()
1203   Возвращает true
1206 Возвращает false
```

<a id="sym-1006587"></a>

## UBlueprintGraphEditor::ListComponentEvents

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1209 · function

```
TArray<FName> UBlueprintGraphEditor::ListComponentEvents(UActorComponent * Component) const
```

AST · строки 1209–1224

```
1211 Объявляет — TArray<FName> Result;
1212 Если (!Component)
1214   Возвращает Result
1216 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropIt(Component->GetClass()); PropIt; ++PropIt)
1218   Если (PropIt->HasAnyPropertyFlags(CPF_BlueprintAssignable))
1220     Вызывает Result.Add(PropIt->GetFName())
1223 Возвращает Result
```

<a id="sym-1006588"></a>

## UBlueprintGraphEditor::AddComponentBoundEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1226 · function

```
UK2Node_ComponentBoundEvent * UBlueprintGraphEditor::AddComponentBoundEventNode(UActorComponent * Component,FName EventName)
```

AST · строки 1226–1290

```
1229 Если (!IsValid() || !Component || EventName == NAME_None)
1231   Возвращает nullptr
1233 Если (!FBlueprintEditorUtils::IsEventGraph(Graph))
1235   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Cannot add component bound event to {Graph} - it is not an event graph", Graph->GetPathName())
1236   Возвращает nullptr
1239 Если (!Blueprint->SkeletonGeneratedClass)
1241   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Cannot add component bound event - Blueprint {Blueprint} has not been compiled", Blueprint->GetName())
1242   Возвращает nullptr
1246 Объявляет — FObjectProperty* ComponentProperty = nullptr;
1247 Если (Blueprint->SimpleConstructionScript)
1249   Перебор — for (USCS_Node* SCSNode : Blueprint->SimpleConstructionScript->GetAllNodes())
1251     Если (SCSNode->ComponentTemplate == Component)
1253       Записывает в ComponentProperty значение FindFProperty<FObjectProperty>(Blueprint->SkeletonGeneratedClass, SCSNode->GetVariableName())
1254       Выходит из ближайшего цикла или switch — break;
1258 Если (!ComponentProperty)
1260   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Could not find a Blueprint property for component {Component}", Component->GetName())
1261   Возвращает nullptr
1264 Объявляет — FMulticastDelegateProperty* DelegateProperty = FindFProperty<FMulticastDelegateProperty>(Component->GetClass(), EventName);
1265 Если (!DelegateProperty)
1267   Вызывает UE_LOGFMT(LogBlueprint, Warning, "Could not find delegate {EventName} on {ComponentClass}", EventName, Component->GetClass()->GetName())
1268   Возвращает nullptr
1272 Если (const UK2Node_ComponentBoundEvent* Existing = FKismetEditorUtilities::FindBoundEventForComponent(Blueprint, EventName, ComponentProperty->GetFName()))
1274   Возвращает const_cast<UK2Node_ComponentBoundEvent*>(Existing)
1277 Объявляет — UK2Node_ComponentBoundEvent* NewNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_ComponentBoundEvent>( Graph, GetNodeLocation(), EK2NewNodeFlags::SelectNewNode, [ComponentProperty, DelegateProperty](UK2Node_ComponentBoundEvent* Instance) { Instance->InitializeComponentBoundEventParams(ComponentProperty, DelegateProperty); } );
1285 Если (NewNode)
1287   Вызывает HandleNodeSpawned(NewNode)
1289 Возвращает NewNode
```

<a id="sym-1006589"></a>

## UBlueprintGraphEditor::AddComponentBoundEventNode::__anon6e53f5440502

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1280 · function

```
UBlueprintGraphEditor::AddComponentBoundEventNode::__anon6e53f5440502(UK2Node_ComponentBoundEvent* Instance)
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — [ComponentProperty, DelegateProperty]
1281 Вызывает Instance->InitializeComponentBoundEventParams(ComponentProperty, DelegateProperty)
```

<a id="sym-1006590"></a>

## UBlueprintGraphEditor::AddCommentNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1292 · function

```
UEdGraphNode_Comment * UBlueprintGraphEditor::AddCommentNode(const FString & CommentText,FVector2D Location,FVector2D Size)
```

AST · строки 1292–1317

```
1294 Если (!IsValid())
1296   Возвращает nullptr
1299 Объявляет — UEdGraphNode_Comment* CommentNode = NewObject<UEdGraphNode_Comment>(Graph);
1300 Вызывает CommentNode->SetFlags(RF_Transactional)
1301 Записывает в CommentNode->NodePosX значение static_cast<int32>(Location.X)
1302 Записывает в CommentNode->NodePosY значение static_cast<int32>(Location.Y)
1303 Записывает в CommentNode->NodeWidth значение static_cast<int32>(Size.X)
1304 Записывает в CommentNode->NodeHeight значение static_cast<int32>(Size.Y)
1306 Вызывает CommentNode->PostPlacedNewNode()
1307 Вызывает CommentNode->AllocateDefaultPins()
1310 Записывает в CommentNode->NodeComment значение CommentText
1312 Вызывает Graph->Modify()
1313 Вызывает Graph->AddNode(CommentNode, /*bFromUI=*/true, /*bSelectNewNode=*/false)
1315 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
1316 Возвращает CommentNode
```

<a id="sym-1006591"></a>

## UBlueprintGraphEditor::AddCommentToNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1319 · function

```
UEdGraphNode_Comment * UBlueprintGraphEditor::AddCommentToNodes(const FString & CommentText,const TArray<UK2Node * > & Nodes,int32 Padding)
```

AST · строки 1319–1363

```
1321 Если (!IsValid() || Nodes.IsEmpty())
1323   Возвращает nullptr
1327 Объявляет — int32 MinX = TNumericLimits<int32>::Max();
1328 Объявляет — int32 MinY = TNumericLimits<int32>::Max();
1329 Объявляет — int32 MaxX = TNumericLimits<int32>::Min();
1330 Объявляет — int32 MaxY = TNumericLimits<int32>::Min();
1332 Перебор — for (UK2Node* Node : Nodes)
1334   Если (!Node)
1334     Переходит к следующей итерации — continue;
1335   Объявляет — const int32 W = Node->NodeWidth > 0 ? Node->NodeWidth : static_cast<int32>(UEdGraphSchema_K2::EstimateNodeWidth(Node));
1336   Объявляет — const int32 H = Node->NodeHeight > 0 ? Node->NodeHeight : static_cast<int32>(UEdGraphSchema_K2::EstimateNodeHeight(Node));
1337   Записывает в MinX значение FMath::Min(MinX, Node->NodePosX)
1338   Записывает в MinY значение FMath::Min(MinY, Node->NodePosY)
1339   Записывает в MaxX значение FMath::Max(MaxX, Node->NodePosX + W)
1340   Записывает в MaxY значение FMath::Max(MaxY, Node->NodePosY + H)
1343 Если (MinX > MaxX || MinY > MaxY)
1345   Возвращает nullptr
1348 Объявляет — const FVector2D Location(MinX - Padding, MinY - Padding);
1349 Объявляет — const FVector2D Size(MaxX - MinX + Padding * 2, MaxY - MinY + Padding * 2);
1351 Объявляет — UEdGraphNode_Comment* CommentNode = AddCommentNode(CommentText, Location, Size);
1352 Если (CommentNode)
1354   Перебор — for (UK2Node* Node : Nodes)
1356     Если (Node)
1358       Вызывает CommentNode->AddNodeUnderComment(Node)
1362 Возвращает CommentNode
```

<a id="sym-1006592"></a>

## UBlueprintGraphEditor::ListCommentNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1365 · function

```
TArray<UEdGraphNode_Comment * > UBlueprintGraphEditor::ListCommentNodes() const
```

AST · строки 1365–1374

```
1367 Объявляет — TArray<UEdGraphNode_Comment*> Result;
1368 Если (!IsValid())
1368   Возвращает Result
1369 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1371   Если (UEdGraphNode_Comment* Comment = Cast<UEdGraphNode_Comment>(Node))
1371     Вызывает Result.Add(Comment)
1373 Возвращает Result
```

<a id="sym-1006593"></a>

## UBlueprintGraphEditor::RemoveCommentNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1376 · function

```
void UBlueprintGraphEditor::RemoveCommentNode(UEdGraphNode_Comment * CommentNode)
```

AST · строки 1376–1382

```
1378 Если (!IsValid() || !CommentNode)
1378   Завершает вызов без значения
1379 Вызывает Graph->Modify()
1380 Вызывает Graph->RemoveNode(CommentNode)
1381 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1006594"></a>

## UBlueprintGraphEditor::AddNodePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1384 · function

```
bool UBlueprintGraphEditor::AddNodePin(UEdGraphNode * Node)
```

AST · строки 1384–1433

```
1386 Если (!IsValid() || !Node)
1388   Возвращает false
1392 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
1393 Если (!K2Node)
1395   Возвращает false
1400 Объявляет — IK2Node_AddPinInterface* AddPinNode = Cast<IK2Node_AddPinInterface>(K2Node);
1401 Если (AddPinNode && !AddPinNode->CanAddPin())
1403   Возвращает false
1406 Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(K2Node))
1408   Вызывает SwitchNode->Modify()
1409   Вызывает SwitchNode->AddPinToSwitchNode()
1410   Вызывает MarkBlueprintForPinChange(SwitchNode, Blueprint)
1411   Возвращает true
1414 Если (UK2Node_FormatText* FormatNode = Cast<UK2Node_FormatText>(K2Node))
1416   Вызывает FormatNode->Modify()
1417   Вызывает FormatNode->AddArgumentPin()
1418   Вызывает MarkBlueprintForPinChange(FormatNode, Blueprint)
1419   Возвращает true
1424 Если (AddPinNode)
1426   Вызывает K2Node->Modify()
1427   Вызывает AddPinNode->AddInputPin()
1428   Вызывает MarkBlueprintForPinChange(K2Node, Blueprint)
1429   Возвращает true
1432 Возвращает false
```

<a id="sym-1006595"></a>

## UBlueprintGraphEditor::RemoveNodePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1435 · function

```
bool UBlueprintGraphEditor::RemoveNodePin(UEdGraphNode * Node,const FBlueprintGraphPin & Pin)
```

AST · строки 1435–1574

```
1437 Если (!IsValid() || !Node)
1439   Возвращает false
1442 Объявляет — UEdGraphPin* NativePin = UBlueprintGraphPinLibrary::GetNativePinSafe(Pin);
1443 Если (!NativePin || NativePin->GetOwningNodeUnchecked() != Node)
1445   Возвращает false
1449 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
1450 Если (!K2Node)
1452   Возвращает false
1457 Объявляет — IK2Node_AddPinInterface* AddPinNode = Cast<IK2Node_AddPinInterface>(K2Node);
1458 Если (AddPinNode && !AddPinNode->CanRemovePin(NativePin))
1460   Возвращает false
1463 Если (UK2Node_Select* SelectNode = Cast<UK2Node_Select>(K2Node))
1465   Если (!SelectNode->CanRemoveOptionPinToNode())
1467     Возвращает false
1471   Объявляет — TArray<UEdGraphPin*> OptionPins;
1472   Вызывает SelectNode->GetOptionPins(OptionPins)
1473   Если (OptionPins.Num() == 0 || OptionPins.Last() != NativePin)
1475     Возвращает false
1477   Объявляет — const int32 PinCountBefore = SelectNode->Pins.Num();
1478   Вызывает SelectNode->Modify()
1479   Вызывает NativePin->Modify()
1480   Вызывает SelectNode->RemoveOptionPinToNode()
1481   Объявляет — const bool bRemoved = SelectNode->Pins.Num() < PinCountBefore;
1482   Если (bRemoved)
1484     Вызывает MarkBlueprintForPinChange(SelectNode, Blueprint)
1486   Возвращает bRemoved
1489 Если (UK2Node_FormatText* FormatNode = Cast<UK2Node_FormatText>(K2Node))
1491   Объявляет — const UEdGraphPin* FormatPin = FormatNode->GetFormatPin();
1492   Объявляет — int32 ArgIndex = INDEX_NONE;
1493   Объявляет — int32 Count = 0;
1494   Перебор — for (UEdGraphPin* ExistingPin : FormatNode->Pins)
1496     Если (ExistingPin->Direction == EGPD_Input && ExistingPin != FormatPin)
1498       Если (ExistingPin == NativePin)
1500         Записывает в ArgIndex значение Count
1501         Выходит из ближайшего цикла или switch — break;
1503       Операция — ++Count
1506   Если (ArgIndex == INDEX_NONE)
1508     Возвращает false
1510   Объявляет — const int32 PinCountBefore = FormatNode->Pins.Num();
1511   Вызывает FormatNode->Modify()
1512   Вызывает NativePin->Modify()
1513   Вызывает FormatNode->RemoveArgument(ArgIndex)
1514   Объявляет — const bool bRemoved = FormatNode->Pins.Num() < PinCountBefore;
1515   Если (bRemoved)
1517     Вызывает MarkBlueprintForPinChange(FormatNode, Blueprint)
1519   Возвращает bRemoved
1522 Если (UK2Node_ExecutionSequence* SequenceNode = Cast<UK2Node_ExecutionSequence>(K2Node))
1524   Если (!SequenceNode->CanRemoveExecutionPin())
1526     Возвращает false
1528   Объявляет — const int32 PinCountBefore = SequenceNode->Pins.Num();
1529   Вызывает SequenceNode->Modify()
1530   Вызывает NativePin->Modify()
1531   Вызывает SequenceNode->RemovePinFromExecutionNode(NativePin)
1532   Объявляет — const bool bRemoved = SequenceNode->Pins.Num() < PinCountBefore;
1533   Если (bRemoved)
1535     Вызывает MarkBlueprintForPinChange(SequenceNode, Blueprint)
1537   Возвращает bRemoved
1540 Если (UK2Node_Switch* SwitchNode = Cast<UK2Node_Switch>(K2Node))
1545   Объявляет — const int32 PinCountBefore = SwitchNode->Pins.Num();
1546   Объявляет — const bool bWasVisible = !NativePin->bAdvancedView;
1547   Объявляет — const int32 LinkCountBefore = NativePin->LinkedTo.Num();
1548   Вызывает SwitchNode->Modify()
1549   Вызывает NativePin->Modify()
1550   Вызывает SwitchNode->RemovePinFromSwitchNode(NativePin)
1551   Объявляет — const bool bRemoved = SwitchNode->Pins.Num() < PinCountBefore || (bWasVisible && NativePin->bAdvancedView) || NativePin->LinkedTo.Num() < LinkCountBefore;
1555   Если (bRemoved)
1557     Вызывает MarkBlueprintForPinChange(SwitchNode, Blueprint)
1559   Возвращает bRemoved
1564 Если (AddPinNode)
1566   Вызывает K2Node->Modify()
1567   Вызывает NativePin->Modify()
1568   Вызывает AddPinNode->RemoveInputPin(NativePin)
1569   Вызывает MarkBlueprintForPinChange(K2Node, Blueprint)
1570   Возвращает true
1573 Возвращает false
```

<a id="sym-1006596"></a>

## UBlueprintGraphEditor::RemoveNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1576 · function

```
void UBlueprintGraphEditor::RemoveNodes(const TArray<UK2Node * > & Nodes)
```

AST · строки 1576–1610

```
1578 Если (!IsValid())
1580   Завершает вызов без значения
1583 Объявляет — bool bNeedToModifyStructurally = false;
1584 Перебор — for(UK2Node* Node : Nodes)
1586   Если (!Node)
1588     Переходит к следующей итерации — continue;
1591   Если (Node->CanUserDeleteNode())
1593     Если (Node->NodeCausesStructuralBlueprintChange())
1595       Записывает в bNeedToModifyStructurally значение true
1598     Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, Node, true)
1602 Если (bNeedToModifyStructurally)
1604   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1606 Иначе
1608   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1006597"></a>

## UBlueprintGraphEditor::AddGraphInputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1612 · function

```
FBlueprintGraphPin UBlueprintGraphEditor::AddGraphInputParameter(FName InputName,const FEdGraphPinType & PinType,const FString & Value)
```

AST · строки 1612–1637

```
1614 Если (!IsValid())
1616   Возвращает FBlueprintGraphPin{}
1619 Объявляет — UK2Node_FunctionEntry* Entry = GetFunctionEntryNode();
1620 Если (!Entry)
1622   Возвращает FBlueprintGraphPin{}
1625 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
1626 Вызывает Entry->Modify()
1627 Объявляет — UEdGraphPin* Pin = Entry->CreateUserDefinedPin(InputName, PinType != FEdGraphPinType() ? PinType : UBlueprintEditorLibrary::GetBasicTypeByName(UEdGraphSchema_K2::PC_Boolean), EGPD_Output);
1630 Если (Pin)
1632   Вызывает Schema->TrySetDefaultValue(*Pin, Value, false)
1633   Возвращает UBlueprintGraphPinLibrary::FromNativePin(Pin)
1636 Возвращает FBlueprintGraphPin{}
```

<a id="sym-1006598"></a>

## UBlueprintGraphEditor::IsValid

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1639 · function

```
bool UBlueprintGraphEditor::IsValid() const
```

AST · строки 1639–1642

```
1641 Возвращает ::IsValid(Graph) && ::IsValid(Blueprint)
```

<a id="sym-1006599"></a>

## UBlueprintGraphEditor::GetNodeLocation

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1644 · function

```
FVector2D UBlueprintGraphEditor::GetNodeLocation()
```

AST · строки 1644–1656

```
1646 Объявляет — const double GRID_SIZE = 120.0;
1647 Объявляет — const double X_LIMIT = 2000.0;
1649 Обновляет SpawnLocation операцией += с FVector2D(GRID_SIZE, 0.0)
1650 Если (SpawnLocation.X > X_LIMIT)
1652   Записывает в SpawnLocation.X значение 0.0
1653   Обновляет SpawnLocation.Y операцией += с GRID_SIZE
1655 Возвращает SpawnLocation
```

<a id="sym-1006600"></a>

## UBlueprintGraphEditor::GetFunctionEntryNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1658 · function

```
UK2Node_FunctionEntry * UBlueprintGraphEditor::GetFunctionEntryNode() const
```

AST · строки 1658–1673

```
1660 Если (!IsValid())
1662   Возвращает nullptr
1665 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
1666 Вызывает Graph->GetNodesOfClass(EntryNodes)
1667 Если (EntryNodes.Num() != 1)
1669   Возвращает nullptr
1672 Возвращает EntryNodes[0]
```

<a id="sym-1006601"></a>

## UBlueprintGraphEditor::HandleNodeSpawned

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1675 · function

```
void UBlueprintGraphEditor::HandleNodeSpawned(UK2Node * Result)
```

AST · строки 1675–1693

```
1677 Вызывает UE_LOGFMT(LogBlueprint, Display, "Node {node_path} spawn at ({pos_x},{pox_y})", Result->GetPathName(), Result->NodePosX, Result->NodePosY)
1679 Если (Result->GetSchema()->MarkBlueprintDirtyFromNewNode(Blueprint, Result))
1681   Завершает вызов без значения
1684 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Result);
1685 Если (Result->NodeCausesStructuralBlueprintChange())
1687   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1689 Иначе
1691   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1006602"></a>

## UBlueprintGraphEditor::FindParameterByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1695 · function

```
const FProperty * UBlueprintGraphEditor::FindParameterByName(FName Name) const
```

AST · строки 1695–1714

```
1697 Объявляет — const UFunction* SkeletonFunction = GetSkeletonFunction();
1698 Если (!SkeletonFunction)
1700   Возвращает nullptr
1703 Цикл — for (TFieldIterator<FProperty> ParamIt(SkeletonFunction); ParamIt && (ParamIt->PropertyFlags & CPF_Parm); ++ParamIt)
1705   Объявляет — FProperty* Param = *ParamIt;
1706   Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_ReturnParm) && (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm));
1707   Если (bIsFunctionInput && Param->GetFName() == Name)
1709     Возвращает *ParamIt
1713 Возвращает nullptr
```

<a id="sym-1006603"></a>

## UBlueprintGraphEditor::FindLocalByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1716 · function

```
const FProperty * UBlueprintGraphEditor::FindLocalByName(FName Name) const
```

AST · строки 1716–1740

```
1718 Объявляет — const UFunction* SkeletonFunction = GetSkeletonFunction();
1719 Если (!SkeletonFunction)
1721   Возвращает nullptr
1724 Объявляет — TFieldIterator<FProperty> ParamIt(SkeletonFunction);
1726 Цикл с условием — while(ParamIt && (ParamIt->PropertyFlags & CPF_Parm))
1728   Операция — ++ParamIt
1730 Цикл с условием — while(ParamIt)
1732   Если ((*ParamIt)->GetFName() == Name)
1734     Возвращает *ParamIt
1736   Операция — ++ParamIt
1739 Возвращает nullptr
```

<a id="sym-1006604"></a>

## UBlueprintGraphEditor::GetSkeletonFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1742 · function

```
const UFunction * UBlueprintGraphEditor::GetSkeletonFunction() const
```

AST · строки 1742–1747

```
1744 Возвращает Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass->FindFunctionByName(Graph->GetFName()) : nullptr
```

<a id="sym-1006605"></a>

## UBlueprintGraphEditor::GetSkeletonFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1749 · function

```
UFunction * UBlueprintGraphEditor::GetSkeletonFunction()
```

AST · строки 1749–1753

```
1751 Объявляет — const UBlueprintGraphEditor* Self = this;
1752 Возвращает const_cast<UFunction*>(Self->GetSkeletonFunction())
```

<a id="sym-1006606"></a>

## UBlueprintGraphEditor::GetClassFromPath

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1755 · function

```
const UClass * UBlueprintGraphEditor::GetClassFromPath(const FString & ClassPath)
```

AST · строки 1755–1764

```
1757 Объявляет — TSoftObjectPtr<UClass> ClassSoftPtr = TSoftObjectPtr<UClass>(FSoftObjectPath(ClassPath));
1758 Объявляет — const UClass* Class = ClassSoftPtr.LoadSynchronous();
1759 Если (Class)
1761   Возвращает Class
1763 Возвращает nullptr
```

<a id="sym-1006607"></a>

## UBlueprintGraphEditor::SetFunctionFlagImpl

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1766 · function

```
void UBlueprintGraphEditor::SetFunctionFlagImpl(UFunction * Function,UK2Node_FunctionEntry * EntryNode,EFunctionFlags Flag,bool bIsSet)
```

AST · строки 1766–1786

```
1768 Если (!ensure(EntryNode) || !ensure(Function))
1770   Завершает вызов без значения
1773 Вызывает EntryNode->Modify()
1774 Вызывает Function->Modify()
1776 Если (bIsSet)
1778   Обновляет Function->FunctionFlags операцией |= с Flag
1779   Вызывает EntryNode->SetExtraFlags(EntryNode->GetExtraFlags() | Flag)
1781 Иначе
1783   Обновляет Function->FunctionFlags операцией &= с ~Flag
1784   Вызывает EntryNode->SetExtraFlags(EntryNode->GetExtraFlags() & ~Flag)
```

<a id="sym-1006608"></a>

## UBlueprintGraphEditor::ListAvailableNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1788 · function

```
void UBlueprintGraphEditor::ListAvailableNodes(TArray<FString> & Result,const TArray<FBlueprintGraphPin> & ContextPins) const
```

AST · строки 1788–1847

```
1790 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintGraphEditor::ListAvailableNodes)
1792 Вызывает Result.Reset()
1793 Если (!IsValid())
1795   Завершает вызов без значения
1797 Объявляет — FBlueprintActionFilter Filter;
1798 Объявляет — FBlueprintActionContext& FilterContext = Filter.Context;
1799 Перебор — for (const FBlueprintGraphPin& ContextPin : ContextPins)
1801   Если (UEdGraphPin* NativePin = UBlueprintGraphPinLibrary::GetNativePinSafe(ContextPin))
1803     Вызывает FilterContext.Pins.Add(NativePin)
1807 Вызывает FilterContext.Graphs.Add(Graph)
1808 Вызывает FilterContext.Blueprints.Add(Blueprint)
1810 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1811 Объявляет — FBlueprintActionDatabase::FActionRegistry const& ActionRegistry = ActionDatabase.GetAllActions();
1813 Цикл — for (auto Iterator(ActionRegistry.CreateConstIterator()); Iterator; ++Iterator)
1815   Объявляет — const FObjectKey& ObjKey = Iterator->Key;
1816   Объявляет — const FBlueprintActionDatabase::FActionList& ActionList = Iterator->Value;
1818   Если (UObject* ActionObject = ObjKey.ResolveObjectPtr())
1820     Перебор — for (UBlueprintNodeSpawner const* NodeSpawner : ActionList)
1822       Объявляет — FBlueprintActionInfo BlueprintAction(ActionObject, NodeSpawner);
1824       Объявляет — bool bPassedFilter = !Filter.IsFiltered(BlueprintAction);
1826       Если (bPassedFilter)
1828         Объявляет — UBlueprintNodeSpawner const* Action = BlueprintAction.NodeSpawner;
1829         Если (!Action)
1831           Переходит к следующей итерации — continue;
1833         Объявляет — FBlueprintActionUiSpec UISpec = Action->GetUiSpec(FilterContext, BlueprintAction.GetBindings());
1834         Объявляет — FString NameAndCategory = FString::Printf(TEXT("%s|%s"), *UISpec.Category.ToString().Replace(TEXT(" "), TEXT("")), *UISpec.MenuName.ToString().Replace(TEXT(" "), TEXT("")));
1837         Вызывает Result.Add(NameAndCategory)
1841   Иначе
1844     Вызывает ActionDatabase.DeferredRemoveEntry(ObjKey)
```

<a id="sym-1006609"></a>

## UBlueprintGraphEditor::CreateNodeFromName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.cpp, строка 1849 · function

```
UEdGraphNode * UBlueprintGraphEditor::CreateNodeFromName(const FString & NodeWithCategory,FVector2D const Location,const TArray<FBlueprintGraphPin> & ContextPins,UClass * DeclaringClass)
```

AST · строки 1849–1968

```
1851 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBlueprintGraphEditor::ListAvailableNodes)
1853 Если (!IsValid())
1855   Возвращает nullptr
1857 Объявляет — FBlueprintActionFilter Filter;
1858 Объявляет — FBlueprintActionContext& FilterContext = Filter.Context;
1859 Вызывает FilterContext.Graphs.Add(Graph)
1860 Вызывает FilterContext.Blueprints.Add(Blueprint)
1861 Перебор — for (const FBlueprintGraphPin& ContextPin : ContextPins)
1863   Если (UEdGraphPin* NativePin = UBlueprintGraphPinLibrary::GetNativePinSafe(ContextPin))
1865     Вызывает FilterContext.Pins.Add(NativePin)
1869 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1870 Объявляет — FBlueprintActionDatabase::FActionRegistry const& ActionRegistry = ActionDatabase.GetAllActions();
1872 Цикл — for (auto Iterator(ActionRegistry.CreateConstIterator()); Iterator; ++Iterator)
1874   Объявляет — const FObjectKey& ObjKey = Iterator->Key;
1875   Объявляет — const FBlueprintActionDatabase::FActionList& ActionList = Iterator->Value;
1877   Если (UObject* ActionObject = ObjKey.ResolveObjectPtr())
1879     Перебор — for (UBlueprintNodeSpawner const* NodeSpawner : ActionList)
1881       Объявляет — FBlueprintActionInfo BlueprintAction(ActionObject, NodeSpawner);
1883       Объявляет — bool bPassedFilter = !Filter.IsFiltered(BlueprintAction);
1885       Если (bPassedFilter)
1887         Объявляет — UBlueprintNodeSpawner const* Action = BlueprintAction.NodeSpawner;
1888         Если (!Action)
1890           Переходит к следующей итерации — continue;
1892         Объявляет — FBlueprintActionUiSpec UISpec = Action->GetUiSpec(FilterContext, BlueprintAction.GetBindings());
1893         Объявляет — FString NameAndCategory = FString::Printf(TEXT("%s|%s"), *UISpec.Category.ToString().Replace(TEXT(" "), TEXT("")), *UISpec.MenuName.ToString().Replace(TEXT(" "), TEXT("")));
1896         Если (NodeWithCategory.Equals(NameAndCategory, ESearchCase::CaseSensitive))
1898           Если (DeclaringClass)
1902             Объявляет — UClass* EffectiveDeclaringClass = FBlueprintEditorUtils::GetSkeletonClass(DeclaringClass);
1903             Если (!EffectiveDeclaringClass)
1905               Записывает в EffectiveDeclaringClass значение DeclaringClass
1907             Если (const UFunction* Func = Cast<UFunction>(ActionObject))
1909               Если (Func->GetOwnerClass() != EffectiveDeclaringClass)
1911                 Переходит к следующей итерации — continue;
1914             Иначе
1914               Если (const UClass* ActionClass = Cast<UClass>(ActionObject))
1916                 Если (ActionClass != DeclaringClass)
1918                   Переходит к следующей итерации — continue;
1921               Иначе
1921                 Если (const UBlueprint* ActionBlueprint = Cast<UBlueprint>(ActionObject))
1925                   Если (ActionBlueprint->SkeletonGeneratedClass != EffectiveDeclaringClass)
1927                     Переходит к следующей итерации — continue;
1930                 Иначе
1930                   Если (const UBlueprintDelegateNodeSpawner* DelegateSpawner = Cast<UBlueprintDelegateNodeSpawner>(Action))
1933                     Если (const FMulticastDelegateProperty* DelegateProp = DelegateSpawner->GetDelegateProperty())
1936                       Если (DelegateProp->GetOwnerClass() != EffectiveDeclaringClass)
1938                         Переходит к следующей итерации — continue;
1943           Объявляет — UEdGraphNode* SpawnedNode = Action->Invoke(Graph, BlueprintAction.GetBindings(), Location);
1944           Если (!SpawnedNode)
1946             Переходит к следующей итерации — continue;
1948           Перебор — for (UEdGraphPin* Pin : FilterContext.Pins)
1950             Вызывает SpawnedNode->AutowireNewNode(Pin)
1952           Если (UK2Node* K2Node = Cast<UK2Node>(SpawnedNode))
1954             Вызывает HandleNodeSpawned(K2Node)
1956           Возвращает SpawnedNode
1961   Иначе
1964     Вызывает ActionDatabase.DeferredRemoveEntry(ObjKey)
1967 Возвращает nullptr
```

<a id="sym-1006610"></a>

## UBlueprintGraphEditor::UBlueprintGraphEditor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 60 · prototype

```
UBlueprintGraphEditor::UBlueprintGraphEditor()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006540)

Комментарий исходника

```
This won't dissuade external NewObject calls, but HideDropDown keeps the editor clients away
Please instantiate this object using one of the provided factory functions (e.g. CreateAndEditFunctionGraph)
```

<a id="sym-1006611"></a>

## UBlueprintGraphEditor::CreateAndEditFunctionGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 65 · prototype

```
UBlueprintGraphEditor * UBlueprintGraphEditor::CreateAndEditFunctionGraph(UBlueprint * Blueprint,const FString & FuncName=FString (TEXT ("NewFunction")))
```

[Разбор связанной реализации](symbols-1007.md#sym-1006541)

Комментарий исходника

```
returns a new UBlueprintGraphEditor for a graph in InBlueprint, creating a new graph named FuncName - useful for creating new function graphs
```

<a id="sym-1006612"></a>

## UBlueprintGraphEditor::GetGraphEditorByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 69 · prototype

```
UBlueprintGraphEditor * UBlueprintGraphEditor::GetGraphEditorByName(UBlueprint * InBlueprint,FName GraphName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006542)

Комментарий исходника

```
returns a new UBlueprintGraphEditor for a graph in InBlueprint named GraphName - useful for editing graphs that already exist
```

<a id="sym-1006613"></a>

## UBlueprintGraphEditor::GetGraphEditor

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 73 · prototype

```
UBlueprintGraphEditor * UBlueprintGraphEditor::GetGraphEditor(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006545)

Комментарий исходника

```
returns a new UBlueprintGraphEditor for the provided graph - useful for editing graphs that already exist
```

<a id="sym-1006614"></a>

## UBlueprintGraphEditor::GetGraph

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 76 · function

```
UEdGraph * UBlueprintGraphEditor::GetGraph() const
```

AST · строки 76–76

```
76 Возвращает Graph
```

<a id="sym-1006615"></a>

## UBlueprintGraphEditor::ListAllNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 82 · prototype

```
void UBlueprintGraphEditor::ListAllNodes(TArray<UK2Node * > & OutNodes)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006546)

Комментарий исходника

```
Lists all nodes in the graph
```

<a id="sym-1006616"></a>

## UBlueprintGraphEditor::ListNodesOfClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 87 · prototype

```
void UBlueprintGraphEditor::ListNodesOfClass(TArray<UK2Node * > & OutNodes,TSubclassOf<UK2Node> Class)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006547)

Комментарий исходника

```
Lists nodes of the type provided by the Class input
```

<a id="sym-1006617"></a>

## UBlueprintGraphEditor::ListNodesWithErrors

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 92 · prototype

```
void UBlueprintGraphEditor::ListNodesWithErrors(TArray<UK2Node * > & OutNodes)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006548)

Комментарий исходника

```
Lists nodes with EMessageSeverity::Error level compiler messages
```

<a id="sym-1006618"></a>

## UBlueprintGraphEditor::ListNodesWithWarnings

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 97 · prototype

```
void UBlueprintGraphEditor::ListNodesWithWarnings(TArray<UK2Node * > & OutNodes)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006549)

Комментарий исходника

```
Lists nodes with EMessageSeverity::Warning level compiler messages
```

<a id="sym-1006619"></a>

## UBlueprintGraphEditor::ListNodesWithNotes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 102 · prototype

```
void UBlueprintGraphEditor::ListNodesWithNotes(TArray<UK2Node * > & OutNodes)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006550)

Комментарий исходника

```
Lists nodes with EMessageSeverity::Info level compiler messages
```

<a id="sym-1006620"></a>

## UBlueprintGraphEditor::ListAvailableNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 108 · prototype

```
void UBlueprintGraphEditor::ListAvailableNodes(TArray<FString> & Result,const TArray<FBlueprintGraphPin> & ContextPins) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006608)

Комментарий исходника

```
List all of the nodes by name that can be added to this graph
```

<a id="sym-1006621"></a>

## UBlueprintGraphEditor::CreateNodeFromName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 120 · prototype

```
UEdGraphNode * UBlueprintGraphEditor::CreateNodeFromName(const FString & NodeWithCategory,FVector2D const Location,const TArray<FBlueprintGraphPin> & ContextPins,UClass * DeclaringClass=nullptr)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006609)

Комментарий исходника

```
Creates node from Catagory and Name. Example:
		- 'Development|PrintString'
		- 'Utilities|Operators|Add'
		- 'Utilities|FlowControl|Branch'
		- 'Math|Vector|VectorLength'
When multiple actions share the same Category|Name string , pass DeclaringClass to 
select the action belonging to that specific class.
```

<a id="sym-1006622"></a>

## UBlueprintGraphEditor::AddGraphInputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 127 · prototype

```
FBlueprintGraphPin UBlueprintGraphEditor::AddGraphInputParameter(FName InputName,const FEdGraphPinType & PinType=FEdGraphPinType (),const FString & Value=FString ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006597)

Комментарий исходника

```
Adds a graph input parameter with name InputName, and optional PinType and Value. Returns the added pin.
By default the type will be a boolean as defined by UBlueprintEditorLibrary.
```

<a id="sym-1006623"></a>

## UBlueprintGraphEditor::RemoveGraphInputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 133 · prototype

```
bool UBlueprintGraphEditor::RemoveGraphInputParameter(FName InputName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006551)

Комментарий исходника

```
Removes the graph input parameter specified by InputName
```

<a id="sym-1006624"></a>

## UBlueprintGraphEditor::FindGraphEntryPin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 139 · prototype

```
FBlueprintGraphPin UBlueprintGraphEditor::FindGraphEntryPin() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006552)

Комментарий исходника

```
Returns the 'entry' pin for the graph, e.g. the 'then' pin of the entry node
```

<a id="sym-1006625"></a>

## UBlueprintGraphEditor::FindEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 148 · prototype

```
UK2Node_Event * UBlueprintGraphEditor::FindEventNode(FName EventName) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006553)

Комментарий исходника

```
Returns the event node associated with EventName - aka Member Name
of the event. Names will not resolve against the display name, so e.g. 'Begin Play'
is not a valid member name - instead search for ReceiveBeginPlay, the underlying
BlueprintImplementableEvent
```

<a id="sym-1006626"></a>

## UBlueprintGraphEditor::AddGraphOutputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 155 · prototype

```
UK2Node_FunctionResult * UBlueprintGraphEditor::AddGraphOutputParameter(FName OutputName,const FEdGraphPinType & PinType=FEdGraphPinType ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006554)

Комментарий исходника

```
Adds a graph output parameter, returning the UK2Node_FunctionResult that has the new output on it.
By default the type will be a boolean as defined by UBlueprintEditorLibrary.
```

<a id="sym-1006627"></a>

## UBlueprintGraphEditor::RemoveGraphOutputParameter

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 161 · prototype

```
bool UBlueprintGraphEditor::RemoveGraphOutputParameter(FName OutputName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006555)

Комментарий исходника

```
Removes the output parameter specified by OutputName, returns true if there is a variable and it is removed
```

<a id="sym-1006628"></a>

## UBlueprintGraphEditor::ListLocalVariableNames

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 167 · prototype

```
void UBlueprintGraphEditor::ListLocalVariableNames(TArray<FString> & OutLocalVariableNames) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006556)

Комментарий исходника

```
Lists the names of the local variables in the function.
```

<a id="sym-1006629"></a>

## UBlueprintGraphEditor::GetLocalVariableType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 173 · prototype

```
TOptional<FEdGraphPinType> UBlueprintGraphEditor::GetLocalVariableType(const FString & LocalVariableName) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006557)

Комментарий исходника

```
Returns the type of a local variable, unset if no variable is found.
```

<a id="sym-1006630"></a>

## UBlueprintGraphEditor::GetLocalVariableDefaultValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 179 · prototype

```
TOptional<FString> UBlueprintGraphEditor::GetLocalVariableDefaultValue(const FString & LocalVariableName) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006558)

Комментарий исходника

```
Returns the default value of a local variable, unset if no variable is found.
```

<a id="sym-1006631"></a>

## UBlueprintGraphEditor::SetLocalVariableDefaultValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 186 · prototype

```
bool UBlueprintGraphEditor::SetLocalVariableDefaultValue(const FString & LocalVariableName,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006559)

Комментарий исходника

```
Set default value of a local variable. Returns false if the operation fails
either because the value is invalid or there is no variable of the specified name.
```

<a id="sym-1006632"></a>

## UBlueprintGraphEditor::AddLocalVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 193 · prototype

```
bool UBlueprintGraphEditor::AddLocalVariable(FName LocalName,const FEdGraphPinType & PinType=FEdGraphPinType (),const FString & Value=FString ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006560)

Комментарий исходника

```
Adds a local variable, use BlueprintEditorLibrary to specify a type. A default value can optionally be provided.
By default the type will be a boolean as defined by UBlueprintEditorLibrary.
```

<a id="sym-1006633"></a>

## UBlueprintGraphEditor::RemoveLocalVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 198 · prototype

```
bool UBlueprintGraphEditor::RemoveLocalVariable(FName LocalName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006561)

Комментарий исходника

```
Removes the local variable with the corresponding name, returns true if there is a variable and it is removed
```

<a id="sym-1006634"></a>

## UBlueprintGraphEditor::AddMemberVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 205 · prototype

```
bool UBlueprintGraphEditor::AddMemberVariable(FName MemberName,const FEdGraphPinType & PinType=FEdGraphPinType (),const FString & Value=FString ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006562)

Комментарий исходника

```
Adds a member variable, use BlueprintEditorLibrary to specify a type. A default value can optionally be provided.
By default the type will be a boolean as defined by UBlueprintEditorLibrary.
```

<a id="sym-1006635"></a>

## UBlueprintGraphEditor::RemoveMemberVariable

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 210 · prototype

```
bool UBlueprintGraphEditor::RemoveMemberVariable(FName MemberName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006563)

Комментарий исходника

```
Removes the member variable with the corresponding name, returns true if there is a variable and it is removed
```

<a id="sym-1006636"></a>

## UBlueprintGraphEditor::SetIsPureFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 216 · prototype

```
void UBlueprintGraphEditor::SetIsPureFunction(bool bIsPure=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006564)

Комментарий исходника

```
Sets the graph's FUNC_BlueprintPure flag
```

<a id="sym-1006637"></a>

## UBlueprintGraphEditor::SetIsCallInEditorFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 221 · prototype

```
void UBlueprintGraphEditor::SetIsCallInEditorFunction(bool bCallInEditor=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006565)

Комментарий исходника

```
Sets the graph's callability in editor
```

<a id="sym-1006638"></a>

## UBlueprintGraphEditor::SetFunctionIsPublic

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 226 · prototype

```
void UBlueprintGraphEditor::SetFunctionIsPublic()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006566)

Комментарий исходника

```
Sets the graph's visibility to public
```

<a id="sym-1006639"></a>

## UBlueprintGraphEditor::SetFunctionIsProtected

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 231 · prototype

```
void UBlueprintGraphEditor::SetFunctionIsProtected()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006567)

Комментарий исходника

```
Sets the graph's visibility to protected
```

<a id="sym-1006640"></a>

## UBlueprintGraphEditor::SetFunctionIsPrivate

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 236 · prototype

```
void UBlueprintGraphEditor::SetFunctionIsPrivate()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006568)

Комментарий исходника

```
Sets the graph's visibility to private
```

<a id="sym-1006641"></a>

## UBlueprintGraphEditor::SetIsConstFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 241 · prototype

```
void UBlueprintGraphEditor::SetIsConstFunction(bool bIsConst=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006569)

Комментарий исходника

```
Sets the graph's FUNC_Const flag
```

<a id="sym-1006642"></a>

## UBlueprintGraphEditor::SetIsExecFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 246 · prototype

```
void UBlueprintGraphEditor::SetIsExecFunction(bool bIsExec=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006570)

Комментарий исходника

```
Sets the graph's FUNC_Exec flag
```

<a id="sym-1006643"></a>

## UBlueprintGraphEditor::SetIsThreadSafeFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 251 · prototype

```
void UBlueprintGraphEditor::SetIsThreadSafeFunction(bool bIsThreadSafe=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006571)

Комментарий исходника

```
Sets the graph's thread safety status
```

<a id="sym-1006644"></a>

## UBlueprintGraphEditor::SetIsUnsafeDuringActorConstructionFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 256 · prototype

```
void UBlueprintGraphEditor::SetIsUnsafeDuringActorConstructionFunction(bool bIsUnsafeDuringActorConstruction=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006572)

Комментарий исходника

```
Sets the graph's construction script safety status
```

<a id="sym-1006645"></a>

## UBlueprintGraphEditor::SetIsDeprecatedFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 261 · prototype

```
void UBlueprintGraphEditor::SetIsDeprecatedFunction(bool bIsDeprecated=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006573)

Комментарий исходника

```
Sets the graph's deprecation status
```

<a id="sym-1006646"></a>

## UBlueprintGraphEditor::SetDeprecationMessageOnFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 266 · prototype

```
void UBlueprintGraphEditor::SetDeprecationMessageOnFunction(FText Message)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006574)

Комментарий исходника

```
Sets the graph's deprecation message
```

<a id="sym-1006647"></a>

## UBlueprintGraphEditor::AddCallFunctionNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 272 · prototype

```
UK2Node_CallFunction * UBlueprintGraphEditor::AddCallFunctionNode(const FString & FunctionPath)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006575)

Комментарий исходника

```
Creates a UK2Node_CallFunction in the current graph invoking the function specified by FunctionPath
```

<a id="sym-1006648"></a>

## UBlueprintGraphEditor::AddMacroNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 277 · prototype

```
UK2Node_MacroInstance * UBlueprintGraphEditor::AddMacroNode(const FString & MacroPath)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006576)

Комментарий исходника

```
Creates a UK2Node_MacroInstance in the current graph for the provided MacroPath
```

<a id="sym-1006649"></a>

## UBlueprintGraphEditor::AddBranchNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 283 · prototype

```
UK2Node_IfThenElse * UBlueprintGraphEditor::AddBranchNode()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006578)

Комментарий исходника

```
Creates a UK2Node_IfThenElse in the current graph
```

<a id="sym-1006650"></a>

## UBlueprintGraphEditor::AddReturnNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 288 · prototype

```
UK2Node_FunctionResult * UBlueprintGraphEditor::AddReturnNode()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006579)

Комментарий исходника

```
Creates a UK2Node_FunctionResult in the current graph
```

<a id="sym-1006651"></a>

## UBlueprintGraphEditor::AddGetMemberVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 296 · prototype

```
UK2Node_VariableGet * UBlueprintGraphEditor::AddGetMemberVariableNode(FName MemberName,const FString & ClassPath=FString ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006580)

Комментарий исходника

```
Creates a UK2Node_VariableGet for the member variable identified by MemberName
by default this will use the current class, provided a ClassPath to work
with a different class
```

<a id="sym-1006652"></a>

## UBlueprintGraphEditor::AddSetMemberVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 303 · prototype

```
UK2Node_VariableSet * UBlueprintGraphEditor::AddSetMemberVariableNode(FName MemberName,const FString & ClassPath=FString ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006581)

Комментарий исходника

```
Creates a UK2Node_VariableSet for the member variable identified by MemberName
by default this will use the current class, provided a ClassPath to work
with a different class
```

<a id="sym-1006653"></a>

## UBlueprintGraphEditor::AddGetLocalVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 308 · prototype

```
UK2Node_VariableGet * UBlueprintGraphEditor::AddGetLocalVariableNode(FName LocalName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006582)

Комментарий исходника

```
Creates a UK2Node_VariableGet for the provided local variable identified by LocalName
```

<a id="sym-1006654"></a>

## UBlueprintGraphEditor::AddSetLocalVariableNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 313 · prototype

```
UK2Node_VariableSet * UBlueprintGraphEditor::AddSetLocalVariableNode(FName LocalName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006583)

Комментарий исходника

```
Creates a UK2Node_VariableSet for the provided local variable identified by LocalName
```

<a id="sym-1006655"></a>

## UBlueprintGraphEditor::AddCustomEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 319 · prototype

```
UK2Node_CustomEvent * UBlueprintGraphEditor::AddCustomEventNode(const FString & EventName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006584)

Комментарий исходника

```
Creates a UK2Node_CustomEvent node if the current graph is an event graph, using the provided EventName
```

<a id="sym-1006656"></a>

## UBlueprintGraphEditor::AddDispatcherEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 331 · prototype

```
UK2Node_Event * UBlueprintGraphEditor::AddDispatcherEventNode(FName DispatcherName,UClass * DeclaringClass=nullptr)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006585)

Комментарий исходника

```
Creates an event node in this event graph whose pins match the signature of the named dispatcher.
The current graph must be an Event Graph and the Blueprint must have a valid SkeletonGeneratedClass
(i.e. it must have been compiled at least once). Returns nullptr if the graph is not an Event Graph,
the skeleton class is absent, or no dispatcher named DispatcherName exists on the Blueprint.
When DeclaringClass is provided the dispatcher is only accepted if it is declared on exactly that
class, not merely inherited through it - use this to disambiguate between sibling classes that
expose a dispatcher under the same name.
```

<a id="sym-1006657"></a>

## UBlueprintGraphEditor::RetargetNodeClass

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 344 · prototype

```
bool UBlueprintGraphEditor::RetargetNodeClass(UEdGraphNode * Node,UClass * OldClass,UClass * NewClass)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006586)

Комментарий исходника

```
Replaces a node's baked-in class reference from OldClass to NewClass and reconstructs
the node so its pins reflect the new type. Handles the following node kinds:
  - UK2Node_DynamicCast     (TargetType)
  - UK2Node_CallFunction    (FunctionReference)
  - UK2Node_Event           (EventReference)
  - UK2Node_BaseMCDelegate  (DelegateReference - covers all multicast delegate nodes)
Returns true if the node was retargeted or already references NewClass.
Returns false if the node type is unsupported or its current class reference does not match OldClass.
```

<a id="sym-1006658"></a>

## UBlueprintGraphEditor::ListComponentEvents

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 350 · prototype

```
TArray<FName> UBlueprintGraphEditor::ListComponentEvents(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006587)

Комментарий исходника

```
Returns the names of all bindable delegate events on the given component.
```

<a id="sym-1006659"></a>

## UBlueprintGraphEditor::AddComponentBoundEventNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 358 · prototype

```
UK2Node_ComponentBoundEvent * UBlueprintGraphEditor::AddComponentBoundEventNode(UActorComponent * Component,FName EventName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006588)

Комментарий исходника

```
Creates a UK2Node_ComponentBoundEvent in this event graph for the given component
and delegate event name. Returns the existing node if one already exists.
The graph must be an event graph.
```

<a id="sym-1006660"></a>

## UBlueprintGraphEditor::AddCommentNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 365 · prototype

```
UEdGraphNode_Comment * UBlueprintGraphEditor::AddCommentNode(const FString & CommentText,FVector2D Location,FVector2D Size=FVector2D (400,200))
```

[Разбор связанной реализации](symbols-1007.md#sym-1006590)

Комментарий исходника

```
Creates a comment node in the current graph at the given location with the given text and size.
```

<a id="sym-1006661"></a>

## UBlueprintGraphEditor::AddCommentToNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 372 · prototype

```
UEdGraphNode_Comment * UBlueprintGraphEditor::AddCommentToNodes(const FString & CommentText,const TArray<UK2Node * > & Nodes,int32 Padding=50)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006591)

Комментарий исходника

```
Creates a comment node that wraps the given nodes with the given padding.
The comment bounds are computed from the node positions plus padding.
```

<a id="sym-1006662"></a>

## UBlueprintGraphEditor::ListCommentNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 378 · prototype

```
TArray<UEdGraphNode_Comment * > UBlueprintGraphEditor::ListCommentNodes() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006592)

Комментарий исходника

```
Returns all comment nodes in the current graph.
```

<a id="sym-1006663"></a>

## UBlueprintGraphEditor::RemoveCommentNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 384 · prototype

```
void UBlueprintGraphEditor::RemoveCommentNode(UEdGraphNode_Comment * CommentNode)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006593)

Комментарий исходника

```
Removes a comment node from the current graph.
```

<a id="sym-1006664"></a>

## UBlueprintGraphEditor::AddNodePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 392 · prototype

```
bool UBlueprintGraphEditor::AddNodePin(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006594)

Комментарий исходника

```
Adds a pin to a node that supports dynamic pin addition, such as a Switch node,
Sequence node, commutative binary operator (Add, Multiply), or Make Array node.
Returns true on success, false if the node type does not support adding pins.
```

<a id="sym-1006665"></a>

## UBlueprintGraphEditor::RemoveNodePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 401 · prototype

```
bool UBlueprintGraphEditor::RemoveNodePin(UEdGraphNode * Node,const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006595)

Комментарий исходника

```
Removes a specific pin from a node that supports dynamic pin removal, such as a Sequence
node, Switch node, commutative binary operator (Add, Multiply), or Make Array node.
Returns true on success, false if the node type does not support removing pins or the
pin cannot be removed (e.g. minimum pin count reached).
```

<a id="sym-1006666"></a>

## UBlueprintGraphEditor::RemoveNodes

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 407 · prototype

```
void UBlueprintGraphEditor::RemoveNodes(const TArray<UK2Node * > & Nodes)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006596)

Комментарий исходника

```
Removes (aka deletes) the provided nodes from the current graph
```

<a id="sym-1006667"></a>

## UBlueprintGraphEditor::IsValid

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 409 · prototype

```
bool UBlueprintGraphEditor::IsValid() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006598)

<a id="sym-1006668"></a>

## UBlueprintGraphEditor::GetNodeLocation

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 410 · prototype

```
FVector2D UBlueprintGraphEditor::GetNodeLocation()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006599)

<a id="sym-1006669"></a>

## UBlueprintGraphEditor::GetFunctionEntryNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 411 · prototype

```
UK2Node_FunctionEntry * UBlueprintGraphEditor::GetFunctionEntryNode() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006600)

<a id="sym-1006670"></a>

## UBlueprintGraphEditor::HandleNodeSpawned

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 412 · prototype

```
void UBlueprintGraphEditor::HandleNodeSpawned(UK2Node * Result)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006601)

<a id="sym-1006671"></a>

## UBlueprintGraphEditor::FindParameterByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 413 · prototype

```
const FProperty * UBlueprintGraphEditor::FindParameterByName(FName Name) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006602)

<a id="sym-1006672"></a>

## UBlueprintGraphEditor::FindLocalByName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 414 · prototype

```
const FProperty * UBlueprintGraphEditor::FindLocalByName(FName Name) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006603)

<a id="sym-1006673"></a>

## UBlueprintGraphEditor::GetSkeletonFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 415 · prototype

```
const UFunction * UBlueprintGraphEditor::GetSkeletonFunction() const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006604)

<a id="sym-1006674"></a>

## UBlueprintGraphEditor::GetSkeletonFunction

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 416 · prototype

```
UFunction * UBlueprintGraphEditor::GetSkeletonFunction()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006605)

<a id="sym-1006675"></a>

## UBlueprintGraphEditor::GetClassFromPath

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 417 · prototype

```
const UClass * UBlueprintGraphEditor::GetClassFromPath(const FString & ClassPath)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006606)

<a id="sym-1006676"></a>

## UBlueprintGraphEditor::SetFunctionFlagImpl

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphEditor.h, строка 418 · prototype

```
void UBlueprintGraphEditor::SetFunctionFlagImpl(UFunction * Function,UK2Node_FunctionEntry * EntryNode,EFunctionFlags Flag,bool bIsSet)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006607)

<a id="sym-1006677"></a>

## FBlueprintGraphPin::operator ==

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 10 · prototype

```
bool FBlueprintGraphPin::operator ==(const FBlueprintGraphPin &) const
```

Явное объявление · строки 10–10

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1006678"></a>

## FBlueprintGraphPin::operator !=

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 11 · prototype

```
bool FBlueprintGraphPin::operator !=(const FBlueprintGraphPin &) const
```

Явное объявление · строки 11–11

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1006679"></a>

## UBlueprintGraphPinLibrary::FromNativePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 13 · function

```
FBlueprintGraphPin UBlueprintGraphPinLibrary::FromNativePin(UEdGraphPin * Pin)
```

AST · строки 13–50

```
15 Если (!Pin)
17   Возвращает FBlueprintGraphPin{}
20 Объявляет — UK2Node* OwningNode = Cast<UK2Node>(Pin->GetOwningNode());
21 Если (!OwningNode)
23   Возвращает FBlueprintGraphPin{}
26 Объявляет — FBlueprintGraphPin ScriptPin;
27 Записывает в ScriptPin.Node значение OwningNode
28 Записывает в ScriptPin.PinDirection значение Pin->Direction
29 Записывает в ScriptPin.PinName значение Pin->PinName
31 Объявляет — int32 LogicalIndex = 0;
32 Перебор — for(UEdGraphPin* NodePin : OwningNode->Pins)
34   Если (NodePin->bHidden)
36     Переходит к следующей итерации — continue;
38   Если (NodePin->Direction == Pin->Direction)
40     Если (NodePin == Pin)
42       Записывает в ScriptPin.PinIndex значение LogicalIndex
43       Выходит из ближайшего цикла или switch — break;
45     Операция — LogicalIndex++
49 Возвращает ScriptPin
```

<a id="sym-1006680"></a>

## UBlueprintGraphPinLibrary::IsValid

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 52 · function

```
bool UBlueprintGraphPinLibrary::IsValid(const FBlueprintGraphPin & Pin)
```

AST · строки 52–60

```
54 Если ( Pin == FBlueprintGraphPin() )
56   Возвращает false
59 Возвращает true
```

<a id="sym-1006681"></a>

## UBlueprintGraphPinLibrary::IsSameNativePin

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 62 · function

```
bool UBlueprintGraphPinLibrary::IsSameNativePin(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

AST · строки 62–72

```
64 Объявляет — const UEdGraphPin* NativePin = GetNativePinSafe(Pin);
65 Объявляет — const UEdGraphPin* OtherNativePin = GetNativePinSafe(Other);
66 Если (!NativePin || !OtherNativePin)
68   Возвращает false
71 Возвращает NativePin == OtherNativePin
```

<a id="sym-1006682"></a>

## UBlueprintGraphPinLibrary::SetPinValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 74 · function

```
bool UBlueprintGraphPinLibrary::SetPinValue(const FBlueprintGraphPin & Pin,const FString & Value)
```

AST · строки 74–90

```
76 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
77 Если (UEdGraphPin* NativePin = GetNativePinSafe(Pin))
79   Вызывает Schema->TrySetDefaultValue(*NativePin, Value, false)
81   Если (!Schema->IsPinDefaultValid(NativePin, NativePin->DefaultValue, NativePin->DefaultObject, NativePin->DefaultTextValue).IsEmpty())
83     Вызывает Schema->ResetPinToAutogeneratedDefaultValue(NativePin, false)
84     Вызывает UE_LOGFMT(LogBlueprint, Warning, "Failed to set default value {Value} on {PinName}", Value, NativePin->PinName)
85     Возвращает false
87   Возвращает true
89 Возвращает false
```

<a id="sym-1006683"></a>

## UBlueprintGraphPinLibrary::TryCreateConnection

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 92 · function

```
bool UBlueprintGraphPinLibrary::TryCreateConnection(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

AST · строки 92–103

```
94 Объявляет — UEdGraphPin* SelfNativePin = GetNativePinSafe(Pin);
95 Объявляет — UEdGraphPin* OtherNativePin = GetNativePinSafe(Other);
96 Если (!SelfNativePin || !OtherNativePin)
98   Возвращает false
101 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
102 Возвращает Schema->TryCreateConnection(SelfNativePin, OtherNativePin)
```

<a id="sym-1006684"></a>

## UBlueprintGraphPinLibrary::CanCreateConnection

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 105 · function

```
bool UBlueprintGraphPinLibrary::CanCreateConnection(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

AST · строки 105–116

```
107 Объявляет — const UEdGraphPin* NativePin = GetNativePinSafe(Pin);
108 Объявляет — const UEdGraphPin* OtherNativePin = GetNativePinSafe(Other);
109 Если (!NativePin || !OtherNativePin)
111   Возвращает false
114 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
115 Возвращает Schema->CanCreateConnection(NativePin, OtherNativePin).Response != CONNECT_RESPONSE_DISALLOW
```

<a id="sym-1006685"></a>

## UBlueprintGraphPinLibrary::BreakPinLinks

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 118 · function

```
bool UBlueprintGraphPinLibrary::BreakPinLinks(const FBlueprintGraphPin & Pin)
```

AST · строки 118–129

```
120 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
121 Если (!NativePin)
123   Возвращает false
126 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
127 Вызывает Schema->BreakPinLinks(*NativePin, true)
128 Возвращает true
```

<a id="sym-1006686"></a>

## UBlueprintGraphPinLibrary::BreakSinglePinLink

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 131 · function

```
bool UBlueprintGraphPinLibrary::BreakSinglePinLink(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

AST · строки 131–143

```
133 Объявляет — UEdGraphPin* SelfNativePin = GetNativePinSafe(Pin);
134 Объявляет — UEdGraphPin* OtherNativePin = GetNativePinSafe(Other);
135 Если (!SelfNativePin || !OtherNativePin)
137   Возвращает false
140 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
141 Вызывает Schema->BreakSinglePinLink(SelfNativePin, OtherNativePin)
142 Возвращает true
```

<a id="sym-1006687"></a>

## UBlueprintGraphPinLibrary::GetPinName

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 145 · function

```
FName UBlueprintGraphPinLibrary::GetPinName(const FBlueprintGraphPin & Pin)
```

AST · строки 145–154

```
147 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
148 Если (!NativePin)
150   Возвращает NAME_None
153 Возвращает NativePin->PinName
```

<a id="sym-1006688"></a>

## UBlueprintGraphPinLibrary::GetPinDirection

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 156 · function

```
TEnumAsByte<EEdGraphPinDirection> UBlueprintGraphPinLibrary::GetPinDirection(const FBlueprintGraphPin & Pin)
```

AST · строки 156–159

```
158 Возвращает Pin.PinDirection
```

<a id="sym-1006689"></a>

## UBlueprintGraphPinLibrary::GetPinTypeAsJsonSchema

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 161 · function

```
FString UBlueprintGraphPinLibrary::GetPinTypeAsJsonSchema(const FBlueprintGraphPin & Pin)
```

AST · строки 161–176

```
163 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
164 Если (!NativePin)
166   Возвращает TEXT("")
169 Объявляет — UK2Node* OwningNode = Cast<UK2Node>(NativePin->GetOwningNode());
170 Если (!OwningNode)
172   Возвращает TEXT("")
175 Возвращает UBlueprintEditorLibrary::PinTypeToJsonSchema(NativePin->PinType, OwningNode->GetBlueprintClassFromNode())
```

<a id="sym-1006690"></a>

## UBlueprintGraphPinLibrary::GetPinTypeDisplayString

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 178 · function

```
FText UBlueprintGraphPinLibrary::GetPinTypeDisplayString(const FBlueprintGraphPin & Pin)
```

AST · строки 178–188

```
180 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
181 Если (!NativePin)
183   Возвращает FText()
186 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
187 Возвращает Schema->TypeToText(NativePin->PinType)
```

<a id="sym-1006691"></a>

## UBlueprintGraphPinLibrary::GetPinType

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 190 · function

```
FEdGraphPinType UBlueprintGraphPinLibrary::GetPinType(const FBlueprintGraphPin & Pin)
```

AST · строки 190–199

```
192 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
193 Если (!NativePin)
195   Возвращает FEdGraphPinType()
198 Возвращает NativePin->PinType
```

<a id="sym-1006692"></a>

## UBlueprintGraphPinLibrary::GetPinValue

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 201 · function

```
FString UBlueprintGraphPinLibrary::GetPinValue(const FBlueprintGraphPin & Pin)
```

AST · строки 201–210

```
203 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
204 Если (!NativePin)
206   Возвращает TEXT("")
209 Возвращает NativePin->GetDefaultAsString()
```

<a id="sym-1006693"></a>

## UBlueprintGraphPinLibrary::GetOwningNode

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 212 · function

```
UK2Node * UBlueprintGraphPinLibrary::GetOwningNode(const FBlueprintGraphPin & Pin)
```

AST · строки 212–215

```
214 Возвращает Pin.Node
```

<a id="sym-1006694"></a>

## UBlueprintGraphPinLibrary::ListConnectedPins

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 217 · function

```
TArray<FBlueprintGraphPin> UBlueprintGraphPinLibrary::ListConnectedPins(const FBlueprintGraphPin & Pin)
```

AST · строки 217–235

```
219 Объявляет — TArray<FBlueprintGraphPin> Result;
220 Объявляет — UEdGraphPin* NativePin = GetNativePinSafe(Pin);
221 Если (!NativePin)
223   Возвращает Result
226 Перебор — for(UEdGraphPin* LinkedToPin : NativePin->LinkedTo)
228   Объявляет — FBlueprintGraphPin WrappedPin = FromNativePin(LinkedToPin);
229   Если (::IsValid(WrappedPin.Node))
231     Вызывает Result.Add(WrappedPin)
234 Возвращает Result
```

<a id="sym-1006695"></a>

## UBlueprintGraphPinLibrary::GetNativePinSafe

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibrary/BlueprintGraphPin.cpp, строка 237 · function

```
UEdGraphPin * UBlueprintGraphPinLibrary::GetNativePinSafe(const FBlueprintGraphPin & Pin)
```

AST · строки 237–280

```
239 Если (!::IsValid(Pin.Node))
241   Возвращает nullptr
246 Объявляет — TArray<UEdGraphPin*, TInlineAllocator<16>> DirectionalPins;
247 Перебор — for(UEdGraphPin* NativePin : Pin.Node->Pins)
249   Если (!NativePin->bHidden && NativePin->Direction == Pin.PinDirection)
251     Вызывает DirectionalPins.Add(NativePin)
256 Если (DirectionalPins.IsValidIndex(Pin.PinIndex) && DirectionalPins[Pin.PinIndex]->PinName == Pin.PinName)
258   Возвращает DirectionalPins[Pin.PinIndex]
264 Цикл — for(int32 Distance = 1; Distance < DirectionalPins.Num(); ++Distance)
266   Объявляет — const int32 Forward = Pin.PinIndex + Distance;
267   Если (DirectionalPins.IsValidIndex(Forward) && DirectionalPins[Forward]->PinName == Pin.PinName)
269     Возвращает DirectionalPins[Forward]
272   Объявляет — const int32 Backward = Pin.PinIndex - Distance;
273   Если (DirectionalPins.IsValidIndex(Backward) && DirectionalPins[Backward]->PinName == Pin.PinName)
275     Возвращает DirectionalPins[Backward]
279 Возвращает nullptr
```

<a id="sym-1006696"></a>

## FBlueprintEditorLibraryModule::StartupModule

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibraryModule.cpp, строка 9 · function

```
void FBlueprintEditorLibraryModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-1006697"></a>

## FBlueprintEditorLibraryModule::ShutdownModule

Source/Editor/BlueprintEditorLibrary/Private/BlueprintEditorLibraryModule.cpp, строка 14 · function

```
void FBlueprintEditorLibraryModule::ShutdownModule()
```

AST · строки 14–18

```
15 Пустое тело функции.
```

<a id="sym-1006698"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlueprintEditorLib,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1006699"></a>

## UBlueprintEditorLibrary::ReplaceVariableReferences

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 100 · prototype

```
UE_API void UBlueprintEditorLibrary::ReplaceVariableReferences(UBlueprint * Blueprint,const FName OldVarName,const FName NewVarName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006431)

Комментарий исходника

```
Replace any references of variables with the OldVarName to references of those with the NewVarName if possible

@param Blueprint		Blueprint to replace the variable references on
@param OldVarName		The variable you want replaced
@param NewVarName		The new variable that will be used in the old one's place
```

<a id="sym-1006700"></a>

## UBlueprintEditorLibrary::FindEventGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 111 · prototype

```
UE_API UEdGraph * UBlueprintEditorLibrary::FindEventGraph(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006432)

Комментарий исходника

```
Finds the event graph of the given blueprint. Null if it doesn't have one. This will only return
the primary event graph of the blueprint (the graph named "EventGraph").

@param Blueprint		Blueprint to search for the event graph on

@return UEdGraph*		Event graph of the blueprint if it has one, null if it doesn't have one
```

<a id="sym-1006701"></a>

## UBlueprintEditorLibrary::CompareAssetSaveVersionTo

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 124 · prototype

```
UE_API void UBlueprintEditorLibrary::CompareAssetSaveVersionTo(const UObject * Asset,const FString & VersionToCheck,EAssetSaveVersionComparisonResults & Result)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006433)

Комментарий исходника

```
Compares the given assets save version to the VersionToCheck. 

@param Asset				The asset which you would like to check the SavedByEngineVersion of.

@param VersionToCheck	String representation of the engine version to compare against. For example, "5.6.0-37518009+++UE5+Main"
						@see GetSavedByEngineVersion and GetCurrentEngineVersion

@param Result			The outcome of the version comparison
```

<a id="sym-1006702"></a>

## UBlueprintEditorLibrary::CompareSoftObjectSaveVersionTo

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 137 · prototype

```
UE_API void UBlueprintEditorLibrary::CompareSoftObjectSaveVersionTo(const TSoftObjectPtr<UObject> ObjectToCheck,const FString & VersionToCheck,EAssetSaveVersionComparisonResults & Result)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006434)

Комментарий исходника

```
Compares the given soft object's save version to the VersionToCheck. This will read the packages file header

@param ObjectToCheck		Soft object pointer to the object whose save version you would like to compare.

@param VersionToCheck	String representation of the engine version to compare against.  For example, "5.6.0-37518009+++UE5+Main"
						@see GetSavedByEngineVersion and GetCurrentEngineVersion

@param Result			The outcome of the version comparison
```

<a id="sym-1006703"></a>

## UBlueprintEditorLibrary::GetSavedByEngineVersion

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 151 · prototype

```
UE_API FString UBlueprintEditorLibrary::GetSavedByEngineVersion(const UObject * Asset)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006435)

Комментарий исходника

```
Returns a string representation of the engine version which the given asset was saved with.

@see FLinker::Summary::SavedByEngineVersion
@see FPackageFileSummary

@param Asset The asset to check the saved by engine version of.

@return	String representation of the engine version which this asset was saved with. "INVALID" if none. 
		For example: "5.6.0-37518009+++UE5+Main"
```

<a id="sym-1006704"></a>

## UBlueprintEditorLibrary::GetCurrentEngineVersion

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 159 · prototype

```
UE_API FString UBlueprintEditorLibrary::GetCurrentEngineVersion()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006436)

Комментарий исходника

```
Returns a string which represents the current engine version (FEngineVersion::Current())

For example: "5.6.0-37518009+++UE5+Main"
```

<a id="sym-1006705"></a>

## UBlueprintEditorLibrary::FindGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 170 · prototype

```
UE_API UEdGraph * UBlueprintEditorLibrary::FindGraph(UBlueprint * Blueprint,FName GraphName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006437)

Комментарий исходника

```
Finds the graph with the given name on the blueprint. Null if it doesn't have one. 

@param Blueprint		Blueprint to search
@param GraphName		The name of the graph to search for 

@return UEdGraph*		Pointer to the graph with the given name, null if not found
```

<a id="sym-1006706"></a>

## UBlueprintEditorLibrary::ListGraphs

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 180 · prototype

```
UE_API TArray<UEdGraph * > UBlueprintEditorLibrary::ListGraphs(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006438)

Комментарий исходника

```
Lists all of the graphs that a Blueprint contains.

@param Blueprint			Blueprint to enumerate	

@return TArray<FName>		A list of the graphs in the blueprint.
```

<a id="sym-1006707"></a>

## UBlueprintEditorLibrary::UpgradeOperatorNodes

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 190 · prototype

```
UE_API void UBlueprintEditorLibrary::UpgradeOperatorNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006440)

Комментарий исходника

```
Replace any old operator nodes (float + float, vector + float, int + vector, etc)
with the newer Promotable Operator version of the node. Preserve any connections the
original node had to the newer version of the node. 

@param Blueprint	Blueprint to upgrade
```

<a id="sym-1006708"></a>

## UBlueprintEditorLibrary::CompileBlueprint

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 200 · prototype

```
UE_API bool UBlueprintEditorLibrary::CompileBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006441)

Комментарий исходника

```
Compiles the given blueprint. 

@param Blueprint	Blueprint to compile

@return True if compilation succeeded with no errors
```

<a id="sym-1006709"></a>

## UBlueprintEditorLibrary::AddFunctionGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 211 · prototype

```
UE_API UEdGraph * UBlueprintEditorLibrary::AddFunctionGraph(UBlueprint * Blueprint,const FString & FuncName=FString (TEXT ("NewFunction")))
```

[Разбор связанной реализации](symbols-1007.md#sym-1006442)

Комментарий исходника

```
Adds a function to the given blueprint

@param Blueprint	The blueprint to add the function to
@param FuncName	Name of the function to add

@return UEdGraph*
```

<a id="sym-1006710"></a>

## UBlueprintEditorLibrary::ListFunctions

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 221 · prototype

```
UE_API TArray<FBlueprintFunctionInfo> UBlueprintEditorLibrary::ListFunctions(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006446)

Комментарий исходника

```
Lists all non-event functions visible on this Blueprint: locally defined function
graphs, overridable parent-class functions, and functions declared on interfaces
(both explicitly implemented and inherited through a natively-implemented interface).
Each entry carries an is_implemented flag indicating whether a function graph for
that name exists on the Blueprint.
```

<a id="sym-1006711"></a>

## UBlueprintEditorLibrary::ListEvents

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 229 · prototype

```
UE_API TArray<FBlueprintFunctionInfo> UBlueprintEditorLibrary::ListEvents(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006447)

Комментарий исходника

```
Lists all events visible on this Blueprint: locally defined custom events, overridable
parent-class events, and event-shape interface members. Each entry carries an
is_implemented flag indicating whether the event node has been placed on the Blueprint.
```

<a id="sym-1006712"></a>

## UBlueprintEditorLibrary::AddFunctionOverride

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 244 · prototype

```
UE_API UEdGraph * UBlueprintEditorLibrary::AddFunctionOverride(UBlueprint * Blueprint,FName FunctionName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006448)

Комментарий исходника

```
Creates a function-graph override of an inherited function. The graph's terminator
nodes inherit the parent's signature and a CallParentFunction node is emitted.

If a function graph with this name already exists it is returned unchanged. Fails if
the function is already overridden as an event node (remove that node first).

@param Blueprint		The blueprint to add the override to
@param FunctionName	Name of an inherited overridable function.
@return				The override function graph, or nullptr if the function
					cannot be overridden on this Blueprint.
```

<a id="sym-1006713"></a>

## UBlueprintEditorLibrary::AddEventOverride

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 261 · prototype

```
UE_API UK2Node_Event * UBlueprintEditorLibrary::AddEventOverride(UBlueprint * Blueprint,FName EventName,FIntPoint Position)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006449)

Комментарий исходника

```
Creates an event-override node in the Blueprint's event graph for an inherited
event-shape function.

If an event node for this function already exists on the Blueprint it is returned
unchanged. Fails (returns nullptr) when the function is not an event-shape
overridable on this Blueprint, when no event graph exists, or when the Blueprint
is invalid.

@param Blueprint		The blueprint to add the event override to
@param EventName		Name of an inherited overridable event-shape function.
@param Position		Position for the new node in the event graph.
@return				The event-override node, or nullptr if it could not be created.
```

<a id="sym-1006714"></a>

## UBlueprintEditorLibrary::RemoveFunctionGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 271 · prototype

```
UE_API void UBlueprintEditorLibrary::RemoveFunctionGraph(UBlueprint * Blueprint,FName FuncName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006451)

Комментарий исходника

```
Deletes the function of the given name on this blueprint. Does NOT replace function call sites.

@param Blueprint		The blueprint to remove the function from
@param FuncName		The name of the function to remove
```

<a id="sym-1006715"></a>

## UBlueprintEditorLibrary::RemoveUnusedNodes

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 279 · prototype

```
UE_API void UBlueprintEditorLibrary::RemoveUnusedNodes(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006452)

Комментарий исходника

```
Remove any nodes in this blueprint that have no connections made to them.

@param Blueprint		The blueprint to remove the nodes from
```

<a id="sym-1006716"></a>

## UBlueprintEditorLibrary::RemoveGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 288 · prototype

```
UE_API void UBlueprintEditorLibrary::RemoveGraph(UBlueprint * Blueprint,UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006453)

Комментарий исходника

```
Removes the given graph from the blueprint if possible 

@param Blueprint	The blueprint the graph will be removed from
@param Graph		The graph to remove
```

<a id="sym-1006717"></a>

## UBlueprintEditorLibrary::RenameGraph

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 297 · prototype

```
UE_API void UBlueprintEditorLibrary::RenameGraph(UEdGraph * Graph,const FString & NewNameStr=FString (TEXT ("NewGraph")))
```

[Разбор связанной реализации](symbols-1007.md#sym-1006454)

Комментарий исходника

```
Attempts to rename the given graph with a new name

@param Graph			The graph to rename
@param NewNameStr		The new name of the graph
```

<a id="sym-1006718"></a>

## UBlueprintEditorLibrary::GetBlueprintAsset

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 311 · prototype

```
UE_API UBlueprint * UBlueprintEditorLibrary::GetBlueprintAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006455)

Комментарий исходника

```
Finds the UBlueprint associated with the object, locally searching the object graph for a
UBlueprint associated with an asset object. If the Object is a UBlueprint this function will 
perform a simple cast. Note that the blueprint object itself is editor only and not present 
in cooked assets.

@param Object			The object we need to get the UBlueprint from

@return UBlueprint*	The blueprint associated with the given object, nullptr if the object has 
no associated blueprint or the blueprint is in another package
```

<a id="sym-1006719"></a>

## UBlueprintEditorLibrary::GetBlueprintForClass

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 324 · prototype

```
UE_API UBlueprint * UBlueprintEditorLibrary::GetBlueprintForClass(UClass * Class,bool & bDoesClassHaveBlueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006456)

Комментарий исходника

```
Looks up the UBlueprint that generated the provided class, if any. Provides a 'true' exec pin
to execute if there is a valid blueprint associated with the Class.

@param Class						The class to look up the blueprint for
@param bDoesClassHaveBlueprint	Whether the provided class had a blueprint

@return							The blueprint that generated the class, nullptr if the UClass
is native or otherwise cooked
```

<a id="sym-1006720"></a>

## UBlueprintEditorLibrary::RefreshOpenEditorsForBlueprint

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 328 · prototype

```
UE_API void UBlueprintEditorLibrary::RefreshOpenEditorsForBlueprint(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006457)

Комментарий исходника

```
Attempt to refresh any open blueprint editors for the given asset
```

<a id="sym-1006721"></a>

## UBlueprintEditorLibrary::RefreshAllOpenBlueprintEditors

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 332 · prototype

```
UE_API void UBlueprintEditorLibrary::RefreshAllOpenBlueprintEditors()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006458)

Комментарий исходника

```
Refresh any open blueprint editors
```

<a id="sym-1006722"></a>

## UBlueprintEditorLibrary::GetBlueprintParentClass

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 341 · prototype

```
UE_API UClass * UBlueprintEditorLibrary::GetBlueprintParentClass(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006459)

Комментарий исходника

```
Returns the parent class of the given Blueprint.

@param Blueprint			Blueprint to query
@return					The parent class of the Blueprint, or null if the Blueprint is invalid
```

<a id="sym-1006723"></a>

## UBlueprintEditorLibrary::ReparentBlueprint

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 350 · prototype

```
UE_API void UBlueprintEditorLibrary::ReparentBlueprint(UBlueprint * Blueprint,UClass * NewParentClass)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006460)

Комментарий исходника

```
Attempts to reparent the given blueprint to the new chosen parent class.

@param Blueprint			Blueprint that you would like to reparent
@param NewParentClass		The new parent class to use
```

<a id="sym-1006724"></a>

## UBlueprintEditorLibrary::GatherUnusedVariables

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 360 · prototype

```
UE_API bool UBlueprintEditorLibrary::GatherUnusedVariables(const UBlueprint * Blueprint,TArray<FProperty * > & OutProperties)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006461)

Комментарий исходника

```
Gathers any unused blueprint variables and populates the given array of FPropertys

@param Blueprint			The blueprint to check
@param OutProperties		Out array of unused FProperty*'s

@return					True if variables were checked on this blueprint, false otherwise.
```

<a id="sym-1006725"></a>

## UBlueprintEditorLibrary::RemoveUnusedVariables

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 372 · prototype

```
UE_API int32 UBlueprintEditorLibrary::RemoveUnusedVariables(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006462)

Комментарий исходника

```
Deletes any unused blueprint created variables the given blueprint.
An Unused variable is any BP variable that is not referenced in any 
blueprint graphs

@param Blueprint			Blueprint that you would like to remove variables from

@return					Number of variables removed
```

<a id="sym-1006726"></a>

## UBlueprintEditorLibrary::GeneratedClass

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 381 · prototype

```
UE_API UClass * UBlueprintEditorLibrary::GeneratedClass(UBlueprint * BlueprintObj)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006463)

Комментарий исходника

```
Gets the class generated when this blueprint is compiled

@param BlueprintObj		The blueprint object
@return UClass*			The generated class
```

<a id="sym-1006727"></a>

## UBlueprintEditorLibrary::ChangeMemberVariableType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 385 · prototype

```
UE_API void UBlueprintEditorLibrary::ChangeMemberVariableType(UBlueprint * Blueprint,const FName & VariableName,const FEdGraphPinType & NewType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006464)

Комментарий исходника

```
Changes the specified member variable's type - inherited variables must have their type changed at the point of declaration
```

<a id="sym-1006728"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableExposeOnSpawn

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 395 · prototype

```
UE_API void UBlueprintEditorLibrary::SetBlueprintVariableExposeOnSpawn(UBlueprint * Blueprint,const FName & VariableName,bool bExposeOnSpawn)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006465)

Комментарий исходника

```
Sets "Expose On Spawn" to true/false on a Blueprint variable

@param Blueprint			The blueprint object
@param VariableName		The variable name
@param bExposeOnSpawn	Set to true to expose on spawn
```

<a id="sym-1006729"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableExposeToCinematics

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 405 · prototype

```
UE_API void UBlueprintEditorLibrary::SetBlueprintVariableExposeToCinematics(UBlueprint * Blueprint,const FName & VariableName,bool bExposeToCinematics)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006473)

Комментарий исходника

```
Sets "Expose To Cinematics" to true/false on a Blueprint variable

@param Blueprint				The blueprint object
@param VariableName			The variable name
@param bExposeToCinematics	Set to true to expose to cinematics
```

<a id="sym-1006730"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableInstanceEditable

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 415 · prototype

```
UE_API void UBlueprintEditorLibrary::SetBlueprintVariableInstanceEditable(UBlueprint * Blueprint,const FName & VariableName,bool bInstanceEditable)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006474)

Комментарий исходника

```
Sets "Instance Editable" to true/false on a Blueprint variable

@param Blueprint				The blueprint object
@param VariableName			The variable name
@param bInstanceEditable		Toggle InstanceEditable
```

<a id="sym-1006731"></a>

## UBlueprintEditorLibrary::GetBlueprintVariableReplication

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 425 · prototype

```
UE_API EBlueprintVariableReplication UBlueprintEditorLibrary::GetBlueprintVariableReplication(UBlueprint * Blueprint,const FName & VariableName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006475)

Комментарий исходника

```
Gets the replication mode of a Blueprint variable.

@param Blueprint		The blueprint object
@param VariableName	The variable name
@return				The replication mode: None, Replicated, or RepNotify
```

<a id="sym-1006732"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableReplication

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 437 · prototype

```
UE_API void UBlueprintEditorLibrary::SetBlueprintVariableReplication(UBlueprint * Blueprint,const FName & VariableName,EBlueprintVariableReplication Replication)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006476)

Комментарий исходника

```
Sets the replication mode on a Blueprint variable.
RepNotify will auto-create an OnRep_ function if one does not already exist.

@param Blueprint		The blueprint object
@param VariableName	The variable name
@param Replication	The replication mode: None, Replicated, or RepNotify
```

<a id="sym-1006733"></a>

## UBlueprintEditorLibrary::GetBlueprintVariableCategory

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 451 · prototype

```
UE_API FText UBlueprintEditorLibrary::GetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VariableName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006477)

Комментарий исходника

```
Gets the user-defined category of a Blueprint member variable. Categories are
used to group variables in the My Blueprint panel.

@param Blueprint		The blueprint object
@param VariableName	The variable name
@return				The category text. Empty if the variable was not found or
					has no explicit category override (defaults to the
					Blueprint's name in the UI).
```

<a id="sym-1006734"></a>

## UBlueprintEditorLibrary::SetBlueprintVariableCategory

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 464 · prototype

```
UE_API void UBlueprintEditorLibrary::SetBlueprintVariableCategory(UBlueprint * Blueprint,const FName & VariableName,const FText & NewCategory)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006478)

Комментарий исходника

```
Sets the user-defined category on a Blueprint member variable. Categories are
used to group variables in the My Blueprint panel.
Note: Will not change the category for variables defined via native classes.

@param Blueprint		The blueprint object
@param VariableName	The variable name
@param NewCategory	The new category text. Pass empty to reset to the default
					(the Blueprint's name).
```

<a id="sym-1006735"></a>

## UBlueprintEditorLibrary::GetCommentText

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 470 · prototype

```
UE_API FString UBlueprintEditorLibrary::GetCommentText(const UEdGraphNode_Comment * CommentNode)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006479)

Комментарий исходника

```
Returns the comment text of a comment node.
```

<a id="sym-1006736"></a>

## UBlueprintEditorLibrary::SetCommentText

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 476 · prototype

```
UE_API void UBlueprintEditorLibrary::SetCommentText(UEdGraphNode_Comment * CommentNode,const FString & NewText)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006480)

Комментарий исходника

```
Sets the comment text of a comment node.
```

<a id="sym-1006737"></a>

## UBlueprintEditorLibrary::GetCommentColor

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 482 · prototype

```
UE_API FLinearColor UBlueprintEditorLibrary::GetCommentColor(const UEdGraphNode_Comment * CommentNode)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006481)

Комментарий исходника

```
Gets the background color of a comment node.
```

<a id="sym-1006738"></a>

## UBlueprintEditorLibrary::SetCommentColor

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 488 · prototype

```
UE_API void UBlueprintEditorLibrary::SetCommentColor(UEdGraphNode_Comment * CommentNode,FLinearColor Color)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006482)

Комментарий исходника

```
Sets the background color of a comment node.
```

<a id="sym-1006739"></a>

## UBlueprintEditorLibrary::GetNodesInComment

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 499 · prototype

```
UE_API TArray<UK2Node * > UBlueprintEditorLibrary::GetNodesInComment(const UEdGraphNode_Comment * CommentNode)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006483)

Комментарий исходника

```
Returns the K2 nodes contained within the given comment node.
Only UK2Node-derived nodes are returned; nested comments and other non-K2 node
types are excluded.
Membership is explicitly maintained when comments are created programmatically.
Note: if the comment is manually moved or resized in the editor, membership is
rebuilt spatially and may diverge from the programmatic assignment.
```

<a id="sym-1006740"></a>

## UBlueprintEditorLibrary::GetNodeSize

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 506 · prototype

```
UE_API FVector2D UBlueprintEditorLibrary::GetNodeSize(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006484)

Комментарий исходника

```
Returns the size (width, height) of a node as stored in the graph data.
Note: sizes are only populated after the graph has been rendered in the editor.
```

<a id="sym-1006741"></a>

## UBlueprintEditorLibrary::CreateBlueprintAssetWithParent

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 515 · prototype

```
UE_API UBlueprint * UBlueprintEditorLibrary::CreateBlueprintAssetWithParent(const FString & AssetPath,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006466)

Комментарий исходника

```
Creates a blueprint based on a specific parent, honoring registered custom blueprint types

@param AssetPath				The full path that the asset should be created with
@param ParentClass			The parent class that the blueprint should be based on
```

<a id="sym-1006742"></a>

## UBlueprintEditorLibrary::ListGraphNames

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 521 · prototype

```
void UBlueprintEditorLibrary::ListGraphNames(const UBlueprint * Blueprint,TArray<FName> & OutGraphNames)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006467)

Комментарий исходника

```
Lists the names of the editable graphs in the BP
```

<a id="sym-1006743"></a>

## UBlueprintEditorLibrary::ListMemberVariableNames

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 527 · prototype

```
void UBlueprintEditorLibrary::ListMemberVariableNames(const UBlueprint * Blueprint,TArray<FString> & OutMemberVariableNames,bool bIncludeInheritedMembers=true)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006468)

Комментарий исходника

```
Lists the names of the member variables in the BP. Inherited members will be prefixed with the full path of their declaring class.
```

<a id="sym-1006744"></a>

## UBlueprintEditorLibrary::GetMemberVariableType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 533 · prototype

```
TOptional<FEdGraphPinType> UBlueprintEditorLibrary::GetMemberVariableType(const UBlueprint * Blueprint,const FString & MemberVariableName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006470)

Комментарий исходника

```
Returns the type of a member variable, unset if no variable is found. Inherited variables can be requested using a fully qualified name to avoid ambiguities.
```

<a id="sym-1006745"></a>

## UBlueprintEditorLibrary::AddMemberVariableWithValue

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 541 · prototype

```
UE_API bool UBlueprintEditorLibrary::AddMemberVariableWithValue(UBlueprint * Blueprint,FName MemberName,const int32 & DefaultValue)
```

Комментарий исходника

```
Adds a member variable to the specified blueprint inferring the type from a provided value.

@return	true if it succeeds, false if it fails.
```

<a id="sym-1006746"></a>

## UBlueprintEditorLibrary::Generic_AddMemberVariableWithValue

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 542 · prototype

```
UE_API bool UBlueprintEditorLibrary::Generic_AddMemberVariableWithValue(UBlueprint * Blueprint,FName MemberName,const uint8 * DefaultValuePtr,const FProperty * DefaultValueProp)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006485)

<a id="sym-1006747"></a>

## UBlueprintEditorLibrary::DECLARE_FUNCTION

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 543 · prototype

```
UBlueprintEditorLibrary::DECLARE_FUNCTION(execAddMemberVariableWithValue)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1006748"></a>

## UBlueprintEditorLibrary::AddMemberVariable

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 551 · prototype

```
UE_API bool UBlueprintEditorLibrary::AddMemberVariable(UBlueprint * Blueprint,FName MemberName,const FEdGraphPinType & VariableType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006487)

Комментарий исходника

```
Adds a member variable to the specified blueprint with the specified type.

@return	true if it succeeds, false if it fails.
```

<a id="sym-1006749"></a>

## UBlueprintEditorLibrary::AddEventDispatcher

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 558 · prototype

```
UE_API bool UBlueprintEditorLibrary::AddEventDispatcher(UBlueprint * Blueprint,FName Name)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006488)

Комментарий исходника

```
Creates a new event dispatcher on the Blueprint with the given name.
Returns false if the name is already in use or the Blueprint is invalid.
```

<a id="sym-1006750"></a>

## UBlueprintEditorLibrary::RemoveEventDispatcher

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 565 · prototype

```
UE_API bool UBlueprintEditorLibrary::RemoveEventDispatcher(UBlueprint * Blueprint,FName Name)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006489)

Комментарий исходника

```
Removes the event dispatcher with the given name from the Blueprint.
Returns false if no dispatcher with that name exists or the Blueprint is invalid.
```

<a id="sym-1006751"></a>

## UBlueprintEditorLibrary::ListEventDispatchers

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 571 · prototype

```
UE_API TArray<FName> UBlueprintEditorLibrary::ListEventDispatchers(const UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006490)

Комментарий исходника

```
Returns the names of all event dispatchers defined on the Blueprint.
```

<a id="sym-1006752"></a>

## UBlueprintEditorLibrary::AddEventDispatcherParameter

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 578 · prototype

```
UE_API bool UBlueprintEditorLibrary::AddEventDispatcherParameter(UBlueprint * Blueprint,FName DispatcherName,FName ParamName,const FEdGraphPinType & ParamType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006491)

Комментарий исходника

```
Adds a parameter to an event dispatcher's signature.
Returns false if the dispatcher does not exist or the parameter name is already in use.
```

<a id="sym-1006753"></a>

## UBlueprintEditorLibrary::RemoveEventDispatcherParameter

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 586 · prototype

```
UE_API bool UBlueprintEditorLibrary::RemoveEventDispatcherParameter(UBlueprint * Blueprint,FName DispatcherName,FName ParamName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006492)

Комментарий исходника

```
Removes a parameter from an event dispatcher's signature.
Returns false if the dispatcher or parameter does not exist.
```

<a id="sym-1006754"></a>

## UBlueprintEditorLibrary::GetBasicTypeByName

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 591 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetBasicTypeByName(FName TypeName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006493)

Комментарий исходника

```
@return a pintype for 'int', 'byte', 'bool', 'real', 'name', 'string' or 'text' - returns 'int' type if invalid type is provided
```

<a id="sym-1006755"></a>

## UBlueprintEditorLibrary::GetStructType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 595 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetStructType(const UScriptStruct * StructType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006494)

Комментарий исходника

```
@return a pintype for the provided struct - returns 'int' type if invalid struct is provided
```

<a id="sym-1006756"></a>

## UBlueprintEditorLibrary::GetClassReferenceType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 599 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetClassReferenceType(const UClass * ClassType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006495)

Комментарий исходника

```
@return a class reference pintype for the provided class - returns 'int' type if invalid class is provided
```

<a id="sym-1006757"></a>

## UBlueprintEditorLibrary::GetObjectReferenceType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 603 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetObjectReferenceType(const UClass * ObjectType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006496)

Комментарий исходника

```
@return a object reference pintype for the provided class - returns 'int' type if invalid object type is provided
```

<a id="sym-1006758"></a>

## UBlueprintEditorLibrary::GetArrayType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 607 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetArrayType(const FEdGraphPinType & ContainedType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006497)

Комментарий исходника

```
@return a array of ContainedType type - returns 'int' type if invalid type is provided
```

<a id="sym-1006759"></a>

## UBlueprintEditorLibrary::GetSetType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 611 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetSetType(const FEdGraphPinType & ContainedType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006498)

Комментарий исходника

```
@return a set of ContainedType type - returns 'int' type if invalid type is provided
```

<a id="sym-1006760"></a>

## UBlueprintEditorLibrary::GetMapType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 615 · prototype

```
UE_API FEdGraphPinType UBlueprintEditorLibrary::GetMapType(const FEdGraphPinType & KeyType,const FEdGraphPinType & ValueType)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006499)

Комментарий исходника

```
@return a map of KeyType to ValueType type - returns 'int' type if invalid type is provided
```

<a id="sym-1006761"></a>

## UBlueprintEditorLibrary::PinTypeToJsonSchema

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 621 · prototype

```
UE_API FString UBlueprintEditorLibrary::PinTypeToJsonSchema(const FEdGraphPinType & PinType,const UClass * SelfContext)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006500)

Комментарий исходника

```
@ A json schema string describing the type
```

<a id="sym-1006762"></a>

## UBlueprintEditorLibrary::ListAllPins

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 629 · prototype

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListAllPins(const UK2Node * Node,TEnumAsByte<EEdGraphPinDirection> InDirection=EEdGraphPinDirection::EGPD_MAX)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006507)

Комментарий исходника

```
Returns all visible pins on this node, optionally discriminated by direction
```

<a id="sym-1006763"></a>

## UBlueprintEditorLibrary::ListInputPins

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 635 · prototype

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListInputPins(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006510)

Комментарий исходника

```
Returns all visible input pins on this node
```

<a id="sym-1006764"></a>

## UBlueprintEditorLibrary::ListOutputPins

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 641 · prototype

```
TArray<FBlueprintGraphPin> UBlueprintEditorLibrary::ListOutputPins(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006511)

Комментарий исходника

```
Returns all visible output pins on this node
```

<a id="sym-1006765"></a>

## UBlueprintEditorLibrary::FindInputPinByIndex

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 647 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindInputPinByIndex(const UK2Node * Node,int32 Index,const FEdGraphPinType & Type=FEdGraphPinType ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006512)

Комментарий исходника

```
Returns an input pin specified by index and, optionally, type
```

<a id="sym-1006766"></a>

## UBlueprintEditorLibrary::FindInputPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 653 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindInputPin(const UK2Node * Node,FName PinName,const FEdGraphPinType & Type=FEdGraphPinType ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006514)

Комментарий исходника

```
Returns an input pin specified by name and, optionally, type
```

<a id="sym-1006767"></a>

## UBlueprintEditorLibrary::FindOutputPinByIndex

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 659 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindOutputPinByIndex(const UK2Node * Node,int32 Index,const FEdGraphPinType & Type=FEdGraphPinType ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006516)

Комментарий исходника

```
Returns an output pin specified by index and, optionally, type
```

<a id="sym-1006768"></a>

## UBlueprintEditorLibrary::FindOutputPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 665 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindOutputPin(const UK2Node * Node,FName PinName,const FEdGraphPinType & Type=FEdGraphPinType ())
```

[Разбор связанной реализации](symbols-1007.md#sym-1006518)

Комментарий исходника

```
Returns an output pin specified by name and, optionally, type
```

<a id="sym-1006769"></a>

## UBlueprintEditorLibrary::FindExecutePin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 671 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindExecutePin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006520)

Комментарий исходника

```
Returns the 'execute' or 'do' pin associated with this node, if any
```

<a id="sym-1006770"></a>

## UBlueprintEditorLibrary::FindThenPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 677 · prototype

```
UE_API FBlueprintGraphPin UBlueprintEditorLibrary::FindThenPin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006522)

Комментарий исходника

```
Returns the 'then' pin associated with this node, if any
```

<a id="sym-1006771"></a>

## UBlueprintEditorLibrary::FindSelfPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 683 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindSelfPin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006524)

Комментарий исходника

```
Returns the self pin associated with this node, if any
```

<a id="sym-1006772"></a>

## UBlueprintEditorLibrary::FindResultPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 689 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindResultPin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006526)

Комментарий исходника

```
Returns the single data output pin associated with this node, returning default pin if there are multiple or no output(s)
```

<a id="sym-1006773"></a>

## UBlueprintEditorLibrary::FindDataInputPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 695 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindDataInputPin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006528)

Комментарий исходника

```
Returns the single data input pin associated with this node, returning default pin if there are multiple or no input(s)
```

<a id="sym-1006774"></a>

## UBlueprintEditorLibrary::SetNodePos

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 701 · prototype

```
void UBlueprintEditorLibrary::SetNodePos(UK2Node * Node,FIntPoint pos)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006530)

Комментарий исходника

```
Sets this node's visual position in the graph
```

<a id="sym-1006775"></a>

## UBlueprintEditorLibrary::GetNodePos

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 707 · prototype

```
FIntPoint UBlueprintEditorLibrary::GetNodePos(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006531)

Комментарий исходника

```
Returns this node's visual position in the graph
```

<a id="sym-1006776"></a>

## UBlueprintEditorLibrary::GetNodeTitle

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 713 · prototype

```
FString UBlueprintEditorLibrary::GetNodeTitle(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006532)

Комментарий исходника

```
Returns this node's title, as used when the node is displayed in a list
```

<a id="sym-1006777"></a>

## UBlueprintEditorLibrary::GetNodeCategory

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 719 · prototype

```
FString UBlueprintEditorLibrary::GetNodeCategory(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006533)

Комментарий исходника

```
Returns this node's menu category
```

<a id="sym-1006778"></a>

## UBlueprintEditorLibrary::SetCreateDelegateFunction

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 730 · prototype

```
void UBlueprintEditorLibrary::SetCreateDelegateFunction(UK2Node_CreateDelegate * Node,FName FunctionName)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006536)

Комментарий исходника

```
Sets the selected function on a Create Event node (the dropdown value).
Use ListCompatibleFunctionsForDelegate to find valid function names.
```

<a id="sym-1006779"></a>

## UBlueprintEditorLibrary::GetCreateDelegateFunction

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 737 · prototype

```
FName UBlueprintEditorLibrary::GetCreateDelegateFunction(const UK2Node_CreateDelegate * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006537)

Комментарий исходника

```
Returns the selected function name on a Create Event node (the dropdown value).
Returns NAME_None if no function is selected.
```

<a id="sym-1006780"></a>

## UBlueprintEditorLibrary::ListCompatibleFunctionsForDelegate

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 744 · prototype

```
TArray<FName> UBlueprintEditorLibrary::ListCompatibleFunctionsForDelegate(const UK2Node_CreateDelegate * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006538)

Комментарий исходника

```
Lists functions compatible with the delegate signature of a Create Event node.
Returns an empty array if the node's delegate output pin is not yet connected.
```

<a id="sym-1006781"></a>

## UBlueprintEditorLibrary::FindElsePin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 752 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindElsePin(const UK2Node_IfThenElse * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006534)

Комментарий исходника

```
Finds the Else pin on this node
```

<a id="sym-1006782"></a>

## UBlueprintEditorLibrary::FindConditionPin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary.h, строка 756 · prototype

```
FBlueprintGraphPin UBlueprintEditorLibrary::FindConditionPin(const UK2Node_IfThenElse * Node)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006535)

Комментарий исходника

```
Finds the Condition pin on this node
```

<a id="sym-1006783"></a>

## FBlueprintGraphPin::operator ==

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 38 · prototype

```
UE_API bool FBlueprintGraphPin::operator ==(const FBlueprintGraphPin &) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006677)

<a id="sym-1006784"></a>

## FBlueprintGraphPin::operator !=

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 39 · prototype

```
UE_API bool FBlueprintGraphPin::operator !=(const FBlueprintGraphPin &) const
```

[Разбор связанной реализации](symbols-1007.md#sym-1006678)

<a id="sym-1006785"></a>

## UBlueprintGraphPinLibrary::FromNativePin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 51 · prototype

```
FBlueprintGraphPin UBlueprintGraphPinLibrary::FromNativePin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006679)

Комментарий исходника

```
Creates a FBlueprintGraphPin representing the underlying native Pin
```

<a id="sym-1006786"></a>

## UBlueprintGraphPinLibrary::IsValid

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 55 · prototype

```
bool UBlueprintGraphPinLibrary::IsValid(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006680)

Комментарий исходника

```
@return true if the pin has a valid underlying pin
```

<a id="sym-1006787"></a>

## UBlueprintGraphPinLibrary::IsSameNativePin

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 65 · prototype

```
bool UBlueprintGraphPinLibrary::IsSameNativePin(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006681)

Комментарий исходника

```
Because these pin objects are proxies for the underlying native pin, this function
should be used for establishing whether to FBlueprintGraphPin values refer to the 
same pin on a node

@return true if the Other pin and this Pin are the same pin
```

<a id="sym-1006788"></a>

## UBlueprintGraphPinLibrary::SetPinValue

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 71 · prototype

```
bool UBlueprintGraphPinLibrary::SetPinValue(const FBlueprintGraphPin & Pin,const FString & Value)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006682)

Комментарий исходника

```
Sets the literal value associated with this pin, returning false if the value is not valid
```

<a id="sym-1006789"></a>

## UBlueprintGraphPinLibrary::TryCreateConnection

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 77 · prototype

```
bool UBlueprintGraphPinLibrary::TryCreateConnection(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006683)

Комментарий исходника

```
Tries to create a connection between this pin and Other, returning false if the connection is not allowed
```

<a id="sym-1006790"></a>

## UBlueprintGraphPinLibrary::CanCreateConnection

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 83 · prototype

```
bool UBlueprintGraphPinLibrary::CanCreateConnection(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006684)

Комментарий исходника

```
Returns true if this and Other pin can be connected. Performing connection may result in implicitly created conversion nodes.
```

<a id="sym-1006791"></a>

## UBlueprintGraphPinLibrary::BreakPinLinks

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 89 · prototype

```
bool UBlueprintGraphPinLibrary::BreakPinLinks(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006685)

Комментарий исходника

```
Breaks all pin links associated with this pin
```

<a id="sym-1006792"></a>

## UBlueprintGraphPinLibrary::BreakSinglePinLink

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 95 · prototype

```
bool UBlueprintGraphPinLibrary::BreakSinglePinLink(const FBlueprintGraphPin & Pin,const FBlueprintGraphPin & Other)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006686)

Комментарий исходника

```
Breaks a pin link between this pin and Other
```

<a id="sym-1006793"></a>

## UBlueprintGraphPinLibrary::GetPinName

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 101 · prototype

```
FName UBlueprintGraphPinLibrary::GetPinName(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006687)

Комментарий исходника

```
Returns the low level name of the pin
```

<a id="sym-1006794"></a>

## UBlueprintGraphPinLibrary::GetPinDirection

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 107 · prototype

```
TEnumAsByte<EEdGraphPinDirection> UBlueprintGraphPinLibrary::GetPinDirection(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006688)

Комментарий исходника

```
Returns the direction of the pin (either EGPD_Output or EGPD_Input)
```

<a id="sym-1006795"></a>

## UBlueprintGraphPinLibrary::GetPinTypeAsJsonSchema

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 113 · prototype

```
FString UBlueprintGraphPinLibrary::GetPinTypeAsJsonSchema(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006689)

Комментарий исходника

```
Returns a json schema encoded description of the pin's type:
```

<a id="sym-1006796"></a>

## UBlueprintGraphPinLibrary::GetPinTypeDisplayString

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 119 · prototype

```
FText UBlueprintGraphPinLibrary::GetPinTypeDisplayString(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006690)

Комментарий исходника

```
Returns the string used to describe the pin type in the blueprint UI
```

<a id="sym-1006797"></a>

## UBlueprintGraphPinLibrary::GetPinType

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 126 · prototype

```
FEdGraphPinType UBlueprintGraphPinLibrary::GetPinType(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006691)

Комментарий исходника

```
Returns the pin's type, FEdGraphPinType is mostly opaque to script but can
be used e.g. to create variables of the same type
```

<a id="sym-1006798"></a>

## UBlueprintGraphPinLibrary::GetPinValue

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 133 · prototype

```
FString UBlueprintGraphPinLibrary::GetPinValue(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006692)

Комментарий исходника

```
Returns the literal value associated with the pin. Empty string for pins 
that have nothing set or are connected to some other pin:
```

<a id="sym-1006799"></a>

## UBlueprintGraphPinLibrary::GetOwningNode

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 139 · prototype

```
UK2Node * UBlueprintGraphPinLibrary::GetOwningNode(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006693)

Комментарий исходника

```
Returns the pin's node
```

<a id="sym-1006800"></a>

## UBlueprintGraphPinLibrary::ListConnectedPins

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 146 · prototype

```
TArray<FBlueprintGraphPin> UBlueprintGraphPinLibrary::ListConnectedPins(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006694)

Комментарий исходника

```
Returns a list of pins this pin is connected to, note that these pin objects are 
proxies and so comparison to other pin objects must be done via IsSameNativePin
```

<a id="sym-1006801"></a>

## UBlueprintGraphPinLibrary::GetNativePinSafe

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibrary/BlueprintGraphPin.h, строка 148 · prototype

```
UEdGraphPin * UBlueprintGraphPinLibrary::GetNativePinSafe(const FBlueprintGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1007.md#sym-1006695)

<a id="sym-1006802"></a>

## FBlueprintEditorLibraryModule::StartupModule

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibraryModule.h, строка 13 · prototype

```
void FBlueprintEditorLibraryModule::StartupModule()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006696)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1006803"></a>

## FBlueprintEditorLibraryModule::ShutdownModule

Source/Editor/BlueprintEditorLibrary/Public/BlueprintEditorLibraryModule.h, строка 14 · prototype

```
void FBlueprintEditorLibraryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1007.md#sym-1006697)

<a id="sym-1006804"></a>

## FAssetBlueprintGraphActions::~FAssetBlueprintGraphActions

Source/Editor/BlueprintGraph/Classes/AssetBlueprintGraphActions.h, строка 17 · prototype

```
FAssetBlueprintGraphActions::~FAssetBlueprintGraphActions()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1006805"></a>

## FAssetBlueprintGraphActions::GetGraphHoverMessage

Source/Editor/BlueprintGraph/Classes/AssetBlueprintGraphActions.h, строка 25 · prototype

```
FText FAssetBlueprintGraphActions::GetGraphHoverMessage(const FAssetData & AssetData,const UEdGraph * HoverGraph) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006806"></a>

## FAssetBlueprintGraphActions::TryCreatingAssetNode

Source/Editor/BlueprintGraph/Classes/AssetBlueprintGraphActions.h, строка 35 · prototype

```
bool FAssetBlueprintGraphActions::TryCreatingAssetNode(const FAssetData & AssetData,UEdGraph * ParentGraph,const FVector2D Location,EK2NewNodeFlags Options) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006807"></a>

## UBlueprintAssetNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintAssetNodeSpawner.h, строка 43 · prototype

```
UE_API UBlueprintAssetNodeSpawner * UBlueprintAssetNodeSpawner::Create(TSubclassOf<UEdGraphNode> const InNodeClass,const FAssetData & InAssetData,UObject * InOuter=nullptr,FCustomizeNodeDelegate InPostSpawnDelegate=FCustomizeNodeDelegate ())
```

[Разбор связанной реализации](symbols-1010.md#sym-1009698)

Комментарий исходника

```
Creates a new UBlueprintAssetNodeSpawner for the supplied asset.
Does not do any compatibility checking to ensure that the asset is
viable for blueprint use.

@param  InNodeClass			The type of node you want the spawner to create.
@param  InAssetData			The asset you want assigned to new nodes.
@param  InOuter				Optional outer for the new spawner (if left null, the transient package will be used).
@param  InPostSpawnDelegate	A delegate to perform specialized node setup post-spawn.
@return A newly allocated instance of this class.
```

<a id="sym-1006808"></a>

## UBlueprintAssetNodeSpawner::GetAssetData

Source/Editor/BlueprintGraph/Classes/BlueprintAssetNodeSpawner.h, строка 50 · prototype

```
UE_API const FAssetData & UBlueprintAssetNodeSpawner::GetAssetData() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009699)

Комментарий исходника

```
Retrieves the asset that this assigns to spawned nodes.

@return The asset that this class was initialized with.
```

<a id="sym-1006809"></a>

## UBlueprintBoundEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 51 · prototype

```
UE_API UBlueprintBoundEventNodeSpawner * UBlueprintBoundEventNodeSpawner::Create(TSubclassOf<UK2Node_Event> NodeClass,FMulticastDelegateProperty * EventDelegate,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009704)

Комментарий исходника

```
Creates a new UBlueprintEventNodeSpawner for delegate bound events. Does
not come bound, instead it is left up to the ui to bind 

@param  NodeClass		The event node type that you want this to spawn.
@param  EventDelegate	The delegate that you want to trigger the spawned event.
@param  Outer			Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006810"></a>

## UBlueprintBoundEventNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 54 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintBoundEventNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009706)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006811"></a>

## UBlueprintBoundEventNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 55 · prototype

```
UE_API UEdGraphNode * UBlueprintBoundEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009707)

<a id="sym-1006812"></a>

## UBlueprintBoundEventNodeSpawner::FindPreExistingEvent

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 59 · prototype

```
UE_API UK2Node_Event const * UBlueprintBoundEventNodeSpawner::FindPreExistingEvent(UBlueprint * Blueprint,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009708)

Комментарий исходника

```
UBlueprintEventNodeSpawner interface
```

<a id="sym-1006813"></a>

## UBlueprintBoundEventNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 63 · prototype

```
UE_API bool UBlueprintBoundEventNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009709)

Комментарий исходника

```
IBlueprintNodeBinder interface
```

<a id="sym-1006814"></a>

## UBlueprintBoundEventNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 64 · prototype

```
UE_API bool UBlueprintBoundEventNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009710)

<a id="sym-1006815"></a>

## UBlueprintBoundEventNodeSpawner::GetEventDelegate

Source/Editor/BlueprintGraph/Classes/BlueprintBoundEventNodeSpawner.h, строка 68 · prototype

```
UE_API FMulticastDelegateProperty const * UBlueprintBoundEventNodeSpawner::GetEventDelegate() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009711)

Комментарий исходника

```
@return
```

<a id="sym-1006816"></a>

## UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 34 · prototype

```
UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanBindObjectDelegate,UObject const *)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanBindObjectDelegate,UObject const *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1006817"></a>

## UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 35 · prototype

```
UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBindObjectDelegate,UEdGraphNode *,UObject *)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBindObjectDelegate,UEdGraphNode *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1006818"></a>

## UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 36 · prototype

```
UBlueprintBoundNodeSpawner::DECLARE_DELEGATE_RetVal_TwoParams(UEdGraphNode *,FFindPreExistingNodeDelegate,const UBlueprint *,IBlueprintNodeBinder::FBindingSet const &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (UEdGraphNode *,FFindPreExistingNodeDelegate,const UBlueprint *,IBlueprintNodeBinder::FBindingSet const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1006819"></a>

## UBlueprintBoundNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 42 · prototype

```
UE_API UBlueprintBoundNodeSpawner * UBlueprintBoundNodeSpawner::Create(TSubclassOf<UEdGraphNode> NodeClass,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009712)

Комментарий исходника

```
@return A newly allocated instance of this class.
```

<a id="sym-1006820"></a>

## UBlueprintBoundNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 45 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintBoundNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009714)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006821"></a>

## UBlueprintBoundNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 46 · prototype

```
UE_API UEdGraphNode * UBlueprintBoundNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009715)

<a id="sym-1006822"></a>

## UBlueprintBoundNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 50 · prototype

```
UE_API bool UBlueprintBoundNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009716)

Комментарий исходника

```
FBlueprintNodeBinder interface
```

<a id="sym-1006823"></a>

## UBlueprintBoundNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Classes/BlueprintBoundNodeSpawner.h, строка 51 · prototype

```
UE_API bool UBlueprintBoundNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009717)

<a id="sym-1006824"></a>

## UBlueprintComponentNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 46 · prototype

```
UE_API UBlueprintComponentNodeSpawner * UBlueprintComponentNodeSpawner::Create(const struct FComponentTypeEntry & Entry)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009720)

Комментарий исходника

```
Creates a new UBlueprintComponentNodeSpawner for the specified class. 
Does not do any compatibility checking to ensure that the class is 
viable as a spawnable component (do that before calling this).

@param  ComponentClass	The component type you want spawned nodes to spawn.
@return A newly allocated instance of this class.
```

<a id="sym-1006825"></a>

## UBlueprintComponentNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 49 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintComponentNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009722)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006826"></a>

## UBlueprintComponentNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 50 · prototype

```
UE_API FBlueprintActionUiSpec UBlueprintComponentNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009725)

<a id="sym-1006827"></a>

## UBlueprintComponentNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 51 · prototype

```
UE_API UEdGraphNode * UBlueprintComponentNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009723)

<a id="sym-1006828"></a>

## UBlueprintComponentNodeSpawner::IsTemplateNodeFilteredOut

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 52 · prototype

```
UE_API bool UBlueprintComponentNodeSpawner::IsTemplateNodeFilteredOut(const FBlueprintActionFilter & Filter) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009729)

<a id="sym-1006829"></a>

## UBlueprintComponentNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 56 · prototype

```
UE_API bool UBlueprintComponentNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009726)

Комментарий исходника

```
IBlueprintNodeBinder interface
```

<a id="sym-1006830"></a>

## UBlueprintComponentNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 57 · prototype

```
UE_API bool UBlueprintComponentNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009727)

<a id="sym-1006831"></a>

## UBlueprintComponentNodeSpawner::GetComponentClass

Source/Editor/BlueprintGraph/Classes/BlueprintComponentNodeSpawner.h, строка 65 · prototype

```
UE_API TSubclassOf<UActorComponent> UBlueprintComponentNodeSpawner::GetComponentClass() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009728)

Комментарий исходника

```
Retrieves the component class that this configures spawned nodes with.

@return The component type that this class was initialized with.
```

<a id="sym-1006832"></a>

## UBlueprintDelegateNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintDelegateNodeSpawner.h, строка 42 · prototype

```
UE_API UBlueprintDelegateNodeSpawner * UBlueprintDelegateNodeSpawner::Create(TSubclassOf<UK2Node_BaseMCDelegate> NodeClass,FMulticastDelegateProperty const * const Property,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009736)

Комментарий исходника

```
Creates a new UBlueprintDelegateNodeSpawner for the specified property.
Does not do any compatibility checking to ensure that the property is
accessible from blueprints (do that before calling this).

@param  NodeClass	The node type that you want the spawner to spawn.
@param  Property		The property you want assigned to spawned nodes.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006833"></a>

## UBlueprintDelegateNodeSpawner::GetDelegateProperty

Source/Editor/BlueprintGraph/Classes/BlueprintDelegateNodeSpawner.h, строка 50 · prototype

```
UE_API FMulticastDelegateProperty const * UBlueprintDelegateNodeSpawner::GetDelegateProperty() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009739)

Комментарий исходника

```
Accessor to the delegate property that this spawner wraps (the delegate
that this will assign spawned nodes with).

@return The delegate property that this was initialized with.
```

<a id="sym-1006834"></a>

## UBlueprintEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 51 · prototype

```
UE_API UBlueprintEventNodeSpawner * UBlueprintEventNodeSpawner::Create(UFunction const * const EventFunc,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009764)

Комментарий исходника

```
Creates a new UBlueprintEventNodeSpawner for the specified function.
Does not do any compatibility checking to ensure that the function is
viable as a blueprint event (do that before calling this).

@param  EventFunc	The function you want assigned to new nodes.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006835"></a>

## UBlueprintEventNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 63 · prototype

```
UE_API UBlueprintEventNodeSpawner * UBlueprintEventNodeSpawner::Create(TSubclassOf<UK2Node_Event> NodeClass,FName CustomEventName,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009765)

Комментарий исходника

```
Creates a new UBlueprintEventNodeSpawner for custom events. The
CustomEventName can be left blank if the node will pick one itself on
instantiation.

@param  NodeClass		The event node type that you want this to spawn.
@param  CustomEventName	The name you want assigned to the event.
@param  Outer			Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006836"></a>

## UBlueprintEventNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 66 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintEventNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009767)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006837"></a>

## UBlueprintEventNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 67 · prototype

```
UE_API UEdGraphNode * UBlueprintEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009768)

<a id="sym-1006838"></a>

## UBlueprintEventNodeSpawner::IsForCustomEvent

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 75 · prototype

```
UE_API bool UBlueprintEventNodeSpawner::IsForCustomEvent() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009772)

Комментарий исходника

```
@return
```

<a id="sym-1006839"></a>

## UBlueprintEventNodeSpawner::GetEventFunction

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 83 · prototype

```
UE_API UFunction const * UBlueprintEventNodeSpawner::GetEventFunction() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009770)

Комментарий исходника

```
Retrieves the function that this assigns to spawned nodes (defines the
event's signature). Can be null if this spawner was for a custom event.

@return The event function that this class was initialized with.
```

<a id="sym-1006840"></a>

## UBlueprintEventNodeSpawner::FindPreExistingEvent

Source/Editor/BlueprintGraph/Classes/BlueprintEventNodeSpawner.h, строка 90 · prototype

```
UE_API UK2Node_Event const * UBlueprintEventNodeSpawner::FindPreExistingEvent(UBlueprint * Blueprint,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009771)

Комментарий исходника

```
@return
```

<a id="sym-1006841"></a>

## UBlueprintFieldNodeSpawner::DECLARE_DELEGATE_TwoParams

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 41 · prototype

```
UBlueprintFieldNodeSpawner::DECLARE_DELEGATE_TwoParams(FSetNodeFieldDelegate,UEdGraphNode *,FFieldVariant)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetNodeFieldDelegate,UEdGraphNode *,FFieldVariant). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1006842"></a>

## UBlueprintFieldNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 55 · prototype

```
UE_API UBlueprintFieldNodeSpawner * UBlueprintFieldNodeSpawner::Create(TSubclassOf<UK2Node> NodeClass,FFieldVariant Field,UObject * Outer=nullptr,UClass const * OwnerClass=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009773)

Комментарий исходника

```
Creates a new UBlueprintFieldNodeSpawner for the supplied field.
Does not do any compatibility checking to ensure that the field is
viable for blueprint use.

@param  NodeClass	The type of node you want the spawner to create.
@param  Field		The field you want assigned to new nodes.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@param  OwnerClass	The class that the variable is a member of or the class it is associated with if it is in a sidecar data structure.
@return A newly allocated instance of this class.
```

<a id="sym-1006843"></a>

## UBlueprintFieldNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 58 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintFieldNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009775)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006844"></a>

## UBlueprintFieldNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 59 · prototype

```
UE_API UEdGraphNode * UBlueprintFieldNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009776)

<a id="sym-1006845"></a>

## UBlueprintFieldNodeSpawner::GetField

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 71 · prototype

```
UE_API FFieldVariant UBlueprintFieldNodeSpawner::GetField() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009778)

Комментарий исходника

```
Retrieves the field that this assigns to spawned nodes (defines the 
node's signature).

@return The field that this class was initialized with.
```

<a id="sym-1006846"></a>

## UBlueprintFieldNodeSpawner::SetField

Source/Editor/BlueprintGraph/Classes/BlueprintFieldNodeSpawner.h, строка 78 · prototype

```
UE_API void UBlueprintFieldNodeSpawner::SetField(FFieldVariant InField)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009779)

Комментарий исходника

```
Sets the field for this spawner
```

<a id="sym-1006847"></a>

## UBlueprintFunctionNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 47 · prototype

```
UE_API UBlueprintFunctionNodeSpawner * UBlueprintFunctionNodeSpawner::Create(UFunction const * const Function,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009789)

Комментарий исходника

```
Creates a new UBlueprintFunctionNodeSpawner for the specified function. 
Does not do any compatibility checking to ensure that the function is 
viable as a blueprint function call (do that before calling this).

@param  Function		The function you want assigned to new nodes.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006848"></a>

## UBlueprintFunctionNodeSpawner::Create

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 59 · prototype

```
UE_API UBlueprintFunctionNodeSpawner * UBlueprintFunctionNodeSpawner::Create(TSubclassOf<UK2Node_CallFunction> NodeClass,UFunction const * const Function,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009790)

Комментарий исходника

```
Creates a new UBlueprintFunctionNodeSpawner for the specified function.
Does not do any compatibility checking to ensure that the function is
viable as a blueprint function call (do that before calling this).

@param  NodeClass	The type of node you want the spawner to create.
@param  Function		The function you want assigned to new nodes.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006849"></a>

## UBlueprintFunctionNodeSpawner::Prime

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 62 · prototype

```
UE_API void UBlueprintFunctionNodeSpawner::Prime()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009793)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006850"></a>

## UBlueprintFunctionNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 63 · prototype

```
UE_API FBlueprintActionUiSpec UBlueprintFunctionNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009794)

<a id="sym-1006851"></a>

## UBlueprintFunctionNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 64 · prototype

```
UE_API UEdGraphNode * UBlueprintFunctionNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009795)

<a id="sym-1006852"></a>

## UBlueprintFunctionNodeSpawner::IsBindingCompatible

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 68 · prototype

```
UE_API bool UBlueprintFunctionNodeSpawner::IsBindingCompatible(FBindingObject BindingCandidate) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009798)

Комментарий исходника

```
IBlueprintNodeBinder interface
```

<a id="sym-1006853"></a>

## UBlueprintFunctionNodeSpawner::CanBindMultipleObjects

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 69 · prototype

```
UE_API bool UBlueprintFunctionNodeSpawner::CanBindMultipleObjects() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009797)

<a id="sym-1006854"></a>

## UBlueprintFunctionNodeSpawner::BindToNode

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 70 · prototype

```
UE_API bool UBlueprintFunctionNodeSpawner::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009799)

<a id="sym-1006855"></a>

## UBlueprintFunctionNodeSpawner::GetFunction

Source/Editor/BlueprintGraph/Classes/BlueprintFunctionNodeSpawner.h, строка 79 · prototype

```
UE_API UFunction const * UBlueprintFunctionNodeSpawner::GetFunction() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009800)

Комментарий исходника

```
Retrieves the function that this assigns to spawned nodes (defines the 
node's signature).

@return The function that this class was initialized with.
```

<a id="sym-1006856"></a>

## FBindingObject::FBindingObject

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 22 · function

```
FBindingObject::FBindingObject()
```

AST · строки 22–24

```
23 Инициализирует — : bIsUObject(false)
24 Пустое тело функции.
```

<a id="sym-1006857"></a>

## FBindingObject::FBindingObject

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 29 · function

```
FBindingObject::FBindingObject(T InObject)
```

AST · строки 29–32

```
30 Инициализирует — : Object(InObject) , bIsUObject(true)
32 Пустое тело функции.
```

<a id="sym-1006858"></a>

## FBindingObject::FBindingObject

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 33 · function

```
FBindingObject::FBindingObject(FField * InField)
```

AST · строки 33–36

```
34 Инициализирует — : Field(InField) , bIsUObject(false)
36 Пустое тело функции.
```

<a id="sym-1006859"></a>

## FBindingObject::FBindingObject

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 37 · function

```
FBindingObject::FBindingObject(const FFieldVariant & InFieldOrObject)
```

AST · строки 37–48

```
39 Записывает в bIsUObject значение InFieldOrObject.IsUObject()
40 Если (bIsUObject)
42   Записывает в Object значение InFieldOrObject.ToUObject()
44 Иначе
46   Записывает в Field значение InFieldOrObject.ToField()
```

<a id="sym-1006860"></a>

## FBindingObject::operator =

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 53 · function

```
FBindingObject & FBindingObject::operator =(T InObject)
```

Границы Ctags · строки 53–59

```
55 Записывает в Object значение ImplicitConv<UObject*>(InObject)
56 Записывает в Field значение nullptr
57 Записывает в bIsUObject значение true
58 Возвращает *this
```

<a id="sym-1006861"></a>

## FBindingObject::operator =

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 60 · function

```
FBindingObject & FBindingObject::operator =(FField * InField)
```

Границы Ctags · строки 60–66

```
62 Записывает в Object значение nullptr
63 Записывает в Field значение InField
64 Записывает в bIsUObject значение false
65 Возвращает *this
```

<a id="sym-1006862"></a>

## FBindingObject::operator =

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 67 · function

```
FBindingObject & FBindingObject::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 67–72

```
69 Записывает в Object значение nullptr
70 Записывает в Field значение nullptr
71 Возвращает *this
```

<a id="sym-1006863"></a>

## FBindingObject::IsUObject

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 73 · function

```
bool FBindingObject::IsUObject() const
```

AST · строки 73–76

```
75 Возвращает bIsUObject
```

<a id="sym-1006864"></a>

## FBindingObject::IsValid

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 77 · function

```
bool FBindingObject::IsValid() const
```

AST · строки 77–80

```
79 Возвращает bIsUObject ? Object != nullptr : Field != nullptr
```

<a id="sym-1006865"></a>

## FBindingObject::GetFName

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 81 · function

```
FName FBindingObject::GetFName() const
```

AST · строки 81–84

```
83 Возвращает bIsUObject ? Object->GetFName() : Field->GetFName()
```

<a id="sym-1006866"></a>

## FBindingObject::GetName

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 85 · function

```
FString FBindingObject::GetName() const
```

AST · строки 85–88

```
87 Возвращает bIsUObject ? Object->GetName() : Field->GetName()
```

<a id="sym-1006867"></a>

## FBindingObject::GetPathName

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 89 · function

```
FString FBindingObject::GetPathName() const
```

AST · строки 89–92

```
91 Возвращает bIsUObject ? Object->GetPathName() : Field->GetPathName()
```

<a id="sym-1006868"></a>

## FBindingObject::GetFullName

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 93 · function

```
FString FBindingObject::GetFullName() const
```

AST · строки 93–96

```
95 Возвращает bIsUObject ? Object->GetFullName() : Field->GetFullName()
```

<a id="sym-1006869"></a>

## FBindingObject::IsA

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 97 · function

```
bool FBindingObject::IsA(const UClass * InClass) const
```

AST · строки 97–100

```
99 Возвращает bIsUObject && Object != nullptr && Object->IsA(InClass)
```

<a id="sym-1006870"></a>

## FBindingObject::IsA

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 101 · function

```
bool FBindingObject::IsA(const FFieldClass * InClass) const
```

AST · строки 101–104

```
103 Возвращает !bIsUObject && Field != nullptr && Field->IsA(InClass)
```

<a id="sym-1006871"></a>

## FBindingObject::IsA

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 106 · function

```
bool FBindingObject::IsA() const
```

AST · строки 106–123

```
108 Если (std::is_base_of_v<UObject, T>)
110   Если (bIsUObject && Object)
112     Возвращает Object->IsA(T::StaticClass())
115 Иначе
117   Если (!bIsUObject && Field != nullptr)
119     Возвращает Field->IsA(T::StaticClass())
122 Возвращает false
```

<a id="sym-1006872"></a>

## FBindingObject::Get

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 125 · function

```
T * FBindingObject::Get() const
```

AST · строки 125–142

```
127 Если (std::is_base_of_v<UObject, T>)
129   Если (bIsUObject && Object)
131     Возвращает Cast<T>(Object)
134 Иначе
136   Если (!bIsUObject && Field != nullptr)
138     Возвращает CastField<T>(Field)
141 Возвращает nullptr
```

<a id="sym-1006873"></a>

## GetTypeHash

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 144 · function

```
uint32 GetTypeHash(const FBindingObject & BindingObject)
```

AST · строки 144–147

```
146 Возвращает BindingObject.bIsUObject ? GetTypeHash(BindingObject.Object) : GetTypeHash(BindingObject.Field)
```

<a id="sym-1006874"></a>

## FBindingObject::operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 149 · function

```
bool FBindingObject::operator ==(const FBindingObject & Other) const
```

AST · строки 149–152

```
151 Возвращает bIsUObject == Other.bIsUObject && Object == Other.Object && Field == Other.Field
```

<a id="sym-1006875"></a>

## FBindingObject::operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 153 · function

```
bool FBindingObject::operator !=(const FBindingObject & Other) const
```

AST · строки 153–156

```
155 Возвращает bIsUObject != Other.bIsUObject || Object != Other.Object || Field != Other.Field
```

<a id="sym-1006876"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 158 · function

```
bool operator ==(const FBindingObject & Lhs,const UObject * Rhs)
```

AST · строки 158–161

```
160 Возвращает Lhs.IsUObject() && Lhs.Object == Rhs
```

<a id="sym-1006877"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 162 · function

```
bool operator !=(const FBindingObject & Lhs,const UObject * Rhs)
```

AST · строки 162–165

```
164 Возвращает !Lhs.IsUObject() || Lhs.Object != Rhs
```

<a id="sym-1006878"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 166 · function

```
bool operator ==(const UObject * Lhs,const FBindingObject & Rhs)
```

AST · строки 166–169

```
168 Возвращает Rhs.IsUObject() && Rhs.Object == Lhs
```

<a id="sym-1006879"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 170 · function

```
bool operator !=(const UObject * Lhs,const FBindingObject & Rhs)
```

AST · строки 170–173

```
172 Возвращает !Rhs.IsUObject() || Rhs.Object != Lhs
```

<a id="sym-1006880"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 175 · function

```
bool operator ==(const FBindingObject & Lhs,const FField * Rhs)
```

AST · строки 175–178

```
177 Возвращает !Lhs.IsUObject() && Lhs.Field == Rhs
```

<a id="sym-1006881"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 179 · function

```
bool operator !=(const FBindingObject & Lhs,const FField * Rhs)
```

AST · строки 179–182

```
181 Возвращает Lhs.IsUObject() || Lhs.Field != Rhs
```

<a id="sym-1006882"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 183 · function

```
bool operator ==(const FField * Lhs,const FBindingObject & Rhs)
```

AST · строки 183–186

```
185 Возвращает !Rhs.IsUObject() && Rhs.Field == Lhs
```

<a id="sym-1006883"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 187 · function

```
bool operator !=(const FField * Lhs,const FBindingObject & Rhs)
```

AST · строки 187–190

```
189 Возвращает Rhs.IsUObject() || Rhs.Field != Lhs
```

<a id="sym-1006884"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 192 · function

```
bool operator ==(const FBindingObject & Lhs,TYPE_OF_NULLPTR)
```

AST · строки 192–195

```
194 Возвращает Lhs.IsUObject() ? Lhs.Object == nullptr : Lhs.Field == nullptr
```

<a id="sym-1006885"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 196 · function

```
bool operator !=(const FBindingObject & Lhs,TYPE_OF_NULLPTR)
```

AST · строки 196–199

```
198 Возвращает Lhs.IsUObject() ? Lhs.Object != nullptr : Lhs.Field != nullptr
```

<a id="sym-1006886"></a>

## operator ==

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 200 · function

```
bool operator ==(TYPE_OF_NULLPTR,const FBindingObject & Rhs)
```

AST · строки 200–203

```
202 Возвращает Rhs.IsUObject() ? Rhs.Object == nullptr : Rhs.Field == nullptr
```

<a id="sym-1006887"></a>

## operator !=

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 204 · function

```
bool operator !=(TYPE_OF_NULLPTR,const FBindingObject & Rhs)
```

AST · строки 204–207

```
206 Возвращает Rhs.IsUObject() ? Rhs.Object != nullptr : Rhs.Field != nullptr
```

<a id="sym-1006888"></a>

## FBindingObject::AddStructReferencedObjects

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 209 · prototype

```
void FBindingObject::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009807)

<a id="sym-1006889"></a>

## IBlueprintNodeBinder::IsBindingCompatible

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 234 · prototype

```
bool IBlueprintNodeBinder::IsBindingCompatible(FBindingObject BindingCandidate) const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006890"></a>

## IBlueprintNodeBinder::CanBindMultipleObjects

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 242 · prototype

```
bool IBlueprintNodeBinder::CanBindMultipleObjects() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006891"></a>

## IBlueprintNodeBinder::ApplyBindings

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 250 · function

```
bool IBlueprintNodeBinder::ApplyBindings(UEdGraphNode * Node,FBindingSet const & Bindings) const
```

AST · строки 250–265

```
252 Объявляет — uint32 BindingCount = 0;
253 Перебор — for (const FBindingObject& Binding : Bindings)
255   Если (Binding.IsValid() && BindToNode(Node, Binding))
257     Операция — ++BindingCount
258     Если (!CanBindMultipleObjects())
260       Выходит из ближайшего цикла или switch — break;
264 Возвращает (BindingCount == Bindings.Num())
```

<a id="sym-1006892"></a>

## IBlueprintNodeBinder::BindToNode

Source/Editor/BlueprintGraph/Classes/BlueprintNodeBinder.h, строка 275 · prototype

```
bool IBlueprintNodeBinder::BindToNode(UEdGraphNode * Node,FBindingObject Binding) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1006893"></a>

## FTypePromotion::Get

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 38 · prototype

```
UE_API FTypePromotion & FTypePromotion::Get()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009878)

Комментарий исходника

```
Creates a new singleton instance of TypePromotion if there isn't one and returns a reference to it
```

<a id="sym-1006894"></a>

## FTypePromotion::Shutdown

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 41 · prototype

```
UE_API void FTypePromotion::Shutdown()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009879)

Комментарий исходника

```
Deletes the singleton instance of type promotion if there is one
```

<a id="sym-1006895"></a>

## FTypePromotion::FindBestMatchingFunc

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 47 · prototype

```
UE_API UFunction * FTypePromotion::FindBestMatchingFunc(FName Operation,const TArray<UEdGraphPin * > & PinsToConsider)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009893)

Комментарий исходника

```
Find the function that is the best match given the pins to consider. 
Ex: Given "Add" operator and an array of two Vector pins, it will return "Add_VectorVector"
```

<a id="sym-1006896"></a>

## FTypePromotion::GetAllFuncsForOp

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 50 · prototype

```
UE_API void FTypePromotion::GetAllFuncsForOp(FName Operation,TArray<UFunction * > & OutFuncs)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009897)

Комментарий исходника

```
Returns all functions for a specific operation. Will empty the given array and populate it with UFunction pointers
```

<a id="sym-1006897"></a>

## FTypePromotion::GetAllOpNames

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 53 · prototype

```
UE_API const TSet<FName> & FTypePromotion::GetAllOpNames()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009898)

Комментарий исходника

```
Get a set of the supported operator names for type promo. Ex: "Add", "Subtract", "Multiply"
```

<a id="sym-1006898"></a>

## FTypePromotion::GetComparisonOpNames

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 56 · prototype

```
UE_API const TSet<FName> & FTypePromotion::GetComparisonOpNames()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009899)

Комментарий исходника

```
Set of comparison operator names (GreaterThan, LessThan, etc)
```

<a id="sym-1006899"></a>

## FTypePromotion::GetKeywordsForOperator

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 59 · prototype

```
UE_API const FText & FTypePromotion::GetKeywordsForOperator(const FName Operator)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009900)

Комментарий исходника

```
Get the keywords metadata for the given operator name
```

<a id="sym-1006900"></a>

## FTypePromotion::GetUserFacingOperatorName

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 62 · prototype

```
UE_API const FText & FTypePromotion::GetUserFacingOperatorName(const FName Operator)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009901)

Комментарий исходника

```
Get the user facing version of this operator name
```

<a id="sym-1006901"></a>

## FTypePromotion::IsComparisonFunc

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 65 · prototype

```
UE_API bool FTypePromotion::IsComparisonFunc(UFunction const * const Func)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009902)

Комментарий исходника

```
Returns true if the given function is a comparison operator
```

<a id="sym-1006902"></a>

## FTypePromotion::IsComparisonOpName

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 68 · prototype

```
UE_API bool FTypePromotion::IsComparisonOpName(const FName OpName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009903)

Комментарий исходника

```
Returns true if the given op name is a comparison operator name
```

<a id="sym-1006903"></a>

## FTypePromotion::GetOpNameFromFunction

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 77 · prototype

```
UE_API FName FTypePromotion::GetOpNameFromFunction(UFunction const * const Func)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009905)

Комментарий исходника

```
Parse the name of the operator that this function matches to (Add, Subtract, etc)

@param Func		The function to parse the operator name from

@return FName		Name of the operator for this function, NO_OP if does not exist.
```

<a id="sym-1006904"></a>

## FTypePromotion::GetPromotedType

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 84 · prototype

```
UE_API FEdGraphPinType FTypePromotion::GetPromotedType(const TArray<UEdGraphPin * > & WildcardPins)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009891)

Комментарий исходника

```
Determine what type a given set of wildcard pins would result in

@return	Pin type that is the "highest" of all the given pins
```

<a id="sym-1006905"></a>

## FTypePromotion::IsFunctionPromotionReady

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 87 · prototype

```
UE_API bool FTypePromotion::IsFunctionPromotionReady(const UFunction * const FuncToConsider)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009889)

Комментарий исходника

```
Returns true if the given function has been registered within the operator table
```

<a id="sym-1006906"></a>

## FTypePromotion::GetHigherType

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 102 · prototype

```
UE_API ETypeComparisonResult FTypePromotion::GetHigherType(const FEdGraphPinType & A,const FEdGraphPinType & B)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009887)

Комментарий исходника

```
Given the two pin types check which pin type is higher. 
Given two structs it will return equal, this does NOT compare PinDefaultSubobjects
```

<a id="sym-1006907"></a>

## FTypePromotion::IsValidPromotion

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 105 · prototype

```
UE_API bool FTypePromotion::IsValidPromotion(const FEdGraphPinType & A,const FEdGraphPinType & B)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009885)

Комментарий исходника

```
Returns true if A can be promoted to type B correctly, or if the types are equal
```

<a id="sym-1006908"></a>

## FTypePromotion::HasStructConversion

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 108 · prototype

```
UE_API bool FTypePromotion::HasStructConversion(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009886)

Комментарий исходника

```
Returns true if the given input pin can correctly be converted to the output type as a struct
```

<a id="sym-1006909"></a>

## FTypePromotion::IsOperatorSpawnerRegistered

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 111 · prototype

```
UE_API bool FTypePromotion::IsOperatorSpawnerRegistered(UFunction const * const Func)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009911)

Комментарий исходника

```
Returns true if the given function has a registered operator node spawner
```

<a id="sym-1006910"></a>

## FTypePromotion::GetOperatorSpawner

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 114 · prototype

```
UE_API UBlueprintFunctionNodeSpawner * FTypePromotion::GetOperatorSpawner(FName OpName)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009913)

Комментарий исходника

```
Function node spawner associated with this operation
```

<a id="sym-1006911"></a>

## FTypePromotion::RegisterOperatorSpawner

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 118 · prototype

```
UE_API void FTypePromotion::RegisterOperatorSpawner(FName OpName,UBlueprintFunctionNodeSpawner * Spawner)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009912)

Комментарий исходника

```
keep track of the operator that this function provides so that we don't add multiple 
to the BP context menu
```

<a id="sym-1006912"></a>

## FTypePromotion::ClearNodeSpawners

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 124 · prototype

```
UE_API void FTypePromotion::ClearNodeSpawners()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009914)

Комментарий исходника

```
Clear all registered node spawners for operators from the system. This is necessary
during hot reload to ensure that all operator spawners are up to date.
```

<a id="sym-1006913"></a>

## FTypePromotion::RefreshPromotionTables

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 132 · prototype

```
UE_API void FTypePromotion::RefreshPromotionTables(EReloadCompleteReason Reason=EReloadCompleteReason::None)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009915)

Комментарий исходника

```
Clear out the promotion table and rebuild it, reassessing each available UFunction.

@param Reason	The reason for refreshing the promotion tables, which can indicate
				whether or not it came from a Live Coding recompile.
```

<a id="sym-1006914"></a>

## FTypePromotion::GetPrimitivePromotionTable

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 140 · prototype

```
UE_API const TMap<FName,TArray<FName>> * const FTypePromotion::GetPrimitivePromotionTable()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009883)

Комментарий исходника

```
Get the "Primitive Promotion Table" which represents what base Pin types 
can be promoted to others. 

@return Const pointer to the primitive promotion table
```

<a id="sym-1006915"></a>

## FTypePromotion::GetAvailablePrimitivePromotions

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 149 · prototype

```
UE_API const TArray<FName> * FTypePromotion::GetAvailablePrimitivePromotions(const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009884)

Комментарий исходника

```
Get a pointer to an array of available promotion types to a given pin type

@param Type		The pin type to find available promotions to

@return const TArray<FName>*	Pointer to the available promotions, nullptr if there are none.
```

<a id="sym-1006916"></a>

## FTypePromotion::FTypePromotion

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 153 · prototype

```
UE_API FTypePromotion::FTypePromotion()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009880)

<a id="sym-1006917"></a>

## FTypePromotion::~FTypePromotion

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 154 · prototype

```
UE_API FTypePromotion::~FTypePromotion()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009881)

<a id="sym-1006918"></a>

## FTypePromotion::IsFunctionPromotionReady_Internal

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 156 · prototype

```
UE_API bool FTypePromotion::IsFunctionPromotionReady_Internal(const UFunction * const FuncToConsider) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009890)

<a id="sym-1006919"></a>

## FTypePromotion::GetPromotedType_Internal

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 158 · prototype

```
UE_API FEdGraphPinType FTypePromotion::GetPromotedType_Internal(const TArray<UEdGraphPin * > & WildcardPins) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009892)

<a id="sym-1006920"></a>

## FTypePromotion::FindBestMatchingFunc_Internal

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 160 · prototype

```
UE_API UFunction * FTypePromotion::FindBestMatchingFunc_Internal(FName Operation,const TArray<UEdGraphPin * > & PinsToConsider)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009895)

<a id="sym-1006921"></a>

## FTypePromotion::GetAllFuncsForOp_Internal

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 162 · prototype

```
UE_API void FTypePromotion::GetAllFuncsForOp_Internal(FName Operation,TArray<UFunction * > & OutFuncs)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009904)

<a id="sym-1006922"></a>

## FTypePromotion::IsPromotableFunction

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 165 · prototype

```
UE_API bool FTypePromotion::IsPromotableFunction(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009910)

Комментарий исходника

```
Returns true if the given function is a candidate to handle type promotion
```

<a id="sym-1006923"></a>

## FTypePromotion::GetHigherType_Internal

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 172 · prototype

```
UE_API ETypeComparisonResult FTypePromotion::GetHigherType_Internal(const FEdGraphPinType & A,const FEdGraphPinType & B) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009888)

Комментарий исходника

```
Determines which pin type is "higher" 

@see FTypePromotion::PromotionTable
```

<a id="sym-1006924"></a>

## FTypePromotion::CreateOpTable

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 175 · prototype

```
UE_API void FTypePromotion::CreateOpTable()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009906)

Комментарий исходника

```
Creates a lookup table of types and operations to their appropriate UFunction
```

<a id="sym-1006925"></a>

## FTypePromotion::CreatePromotionTable

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 178 · prototype

```
UE_API TMap<FName,TArray<FName>> FTypePromotion::CreatePromotionTable()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009882)

Комментарий исходника

```
Creates the table of what types can be promoted to others
```

<a id="sym-1006926"></a>

## FTypePromotion::AddOpFunction

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 180 · prototype

```
UE_API void FTypePromotion::AddOpFunction(FName OpName,UFunction * Function)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009908)

<a id="sym-1006927"></a>

## TypePromoDebug::IsTypePromoEnabled

Source/Editor/BlueprintGraph/Classes/BlueprintTypePromotion.h, строка 215 · function

```
bool TypePromoDebug::IsTypePromoEnabled()
```

AST · строки 215–218

```
217 Возвращает GetDefault<UBlueprintEditorSettings>()->bEnableTypePromotion
```

<a id="sym-1006928"></a>

## UBlueprintVariableNodeSpawner::CreateFromMemberOrParam

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 57 · prototype

```
UE_API UBlueprintVariableNodeSpawner * UBlueprintVariableNodeSpawner::CreateFromMemberOrParam(TSubclassOf<UK2Node_Variable> NodeClass,FProperty const * VarProperty,UEdGraph * VarContext=nullptr,UClass * OwnerClass=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009916)

Комментарий исходника

```
Creates a new UBlueprintVariableNodeSpawner, charged with spawning 
a member-variable node (for a variable that has an associated FProperty) 

@param  NodeClass	The node type that you want the spawner to spawn.
@param  VarProperty	The property that represents the member-variable you want nodes spawned for.
@param  VarContext	The graph that the local variable belongs to.
@param  OwnerClass	The class that the variable is a member of or the class it is associated with if it is in a sidecar data structure.
@return A newly allocated instance of this class.
```

<a id="sym-1006929"></a>

## UBlueprintVariableNodeSpawner::CreateFromLocal

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 70 · prototype

```
UE_API UBlueprintVariableNodeSpawner * UBlueprintVariableNodeSpawner::CreateFromLocal(TSubclassOf<UK2Node_Variable> NodeClass,UEdGraph * VarContext,FBPVariableDescription const & VarDesc,FProperty * VarProperty,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1010.md#sym-1009918)

Комментарий исходника

```
Creates a new UBlueprintVariableNodeSpawner, charged with spawning
a local-variable node (for a variable that belongs to a specific graph).

@param  NodeClass	The node type that you want the spawner to spawn.
@param  VarContext	The graph that the local variable belongs to.
@param  VarDesc		Details the local variable (name, type, etc.)
@param  VarProperty	The property that represents the local-variable you want nodes spawned for.
@param  Outer		Optional outer for the new spawner (if left null, the transient package will be used).
@return A newly allocated instance of this class.
```

<a id="sym-1006930"></a>

## UBlueprintVariableNodeSpawner::Prime

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 73 · prototype

```
UE_API void UBlueprintVariableNodeSpawner::Prime()
```

[Разбор связанной реализации](symbols-1010.md#sym-1009920)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-1006931"></a>

## UBlueprintVariableNodeSpawner::GetSpawnerSignature

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 74 · prototype

```
UE_API FBlueprintNodeSignature UBlueprintVariableNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009921)

<a id="sym-1006932"></a>

## UBlueprintVariableNodeSpawner::GetUiSpec

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 75 · prototype

```
UE_API FBlueprintActionUiSpec UBlueprintVariableNodeSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009922)

<a id="sym-1006933"></a>

## UBlueprintVariableNodeSpawner::Invoke

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 76 · prototype

```
UE_API UEdGraphNode * UBlueprintVariableNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009923)

<a id="sym-1006934"></a>

## UBlueprintVariableNodeSpawner::IsUserLocalVariable

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 82 · prototype

```
UE_API bool UBlueprintVariableNodeSpawner::IsUserLocalVariable() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009925)

Комментарий исходника

```
@return True if this is a user-created local variable
```

<a id="sym-1006935"></a>

## UBlueprintVariableNodeSpawner::IsLocalVariable

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 90 · prototype

```
UE_API bool UBlueprintVariableNodeSpawner::IsLocalVariable() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009926)

Комментарий исходника

```
Since this spawner can wrap both local and member variables, we use this
method to discern between the two.

@return True if this spawner wraps a local variable, false if not.
```

<a id="sym-1006936"></a>

## UBlueprintVariableNodeSpawner::GetVarOuter

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 99 · prototype

```
UE_API FFieldVariant UBlueprintVariableNodeSpawner::GetVarOuter() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009927)

Комментарий исходника

```
If this is a local variable, then this will return the UEdGraph that it
belongs to, otherwise it pulls the outer from the wrapped member-variable 
property.

@return Null if the variable is no longer valid, otherwise an object pointer to the variable's owner.
```

<a id="sym-1006937"></a>

## UBlueprintVariableNodeSpawner::GetVarProperty

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 107 · prototype

```
UE_API FProperty const * UBlueprintVariableNodeSpawner::GetVarProperty() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009928)

Комментарий исходника

```
Accessor to the variable's property. Will be null if this is for a local 
variable (as they don't have UProperties associated with them).

@return Null if this wraps a local variable (or if the variable property is stale), otherwise the property this was initialized with.
```

<a id="sym-1006938"></a>

## UBlueprintVariableNodeSpawner::GetVarType

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 116 · prototype

```
UE_API FEdGraphPinType UBlueprintVariableNodeSpawner::GetVarType() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009929)

Комментарий исходника

```
Utility function for easily accessing the variable's type (needs to pull
the information differently if it is a local variable as opposed to a
member variable with a FProperty).

@return A struct detailing the wrapped variable's type.
```

<a id="sym-1006939"></a>

## UBlueprintVariableNodeSpawner::GetVariableName

Source/Editor/BlueprintGraph/Classes/BlueprintVariableNodeSpawner.h, строка 126 · prototype

```
UE_API FText UBlueprintVariableNodeSpawner::GetVariableName() const
```

[Разбор связанной реализации](symbols-1010.md#sym-1009930)

Комментарий исходника

```
Utility function for easily accessing the variable's name (needs to pull
the information differently if it is a local variable as opposed to a
member variable with a FProperty).

@return A friendly, user presentable, name for the variable that this wraps.
```

<a id="sym-1006940"></a>

## FEdGraphSchemaAction_K2Struct::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 58 · function

```
FEdGraphSchemaAction_K2Struct::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 58–61

```
61 Объявляет — static FName Type("FEdGraphSchemaAction_K2Struct");
61 Возвращает Type
```

<a id="sym-1006941"></a>

## FEdGraphSchemaAction_K2Struct::GetTypeId

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 62 · function

```
FName FEdGraphSchemaAction_K2Struct::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает StaticGetTypeId()
```

<a id="sym-1006942"></a>

## FEdGraphSchemaAction_K2Struct::AddReferencedObjects

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 66 · function

```
void FEdGraphSchemaAction_K2Struct::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 66–72

```
68 Если ( Struct )
70   Вызывает Collector.AddReferencedObject(Struct)
```

<a id="sym-1006943"></a>

## FEdGraphSchemaAction_K2Struct::GetPathName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 74 · function

```
FName FEdGraphSchemaAction_K2Struct::GetPathName() const
```

AST · строки 74–77

```
76 Возвращает Struct ? FName(*Struct->GetPathName()) : NAME_None
```

<a id="sym-1006944"></a>

## FEdGraphSchemaAction_K2Struct::FEdGraphSchemaAction_K2Struct

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 79 · function

```
FEdGraphSchemaAction_K2Struct::FEdGraphSchemaAction_K2Struct()
```

AST · строки 79–82

```
80 Инициализирует — : FEdGraphSchemaAction() , Struct(nullptr)
82 Пустое тело функции.
```

<a id="sym-1006945"></a>

## FEdGraphSchemaAction_K2Struct::FEdGraphSchemaAction_K2Struct

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 84 · function

```
FEdGraphSchemaAction_K2Struct::FEdGraphSchemaAction_K2Struct(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 84–87

```
85 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , Struct(nullptr)
87 Пустое тело функции.
```

<a id="sym-1006946"></a>

## FBlueprintMetadata::FBlueprintMetadata

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 314 · function

```
FBlueprintMetadata::FBlueprintMetadata()
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1006947"></a>

## FBlueprintCallableFunctionRedirect::GENERATED_USTRUCT_BODY

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 322 · prototype

```
FBlueprintCallableFunctionRedirect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1006948"></a>

## GetTypeHash

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 351 · function

```
uint32 GetTypeHash(const FAllowedMutableContainerFunction & Input)
```

Возвращает результат GetTypeHash с аргументами Input.Function. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает GetTypeHash(Input.Function)
```

<a id="sym-1006949"></a>

## FAllowedMutableContainerFunction::operator ==

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 356 · function

```
bool FAllowedMutableContainerFunction::operator ==(const FAllowedMutableContainerFunction & RHS) const
```

AST · строки 356–359

```
358 Возвращает (Function == RHS.Function)
```

<a id="sym-1006950"></a>

## ENUM_CLASS_FLAGS

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 384 · prototype

```
ENUM_CLASS_FLAGS(ETypeTreeFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1006951"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetPinType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 510 · prototype

```
UE_API const FEdGraphPinType & UEdGraphSchema_K2::FPinTypeTreeInfo::GetPinType(bool bForceLoadedSubCategoryObject)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010003)

<a id="sym-1006952"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetPinTypeNoResolve

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 511 · function

```
const FEdGraphPinType & UEdGraphSchema_K2::FPinTypeTreeInfo::GetPinTypeNoResolve() const
```

Границы Ctags · строки 511–511

```
511 Возвращает PinType
```

<a id="sym-1006953"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::SetPinSubTypeCategory

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 512 · function

```
void UEdGraphSchema_K2::FPinTypeTreeInfo::SetPinSubTypeCategory(const FName SubCategory)
```

Выполняет присваивание PinType.PinSubCategory из SubCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–515

```
514 Записывает в PinType.PinSubCategory значение SubCategory
```

<a id="sym-1006954"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 517 · prototype

```
UE_API UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo(const FText & InFriendlyName,const FName CategoryName,const UEdGraphSchema_K2 * Schema,const FText & InTooltip,bool bInReadOnly=false)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010004)

<a id="sym-1006955"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 518 · prototype

```
UE_API UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo(const FName CategoryName,UObject * SubCategoryObject,const FText & InTooltip,bool bInReadOnly=false,uint8 InPossibleObjectReferenceTypes=0)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010005)

<a id="sym-1006956"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 519 · prototype

```
UE_API UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo(const FText & InFriendlyName,const FName CategoryName,const FAssetData & AssetData,const FText & InTooltip,bool bInReadOnly=false,uint8 InPossibleObjectReferenceTypes=0)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010006)

<a id="sym-1006957"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 520 · prototype

```
UE_API UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo(TSharedPtr<FPinTypeTreeInfo> InInfo)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010007)

<a id="sym-1006958"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetDescription

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 523 · prototype

```
UE_API const FText & UEdGraphSchema_K2::FPinTypeTreeInfo::GetDescription() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010008)

Комментарий исходника

```
Returns a succinct menu description of this type
```

<a id="sym-1006959"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetCachedDescriptionString

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 526 · function

```
const FString & UEdGraphSchema_K2::FPinTypeTreeInfo::GetCachedDescriptionString() const
```

Границы Ctags · строки 526–529

```
528 Возвращает *CachedDescriptionString
```

<a id="sym-1006960"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetToolTip

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 531 · function

```
FText UEdGraphSchema_K2::FPinTypeTreeInfo::GetToolTip() const
```

AST · строки 531–544

```
533 Если (PinType.PinSubCategoryObject.IsValid())
535   Если (Tooltip.IsEmpty())
537     Если ( (PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && PinType.PinSubCategoryObject->IsA(UScriptStruct::StaticClass()) )
539       Возвращает FText::FromString(PinType.PinSubCategoryObject->GetPathName())
543 Возвращает Tooltip
```

<a id="sym-1006961"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetPossibleObjectReferenceTypes

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 546 · function

```
uint8 UEdGraphSchema_K2::FPinTypeTreeInfo::GetPossibleObjectReferenceTypes() const
```

AST · строки 546–549

```
548 Возвращает PossibleObjectReferenceTypes
```

<a id="sym-1006962"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GetCachedAssetData

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 551 · prototype

```
UE_API const FAssetData & UEdGraphSchema_K2::FPinTypeTreeInfo::GetCachedAssetData() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010010)

<a id="sym-1006963"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 555 · function

```
UEdGraphSchema_K2::FPinTypeTreeInfo::FPinTypeTreeInfo()
```

AST · строки 555–558

```
556 Инициализирует — : PossibleObjectReferenceTypes(0) , bReadOnly(false)
558 Пустое тело функции.
```

<a id="sym-1006964"></a>

## UEdGraphSchema_K2::FPinTypeTreeInfo::GenerateDescription

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 560 · prototype

```
UE_API FText UEdGraphSchema_K2::FPinTypeTreeInfo::GenerateDescription()
```

[Разбор связанной реализации](symbols-1011.md#sym-1010009)

<a id="sym-1006965"></a>

## UEdGraphSchema_K2::SelectAllNodesInDirection

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 564 · prototype

```
UE_API void UEdGraphSchema_K2::SelectAllNodesInDirection(TEnumAsByte<enum EEdGraphPinDirection> InDirection,UEdGraph * Graph,UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-1011.md#sym-1010043)

<a id="sym-1006966"></a>

## UEdGraphSchema_K2::GetContextMenuActions

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 567 · prototype

```
UE_API void UEdGraphSchema_K2::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010047)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1006967"></a>

## UEdGraphSchema_K2::CanCreateConnection

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 568 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_K2::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010058)

<a id="sym-1006968"></a>

## UEdGraphSchema_K2::TryCreateConnection

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 569 · prototype

```
UE_API bool UEdGraphSchema_K2::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010059)

<a id="sym-1006969"></a>

## UEdGraphSchema_K2::CreateAutomaticConversionNodeAndConnections

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 570 · prototype

```
UE_API bool UEdGraphSchema_K2::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010085)

<a id="sym-1006970"></a>

## UEdGraphSchema_K2::CreatePromotedConnection

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 571 · prototype

```
UE_API bool UEdGraphSchema_K2::CreatePromotedConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010086)

<a id="sym-1006971"></a>

## UEdGraphSchema_K2::IsPinDefaultValid

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 572 · prototype

```
UE_API FString UEdGraphSchema_K2::IsPinDefaultValid(const UEdGraphPin * Pin,const FString & NewDefaultValue,TObjectPtr<UObject> NewDefaultObject,const FText & InNewDefaultText) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010087)

<a id="sym-1006972"></a>

## UEdGraphSchema_K2::DoesSupportPinWatching

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 573 · prototype

```
UE_API bool UEdGraphSchema_K2::DoesSupportPinWatching() const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010088)

<a id="sym-1006973"></a>

## UEdGraphSchema_K2::IsPinBeingWatched

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 574 · prototype

```
UE_API bool UEdGraphSchema_K2::IsPinBeingWatched(UEdGraphPin const * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010089)

<a id="sym-1006974"></a>

## UEdGraphSchema_K2::ClearPinWatch

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 575 · prototype

```
UE_API void UEdGraphSchema_K2::ClearPinWatch(UEdGraphPin const * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010090)

<a id="sym-1006975"></a>

## UEdGraphSchema_K2::TrySetDefaultValue

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 576 · prototype

```
UE_API void UEdGraphSchema_K2::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010131)

<a id="sym-1006976"></a>

## UEdGraphSchema_K2::TrySetDefaultObject

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 577 · prototype

```
UE_API void UEdGraphSchema_K2::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010132)

<a id="sym-1006977"></a>

## UEdGraphSchema_K2::TrySetDefaultText

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 578 · prototype

```
UE_API void UEdGraphSchema_K2::TrySetDefaultText(UEdGraphPin & InPin,const FText & InNewDefaultText,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010133)

<a id="sym-1006978"></a>

## UEdGraphSchema_K2::DoesDefaultValueMatchAutogenerated

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 579 · prototype

```
UE_API bool UEdGraphSchema_K2::DoesDefaultValueMatchAutogenerated(const UEdGraphPin & InPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010134)

<a id="sym-1006979"></a>

## UEdGraphSchema_K2::ResetPinToAutogeneratedDefaultValue

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 580 · prototype

```
UE_API void UEdGraphSchema_K2::ResetPinToAutogeneratedDefaultValue(UEdGraphPin * Pin,bool bCallModifyCallbacks=true) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010142)

<a id="sym-1006980"></a>

## UEdGraphSchema_K2::ShouldHidePinDefaultValue

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 581 · prototype

```
UE_API bool UEdGraphSchema_K2::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010136)

<a id="sym-1006981"></a>

## UEdGraphSchema_K2::ShouldShowAssetPickerForPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 582 · prototype

```
UE_API bool UEdGraphSchema_K2::ShouldShowAssetPickerForPin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010137)

<a id="sym-1006982"></a>

## UEdGraphSchema_K2::GetPinTypeColor

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 583 · prototype

```
UE_API FLinearColor UEdGraphSchema_K2::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010091)

<a id="sym-1006983"></a>

## UEdGraphSchema_K2::GetSecondaryPinTypeColor

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 584 · prototype

```
UE_API FLinearColor UEdGraphSchema_K2::GetSecondaryPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010092)

<a id="sym-1006984"></a>

## UEdGraphSchema_K2::GetPinDisplayName

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 585 · prototype

```
UE_API FText UEdGraphSchema_K2::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010093)

<a id="sym-1006985"></a>

## UEdGraphSchema_K2::ConstructBasicPinTooltip

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 586 · prototype

```
UE_API void UEdGraphSchema_K2::ConstructBasicPinTooltip(const UEdGraphPin & Pin,const FText & PinDescription,FString & TooltipOut) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010094)

<a id="sym-1006986"></a>

## UEdGraphSchema_K2::GetGraphType

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 587 · prototype

```
UE_API EGraphType UEdGraphSchema_K2::GetGraphType(const UEdGraph * TestEdGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010095)

<a id="sym-1006987"></a>

## UEdGraphSchema_K2::IsTitleBarPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 588 · prototype

```
UE_API bool UEdGraphSchema_K2::IsTitleBarPin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010096)

<a id="sym-1006988"></a>

## UEdGraphSchema_K2::BreakNodeLinks

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 589 · prototype

```
UE_API void UEdGraphSchema_K2::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010122)

<a id="sym-1006989"></a>

## UEdGraphSchema_K2::BreakPinLinks

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 590 · prototype

```
UE_API void UEdGraphSchema_K2::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010123)

<a id="sym-1006990"></a>

## UEdGraphSchema_K2::BreakSinglePinLink

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 591 · prototype

```
UE_API void UEdGraphSchema_K2::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010124)

<a id="sym-1006991"></a>

## UEdGraphSchema_K2::ReconstructNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 592 · prototype

```
UE_API void UEdGraphSchema_K2::ReconstructNode(UEdGraphNode & TargetNode,bool bIsBatchRequest=false) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010125)

<a id="sym-1006992"></a>

## UEdGraphSchema_K2::CanEncapuslateNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 593 · prototype

```
UE_API bool UEdGraphSchema_K2::CanEncapuslateNode(UEdGraphNode const & TestNode) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010126)

<a id="sym-1006993"></a>

## UEdGraphSchema_K2::HandleGraphBeingDeleted

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 594 · prototype

```
UE_API void UEdGraphSchema_K2::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010127)

<a id="sym-1006994"></a>

## UEdGraphSchema_K2::GetGraphDisplayInformation

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 595 · prototype

```
UE_API void UEdGraphSchema_K2::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010175)

<a id="sym-1006995"></a>

## UEdGraphSchema_K2::DroppedAssetsOnGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 596 · prototype

```
UE_API void UEdGraphSchema_K2::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010184)

<a id="sym-1006996"></a>

## UEdGraphSchema_K2::DroppedAssetsOnNode

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 597 · prototype

```
UE_API void UEdGraphSchema_K2::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010185)

<a id="sym-1006997"></a>

## UEdGraphSchema_K2::DroppedAssetsOnPin

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 598 · prototype

```
UE_API void UEdGraphSchema_K2::DroppedAssetsOnPin(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010186)

<a id="sym-1006998"></a>

## UEdGraphSchema_K2::GetAssetsPinHoverMessage

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 599 · prototype

```
UE_API void UEdGraphSchema_K2::GetAssetsPinHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphPin * HoverPin,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010187)

<a id="sym-1006999"></a>

## UEdGraphSchema_K2::GetAssetsGraphHoverMessage

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 600 · prototype

```
UE_API void UEdGraphSchema_K2::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010188)

<a id="sym-1007000"></a>

## UEdGraphSchema_K2::CanDuplicateGraph

Source/Editor/BlueprintGraph/Classes/EdGraphSchema_K2.h, строка 601 · prototype

```
UE_API bool UEdGraphSchema_K2::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

[Разбор связанной реализации](symbols-1011.md#sym-1010203)


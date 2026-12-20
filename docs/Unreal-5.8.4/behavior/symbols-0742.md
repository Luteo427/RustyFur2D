# Записи 741001–742000

[По модулям](README.md) · [Предыдущий том](symbols-0741.md) · [Следующий том](symbols-0743.md)

<a id="sym-741001"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::GenerateHeaderRowLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersList.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::GenerateHeaderRowLabel() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740987)

Комментарий исходника

```
Generates the header row label
```

<a id="sym-741002"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::IsHeaderRowChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersList.h, строка 52 · prototype

```
ECheckBoxState UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::IsHeaderRowChecked() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740991)

Комментарий исходника

```
Returns true if the checkbox in the header row is checked
```

<a id="sym-741003"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::OnHeaderRowCheckStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersList.h, строка 55 · prototype

```
void UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::OnHeaderRowCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740992)

Комментарий исходника

```
Called when the check state of the checkbox in the header row changed
```

<a id="sym-741004"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::GetColumnSortMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersList.h, строка 58 · prototype

```
EColumnSortMode::Type UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::GetColumnSortMode(const FName ColumnID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740993)

Комментарий исходника

```
Returns the sort mode for the column
```

<a id="sym-741005"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::SortByColumnID

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersList.h, строка 61 · prototype

```
void UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersList::SortByColumnID(const EColumnSortPriority::Type SortPriority,const FName & ColumnID,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740994)

Комментарий исходника

```
Sorts the list by column ID
```

<a id="sym-741006"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.cpp, строка 12 · function

```
void UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::Construct(const FArguments & InArgs,const TSharedPtr<FRigVMEditorRemoveUnusedMembersListItem> & InItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 12–23

```
17 Записывает в WeakItem значение InItem
19 Вызывает SMultiColumnTableRow<TSharedPtr<FRigVMEditorRemoveUnusedMembersListItem>>::Construct( FSuperRowType::FArguments() .Padding(FMargin(8.f, 0.f, 0.f, 0.f)), InOwnerTableView)
```

<a id="sym-741007"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::GenerateWidgetForColumn

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::GenerateWidgetForColumn(const FName & ColumnID)
```

AST · строки 25–64

```
27 Если (WeakItem.IsValid())
29   Объявляет — const TSharedRef<FRigVMEditorRemoveUnusedMembersListItem> Item = WeakItem.Pin().ToSharedRef();
31   Если (ColumnID == FRigVMEditorRemoveUnusedMembersColumnID::LabelRow)
33     Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(Item->GetMemberName())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ]
44   Иначе
44     Если (ColumnID == FRigVMEditorRemoveUnusedMembersColumnID::SelectedCheckBox)
46       Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Center) [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked(this, &SRigVMEditorRemoveUnusedMembersRow::IsChecked) .OnCheckStateChanged(this, &SRigVMEditorRemoveUnusedMembersRow::OnCheckStateChanged) ]
57     Иначе
59       Вызывает ensureMsgf(0, TEXT("Unhandled column ID"))
63 Возвращает SNullWidget::NullWidget
```

<a id="sym-741008"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::IsChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.cpp, строка 66 · function

```
ECheckBoxState UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::IsChecked() const
```

AST · строки 66–71

```
68 Объявляет — const bool bSelected = WeakItem.IsValid() && WeakItem.Pin()->IsSelected() ? true : false;
70 Возвращает bSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-741009"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::OnCheckStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.cpp, строка 73 · function

```
void UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 73–86

```
75 Если (WeakItem.IsValid())
77   Если (NewState == ECheckBoxState::Checked)
79     Вызывает WeakItem.Pin()->SetSelected(true)
81   Иначе
81     Если (NewState == ECheckBoxState::Unchecked)
83       Вызывает WeakItem.Pin()->SetSelected(false)
```

<a id="sym-741010"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.h, строка 19 · function

```
UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::SLATE_BEGIN_ARGS(SRigVMEditorRemoveUnusedMembersRow)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-741011"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.h, строка 22 · prototype

```
UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-741012"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::GenerateWidgetForColumn

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::GenerateWidgetForColumn(const FName & ColumnID)
```

[Разбор связанной реализации](symbols-0742.md#sym-741007)

Комментарий исходника

```
Generates a widget for this column ID
```

<a id="sym-741013"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::IsChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.h, строка 35 · prototype

```
ECheckBoxState UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::IsChecked() const
```

[Разбор связанной реализации](symbols-0742.md#sym-741008)

Комментарий исходника

```
Returns true if the checkbox in this row is checked
```

<a id="sym-741014"></a>

## UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::OnCheckStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RemoveUnusedMembers/SRigVMEditorRemoveUnusedMembersRow.h, строка 38 · prototype

```
void UE::RigVMEditor::SRigVMEditorRemoveUnusedMembersRow::OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0742.md#sym-741009)

Комментарий исходника

```
Called when the check state of the checkbox in this row changed
```

<a id="sym-741015"></a>

## FRigVMTreeContext::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 9 · function

```
uint32 FRigVMTreeContext::GetVisibleChildrenHash() const
```

AST · строки 9–17

```
11 Объявляет — uint32 Hash = HashOffset;
12 Перебор — for(const TSharedRef<FRigVMTreeFilter>& Filter : Filters)
14   Записывает в Hash значение HashCombine(Hash, Filter->GetVisibleChildrenHash())
16 Возвращает Hash
```

<a id="sym-741016"></a>

## FRigVMTreeContext::FiltersNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 19 · function

```
bool FRigVMTreeContext::FiltersNode(TSharedRef<FRigVMTreeNode> InNode) const
```

AST · строки 19–37

```
21 Объявляет — const TSharedRef<FRigVMTreeContext> SharedRef = ToSharedRef();
22 Если (!InNode->GetVisibleChildren(SharedRef).IsEmpty())
24   Возвращает false
26 Перебор — for(const TSharedRef<FRigVMTreeFilter>& Filter : Filters)
28   Если (Filter->IsEnabled())
30     Если (Filter->Filters(InNode, SharedRef))
32       Возвращает true
36 Возвращает false
```

<a id="sym-741017"></a>

## FRigVMTreeContext::FindAssetFromAnyPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 39 · function

```
FAssetData FRigVMTreeContext::FindAssetFromAnyPath(const FString & InPartialOrFullPath,bool bConvertToRootPath)
```

Возвращает результат UE::RigVM::Editor::Tools::FindAssetFromAnyPath с аргументами InPartialOrFullPath, bConvertToRootPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UE::RigVM::Editor::Tools::FindAssetFromAnyPath(InPartialOrFullPath, bConvertToRootPath)
```

<a id="sym-741018"></a>

## FRigVMTreeContext::LogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 44 · function

```
void FRigVMTreeContext::LogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

Передаёт управление OnLogTokenizedMessage.Broadcast с аргументами InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает OnLogTokenizedMessage.Broadcast(InMessage)
```

<a id="sym-741019"></a>

## FRigVMTreeContext::LogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 49 · function

```
void FRigVMTreeContext::LogMessage(const FText & InText) const
```

AST · строки 49–52

```
51 Возвращает LogMessage(FTokenizedMessage::Create(EMessageSeverity::Info, InText))
```

<a id="sym-741020"></a>

## FRigVMTreeContext::LogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 54 · function

```
void FRigVMTreeContext::LogMessage(const FString & InString) const
```

AST · строки 54–57

```
56 Возвращает LogMessage(FText::FromString(InString))
```

<a id="sym-741021"></a>

## FRigVMTreeContext::LogWarning

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 59 · function

```
void FRigVMTreeContext::LogWarning(const FText & InText) const
```

AST · строки 59–62

```
61 Возвращает LogMessage(FTokenizedMessage::Create(EMessageSeverity::Warning, InText))
```

<a id="sym-741022"></a>

## FRigVMTreeContext::LogWarning

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 64 · function

```
void FRigVMTreeContext::LogWarning(const FString & InString) const
```

AST · строки 64–67

```
66 Возвращает LogWarning(FText::FromString(InString))
```

<a id="sym-741023"></a>

## FRigVMTreeContext::LogError

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 69 · function

```
void FRigVMTreeContext::LogError(const FText & InText) const
```

AST · строки 69–72

```
71 Возвращает LogMessage(FTokenizedMessage::Create(EMessageSeverity::Error, InText))
```

<a id="sym-741024"></a>

## FRigVMTreeContext::LogError

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 74 · function

```
void FRigVMTreeContext::LogError(const FString & InString) const
```

AST · строки 74–77

```
76 Возвращает LogError(FText::FromString(InString))
```

<a id="sym-741025"></a>

## FRigVMTreePhase::FRigVMTreePhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 79 · function

```
FRigVMTreePhase::FRigVMTreePhase(int32 InID,const FString & InName,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 79–87

```
80 Инициализирует — : ID(InID) , Name(InName) , bIsActive(false) , bAllowsMultiSelection(false) , Context(InContext) , RootNode(FRigVMTreeRootNode::Create())
86 Пустое тело функции.
```

<a id="sym-741026"></a>

## FRigVMTreePhase::IncrementContextHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 89 · function

```
void FRigVMTreePhase::IncrementContextHash()
```

AST · строки 89–92

```
91 Операция — Context->HashOffset++
```

<a id="sym-741027"></a>

## FRigVMTreePhase::GetAllNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 94 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreePhase::GetAllNodes() const
```

Возвращает результат RootNode->GetChildren с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает RootNode->GetChildren(Context)
```

<a id="sym-741028"></a>

## FRigVMTreePhase::GetVisibleNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 99 · function

```
const TArray<TSharedRef<FRigVMTreeNode>> & FRigVMTreePhase::GetVisibleNodes() const
```

Возвращает результат RootNode->GetVisibleChildren с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает RootNode->GetVisibleChildren(Context)
```

<a id="sym-741029"></a>

## FRigVMTreePhase::AddNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 104 · function

```
void FRigVMTreePhase::AddNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

Передаёт управление RootNode->AddChild с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает RootNode->AddChild(InNode)
```

<a id="sym-741030"></a>

## FRigVMTreePhase::RemoveNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 109 · function

```
void FRigVMTreePhase::RemoveNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

Передаёт управление RootNode->RemoveChild с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает RootNode->RemoveChild(InNode)
```

<a id="sym-741031"></a>

## FRigVMTreePhase::SetNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 114 · function

```
void FRigVMTreePhase::SetNodes(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes)
```

Передаёт управление RootNode->SetChildren с аргументами InNodes. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает RootNode->SetChildren(InNodes)
```

<a id="sym-741032"></a>

## FRigVMTreePhase::FindVisibleNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitContext.cpp, строка 119 · function

```
TSharedPtr<FRigVMTreeNode> FRigVMTreePhase::FindVisibleNode(const FString & InPath) const
```

AST · строки 119–122

```
121 Возвращает FRigVMTreeNode::FindVisibleNodeInSet(GetVisibleNodes(), InPath, Context)
```

<a id="sym-741033"></a>

## FRigVMTreeFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 8 · function

```
bool FRigVMTreeFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8–11

```
10 Возвращает false
```

<a id="sym-741034"></a>

## FRigVMTreeFilter::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 13 · function

```
uint32 FRigVMTreeFilter::GetVisibleChildrenHash() const
```

AST · строки 13–16

```
15 Возвращает HashCombine(GetTypeHash(Type.ToString()), GetTypeHash(bEnabled))
```

<a id="sym-741035"></a>

## FRigVMTreePathFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 18 · function

```
bool FRigVMTreePathFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 18–25

```
20 Если (FilterText.IsEmpty())
22   Возвращает false
24 Возвращает !InNode->GetPath().Contains(FilterText, ESearchCase::IgnoreCase)
```

<a id="sym-741036"></a>

## FRigVMTreePathFilter::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 27 · function

```
uint32 FRigVMTreePathFilter::GetVisibleChildrenHash() const
```

AST · строки 27–30

```
29 Возвращает HashCombine(FRigVMTreeFilter::GetVisibleChildrenHash(), GetTypeHash(FilterText))
```

<a id="sym-741037"></a>

## FRigVMTreeEngineContentFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 32 · function

```
FText FRigVMTreeEngineContentFilter::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "ShowEngineContent", "Show Engine Content". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("ShowEngineContent", "Show Engine Content")
```

<a id="sym-741038"></a>

## FRigVMTreeEngineContentFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 37 · function

```
bool FRigVMTreeEngineContentFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 37–41

```
39 Объявляет — static const FString Prefix = TEXT("/Game/");
40 Возвращает !InNode->GetPath().StartsWith(Prefix, ESearchCase::IgnoreCase)
```

<a id="sym-741039"></a>

## FRigVMTreeDeveloperContentFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 43 · function

```
FText FRigVMTreeDeveloperContentFilter::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "ShowDeveloperContent", "Show Developer Content". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("ShowDeveloperContent", "Show Developer Content")
```

<a id="sym-741040"></a>

## FRigVMTreeDeveloperContentFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitFilter.cpp, строка 48 · function

```
bool FRigVMTreeDeveloperContentFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 48–52

```
50 Объявляет — static const FString Prefix = TEXT("/Game/Developers");
51 Возвращает InNode->GetPath().StartsWith(Prefix, ESearchCase::IgnoreCase)
```

<a id="sym-741041"></a>

## FRigVMTreeNode::GetAssetData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 9 · function

```
FAssetData FRigVMTreeNode::GetAssetData() const
```

AST · строки 9–12

```
11 Возвращает FRigVMTreeContext::FindAssetFromAnyPath(GetPath(), false)
```

<a id="sym-741042"></a>

## FRigVMTreeNode::GetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 14 · function

```
IRigVMEditorAssetInterface * FRigVMTreeNode::GetAsset() const
```

AST · строки 14–23

```
16 Объявляет — const FAssetData AssetData = FRigVMTreeContext::FindAssetFromAnyPath(GetPath(), true);
17 Если (AssetData.IsAssetLoaded())
19   Объявляет — UObject* Asset = AssetData.GetAsset();
20   Возвращает Cast<IRigVMEditorAssetInterface>(Asset)
22 Возвращает nullptr
```

<a id="sym-741043"></a>

## FRigVMTreeNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 25 · function

```
FText FRigVMTreeNode::GetLabel() const
```

AST · строки 25–36

```
27 Объявляет — FString Label = GetPath();
28 Если (Parent)
30   Если (Label.StartsWith(Parent->GetPath(), ESearchCase::IgnoreCase))
32     Записывает в Label значение Label.Mid(Parent->GetPath().Len() + 1)
35 Возвращает FText::FromString(Label)
```

<a id="sym-741044"></a>

## FRigVMTreeNode::GetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 38 · function

```
ECheckBoxState FRigVMTreeNode::GetCheckState() const
```

AST · строки 38–53

```
40 Если (CheckState.IsSet())
42   Возвращает CheckState.GetValue()
45 Если (Parent)
47   Если (Parent->GetCheckState() != ECheckBoxState::Unchecked)
49     Возвращает ECheckBoxState::Undetermined
52 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-741045"></a>

## FRigVMTreeNode::SetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 55 · function

```
void FRigVMTreeNode::SetCheckState(ECheckBoxState InNewState)
```

Выполняет присваивание CheckState из InNewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в CheckState значение InNewState
```

<a id="sym-741046"></a>

## FRigVMTreeNode::ResetCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 60 · function

```
void FRigVMTreeNode::ResetCheckState()
```

Передаёт управление CheckState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает CheckState.Reset()
```

<a id="sym-741047"></a>

## FRigVMTreeNode::GetDepth

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 65 · function

```
int32 FRigVMTreeNode::GetDepth() const
```

AST · строки 65–72

```
67 Если (Parent && !Parent->IsA<FRigVMTreeRootNode>())
69   Возвращает Parent->GetDepth() + 1
71 Возвращает 0
```

<a id="sym-741048"></a>

## FRigVMTreeNode::GetRoot

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 74 · function

```
TSharedRef<FRigVMTreeNode> FRigVMTreeNode::GetRoot() const
```

AST · строки 74–81

```
76 Если (Parent && !Parent->IsA<FRigVMTreeRootNode>())
78   Возвращает Parent->GetRoot()
80 Возвращает ToSharedRef()
```

<a id="sym-741049"></a>

## FRigVMTreeNode::FindVisibleChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 83 · function

```
TSharedPtr<FRigVMTreeNode> FRigVMTreeNode::FindVisibleChild(const FString & InFullPath,const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 83–86

```
85 Возвращает FindVisibleNodeInSet(GetVisibleChildren(InContext), InFullPath, InContext)
```

<a id="sym-741050"></a>

## FRigVMTreeNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 88 · function

```
void FRigVMTreeNode::DirtyChildren()
```

AST · строки 88–92

```
90 Вызывает Children.Reset()
91 Вызывает DirtyVisibleChildren()
```

<a id="sym-741051"></a>

## FRigVMTreeNode::DirtyVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 94 · function

```
void FRigVMTreeNode::DirtyVisibleChildren()
```

AST · строки 94–100

```
96 Вызывает VisibleChildren.Reset()
97 Записывает в VisibleChildrenHash значение UINT32_MAX
98 Вызывает DirtyVisibleParent()
99 Вызывает RequestRefresh()
```

<a id="sym-741052"></a>

## FRigVMTreeNode::DirtyVisibleParent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 102 · function

```
void FRigVMTreeNode::DirtyVisibleParent() const
```

AST · строки 102–110

```
104 Если (bIsDirtyingParent || (Parent==nullptr))
106   Завершает вызов без значения
108 Объявляет — const TGuardValue<bool> ReEntryGuard(bIsDirtyingParent, true);
109 Вызывает GetParent()->DirtyVisibleChildren()
```

<a id="sym-741053"></a>

## FRigVMTreeNode::RequestRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 112 · function

```
void FRigVMTreeNode::RequestRefresh(bool bForce)
```

AST · строки 112–115

```
114 Операция — (void)RefreshDelegate.ExecuteIfBound(bForce)
```

<a id="sym-741054"></a>

## FRigVMTreeNode::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 117 · function

```
const FSlateBrush * FRigVMTreeNode::GetBackgroundImage(bool bIsHovered,bool bIsSelected) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–120

```
119 Возвращает nullptr
```

<a id="sym-741055"></a>

## FRigVMTreeNode::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 122 · function

```
FSlateColor FRigVMTreeNode::GetBackgroundColor(bool bIsHovered,bool bIsSelected) const
```

Возвращает результат FSlateColor с аргументами EStyleColor::Background. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FSlateColor(EStyleColor::Background)
```

<a id="sym-741056"></a>

## FRigVMTreeNode::IsLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 127 · function

```
bool FRigVMTreeNode::IsLoaded() const
```

AST · строки 127–137

```
129 Если (Parent)
131   Если (!Parent->IsLoaded())
133     Возвращает false
136 Возвращает true
```

<a id="sym-741057"></a>

## FRigVMTreeNode::AddChildImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 139 · function

```
void FRigVMTreeNode::AddChildImpl(const TSharedRef<FRigVMTreeNode> & InChild) const
```

AST · строки 139–147

```
141 Если (!Children.IsSet())
143   Записывает в Children значение TArray<TSharedRef<FRigVMTreeNode>>()
145 Вызывает Children.GetValue().Add(InChild)
146 Записывает в InChild->Parent значение this
```

<a id="sym-741058"></a>

## FRigVMTreeNode::UpdateChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 149 · function

```
void FRigVMTreeNode::UpdateChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 149–196

```
151 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> NewChildren = GetChildrenImpl(InContext);
152 Если (NewChildren.IsEmpty())
154   Вызывает Children.Reset()
155   Завершает вызов без значения
158 Объявляет — bool bRequiresSort = false;
159 Объявляет — bool bIsIdentical = false;
160 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> OldChildren = Children.Get(TArray<TSharedRef<FRigVMTreeNode>>());
163 Если (Children.IsSet())
165   Записывает в bIsIdentical значение OldChildren.Num() == NewChildren.Num()
166   Перебор — for(const TSharedRef<FRigVMTreeNode>& OldChild : OldChildren)
168     Если (!NewChildren.Contains(OldChild))
170       Вызывает Children.GetValue().Remove(OldChild)
171       Записывает в bIsIdentical значение false
177 Если (!bIsIdentical)
179   Перебор — for(TSharedRef<FRigVMTreeNode> NewChild : NewChildren)
181     Если (!OldChildren.Contains(NewChild))
183       Вызывает AddChildImpl(NewChild)
184       Записывает в bRequiresSort значение true
189 Если (bRequiresSort && Children.IsSet())
191   Вызывает Algo::Sort(Children.GetValue(), [](const TSharedPtr<FRigVMTreeNode>& A, const TSharedPtr<FRigVMTreeNode>& B) { return FCString::Strcmp(*A->GetPath(),*B->GetPath()) < 0; })
```

<a id="sym-741059"></a>

## FRigVMTreeNode::UpdateChildren::__anonfe98fdfa0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 192 · function

```
FRigVMTreeNode::UpdateChildren::__anonfe98fdfa0102(const TSharedPtr<FRigVMTreeNode>& A, const TSharedPtr<FRigVMTreeNode>& B)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает FCString::Strcmp(*A->GetPath(),*B->GetPath()) < 0
```

<a id="sym-741060"></a>

## FRigVMTreeNode::UpdateVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 198 · function

```
void FRigVMTreeNode::UpdateVisibleChildren(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 198–223

```
200 Объявляет — const uint32 ExpectedHash = InContext->GetVisibleChildrenHash();
201 Если (VisibleChildrenHash == ExpectedHash)
203   Завершает вызов без значения
205 Записывает в VisibleChildrenHash значение ExpectedHash
207 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> NewChildren = GetChildren(InContext);
208 Если (NewChildren.IsEmpty())
210   Вызывает VisibleChildren.Reset()
211   Завершает вызов без значения
214 Записывает в VisibleChildren значение NewChildren.FilterByPredicate([InContext](const TSharedRef<FRigVMTreeNode>& Node) { return !InContext->FiltersNode(Node); })
219 Вызывает Algo::Sort(VisibleChildren, [](const TSharedPtr<FRigVMTreeNode>& A, const TSharedPtr<FRigVMTreeNode>& B) { return FCString::Strcmp(*A->GetPath(),*B->GetPath()) < 0; })
```

<a id="sym-741061"></a>

## FRigVMTreeNode::UpdateVisibleChildren::__anonfe98fdfa0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 215 · function

```
FRigVMTreeNode::UpdateVisibleChildren::__anonfe98fdfa0202(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [InContext]
216 Возвращает !InContext->FiltersNode(Node)
```

<a id="sym-741062"></a>

## FRigVMTreeNode::UpdateVisibleChildren::__anonfe98fdfa0302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 220 · function

```
FRigVMTreeNode::UpdateVisibleChildren::__anonfe98fdfa0302(const TSharedPtr<FRigVMTreeNode>& A, const TSharedPtr<FRigVMTreeNode>& B)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает FCString::Strcmp(*A->GetPath(),*B->GetPath()) < 0
```

<a id="sym-741063"></a>

## FRigVMTreeNode::ContainsAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 225 · function

```
bool FRigVMTreeNode::ContainsAnyVisibleCheckedNode() const
```

AST · строки 225–240

```
228 Перебор — for(const TSharedRef<FRigVMTreeNode>& VisibleChild : VisibleChildren)
230   Если (VisibleChild->GetCheckState() != ECheckBoxState::Unchecked)
232     Возвращает true
234   Если (VisibleChild->ContainsAnyVisibleCheckedNode())
236     Возвращает true
239 Возвращает false
```

<a id="sym-741064"></a>

## FRigVMTreeNode::FindVisibleNodeInSet

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 242 · function

```
TSharedPtr<FRigVMTreeNode> FRigVMTreeNode::FindVisibleNodeInSet(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes,const FString & InPath,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 242–276

```
244 Если (!InPath.IsEmpty())
246   Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : InNodes)
248     Если (Node->GetPath() == InPath)
250       Возвращает Node->ToSharedPtr()
255   Объявляет — int32 MatchingPathLength = 0;
256   Объявляет — TSharedPtr<FRigVMTreeNode> MatchingNode;
258   Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : InNodes)
260     Если (InPath.StartsWith(Node->GetPath()))
262       Если (Node->GetPath().Len() > MatchingPathLength)
264         Записывает в MatchingPathLength значение Node->GetPath().Len()
265         Записывает в MatchingNode значение Node->ToSharedPtr()
270   Если (MatchingNode)
272     Возвращает MatchingNode->FindVisibleChild(InPath, InContext)
275 Возвращает nullptr
```

<a id="sym-741065"></a>

## FRigVMTreeRootNode::FRigVMTreeRootNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 278 · function

```
FRigVMTreeRootNode::FRigVMTreeRootNode()
```

AST · строки 278–281

```
279 Инициализирует — : FRigVMTreeNode(TEXT("Root"))
280 Пустое тело функции.
```

<a id="sym-741066"></a>

## FRigVMTreeRootNode::AddChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 283 · function

```
void FRigVMTreeRootNode::AddChild(const TSharedRef<FRigVMTreeNode> & InNode)
```

AST · строки 283–288

```
285 Вызывает check(!InNode->GetParent().IsValid() || InNode->GetParent().Get() == this)
286 Вызывает AddChildImpl(InNode)
287 Вызывает DirtyVisibleChildren()
```

<a id="sym-741067"></a>

## FRigVMTreeRootNode::RemoveChild

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 290 · function

```
void FRigVMTreeRootNode::RemoveChild(const TSharedRef<FRigVMTreeNode> & InNode)
```

AST · строки 290–299

```
292 Если (Children.IsSet())
294   Если (Children.GetValue().Remove(InNode) > 0)
296     Вызывает DirtyVisibleChildren()
```

<a id="sym-741068"></a>

## FRigVMTreeRootNode::SetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 301 · function

```
void FRigVMTreeRootNode::SetChildren(const TArray<TSharedRef<FRigVMTreeNode>> & InNodes)
```

AST · строки 301–313

```
303 Если (InNodes.IsEmpty())
305   Завершает вызов без значения
307 Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : InNodes)
309   Вызывает check(!Node->GetParent().IsValid() || Node->GetParent().Get() == this)
310   Вызывает AddChildImpl(Node)
312 Вызывает DirtyVisibleChildren()
```

<a id="sym-741069"></a>

## FRigVMTreeCategoryNode::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 315 · function

```
const FSlateBrush * FRigVMTreeCategoryNode::GetBackgroundImage(bool bIsHovered,bool bIsSelected) const
```

AST · строки 315–318

```
317 Возвращает FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-741070"></a>

## FRigVMTreeCategoryNode::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 320 · function

```
FSlateColor FRigVMTreeCategoryNode::GetBackgroundColor(bool bIsHovered,bool bIsSelected) const
```

AST · строки 320–331

```
322 Если (bIsSelected)
324   Возвращает FSlateColor(EStyleColor::Select)
326 Если (bIsHovered)
328   Возвращает FSlateColor(EStyleColor::Hover)
330 Возвращает FAppStyle::Get().GetSlateColor("Colors.Header")
```

<a id="sym-741071"></a>

## FRigVMTreePackageNode::FRigVMTreePackageNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 333 · function

```
FRigVMTreePackageNode::FRigVMTreePackageNode(const FAssetData & InAssetData)
```

AST · строки 333–339

```
334 Инициализирует — : FRigVMTreeCategoryNode(InAssetData.GetObjectPathString()) , bRetrievedTags(false)
337 Записывает в SoftObjectPath значение InAssetData.GetSoftObjectPath()
338 Записывает в bIsLoaded значение InAssetData.IsAssetLoaded()
```

<a id="sym-741072"></a>

## FRigVMTreePackageNode::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 341 · function

```
void FRigVMTreePackageNode::Initialize()
```

Передаёт управление FCoreUObjectDelegates::OnAssetLoaded.AddSP с аргументами this, &FRigVMTreePackageNode::HandleAssetLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddSP(this, &FRigVMTreePackageNode::HandleAssetLoaded)
```

<a id="sym-741073"></a>

## FRigVMTreePackageNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 346 · function

```
FText FRigVMTreePackageNode::GetLabel() const
```

AST · строки 346–359

```
348 Объявляет — FText Label = FRigVMTreeCategoryNode::GetLabel();
349 Объявляет — const FString LabelString = Label.ToString();
350 Объявляет — FString Right;
351 Если (LabelString.Split(TEXT("."), nullptr, &Right, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
353   Если (LabelString.EndsWith(FString::Printf(TEXT("/%s.%s"), *Right, *Right), ESearchCase::CaseSensitive))
355     Записывает в Label значение FText::FromString(LabelString.LeftChop(Right.Len() + 1))
358 Возвращает Label
```

<a id="sym-741074"></a>

## FRigVMTreePackageNode::IsLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 361 · function

```
bool FRigVMTreePackageNode::IsLoaded() const
```

AST · строки 361–376

```
363 Если (!FRigVMTreeCategoryNode::IsLoaded())
365   Возвращает false
368 Если (!bIsLoaded.IsSet())
370   Объявляет — const TSoftObjectPtr<UObject> SoftObject(SoftObjectPath);
371   Возвращает SoftObject.Get() != nullptr
375 Возвращает bIsLoaded.GetValue()
```

<a id="sym-741075"></a>

## FRigVMTreePackageNode::GetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 378 · function

```
const TArray<FRigVMTag> & FRigVMTreePackageNode::GetTags() const
```

Границы Ctags · строки 378–401

```
380 Если (!bRetrievedTags)
382   Если (IsLoaded())
384     Если (const IRigVMEditorAssetInterface* Blueprint = GetAsset())
386       Записывает в Tags значение Blueprint->GetAssetVariant().Tags
388     Иначе
390       Объявляет — const FAssetData AssetData = GetAssetData();
391       Если (AssetData.FindTag(TEXT("AssetVariant")))
398   Записывает в bRetrievedTags значение true
400 Возвращает FRigVMTreeCategoryNode::GetTags()
```

<a id="sym-741076"></a>

## FRigVMTreePackageNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 403 · function

```
const FSlateBrush * FRigVMTreePackageNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 403–419

```
405 Если (!IconBrush.IsSet())
407   Объявляет — const FAssetData AssetData = GetAssetData();
408   Если (AssetData.IsValid())
410     Если (UClass* Class = AssetData.GetClass())
412       Записывает в Icon значение FSlateIconFinder::FindIconForClass(Class)
413       Записывает в IconBrush значение Icon.GetIcon()
418 Возвращает IconBrush.Get(nullptr)
```

<a id="sym-741077"></a>

## FRigVMTreePackageNode::HandleAssetLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitNode.cpp, строка 421 · function

```
void FRigVMTreePackageNode::HandleAssetLoaded(UObject * InAsset)
```

AST · строки 421–431

```
423 Если (InAsset)
425   Если (InAsset->GetPathName() == SoftObjectPath.ToString())
427     Вызывает DirtyChildren()
428     Записывает в bIsLoaded значение true
```

<a id="sym-741078"></a>

## FRigVMTreeLoadPackageForNodeTask::FRigVMTreeLoadPackageForNodeTask

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitTask.cpp, строка 11 · function

```
FRigVMTreeLoadPackageForNodeTask::FRigVMTreeLoadPackageForNodeTask(const TSharedRef<FRigVMTreeNode> & InNode)
```

AST · строки 11–15

```
13 Объявляет — static const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
14 Записывает в AssetData значение AssetRegistry.GetAssetByObjectPath(InNode->GetPath())
```

<a id="sym-741079"></a>

## FRigVMTreeLoadPackageForNodeTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitTask.cpp, строка 17 · function

```
bool FRigVMTreeLoadPackageForNodeTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

AST · строки 17–39

```
19 Если (AssetData.IsValid())
21   Если (!AssetData.IsAssetLoaded())
23     Объявляет — const TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
24     Вызывает Message->AddText(LOCTEXT("Loading", "Loading"))
25     Вызывает Message->AddToken(FAssetNameToken::Create(AssetData.PackageName.ToString()))
26     Вызывает InPhase->GetContext()->LogMessage(Message)
29     Если (AssetData.GetAsset() == nullptr)
31       Вызывает InPhase->GetContext()->LogError(FString::Printf(TEXT("Asset '%s' cannot be loaded."), *AssetData.GetObjectPathString()))
32       Возвращает false
35   Возвращает true
37 Вызывает InPhase->GetContext()->LogError(TEXT("Provided AssetData is not valid."))
38 Возвращает false
```

<a id="sym-741080"></a>

## FRigVMCompileBlueprintTask::FRigVMCompileBlueprintTask

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitTask.cpp, строка 41 · function

```
FRigVMCompileBlueprintTask::FRigVMCompileBlueprintTask(const TSharedRef<FRigVMTreeNode> & InNode)
```

AST · строки 41–44

```
43 Записывает в ObjectPath значение InNode->GetPath()
```

<a id="sym-741081"></a>

## FRigVMCompileBlueprintTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/RigVMTreeToolkitTask.cpp, строка 46 · function

```
bool FRigVMCompileBlueprintTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

AST · строки 46–72

```
48 Если (const UObject* Object = ObjectPath.TryLoad())
50   Если (UBlueprint* Blueprint = Object->GetTypedOuter<UBlueprint>())
52     Объявляет — const TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
53     Вызывает Message->AddText(LOCTEXT("Compiling", "Compiling"))
54     Вызывает Message->AddToken(FAssetNameToken::Create(Blueprint->GetOutermost()->GetPathName()))
55     Вызывает InPhase->GetContext()->LogMessage(Message)
57     Объявляет — FCompilerResultsLog CompilerResults;
58     Вызывает CompilerResults.SetSourcePath(Blueprint->GetPathName())
59     Записывает в CompilerResults.bSilentMode значение true
60     Вызывает CompilerResults.BeginEvent(TEXT("Compile"))
61     Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint, EBlueprintCompileOptions::SkipGarbageCollection | EBlueprintCompileOptions::SkipSave, &CompilerResults)
62     Вызывает CompilerResults.EndEvent()
64     Перебор — for(const TSharedRef<FTokenizedMessage>& CompilerMessage : CompilerResults.Messages)
66       Вызывает InPhase->GetContext()->LogMessage(CompilerMessage)
68     Возвращает true
71 Возвращает false
```

<a id="sym-741082"></a>

## SRigVMBulkEditWidget::~SRigVMBulkEditWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 26 · function

```
SRigVMBulkEditWidget::~SRigVMBulkEditWidget()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-741083"></a>

## SRigVMBulkEditWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 30 · function

```
void SRigVMBulkEditWidget::Construct(const FArguments & InArgs)
```

AST · строки 30–210

```
32 Записывает в Phases значение InArgs._Phases
33 Записывает в bEnableUndo значение InArgs._EnableUndo
34 Записывает в bCloseOnSuccess значение InArgs._CloseOnSuccess
36 Записывает в OnPhaseActivated значение InArgs._OnPhaseActivated
38 Записывает в BulkEditTitle значение InArgs._BulkEditTitle
39 Записывает в BulkEditConfirmMessage значение InArgs._BulkEditConfirmMessage
40 Записывает в BulkEditConfirmIniField значение InArgs._BulkEditConfirmIniField
42 Если (BulkEditTitle.Get().IsEmpty())
44   Записывает в BulkEditTitle значение LOCTEXT("BulkEdit", "Bulk Edit")
46 Если (BulkEditConfirmMessage.Get().IsEmpty())
48   Записывает в BulkEditConfirmMessage значение LOCTEXT("ConfirmBulkEditWithoutUndo", "This Bulk Edit will run with support for Undo. Are you sure?")
51 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
52 Объявляет — TSharedRef<SHorizontalBox> MainHorizontalBox = SNew(SHorizontalBox);
53 Если (InArgs._LeftWidget)
55   Операция — MainHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ InArgs._LeftWidget.ToSharedRef() ]
64 Операция — MainHorizontalBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Fill) [ SAssignNew(TreeView, SRigVMChangesTreeView) .Visibility_Lambda([this]() { return !bShowLog ? EVisibility::Visible : EVisibility::Collapsed; }) .Phase(this, &SRigVMBulkEditWidget::GetActivePhasePtr) .OnNodeSelected(InArgs._OnNodeSelected) .OnNodeDoubleClicked(InArgs._OnNodeDoubleClicked) ]
78 Операция — MainHorizontalBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Fill) [ SAssignNew(BulkEditLogWidget, SRigVMLogWidget) .LogName(TEXT("RigVMBulkEditLog")) .LogLabel(LOCTEXT("RigVMBulkEditLog", "Bulk Edit Log")) .Visibility_Lambda([this]() { return bShowLog ? EVisibility::Visible : EVisibility::Collapsed; }) ]
91 Вызывает BulkEditLogWidget->GetListing()->ClearMessages()
93 Если (InArgs._RightWidget)
95   Операция — MainHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ InArgs._RightWidget.ToSharedRef() ]
104 Если (InArgs._HeaderWidget)
106   Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ InArgs._HeaderWidget.ToSharedRef() ]
115 Операция — MainVerticalBox->AddSlot() .VAlign(VAlign_Fill) .FillHeight(1.0f) // This is required to make the scrollbar work, as content overflows Slate containers by default [ MainHorizontalBox ]
122 Если (InArgs._FooterWidget)
124   Операция — MainVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ InArgs._FooterWidget.ToSharedRef() ]
133 Операция — MainVerticalBox->AddSlot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SProgressBar) .Visibility(this, &SRigVMBulkEditWidget::GetTasksProgressVisibility) .Percent(this, &SRigVMBulkEditWidget::GetTasksProgressPercentage) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4, 0, 0) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .Visibility(this, &SRigVMBulkEditWidget::GetBackButtonVisibility) .IsEnabled(this, &SRigVMBulkEditWidget::IsBackButtonEnabled) .Text(LOCTEXT("Back", "Back")) .OnClicked(this, &SRigVMBulkEditWidget::OnBackButtonClicked) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .Visibility(this, &SRigVMBulkEditWidget::GetCancelButtonVisibility) .IsEnabled(this, &SRigVMBulkEditWidget::IsCancelButtonEnabled) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SRigVMBulkEditWidget::OnCancelButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .Visibility(this, &SRigVMBulkEditWidget::GetPrimaryButtonVisibility) .IsEnabled(this, &SRigVMBulkEditWidget::IsPrimaryButtonEnabled) .Text(this, &SRigVMBulkEditWidget::GetPrimaryButtonText) .OnClicked(this, &SRigVMBulkEditWidget::OnPrimaryButtonClicked) ] ] ] ]
202 Операция — ChildSlot [ MainVerticalBox ]
207 Вызывает BulkEditLogWidget->BindLog(LogRigVMDeveloper.GetCategoryName())
208 Вызывает BulkEditLogWidget->BindLog(LogRigVMEditor.GetCategoryName())
209 Вызывает ActivatePhase(InArgs._PhaseToActivate)
```

<a id="sym-741084"></a>

## SRigVMBulkEditWidget::Construct::__anon949236a90102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 70 · function

```
SRigVMBulkEditWidget::Construct::__anon949236a90102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Возвращает !bShowLog ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741085"></a>

## SRigVMBulkEditWidget::Construct::__anon949236a90202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 86 · function

```
SRigVMBulkEditWidget::Construct::__anon949236a90202()
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Возвращает bShowLog ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741086"></a>

## SRigVMBulkEditWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 212 · function

```
void SRigVMBulkEditWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 212–348

```
214 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
217 Если (bShowLog)
219   Вызывает TreeView->RefreshFilteredNodesIfRequired()
222 Объявляет — FScopeLock _(&TasksCriticalSection);
223 Если (!RemainingTasks.IsEmpty())
225   Если (bEnableUndo && !Transaction.IsValid())
227     Записывает в Transaction значение MakeShareable(new FScopedTransaction(LOCTEXT("BulkEdit", "Bulk Edit")))
230   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { TSharedPtr<FRigVMTreeTask> Task; { FScopeLock _(&TasksCriticalSection); if(RemainingTasks.IsEmpty()) { return; } Task = RemainingTasks[0].ToSharedPtr(); } if(Task.IsValid()) { Task->SetEnableUndo(bEnableUndo); FScopedScriptExceptionHandler ScopedScriptExceptionHandler( [this](ELogVerbosity::Type InVerbosity, const TCHAR* InMessage, const TCHAR* InStackMessage) { OnScriptException(InVerbosity, InMessage, InStackMessage); }); const TSharedRef<FRigVMTreePhase>& Phase = GetActivePhase(); TSharedPtr<TGuardValue<FRigVMReportDelegate>> ReportDelegateGuard; if(FRigVMEditorAssetInterfacePtr Blueprint = Task->GetRigVMAsset(Phase)) { ReportDelegateGuard = MakeShareable(new TGuardValue<FRigVMReportDelegate>( Blueprint->GetVMCompileSettings().ASTSettings.ReportDelegate, FRigVMReportDelegate::CreateLambda( [this](EMessageSeverity::Type InSeverity, UObject* InSubject, const FString& InMessage) { TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity); if(InSubject) { FString Left, Right; if(InMessage.Split(TEXT("@@"), &Left, &Right)) { Left.TrimStartAndEndInline(); Right.TrimStartAndEndInline(); Message->AddText(FText::FromString(Left)); const TSharedRef<FUObjectToken> SubjectToken = FUObjectToken::Create(InSubject); TWeakObjectPtr<UObject> WeakSubject(InSubject); SubjectToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([WeakSubject](const TSharedRef<IMessageToken>&) { if(WeakSubject.IsValid()) { if (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakSubject.Get())) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor()); if(IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true)) { if (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor)) { RigVMEditor->HandleJumpToHyperlink(WeakSubject.Get()); } } } } })); Message->AddToken(SubjectToken); Message->AddText(FText::FromString(Right)); } } else { Message->AddText(FText::FromString(InMessage)); } BulkEditLogWidget->GetListing()->AddMessage(Message); }) )); } if(Task->Execute(Phase)) { FScopeLock _(&TasksCriticalSection); RemainingTasks.Remove(Task.ToSharedRef()); CompletedTasks.Add(Task.ToSharedRef()); const TArray<FString> AffectedPaths = Task->GetAffectedNodes(); for(const FString& AffectedPath : AffectedPaths) { if(const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(AffectedPath)) { if(const TSharedPtr<FRigVMTreeNode> Parent = Node->GetParent()) { Parent->DirtyChildren(); } else { Node->DirtyChildren(); } } } if(Task->RequiresRefresh() || !AffectedPaths.IsEmpty()) { TreeView->RequestRefresh_AnyThread(true); } } else { CancelTasks(); } ReportDelegateGuard.Reset(); } })
341 Иначе
341   Если (!CompletedTasks.IsEmpty())
343     Вызывает CompletedTasks.Reset()
344     Вызывает Transaction.Reset()
345     Записывает в bTasksSucceeded значение true
346     Вызывает TreeView->RequestRefresh_AnyThread(true)
```

<a id="sym-741087"></a>

## SRigVMBulkEditWidget::Tick::__anon949236a90302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 231 · function

```
SRigVMBulkEditWidget::Tick::__anon949236a90302()
```

Лямбда AST · строки 231–339

```
230 Захват лямбды — [this]
232 Объявляет — TSharedPtr<FRigVMTreeTask> Task;
234 Объявляет — FScopeLock _(&TasksCriticalSection);
235 Если (RemainingTasks.IsEmpty())
237   Завершает вызов без значения
239 Записывает в Task значение RemainingTasks[0].ToSharedPtr()
242 Если (Task.IsValid())
244   Вызывает Task->SetEnableUndo(bEnableUndo)
246   Объявляет — FScopedScriptExceptionHandler ScopedScriptExceptionHandler( [this](ELogVerbosity::Type InVerbosity, const TCHAR* InMessage, const TCHAR* InStackMessage) { OnScriptException(InVerbosity, InMessage, InStackMessage); });
252   Объявляет — const TSharedRef<FRigVMTreePhase>& Phase = GetActivePhase();
254   Объявляет — TSharedPtr<TGuardValue<FRigVMReportDelegate>> ReportDelegateGuard;
255   Если (FRigVMEditorAssetInterfacePtr Blueprint = Task->GetRigVMAsset(Phase))
257     Записывает в ReportDelegateGuard значение MakeShareable(new TGuardValue<FRigVMReportDelegate>( Blueprint->GetVMCompileSettings().ASTSettings.ReportDelegate, FRigVMReportDelegate::CreateLambda( [this](EMessageSeverity::Type InSeverity, UObject* InSubject, const FString& InMessage) { TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity); if(InSubject) { FString Left, Right; if(InMessage.Split(TEXT("@@"), &Left, &Right)) { Left.TrimStartAndEndInline(); Right.TrimStartAndEndInline(); Message->AddText(FText::FromString(Left)); const TSharedRef<FUObjectToken> SubjectToken = FUObjectToken::Create(InSubject); TWeakObjectPtr<UObject> WeakSubject(InSubject); SubjectToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([WeakSubject](const TSharedRef<IMessageToken>&) { if(WeakSubject.IsValid()) { if (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakSubject.Get())) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor()); if(IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true)) { if (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor)) { RigVMEditor->HandleJumpToHyperlink(WeakSubject.Get()); } } } } })); Message->AddToken(SubjectToken); Message->AddText(FText::FromString(Right)); } } else { Message->AddText(FText::FromString(InMessage)); } BulkEditLogWidget->GetListing()->AddMessage(Message); }) ))
305   Если (Task->Execute(Phase))
307     Объявляет — FScopeLock _(&TasksCriticalSection);
308     Вызывает RemainingTasks.Remove(Task.ToSharedRef())
309     Вызывает CompletedTasks.Add(Task.ToSharedRef())
311     Объявляет — const TArray<FString> AffectedPaths = Task->GetAffectedNodes();
312     Перебор — for(const FString& AffectedPath : AffectedPaths)
314       Если (const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(AffectedPath))
316         Если (const TSharedPtr<FRigVMTreeNode> Parent = Node->GetParent())
318           Вызывает Parent->DirtyChildren()
320         Иначе
322           Вызывает Node->DirtyChildren()
327     Если (Task->RequiresRefresh() || !AffectedPaths.IsEmpty())
329       Вызывает TreeView->RequestRefresh_AnyThread(true)
332   Иначе
334     Вызывает CancelTasks()
337   Вызывает ReportDelegateGuard.Reset()
```

<a id="sym-741088"></a>

## SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 248 · function

```
SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90402(ELogVerbosity::Type InVerbosity, const TCHAR* InMessage, const TCHAR* InStackMessage)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this]
249 Вызывает OnScriptException(InVerbosity, InMessage, InStackMessage)
```

<a id="sym-741089"></a>

## SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 261 · function

```
SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90502(EMessageSeverity::Type InSeverity, UObject* InSubject, const FString& InMessage)
```

Лямбда AST · строки 261–301

```
260 Захват лямбды — [this]
262 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity);
263 Если (InSubject)
265   Объявляет — FString Left, Right;
266   Если (InMessage.Split(TEXT("@@"), &Left, &Right))
268     Вызывает Left.TrimStartAndEndInline()
269     Вызывает Right.TrimStartAndEndInline()
270     Вызывает Message->AddText(FText::FromString(Left))
272     Объявляет — const TSharedRef<FUObjectToken> SubjectToken = FUObjectToken::Create(InSubject);
273     Объявляет — TWeakObjectPtr<UObject> WeakSubject(InSubject);
274     Вызывает SubjectToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([WeakSubject](const TSharedRef<IMessageToken>&) { if(WeakSubject.IsValid()) { if (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakSubject.Get())) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor()); if(IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true)) { if (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor)) { RigVMEditor->HandleJumpToHyperlink(WeakSubject.Get()); } } } } }))
292     Вызывает Message->AddToken(SubjectToken)
293     Вызывает Message->AddText(FText::FromString(Right))
296 Иначе
298   Вызывает Message->AddText(FText::FromString(InMessage))
300 Вызывает BulkEditLogWidget->GetListing()->AddMessage(Message)
```

<a id="sym-741090"></a>

## SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90502::__anon949236a90602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 275 · function

```
SRigVMBulkEditWidget::Tick::__anon949236a90302::__anon949236a90502::__anon949236a90602(const TSharedRef<IMessageToken>&)
```

Лямбда AST · строки 275–291

```
274 Захват лямбды — [WeakSubject]
276 Если (WeakSubject.IsValid())
278   Если (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakSubject.Get()))
280     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor())
282     Если (IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true))
284       Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor))
286         Вызывает RigVMEditor->HandleJumpToHyperlink(WeakSubject.Get())
```

<a id="sym-741091"></a>

## SRigVMBulkEditWidget::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 350 · function

```
FText SRigVMBulkEditWidget::GetDialogTitle() const
```

AST · строки 350–357

```
352 Если (bShowLog)
354   Возвращает LOCTEXT("ProcessingTasks", "Performing Bulk Edit...")
356 Возвращает FText::FromString(GetActivePhase()->GetName())
```

<a id="sym-741092"></a>

## SRigVMBulkEditWidget::AreTasksInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 359 · function

```
bool SRigVMBulkEditWidget::AreTasksInProgress() const
```

AST · строки 359–363

```
361 Объявляет — FScopeLock _(&TasksCriticalSection);
362 Возвращает !RemainingTasks.IsEmpty()
```

<a id="sym-741093"></a>

## SRigVMBulkEditWidget::GetTasksProgressVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 365 · function

```
EVisibility SRigVMBulkEditWidget::GetTasksProgressVisibility() const
```

AST · строки 365–368

```
367 Возвращает AreTasksInProgress() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741094"></a>

## SRigVMBulkEditWidget::GetTasksProgressPercentage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 370 · function

```
TOptional<float> SRigVMBulkEditWidget::GetTasksProgressPercentage() const
```

AST · строки 370–384

```
372 Если (!AreTasksInProgress())
374   Возвращает TOptional<float>()
377 Объявляет — FScopeLock _(&TasksCriticalSection);
378 Объявляет — const int32 NumTotalTasks = CompletedTasks.Num() + RemainingTasks.Num();
379 Если (NumTotalTasks == 0)
381   Возвращает TOptional<float>()
383 Возвращает float(CompletedTasks.Num()) / float(NumTotalTasks)
```

<a id="sym-741095"></a>

## SRigVMBulkEditWidget::OnLogMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 386 · function

```
void SRigVMBulkEditWidget::OnLogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

AST · строки 386–389

```
388 Вызывает BulkEditLogWidget->GetListing()->AddMessage( InMessage )
```

<a id="sym-741096"></a>

## SRigVMBulkEditWidget::OnScriptException

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 391 · function

```
void SRigVMBulkEditWidget::OnScriptException(ELogVerbosity::Type InVerbosity,const TCHAR * InMessage,const TCHAR * InStackMessage)
```

AST · строки 391–415

```
393 Если (InMessage)
395   Выбор ветви — switch(InVerbosity)
397     Ветка ELogVerbosity::Fatal
398     Ветка ELogVerbosity::Error
400       Вызывает OnLogMessage(FTokenizedMessage::Create(EMessageSeverity::Error, FText::FromString(InMessage)))
401       Выходит из ближайшего цикла или switch — break;
403     Ветка ELogVerbosity::Warning
405       Вызывает OnLogMessage(FTokenizedMessage::Create(EMessageSeverity::Warning, FText::FromString(InMessage)))
406       Выходит из ближайшего цикла или switch — break;
408     Ветка default
410       Вызывает OnLogMessage(FTokenizedMessage::Create(EMessageSeverity::Info, FText::FromString(InMessage)))
411       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741097"></a>

## SRigVMBulkEditWidget::CloseDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 417 · function

```
void SRigVMBulkEditWidget::CloseDialog()
```

AST · строки 417–424

```
419 Объявляет — const TSharedPtr<SWindow> OwningWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
420 Если (OwningWindow)
422   Вызывает OwningWindow->RequestDestroyWindow()
```

<a id="sym-741098"></a>

## SRigVMBulkEditWidget::GetBackButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 426 · function

```
EVisibility SRigVMBulkEditWidget::GetBackButtonVisibility() const
```

AST · строки 426–433

```
428 Если (IsReadyToClose())
430   Возвращает EVisibility::Collapsed
432 Возвращает EVisibility::Visible
```

<a id="sym-741099"></a>

## SRigVMBulkEditWidget::IsBackButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 435 · function

```
bool SRigVMBulkEditWidget::IsBackButtonEnabled() const
```

AST · строки 435–450

```
437 Если (IsReadyToClose())
439   Возвращает false
441 Если (bShowLog)
443   Возвращает true
445 Если (AreTasksInProgress())
447   Возвращает false
449 Возвращает ActivatedPhaseIDs.Num() > 1
```

<a id="sym-741100"></a>

## SRigVMBulkEditWidget::OnBackButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 452 · function

```
FReply SRigVMBulkEditWidget::OnBackButtonClicked()
```

AST · строки 452–471

```
454 Если (bShowLog)
456   Записывает в bShowLog значение false
457   Возвращает FReply::Handled()
460 Если (ActivatedPhaseIDs.Num() > 1)
462   Записывает в bShowLog значение false
463   Вызывает ActivatedPhaseIDs.Pop()
464   Объявляет — const int32 PreviousID = ActivatedPhaseIDs.Pop();
465   Если (ActivatePhase(PreviousID))
467     Возвращает FReply::Handled()
470 Возвращает FReply::Unhandled()
```

<a id="sym-741101"></a>

## SRigVMBulkEditWidget::GetCancelButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 473 · function

```
EVisibility SRigVMBulkEditWidget::GetCancelButtonVisibility() const
```

AST · строки 473–484

```
475 Если (IsReadyToClose())
477   Возвращает EVisibility::Collapsed
479 Если (AreTasksInProgress())
481   Возвращает EVisibility::Visible
483 Возвращает GetActivePhase()->IsCancelButtonVisible().Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741102"></a>

## SRigVMBulkEditWidget::IsCancelButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 486 · function

```
bool SRigVMBulkEditWidget::IsCancelButtonEnabled() const
```

AST · строки 486–497

```
488 Если (IsReadyToClose())
490   Возвращает false
492 Если (AreTasksInProgress())
494   Возвращает true
496 Возвращает GetActivePhase()->IsCancelButtonEnabled().Get(true)
```

<a id="sym-741103"></a>

## SRigVMBulkEditWidget::OnCancelButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 499 · function

```
FReply SRigVMBulkEditWidget::OnCancelButtonClicked()
```

AST · строки 499–514

```
501 Если (AreTasksInProgress())
503   Вызывает CancelTasks()
504   Возвращает FReply::Handled()
506 Если (!GetActivePhase()->OnCancel().IsBound())
508   Вызывает CloseDialog()
509   Возвращает FReply::Handled()
511 Объявляет — FReply Reply = GetActivePhase()->Cancel();
512 Вызывает TreeView->RequestRefresh_AnyThread(true)
513 Возвращает Reply
```

<a id="sym-741104"></a>

## SRigVMBulkEditWidget::GetPrimaryButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 516 · function

```
EVisibility SRigVMBulkEditWidget::GetPrimaryButtonVisibility() const
```

AST · строки 516–523

```
518 Если (IsReadyToClose())
520   Возвращает EVisibility::Visible
522 Возвращает GetActivePhase()->IsPrimaryButtonVisible().Get(false) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741105"></a>

## SRigVMBulkEditWidget::IsPrimaryButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 525 · function

```
bool SRigVMBulkEditWidget::IsPrimaryButtonEnabled() const
```

AST · строки 525–536

```
527 Если (IsReadyToClose())
529   Возвращает true
531 Если (AreTasksInProgress())
533   Возвращает false
535 Возвращает GetActivePhase()->IsPrimaryButtonEnabled().Get(true)
```

<a id="sym-741106"></a>

## SRigVMBulkEditWidget::GetPrimaryButtonText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 538 · function

```
FText SRigVMBulkEditWidget::GetPrimaryButtonText() const
```

AST · строки 538–545

```
540 Если (IsReadyToClose())
542   Возвращает LOCTEXT("Close", "Close")
544 Возвращает GetActivePhase()->PrimaryButtonText().Get(LOCTEXT("Ok", "Ok"))
```

<a id="sym-741107"></a>

## SRigVMBulkEditWidget::IsReadyToClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 547 · function

```
bool SRigVMBulkEditWidget::IsReadyToClose() const
```

AST · строки 547–550

```
549 Возвращает bTasksSucceeded && bCloseOnSuccess
```

<a id="sym-741108"></a>

## SRigVMBulkEditWidget::OnPrimaryButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 552 · function

```
FReply SRigVMBulkEditWidget::OnPrimaryButtonClicked()
```

AST · строки 552–571

```
554 Если (IsReadyToClose())
556   Вызывает CloseDialog()
557   Возвращает FReply::Handled()
560 Объявляет — FReply Reply = GetActivePhase()->PrimaryAction();
561 Если (Reply.IsEventHandled())
563   Если (GetActivePhase() == Phases.Last())
565     Объявляет — FScopeLock _(&TasksCriticalSection);
566     Записывает в bShowLog значение !RemainingTasks.IsEmpty()
569 Вызывает TreeView->RequestRefresh_AnyThread(true)
570 Возвращает Reply
```

<a id="sym-741109"></a>

## SRigVMBulkEditWidget::QueueTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 573 · function

```
void SRigVMBulkEditWidget::QueueTasks(const TArray<TSharedRef<FRigVMTreeTask>> & InTasks)
```

AST · строки 573–599

```
575 Объявляет — FScopeLock _(&TasksCriticalSection);
577 Если (!bEnableUndo)
579   Объявляет — const bool bRequiresUndo = InTasks.ContainsByPredicate([](const TSharedRef<FRigVMTreeTask>& Task) { return Task->RequiresUndo(); });
584   Если (bRequiresUndo)
586     Объявляет — FSuppressableWarningDialog::FSetupInfo Info(BulkEditConfirmMessage.Get(), BulkEditTitle.Get(), BulkEditConfirmIniField.Get());
587     Записывает в Info.ConfirmText значение LOCTEXT("Yes", "Yes")
588     Записывает в Info.CancelText значение LOCTEXT("No", "No")
590     Объявляет — const FSuppressableWarningDialog ConfirmationDialog(Info);
591     Если (!ConfirmationDialog.ShowModal())
593       Завершает вызов без значения
598 Вызывает RemainingTasks.Append(InTasks)
```

<a id="sym-741110"></a>

## SRigVMBulkEditWidget::QueueTasks::__anon949236a90702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 580 · function

```
SRigVMBulkEditWidget::QueueTasks::__anon949236a90702(const TSharedRef<FRigVMTreeTask>& Task)
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — []
581 Возвращает Task->RequiresUndo()
```

<a id="sym-741111"></a>

## SRigVMBulkEditWidget::CancelTasks

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 601 · function

```
void SRigVMBulkEditWidget::CancelTasks()
```

AST · строки 601–612

```
603 Объявляет — FScopeLock _(&TasksCriticalSection);
604 Вызывает RemainingTasks.Reset()
605 Вызывает CompletedTasks.Reset()
606 Если (Transaction.IsValid())
608   Вызывает Transaction->Cancel()
609   Вызывает Transaction.Reset()
611 Записывает в bTasksSucceeded значение false
```

<a id="sym-741112"></a>

## SRigVMBulkEditWidget::GetActivePhasePtr

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 614 · function

```
TSharedPtr<FRigVMTreePhase> SRigVMBulkEditWidget::GetActivePhasePtr() const
```

AST · строки 614–624

```
616 Перебор — for(const TSharedRef<FRigVMTreePhase>& Phase : Phases)
618   Если (Phase->IsActive())
620     Возвращает Phase
623 Возвращает nullptr
```

<a id="sym-741113"></a>

## SRigVMBulkEditWidget::GetActivePhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 626 · function

```
TSharedRef<FRigVMTreePhase> SRigVMBulkEditWidget::GetActivePhase() const
```

AST · строки 626–638

```
628 Перебор — for(const TSharedRef<FRigVMTreePhase>& Phase : Phases)
630   Если (Phase->IsActive())
632     Возвращает Phase
635 Объявляет — static const TSharedRef<FRigVMTreeContext> EmptyContext = FRigVMTreeContext::Create();
636 Объявляет — static const TSharedRef<FRigVMTreePhase> EmptyPhase = FRigVMTreePhase::Create(INDEX_NONE, TEXT("Default"), EmptyContext);
637 Возвращает EmptyPhase
```

<a id="sym-741114"></a>

## SRigVMBulkEditWidget::FindPhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 640 · function

```
TSharedPtr<FRigVMTreePhase> SRigVMBulkEditWidget::FindPhase(int32 InID) const
```

AST · строки 640–650

```
642 Перебор — for(const TSharedRef<FRigVMTreePhase>& Phase : Phases)
644   Если (Phase->GetID() == InID)
646     Возвращает Phase.ToSharedPtr()
649 Возвращает nullptr
```

<a id="sym-741115"></a>

## SRigVMBulkEditWidget::ActivatePhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 652 · function

```
bool SRigVMBulkEditWidget::ActivatePhase(int32 InID)
```

AST · строки 652–689

```
654 Объявляет — FString PreviouslySelectedPath;
655 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> PreviousSelection = GetSelectedNodes();
656 Если (!PreviousSelection.IsEmpty())
658   Записывает в PreviouslySelectedPath значение PreviousSelection[0]->GetPath()
661 Перебор — for(const TSharedRef<FRigVMTreePhase>& Phase : Phases)
663   Записывает в Phase->bIsActive значение false
666 Объявляет — bool bResult = false;
667 Если (const TSharedPtr<FRigVMTreePhase> Phase = FindPhase(InID))
669   Записывает в Phase->bIsActive значение true
670   Вызывает Phase->GetContext()->OnLogTokenizedMessage.RemoveAll(this)
671   Вызывает Phase->GetContext()->OnLogTokenizedMessage.AddSP(this, &SRigVMBulkEditWidget::OnLogMessage)
671   Операция — ;
672   Вызывает OnPhaseActivated.Execute(Phase.ToSharedRef())
673   Вызывает ActivatedPhaseIDs.Add(Phase->GetID())
674   Вызывает Phase->OnQueueTasks().BindSP(this, &SRigVMBulkEditWidget::QueueTasks)
675   Записывает в bResult значение true
678 Вызывает TreeView->OnPhaseChanged()
680 Если (!PreviouslySelectedPath.IsEmpty())
682   Если (const TSharedPtr<FRigVMTreeNode> Node = GetActivePhase()->FindVisibleNode(PreviouslySelectedPath))
684     Вызывает TreeView->SetSelection(Node, true)
688 Возвращает bResult
```

<a id="sym-741116"></a>

## SRigVMBulkEditWidget::GetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 691 · function

```
TSharedRef<FRigVMTreeContext> SRigVMBulkEditWidget::GetContext() const
```

AST · строки 691–694

```
693 Возвращает GetActivePhase()->GetContext()
```

<a id="sym-741117"></a>

## SRigVMBulkEditWidget::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 696 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMBulkEditWidget::GetSelectedNodes() const
```

Возвращает результат TreeView->GetSelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает TreeView->GetSelectedNodes()
```

<a id="sym-741118"></a>

## SRigVMBulkEditWidget::HasAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 701 · function

```
bool SRigVMBulkEditWidget::HasAnyVisibleCheckedNode() const
```

Возвращает результат TreeView->HasAnyVisibleCheckedNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает TreeView->HasAnyVisibleCheckedNode()
```

<a id="sym-741119"></a>

## SRigVMBulkEditWidget::GetCheckedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMBulkEditWidget.cpp, строка 706 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMBulkEditWidget::GetCheckedNodes() const
```

Возвращает результат TreeView->GetCheckedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает TreeView->GetCheckedNodes()
```

<a id="sym-741120"></a>

## SRigVMChangesTreeRow::~SRigVMChangesTreeRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 19 · function

```
SRigVMChangesTreeRow::~SRigVMChangesTreeRow()
```

AST · строки 19–25

```
21 Если (Node)
23   Вызывает Node->RefreshDelegate.Unbind()
```

<a id="sym-741121"></a>

## SRigVMChangesTreeRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 27 · function

```
void SRigVMChangesTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 27–121

```
29 Записывает в Node значение InArgs._Node
30 Записывает в OwningWidget значение InArgs._OwningWidget.Get()
32 Вызывает Node->RefreshDelegate.BindRaw(this, &SRigVMChangesTreeRow::RequestRefresh)
34 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(this, &SRigVMChangesTreeRow::GetBackgroundImage) .BorderBackgroundColor(this, &SRigVMChangesTreeRow::GetBackgroundColor) .Padding(3.0f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SBox) .WidthOverride(this, &SRigVMChangesTreeRow::GetIndentWidth) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0) .AutoWidth() [ SNew( SImage ) .Image(this, &SRigVMChangesTreeRow::GetExpanderImage) .Visibility( this, &SRigVMChangesTreeRow::GetExpanderVisibility ) .OnMouseButtonDown(this, &SRigVMChangesTreeRow::OnExpanderMouseButtonDown) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 3.f, 0.f) .AutoWidth() [ SNew( SImage ) .Image(this, &SRigVMChangesTreeRow::GetIcon) .ColorAndOpacity(this, &SRigVMChangesTreeRow::GetIconColor) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 4.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Node->GetLabel()) .ColorAndOpacity(this, &SRigVMChangesTreeRow::GetTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8, 0, 0, 0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SRigVMVariantTagWidget) .Visibility(GetVariantTags().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible) .CanAddTags(false) .EnableContextMenu(false) .EnableTick(false) .Orientation(EOrientation::Orient_Horizontal) .OnGetTags(this, &SRigVMChangesTreeRow::GetVariantTags) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) .Size(FVector2D(10000,0)) ] + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .AutoWidth() [ SNew(SCheckBox) .Visibility(this, &SRigVMChangesTreeRow::GetCheckBoxVisibility) .IsChecked(this, &SRigVMChangesTreeRow::GetCheckBoxState) .OnCheckStateChanged(this, &SRigVMChangesTreeRow::OnCheckBoxStateChanged) ] ] ]
119 Вызывает STableRow< TSharedRef<FRigVMTreeNode> >::ConstructInternal( STableRow<TSharedRef<FRigVMTreeNode>>::FArguments(), InOwnerTableView)
```

<a id="sym-741122"></a>

## SRigVMChangesTreeRow::GetBackgroundImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 123 · function

```
const FSlateBrush * SRigVMChangesTreeRow::GetBackgroundImage() const
```

AST · строки 123–126

```
125 Возвращает Node->GetBackgroundImage(IsHovered(), IsSelected())
```

<a id="sym-741123"></a>

## SRigVMChangesTreeRow::GetBackgroundColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 128 · function

```
FSlateColor SRigVMChangesTreeRow::GetBackgroundColor() const
```

AST · строки 128–131

```
130 Возвращает Node->GetBackgroundColor(IsHovered(), IsSelected())
```

<a id="sym-741124"></a>

## SRigVMChangesTreeRow::GetIndentWidth

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 133 · function

```
FOptionalSize SRigVMChangesTreeRow::GetIndentWidth() const
```

AST · строки 133–136

```
135 Возвращает float(Node->GetDepth()) * 16.0f
```

<a id="sym-741125"></a>

## SRigVMChangesTreeRow::GetTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 138 · function

```
FSlateColor SRigVMChangesTreeRow::GetTextColor() const
```

AST · строки 138–145

```
140 Если (!Node->IsLoaded())
142   Возвращает FLinearColor(0.3f, 0.3f, 0.3f, 1.f)
144 Возвращает FSlateColor::UseForeground()
```

<a id="sym-741126"></a>

## SRigVMChangesTreeRow::GetIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 147 · function

```
const FSlateBrush * SRigVMChangesTreeRow::GetIcon() const
```

AST · строки 147–151

```
149 Объявляет — FLinearColor Color = FLinearColor::White;
150 Возвращает Node->GetIconAndTint(Color)
```

<a id="sym-741127"></a>

## SRigVMChangesTreeRow::GetIconColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 153 · function

```
FSlateColor SRigVMChangesTreeRow::GetIconColor() const
```

AST · строки 153–162

```
155 Объявляет — FLinearColor Color = FLinearColor::White;
156 Операция — (void)Node->GetIconAndTint(Color)
157 Если (!Node->IsLoaded())
159   Записывает в Color значение Color * FLinearColor(0.1f, 0.1f, 0.1f, 1.f)
161 Возвращает Color
```

<a id="sym-741128"></a>

## SRigVMChangesTreeRow::GetExpanderImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 164 · function

```
const FSlateBrush * SRigVMChangesTreeRow::GetExpanderImage() const
```

AST · строки 164–179

```
166 Если (IsItemExpanded())
168   Если (IsHovered())
170     Возвращает FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")
172   Возвращает FAppStyle::GetBrush("TreeArrow_Expanded")
174 Если (IsHovered())
176   Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")
178 Возвращает FAppStyle::GetBrush("TreeArrow_Collapsed")
```

<a id="sym-741129"></a>

## SRigVMChangesTreeRow::OnExpanderMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 181 · function

```
FReply SRigVMChangesTreeRow::OnExpanderMouseButtonDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 181–190

```
183 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
185   Объявляет — const TSharedRef< ITypedTableView< TSharedRef< FRigVMTreeNode> > > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
186   Вызывает OwnerTable->Private_SetItemExpansion(Node.ToSharedRef(), !IsItemExpanded())
187   Возвращает FReply::Handled()
189 Возвращает FReply::Unhandled()
```

<a id="sym-741130"></a>

## SRigVMChangesTreeRow::GetExpanderVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 192 · function

```
EVisibility SRigVMChangesTreeRow::GetExpanderVisibility() const
```

AST · строки 192–195

```
194 Возвращает Node->HasVisibleChildren() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741131"></a>

## SRigVMChangesTreeRow::GetVariantTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 197 · function

```
TArray<FRigVMTag> SRigVMChangesTreeRow::GetVariantTags() const
```

AST · строки 197–204

```
199 Если (!Tags.IsSet())
201   Записывает в Tags значение Node->GetTags()
203 Возвращает Tags.GetValue()
```

<a id="sym-741132"></a>

## SRigVMChangesTreeRow::RequestRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 206 · function

```
void SRigVMChangesTreeRow::RequestRefresh(bool bForce)
```

AST · строки 206–212

```
208 Если (OwningWidget)
210   Вызывает OwningWidget->RequestRefresh_AnyThread(bForce)
```

<a id="sym-741133"></a>

## SRigVMChangesTreeRow::GetCheckBoxVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 214 · function

```
EVisibility SRigVMChangesTreeRow::GetCheckBoxVisibility() const
```

AST · строки 214–217

```
216 Возвращает Node->IsCheckable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741134"></a>

## SRigVMChangesTreeRow::GetCheckBoxState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 219 · function

```
ECheckBoxState SRigVMChangesTreeRow::GetCheckBoxState() const
```

Возвращает результат Node->GetCheckState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Node->GetCheckState()
```

<a id="sym-741135"></a>

## SRigVMChangesTreeRow::OnCheckBoxStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 224 · function

```
void SRigVMChangesTreeRow::OnCheckBoxStateChanged(ECheckBoxState InNewState)
```

AST · строки 224–238

```
226 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>>& SelectedNodes = OwningWidget->GetSelectedNodes();
227 Если (SelectedNodes.Contains(Node))
229   Перебор — for(TSharedRef<FRigVMTreeNode> SelectedNode : SelectedNodes)
231     Вызывает SelectedNode->SetCheckState(InNewState)
234 Иначе
236   Вызывает Node->SetCheckState(InNewState)
```

<a id="sym-741136"></a>

## SRigVMChangesTreeView::~SRigVMChangesTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 243 · function

```
SRigVMChangesTreeView::~SRigVMChangesTreeView()
```

AST · строки 243–245

```
244 Пустое тело функции.
```

<a id="sym-741137"></a>

## SRigVMChangesTreeView::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 247 · function

```
void SRigVMChangesTreeView::Construct(const FArguments & InArgs)
```

AST · строки 247–336

```
249 Записывает в RequestRefreshCount значение 0
250 Записывает в RequestRefreshForceCount значение 0
251 Записывает в PhaseAttribute значение InArgs._Phase
253 Записывает в OnNodeSelected значение InArgs._OnNodeSelected
254 Записывает в OnNodeDoubleClicked значение InArgs._OnNodeDoubleClicked
256 Объявляет — TSharedRef<SVerticalBox> MainVerticalBox = SNew(SVerticalBox);
258 Объявляет — TSharedRef<SHorizontalBox> PathFilterHorizontalBox = SNew(SHorizontalBox);
259 Операция — PathFilterHorizontalBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Fill) [ SAssignNew(PathFilterBox, SSearchBox) .Visibility(this, &SRigVMChangesTreeView::GetPathFilterVisibility) .SelectAllTextWhenFocused(true) .InitialText(GetPathFilterText()) .OnTextChanged(this, &SRigVMChangesTreeView::OnPathFilterTextChanged) .OnTextCommitted(this, &SRigVMChangesTreeView::OnPathFilterTextCommitted) ]
271 Операция — PathFilterHorizontalBox->AddSlot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(1, 1)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Refresh")) .ToolTipText(LOCTEXT("RefreshToolTip", "Refresh the contents of the view")) ] .OnClicked_Lambda([this]() { RequestRefresh_AnyThread(true); return FReply::Handled(); }) ]
288 Операция — PathFilterHorizontalBox->AddSlot() .AutoWidth() [ SNew(SButton) .Visibility(this, &SRigVMChangesTreeView::GetSettingsButtonVisibility) .ContentPadding(FMargin(1, 1)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ToolTipText(LOCTEXT("SettingsToolTip", "Change filtering settings here")) ] .OnClicked(this, &SRigVMChangesTreeView::OnSettingsButtonClicked) ]
302 Объявляет — TSharedRef<SHorizontalBox> MainHorizontalBox = SNew(SHorizontalBox);
304 Операция — MainHorizontalBox->AddSlot() .FillWidth(1) .HAlign(HAlign_Fill) [ SAssignNew(TreeView, STreeView<TSharedRef<FRigVMTreeNode>>) .TreeItemsSource(&FilteredNodes) .OnGenerateRow(this, &SRigVMChangesTreeView::MakeTreeRowWidget) .OnGetChildren(this, &SRigVMChangesTreeView::GetChildrenForNode) .OnSelectionChanged(this, &SRigVMChangesTreeView::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SRigVMChangesTreeView::OnTreeElementDoubleClicked) .SelectionMode(this, &SRigVMChangesTreeView::GetSelectionMode) .OnContextMenuOpening(this, &SRigVMChangesTreeView::OnGetNodeContextMenuContent) ]
318 Операция — MainVerticalBox->AddSlot() .AutoHeight() .Padding(0, 2) [ PathFilterHorizontalBox ]
325 Операция — MainVerticalBox->AddSlot() .VAlign(VAlign_Fill) .FillHeight(1.0f) // This is required to make the scrollbar work, as content overflows Slate containers by default [ MainHorizontalBox ]
332 Операция — ChildSlot [ MainVerticalBox ]
```

<a id="sym-741138"></a>

## SRigVMChangesTreeView::Construct::__anon568f60f50102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 282 · function

```
SRigVMChangesTreeView::Construct::__anon568f60f50102()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Вызывает RequestRefresh_AnyThread(true)
284 Возвращает FReply::Handled()
```

<a id="sym-741139"></a>

## SRigVMChangesTreeView::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 338 · function

```
void SRigVMChangesTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 338–342

```
340 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
341 Вызывает RefreshFilteredNodesIfRequired()
```

<a id="sym-741140"></a>

## SRigVMChangesTreeView::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 344 · function

```
TSharedRef<ITableRow> SRigVMChangesTreeView::MakeTreeRowWidget(TSharedRef<FRigVMTreeNode> InNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 344–349

```
346 Возвращает SNew(SRigVMChangesTreeRow, OwnerTable) .Node(InNode) .OwningWidget(SharedThis(this))
```

<a id="sym-741141"></a>

## SRigVMChangesTreeView::GetChildrenForNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 351 · function

```
void SRigVMChangesTreeView::GetChildrenForNode(TSharedRef<FRigVMTreeNode> InNode,TArray<TSharedRef<FRigVMTreeNode>> & OutChildren)
```

AST · строки 351–354

```
353 Записывает в OutChildren значение InNode->GetVisibleChildren(GetContext())
```

<a id="sym-741142"></a>

## SRigVMChangesTreeView::OnSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 356 · function

```
void SRigVMChangesTreeView::OnSelectionChanged(TSharedPtr<FRigVMTreeNode> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 356–368

```
358 Если (Selection.IsValid())
360   Если (OnNodeSelected.IsBound())
362     Если (OnNodeSelected.Execute(Selection.ToSharedRef()).IsEventHandled())
364       Завершает вызов без значения
```

<a id="sym-741143"></a>

## SRigVMChangesTreeView::OnTreeElementDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 370 · function

```
void SRigVMChangesTreeView::OnTreeElementDoubleClicked(TSharedRef<FRigVMTreeNode> InNode)
```

AST · строки 370–391

```
372 Если (OnNodeDoubleClicked.IsBound())
374   Если (OnNodeDoubleClicked.Execute(InNode).IsEventHandled())
376     Завершает вызов без значения
380 Если (const TSharedPtr<FRigVMTreePackageNode> PackageNode = Cast<FRigVMTreePackageNode>(InNode))
382   Объявляет — const FAssetData AssetData = PackageNode->GetAssetData();
383   Если (AssetData.IsValid())
385     Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
386     Объявляет — TArray<FAssetData> Assets;
387     Вызывает Assets.Add(AssetData)
388     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-741144"></a>

## SRigVMChangesTreeView::GetSelectionMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 393 · function

```
ESelectionMode::Type SRigVMChangesTreeView::GetSelectionMode() const
```

AST · строки 393–396

```
395 Возвращает GetPhase()->AllowsMultiSelection() ? ESelectionMode::Multi : ESelectionMode::Single
```

<a id="sym-741145"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 398 · function

```
TSharedPtr<SWidget> SRigVMChangesTreeView::OnGetNodeContextMenuContent()
```

AST · строки 398–499

```
400 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
401 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, TSharedPtr<const FUICommandList>());
403 Объявляет — TArray< TSharedRef< FRigVMTreeNode > > SelectedNodes = TreeView->GetSelectedItems();
404 Объявляет — TArray< TSharedRef< FRigVMTreeNode > > RootNodes;
406 Перебор — for(const TSharedRef< FRigVMTreeNode >& Node : SelectedNodes)
408   Если (!Node->IsLoaded())
410     Вызывает RootNodes.AddUnique(Node->GetRoot())
414 Вызывает MenuBuilder.BeginSection("Assets", LOCTEXT( "Assets", "Assets" ) )
415 Перебор — for(const TSharedRef< FRigVMTreeNode >& Node : RootNodes)
417   Если (!Node->IsLoaded())
419     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoadAssets", "Load Assets"), LOCTEXT("LoadAssets_ToolTip", "Loads all of the assets backing up the selection"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, RootNodes]() { TArray<TSharedRef<FRigVMTreeTask>> Tasks; for(const TSharedRef<FRigVMTreeNode>& Node : RootNodes) { Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(Node)); } GetPhase()->QueueTasks(Tasks); })))
432     Выходит из ближайшего цикла или switch — break;
435 Перебор — for(const TSharedRef< FRigVMTreeNode >& Node : RootNodes)
437   Если (const TSharedPtr<FRigVMTreePackageNode> PackageNode = Cast<FRigVMTreePackageNode>(Node))
439     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInContentBrowser", "Locate in Content Browser"), LOCTEXT("ShowInContentBrowser_ToolTip", "Locates the asset in the content browser"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([PackageNode]() { const FAssetData AssetData = PackageNode->GetAssetData(); if(AssetData.IsValid()) { const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); TArray<FAssetData> Assets; Assets.Add(AssetData); ContentBrowserModule.Get().SyncBrowserToAssets(Assets); } })))
454     Выходит из ближайшего цикла или switch — break;
457 Вызывает MenuBuilder.EndSection()
459 Перебор — for(const TSharedRef<FRigVMTreeNode>& SelectedNode : SelectedNodes)
461   Если (SelectedNode->IsCheckable())
463     Вызывает MenuBuilder.BeginSection("Marking", LOCTEXT( "Marking", "Marking" ) )
464     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MarkAllSelected", "Mark Selection"), LOCTEXT("MarkAllSelected_ToolTip", "Marks all checkboes for the selection"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { TArray< TSharedRef< FRigVMTreeNode > > SelectedNodes = TreeView->GetSelectedItems(); for(const TSharedRef<FRigVMTreeNode>& SelectedNode : SelectedNodes) { SelectedNode->SetCheckState(ECheckBoxState::Checked); } })))
476     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UnmarkAllSelected", "Unmark Selection"), LOCTEXT("UnmarkAllSelected_ToolTip", "Unmarks all checkboes for the selection"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { TArray< TSharedRef< FRigVMTreeNode > > SelectedNodes = TreeView->GetSelectedItems(); for(const TSharedRef<FRigVMTreeNode>& SelectedNode : SelectedNodes) { SelectedNode->ResetCheckState(); } })))
488     Вызывает MenuBuilder.EndSection()
489     Выходит из ближайшего цикла или switch — break;
493 Если (!SelectedNodes.IsEmpty())
495   Вызывает SelectedNodes[0]->GetContextMenu(MenuBuilder)
498 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741146"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 424 · function

```
SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50202()
```

Лямбда AST · строки 424–431

```
423 Захват лямбды — [this, RootNodes]
425 Объявляет — TArray<TSharedRef<FRigVMTreeTask>> Tasks;
426 Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : RootNodes)
428   Вызывает Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(Node))
430 Вызывает GetPhase()->QueueTasks(Tasks)
```

<a id="sym-741147"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 444 · function

```
SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50302()
```

Лямбда AST · строки 444–453

```
443 Захват лямбды — [PackageNode]
445 Объявляет — const FAssetData AssetData = PackageNode->GetAssetData();
446 Если (AssetData.IsValid())
448   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
449   Объявляет — TArray<FAssetData> Assets;
450   Вызывает Assets.Add(AssetData)
451   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-741148"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 469 · function

```
SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50402()
```

Лямбда AST · строки 469–475

```
468 Захват лямбды — [this]
470 Объявляет — TArray< TSharedRef< FRigVMTreeNode > > SelectedNodes = TreeView->GetSelectedItems();
471 Перебор — for(const TSharedRef<FRigVMTreeNode>& SelectedNode : SelectedNodes)
473   Вызывает SelectedNode->SetCheckState(ECheckBoxState::Checked)
```

<a id="sym-741149"></a>

## SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 481 · function

```
SRigVMChangesTreeView::OnGetNodeContextMenuContent::__anon568f60f50502()
```

Лямбда AST · строки 481–487

```
480 Захват лямбды — [this]
482 Объявляет — TArray< TSharedRef< FRigVMTreeNode > > SelectedNodes = TreeView->GetSelectedItems();
483 Перебор — for(const TSharedRef<FRigVMTreeNode>& SelectedNode : SelectedNodes)
485   Вызывает SelectedNode->ResetCheckState()
```

<a id="sym-741150"></a>

## SRigVMChangesTreeView::GetSettingsButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 501 · function

```
EVisibility SRigVMChangesTreeView::GetSettingsButtonVisibility() const
```

AST · строки 501–508

```
503 Объявляет — const bool bHasFilterSettings = GetContext()->Filters.ContainsByPredicate([](const TSharedPtr<FRigVMTreeFilter>& Filter) -> bool { return Filter->CanBeToggledInUI(); });
507 Возвращает bHasFilterSettings ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741151"></a>

## SRigVMChangesTreeView::GetSettingsButtonVisibility::__anon568f60f50602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 504 · function

```
bool SRigVMChangesTreeView::GetSettingsButtonVisibility::__anon568f60f50602(const TSharedPtr<FRigVMTreeFilter>& Filter)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Возвращает Filter->CanBeToggledInUI()
```

<a id="sym-741152"></a>

## SRigVMChangesTreeView::OnSettingsButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 510 · function

```
FReply SRigVMChangesTreeView::OnSettingsButtonClicked()
```

AST · строки 510–546

```
512 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
514 Перебор — for(const TSharedRef<FRigVMTreeFilter>& Filter : GetContext()->Filters)
516   Если (!Filter->CanBeToggledInUI())
518     Переходит к следующей итерации — continue;
521   Объявляет — FUIAction ToggleSettingAction(FExecuteAction::CreateLambda([this, Filter]() { Filter->SetEnabled(!Filter->IsEnabled()); RefreshFilteredNodes(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Filter]() { return Filter->IsInvertedInUI() ? !Filter->IsEnabled() : Filter->IsEnabled(); }));
532   Вызывает MenuBuilder.AddMenuEntry( Filter->GetLabel(), Filter->GetToolTip(), FSlateIcon(), ToggleSettingAction, NAME_None, EUserInterfaceActionType::Check)
541 Вызывает MenuBuilder.MakeWidget()
543 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
545 Возвращает FReply::Handled()
```

<a id="sym-741153"></a>

## SRigVMChangesTreeView::OnSettingsButtonClicked::__anon568f60f50702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 522 · function

```
SRigVMChangesTreeView::OnSettingsButtonClicked::__anon568f60f50702()
```

Лямбда AST · строки 522–525

```
521 Захват лямбды — [this, Filter]
523 Вызывает Filter->SetEnabled(!Filter->IsEnabled())
524 Вызывает RefreshFilteredNodes()
```

<a id="sym-741154"></a>

## SRigVMChangesTreeView::OnSettingsButtonClicked::__anon568f60f50802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 528 · function

```
SRigVMChangesTreeView::OnSettingsButtonClicked::__anon568f60f50802()
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [Filter]
529 Возвращает Filter->IsInvertedInUI() ? !Filter->IsEnabled() : Filter->IsEnabled()
```

<a id="sym-741155"></a>

## SRigVMChangesTreeView::GetPathFilterVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 548 · function

```
EVisibility SRigVMChangesTreeView::GetPathFilterVisibility() const
```

AST · строки 548–551

```
550 Возвращает GetPathFilter().IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741156"></a>

## SRigVMChangesTreeView::OnPathFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 553 · function

```
void SRigVMChangesTreeView::OnPathFilterTextChanged(const FText & SearchText)
```

AST · строки 553–564

```
555 Объявляет — const TSharedPtr<FRigVMTreePathFilter> PathFilter = GetPathFilter();
556 Если (PathFilter.IsValid())
558   Если (GetPathFilterText().CompareToCaseIgnored(SearchText) != 0)
560     Вызывает PathFilter->SetFilterText(SearchText.ToString())
561     Вызывает RefreshFilteredNodes()
```

<a id="sym-741157"></a>

## SRigVMChangesTreeView::OnPathFilterTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 566 · function

```
void SRigVMChangesTreeView::OnPathFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnPathFilterTextChanged с аргументами SearchText. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает OnPathFilterTextChanged(SearchText)
```

<a id="sym-741158"></a>

## SRigVMChangesTreeView::GetPathFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 571 · function

```
FText SRigVMChangesTreeView::GetPathFilterText()
```

AST · строки 571–580

```
573 Объявляет — TSharedPtr<FRigVMTreePathFilter> PathFilter = GetPathFilter();
574 Если (PathFilter.IsValid())
576   Возвращает FText::FromString(PathFilter->GetFilterText())
578 Объявляет — static const FText EmptyText;
579 Возвращает EmptyText
```

<a id="sym-741159"></a>

## SRigVMChangesTreeView::RequestRefresh_AnyThread

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 582 · function

```
void SRigVMChangesTreeView::RequestRefresh_AnyThread(bool bForce)
```

AST · строки 582–589

```
584 Операция — (void)RequestRefreshCount++
585 Если (bForce)
587   Операция — (void)RequestRefreshForceCount++
```

<a id="sym-741160"></a>

## SRigVMChangesTreeView::RefreshFilteredNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 591 · function

```
void SRigVMChangesTreeView::RefreshFilteredNodes(bool bForce)
```

AST · строки 591–600

```
593 Объявляет — const TSharedRef<FRigVMTreePhase> ActivePhase = GetPhase();
594 Если (bForce)
596   Вызывает ActivePhase->IncrementContextHash()
598 Записывает в FilteredNodes значение ActivePhase->GetVisibleNodes()
599 Вызывает TreeView->RebuildList()
```

<a id="sym-741161"></a>

## SRigVMChangesTreeView::RefreshFilteredNodesIfRequired

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 602 · function

```
void SRigVMChangesTreeView::RefreshFilteredNodesIfRequired()
```

AST · строки 602–609

```
604 Если (RequestRefreshCount.exchange(0) > 0)
606   Объявляет — const bool bForce = RequestRefreshForceCount.exchange(0) > 0;
607   Вызывает RefreshFilteredNodes(bForce)
```

<a id="sym-741162"></a>

## SRigVMChangesTreeView::OnPhaseChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 611 · function

```
void SRigVMChangesTreeView::OnPhaseChanged()
```

AST · строки 611–627

```
613 Вызывает RefreshFilteredNodes(true)
615 Если (const TSharedPtr<FRigVMTreePathFilter> PathFilter = GetPathFilter())
617   Вызывает PathFilterBox->SetText(FText::FromString(PathFilter->GetFilterText()))
620 Перебор — for(const TSharedRef<FRigVMTreeNode>& RootNode : FilteredNodes)
622   Если (RootNode->ShouldExpandByDefault())
624     Вызывает TreeView->SetItemExpansion(RootNode, true)
```

<a id="sym-741163"></a>

## SRigVMChangesTreeView::SetSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 629 · function

```
void SRigVMChangesTreeView::SetSelection(const TSharedPtr<FRigVMTreeNode> & InNode,bool bRequestScrollIntoView)
```

AST · строки 629–643

```
631 Если (InNode.IsValid())
633   Вызывает TreeView->SetSelection(InNode.ToSharedRef())
634   Если (bRequestScrollIntoView)
636     Вызывает TreeView->RequestScrollIntoView(InNode.ToSharedRef())
639 Иначе
641   Вызывает TreeView->ClearSelection()
```

<a id="sym-741164"></a>

## SRigVMChangesTreeView::GetPhase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 645 · function

```
TSharedRef<FRigVMTreePhase> SRigVMChangesTreeView::GetPhase() const
```

AST · строки 645–654

```
647 Если (const TSharedPtr<FRigVMTreePhase> Phase = PhaseAttribute.Get())
649   Возвращает Phase.ToSharedRef()
651 Объявляет — static const TSharedRef<FRigVMTreeContext> EmptyContext = FRigVMTreeContext::Create();
652 Объявляет — static const TSharedRef<FRigVMTreePhase> EmptyPhase = FRigVMTreePhase::Create(INDEX_NONE, TEXT("Default"), EmptyContext);
653 Возвращает EmptyPhase
```

<a id="sym-741165"></a>

## SRigVMChangesTreeView::GetContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 656 · function

```
TSharedRef<FRigVMTreeContext> SRigVMChangesTreeView::GetContext() const
```

AST · строки 656–659

```
658 Возвращает GetPhase()->GetContext()
```

<a id="sym-741166"></a>

## SRigVMChangesTreeView::GetPathFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 661 · function

```
TSharedPtr<FRigVMTreePathFilter> SRigVMChangesTreeView::GetPathFilter() const
```

AST · строки 661–672

```
663 Объявляет — const TSharedRef<FRigVMTreeContext> Context = GetContext();
664 Перебор — for(const TSharedRef<FRigVMTreeFilter>& Filter : Context->Filters)
666   Если (Filter->IsA<FRigVMTreePathFilter>())
668     Возвращает Cast<FRigVMTreePathFilter>(Filter)
671 Возвращает nullptr
```

<a id="sym-741167"></a>

## SRigVMChangesTreeView::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 674 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMChangesTreeView::GetSelectedNodes() const
```

Возвращает результат TreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает TreeView->GetSelectedItems()
```

<a id="sym-741168"></a>

## SRigVMChangesTreeView::HasAnyVisibleCheckedNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 679 · function

```
bool SRigVMChangesTreeView::HasAnyVisibleCheckedNode() const
```

AST · строки 679–694

```
681 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes = GetPhase()->GetVisibleNodes();
682 Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : Nodes)
684   Если (Node->GetCheckState() != ECheckBoxState::Unchecked)
686     Возвращает true
688   Если (Node->ContainsAnyVisibleCheckedNode())
690     Возвращает true
693 Возвращает false
```

<a id="sym-741169"></a>

## SRigVMChangesTreeView::GetCheckedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 696 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMChangesTreeView::GetCheckedNodes() const
```

AST · строки 696–710

```
698 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes = GetPhase()->GetVisibleNodes();
699 Цикл — for(int32 Index = 0; Index < Nodes.Num(); Index++)
701   Вызывает Nodes.Append(Nodes[Index]->GetVisibleChildren(GetContext()))
704 Записывает в Nodes значение Nodes.FilterByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->GetCheckState() != ECheckBoxState::Unchecked; })
709 Возвращает Nodes
```

<a id="sym-741170"></a>

## SRigVMChangesTreeView::GetCheckedNodes::__anon568f60f50902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMChangesTreeView.cpp, строка 705 · function

```
SRigVMChangesTreeView::GetCheckedNodes::__anon568f60f50902(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — []
706 Возвращает Node->GetCheckState() != ECheckBoxState::Unchecked
```

<a id="sym-741171"></a>

## FRigVMGraphExplorerDragDropOp::New

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 44 · function

```
TSharedRef<FRigVMGraphExplorerDragDropOp> FRigVMGraphExplorerDragDropOp::New(const FRigVMExplorerElementKey & InElement,TObjectPtr<URigVMBlueprint> InBlueprint)
```

AST · строки 44–48

```
46 Объявляет — const FRigVMEditorAssetInterfacePtr Asset(InBlueprint);
47 Возвращает New(InElement, Asset)
```

<a id="sym-741172"></a>

## FRigVMGraphExplorerDragDropOp::New

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 50 · function

```
TSharedRef<FRigVMGraphExplorerDragDropOp> FRigVMGraphExplorerDragDropOp::New(const::FRigVMExplorerElementKey & InElement,FRigVMEditorAssetInterfacePtr InBlueprint)
```

AST · строки 50–57

```
52 Объявляет — TSharedRef<FRigVMGraphExplorerDragDropOp> Operation = MakeShared<FRigVMGraphExplorerDragDropOp>();
53 Записывает в Operation->Element значение InElement
54 Записывает в Operation->SourceBlueprint значение InBlueprint
55 Вызывает Operation->Construct()
56 Возвращает Operation
```

<a id="sym-741173"></a>

## FRigVMGraphExplorerDragDropOp::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 59 · function

```
void FRigVMGraphExplorerDragDropOp::Construct()
```

AST · строки 59–103

```
62 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
63 Объявляет — const bool bShowImmediately = false;
64 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), bShowImmediately)
66 Объявляет — const FSlateBrush* PrimarySymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.NewNode"));
67 Объявляет — const FSlateBrush* SecondarySymbol = nullptr;
68 Объявляет — FSlateColor PrimaryColor = FLinearColor::White;
69 Объявляет — FSlateColor SecondaryColor = FLinearColor::White;
72 Объявляет — TSharedRef<SWidget> TypeImage = SPinTypeSelector::ConstructPinTypeImage(PrimarySymbol, PrimaryColor, SecondarySymbol, SecondaryColor, TSharedPtr<SToolTip>());
74 Вызывает CursorDecoratorWindow->ShowWindow()
75 Вызывает CursorDecoratorWindow->SetContent ( SNew(SBorder) . BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ TypeImage ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .MaxWidth(500) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt( 480 ) .Text( FText::FromString(GetElement().Name )) ] ] )
```

<a id="sym-741174"></a>

## FRigVMGraphExplorerDragDropOp::DroppedOnPanel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 105 · function

```
FReply FRigVMGraphExplorerDragDropOp::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 105–153

```
107 Если (URigVMEdGraph* TargetRigGraph = Cast<URigVMEdGraph>(&Graph))
109   Если (FRigVMEditorAssetInterfacePtr Blueprint = TargetRigGraph->GetAsset())
112     Объявляет — UObject* AssetObj = Blueprint.GetObject();
114     Объявляет — const TArray<IAssetEditorInstance*> AssetEditors = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorsForAsset(AssetObj);
115     Объявляет — IAssetEditorInstance* FocusedAssetEditor = nullptr;
116     Перебор — for (IAssetEditorInstance* AssetEditor : AssetEditors)
118       Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(AssetEditor))
120         Объявляет — TWeakPtr<SGraphEditor> GraphEditor = RigVMEditor->GetFocusedGraphEditor();
121         Объявляет — TSharedPtr<SWidget> Widget = Panel->GetParentWidget();
122         Цикл с условием — while (Widget)
124           Если (Widget == GraphEditor)
126             Выходит из ближайшего цикла или switch — break;
128           Записывает в Widget значение Widget->GetParentWidget()
130         Если (Widget)
132           Записывает в FocusedAssetEditor значение AssetEditor
133           Выходит из ближайшего цикла или switch — break;
138     Если (!FocusedAssetEditor)
140       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint->GetAssetObjectForEditor())
141       Записывает в FocusedAssetEditor значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AssetObj, /*bFocusIfOpen =*/true)
143     Если (FocusedAssetEditor)
145       Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(FocusedAssetEditor))
147         Вызывает RigVMEditor->OnGraphNodeDropToPerform(SharedThis(this), TargetRigGraph, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition))
152 Возвращает FGraphEditorDragDropAction::DroppedOnPanel(Panel, ScreenPosition, GraphPosition, Graph)
```

<a id="sym-741175"></a>

## FRigVMGraphExplorerDragDropOp::DroppedOnPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 155 · function

```
FReply FRigVMGraphExplorerDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 155–189

```
157 Объявляет — UEdGraph* TargetGraph = GetHoveredGraph();
158 Объявляет — UEdGraphPin* TargetPin = GetHoveredPin();
159 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface();
161 Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
163 Если (Element.Type == ERigVMExplorerElementType::Variable)
165   Если (FProperty* Property = Blueprint->FindGeneratedPropertyByName(*GetElement().Name))
167     Если (EdSchema->RequestVariableDropOnPin(TargetGraph, Property, TargetPin, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition)))
169       Возвращает FReply::Handled()
173 Иначе
173   Если (Element.Type == ERigVMExplorerElementType::LocalVariable)
175     Перебор — for (FRigVMGraphVariableDescription& Variable : Blueprint->GetFocusedModel()->GetLocalVariables())
177       Если (Variable.Name == *Element.Name)
179         Если (EdSchema->RequestVariableDropOnPin(TargetGraph, Variable.ToExternalVariable(), TargetPin, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition)))
181           Возвращает FReply::Handled()
183         Выходит из ближайшего цикла или switch — break;
188 Возвращает FGraphEditorDragDropAction::DroppedOnPin(ScreenPosition, GraphPosition)
```

<a id="sym-741176"></a>

## FRigVMEditorGraphExplorerCommands::FRigVMEditorGraphExplorerCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 191 · function

```
FRigVMEditorGraphExplorerCommands::FRigVMEditorGraphExplorerCommands()
```

AST · строки 191–196

```
192 Инициализирует — : TCommands<FRigVMEditorGraphExplorerCommands>( TEXT("RigVMEditorGraphExplorer"), NSLOCTEXT("Contexts", "Explorer", "Explorer"), NAME_None, FAppStyle::GetAppStyleSetName())
195 Пустое тело функции.
```

<a id="sym-741177"></a>

## FRigVMEditorGraphExplorerCommands::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 199 · function

```
void FRigVMEditorGraphExplorerCommands::RegisterCommands()
```

AST · строки 199–214

```
201 Вызывает UI_COMMAND(OpenGraph, "Open Graph", "Opens up this graph in the editor.", EUserInterfaceActionType::Button, FInputChord())
202 Вызывает UI_COMMAND(OpenGraphInNewTab, "Open Graph In New Tab", "Opens up this graph in a new tab.", EUserInterfaceActionType::Button, FInputChord())
203 Вызывает UI_COMMAND(CreateGraph, "Add New Graph", "Create a new graph and show it in the editor.", EUserInterfaceActionType::Button, FInputChord())
204 Вызывает UI_COMMAND(CreateFunction, "Add New Function", "Create a new function and show it in the editor.", EUserInterfaceActionType::Button, FInputChord())
205 Вызывает UI_COMMAND(CreateVariable, "Add New Variable", "Create a new member variable.", EUserInterfaceActionType::Button, FInputChord())
206 Вызывает UI_COMMAND(CreateLocalVariable, "Add New Local Variable", "Create a new local variable to the function.", EUserInterfaceActionType::Button, FInputChord())
207 Вызывает UI_COMMAND(AddFunctionVariant, "Add Variant", "Creates a new variant of a function.", EUserInterfaceActionType::Button, FInputChord())
208 Вызывает UI_COMMAND(PasteFunction, "Paste Function", "Pastes the function.", EUserInterfaceActionType::Button, FInputChord())
209 Вызывает UI_COMMAND(PasteVariable, "Paste Variable", "Pastes the variable.", EUserInterfaceActionType::Button, FInputChord())
210 Вызывает UI_COMMAND(PasteLocalVariable, "Paste Local Variable", "Pastes the local variable.", EUserInterfaceActionType::Button, FInputChord())
211 Вызывает UI_COMMAND(RemoveUnusedFunctions, "Remove Unused Functions", "Removes unsued functions.", EUserInterfaceActionType::Button, FInputChord())
212 Вызывает UI_COMMAND(RemoveUnusedVariables, "Remove Unused Variables", "Removes unused variables.", EUserInterfaceActionType::Button, FInputChord())
213 Вызывает UI_COMMAND(FindReferences, "Find references", "Find references.", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
```

<a id="sym-741178"></a>

## SRigVMEditorGraphExplorer::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 217 · function

```
void SRigVMEditorGraphExplorer::Construct(const FArguments & InArgs,TWeakPtr<IRigVMEditor> InRigVMEditor)
```

AST · строки 217–243

```
219 Записывает в bNeedsRefresh значение false
220 Записывает в RigVMEditor значение InRigVMEditor
221 Записывает в UICommandList значение MakeShared<FUICommandList>()
223 Вызывает RegisterCommands()
225 Вызывает CreateWidgets()
227 Вызывает LastPinType.ResetToDefaults()
228 Записывает в LastPinType.PinCategory значение TEXT("bool")
230 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
231 Если (Editor)
233   Вызывает Editor->OnRefresh().AddSP(this, &SRigVMEditorGraphExplorer::Refresh)
234   Вызывает Editor->GetKeyDownDelegate().BindSP(this, &SRigVMEditorGraphExplorer::OnKeyDown)
237   Если (const TScriptInterface<IRigVMEditorAssetInterface> AssetInterface = Editor->GetRigVMAssetInterface())
239     Записывает в EdGraphNodeFunctionRegistry значение FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(AssetInterface, URigVMFunctionReferenceNode::StaticClass())
240     Записывает в EdGraphNodeVariableRegistry значение FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(AssetInterface, URigVMVariableNode::StaticClass())
```

<a id="sym-741179"></a>

## SRigVMEditorGraphExplorer::Refresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 245 · function

```
void SRigVMEditorGraphExplorer::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bNeedsRefresh значение true
```

<a id="sym-741180"></a>

## SRigVMEditorGraphExplorer::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 250 · function

```
void SRigVMEditorGraphExplorer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 250–259

```
252 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
254 Если (bNeedsRefresh)
256   Вызывает TreeView->RefreshTreeView(true)
257   Записывает в bNeedsRefresh значение false
```

<a id="sym-741181"></a>

## SRigVMEditorGraphExplorer::GetSelectedVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 261 · function

```
FName SRigVMEditorGraphExplorer::GetSelectedVariableName() const
```

AST · строки 261–275

```
263 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
264 Если (Selected.Num() != 1)
266   Возвращает NAME_None
269 Если (Selected[0].Type != ERigVMExplorerElementType::Variable && Selected[0].Type != ERigVMExplorerElementType::LocalVariable)
271   Возвращает NAME_None
274 Возвращает *Selected[0].Name
```

<a id="sym-741182"></a>

## SRigVMEditorGraphExplorer::GetSelectedType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 277 · function

```
ERigVMExplorerElementType::Type SRigVMEditorGraphExplorer::GetSelectedType() const
```

AST · строки 277–286

```
279 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
280 Если (Selected.Num() != 1)
282   Возвращает ERigVMExplorerElementType::Invalid
285 Возвращает Selected[0].Type
```

<a id="sym-741183"></a>

## SRigVMEditorGraphExplorer::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 288 · function

```
void SRigVMEditorGraphExplorer::ClearSelection()
```

Передаёт управление TreeView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает TreeView->ClearSelection()
```

<a id="sym-741184"></a>

## SRigVMEditorGraphExplorer::HandleGraphModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 293 · function

```
void SRigVMEditorGraphExplorer::HandleGraphModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 293–327

```
295 Выбор ветви — switch (InNotifType)
297   Ветка ERigVMGraphNotifType::GraphChanged
298   Ветка ERigVMGraphNotifType::VariableAdded
299   Ветка ERigVMGraphNotifType::VariableRenamed
300   Ветка ERigVMGraphNotifType::VariableRemoved
301   Ветка ERigVMGraphNotifType::LocalVariableAdded
302   Ветка ERigVMGraphNotifType::LocalVariableRenamed
303   Ветка ERigVMGraphNotifType::LocalVariableRemoved
304   Ветка ERigVMGraphNotifType::LocalVariableTypeChanged
306     Вызывает Refresh()
307     Выходит из ближайшего цикла или switch — break;
309   Ветка ERigVMGraphNotifType::NodeAdded
310   Ветка ERigVMGraphNotifType::NodeRemoved
311   Ветка ERigVMGraphNotifType::NodeRenamed
313     Если (URigVMCollapseNode* FunctionLibrary = Cast<URigVMCollapseNode>(InSubject))
315       Вызывает Refresh()
317     Если (URigVMUnitNode* Node = Cast<URigVMUnitNode>(InSubject))
319       Если (Node->IsEvent())
321         Вызывает Refresh()
324     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741185"></a>

## SRigVMEditorGraphExplorer::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 329 · function

```
FReply SRigVMEditorGraphExplorer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 329–336

```
331 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
333   Возвращает FReply::Handled()
335 Возвращает FReply::Unhandled()
```

<a id="sym-741186"></a>

## SRigVMEditorGraphExplorer::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 338 · function

```
void SRigVMEditorGraphExplorer::RegisterCommands()
```

AST · строки 338–465

```
340 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
342 Если (Editor)
344   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().OpenGraph, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnOpenGraph, false), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanOpenGraph))
349   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().OpenGraphInNewTab, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnOpenGraph, true), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanOpenGraph))
354   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().CreateGraph, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateGraph), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCreateGraph) )
359   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().CreateFunction, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateFunction), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCreateFunction) )
364   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().CreateVariable, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateVariable), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCreateVariable) )
369   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().CreateLocalVariable, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateLocalVariable), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCreateLocalVariable) )
374   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().AddFunctionVariant, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnAddFunctionVariant), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanAddFunctionVariant) )
379   Вызывает UICommandList->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnRenameEntry), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanRenameEntry))
383   Вызывает UICommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCopy), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCopy))
387   Вызывает UICommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCut), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanCut))
391   Вызывает UICommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnDuplicate), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanDuplicate))
395   Вызывает UICommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnPasteGeneric), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanPasteGeneric))
400   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().PasteFunction, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnPasteFunction), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanPasteFunction))
405   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().PasteVariable, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnPasteVariable), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanPasteVariable))
410   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().PasteLocalVariable, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnPasteLocalVariable), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanPasteLocalVariable))
415   Вызывает UICommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnDeleteEntry), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanDeleteEntry))
421   Объявляет — constexpr bool bSearchAllBlueprints = false;
423   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().FindReferences, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnFindReferences, bSearchAllBlueprints), FCanExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::CanFindReferences))
430   Объявляет — constexpr bool bSearchAllBlueprints = false;
432   Вызывает UICommandList->MapAction(FRigVMEditorCommands::Get().FindReferencesByNameLocal, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnFindReferences, bSearchAllBlueprints), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanFindReferences))
441   Объявляет — constexpr bool bSearchAllBlueprints = true;
443   Вызывает UICommandList->MapAction(FRigVMEditorCommands::Get().FindReferencesByNameGlobal, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnFindReferences, bSearchAllBlueprints), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanFindReferences))
452   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedFunctions, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnRemoveUnusedFunctions), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanRemoveUnusedFunctions))
458   Вызывает UICommandList->MapAction(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedVariables, FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnRemoveUnusedVariables), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SRigVMEditorGraphExplorer::CanRemoveUnusedVariables))
```

<a id="sym-741187"></a>

## SRigVMEditorGraphExplorer::CreateWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 467 · function

```
void SRigVMEditorGraphExplorer::CreateWidgets()
```

AST · строки 467–603

```
469 Объявляет — TSharedPtr<SWidget> AddNewMenu = SNew(SPositiveActionButton) .ToolTipText(LOCTEXT("AddNewToolTip", "Add a new item.")) .OnGetMenuContent(this, &SRigVMEditorGraphExplorer::CreateAddNewMenuWidget) .Icon(FAppStyle::GetBrush("Plus")) .Text(LOCTEXT("AddNew", "Add"));
475 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
477 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowEmptySections", "Show Empty Sections"), LOCTEXT("ShowEmptySectionsTooltip", "Should we show empty sections? eg. Graphs, Functions...etc."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SRigVMEditorGraphExplorer::OnToggleShowEmptySections), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SRigVMEditorGraphExplorer::IsShowingEmptySections)), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("RigVMGraphExplorer_ShowEmptySections"))
489 Вызывает SAssignNew(FilterBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InFilterText) { TreeView->FilterText = InFilterText; TreeView->RefreshTreeView(); } )
493 Объявляет — FRigVMEditorGraphExplorerTreeDelegates Delegates;
494 Записывает в Delegates.OnGetRootGraphs значение FRigVMGraphExplorer_OnGetRootGraphs::CreateSP(this, &SRigVMEditorGraphExplorer::GetRootGraphs)
495 Записывает в Delegates.OnGetChildrenGraphs значение FRigVMGraphExplorer_OnGetChildrenGraphs::CreateSP(this, &SRigVMEditorGraphExplorer::GetChildrenGraphs)
496 Записывает в Delegates.OnGetEventNodesInGraph значение FRigVMGraphExplorer_OnGetEventNodesInGraph::CreateSP(this, &SRigVMEditorGraphExplorer::GetEventNodesInGraph)
497 Записывает в Delegates.OnGetFunctions значение FRigVMGraphExplorer_OnGetFunctions::CreateSP(this, &SRigVMEditorGraphExplorer::GetFunctions)
498 Записывает в Delegates.OnGetVariables значение FRigVMGraphExplorer_OnGetVariables::CreateSP(this, &SRigVMEditorGraphExplorer::GetVariables)
499 Записывает в Delegates.OnGetLocalVariables значение FRigVMGraphExplorer_OnGetVariables::CreateSP(this, &SRigVMEditorGraphExplorer::GetLocalVariables)
500 Записывает в Delegates.OnGetGraphDisplayName значение FRigVMGraphExplorer_OnGetGraphDisplayName::CreateSP(this, &SRigVMEditorGraphExplorer::GetGraphDisplayName)
501 Записывает в Delegates.OnGetEventDisplayName значение FRigVMGraphExplorer_OnGetEventDisplayName::CreateSP(this, &SRigVMEditorGraphExplorer::GetEventDisplayName)
502 Записывает в Delegates.OnGetGraphIcon значение FRigVMGraphExplorer_OnGetGraphIcon::CreateSP(this, &SRigVMEditorGraphExplorer::GetGraphIcon)
503 Записывает в Delegates.OnGetGraphTooltip значение FRigVMGraphExplorer_OnGetGraphTooltip::CreateSP(this, &SRigVMEditorGraphExplorer::GetGraphTooltip)
504 Записывает в Delegates.OnGraphClicked значение FRigVMGraphExplorer_OnGraphClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnGraphClicked)
505 Записывает в Delegates.OnEventClicked значение FRigVMGraphExplorer_OnEventClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnEventClicked)
506 Записывает в Delegates.OnFunctionClicked значение FRigVMGraphExplorer_OnFunctionClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnFunctionClicked)
507 Записывает в Delegates.OnVariableClicked значение FRigVMGraphExplorer_OnVariableClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnVariableClicked)
508 Записывает в Delegates.OnGraphDoubleClicked значение FRigVMGraphExplorer_OnGraphDoubleClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnGraphDoubleClicked)
509 Записывает в Delegates.OnEventDoubleClicked значение FRigVMGraphExplorer_OnEventDoubleClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnEventDoubleClicked)
510 Записывает в Delegates.OnFunctionDoubleClicked значение FRigVMGraphExplorer_OnFunctionDoubleClicked::CreateSP(this, &SRigVMEditorGraphExplorer::OnFunctionDoubleClicked)
511 Записывает в Delegates.OnCreateGraph значение FRigVMGraphExplorer_OnCreateGraph::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateGraph)
512 Записывает в Delegates.OnCreateFunction значение FRigVMGraphExplorer_OnCreateFunction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateFunction)
513 Записывает в Delegates.OnCreateVariable значение FRigVMGraphExplorer_OnCreateVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateVariable)
514 Записывает в Delegates.OnCreateLocalVariable значение FRigVMGraphExplorer_OnCreateVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnCreateLocalVariable)
515 Записывает в Delegates.OnRenameGraph значение FRigVMGraphExplorer_OnRenameGraph::CreateSP(this, &SRigVMEditorGraphExplorer::OnRenameGraph)
516 Записывает в Delegates.OnRenameFunction значение FRigVMGraphExplorer_OnRenameFunction::CreateSP(this, &SRigVMEditorGraphExplorer::OnRenameFunction)
517 Записывает в Delegates.OnCanRenameGraph значение FRigVMGraphExplorer_OnCanRenameGraph::CreateSP(this, &SRigVMEditorGraphExplorer::OnCanRenameGraph)
518 Записывает в Delegates.OnCanRenameFunction значение FRigVMGraphExplorer_OnCanRenameFunction::CreateSP(this, &SRigVMEditorGraphExplorer::OnCanRenameFunction)
519 Записывает в Delegates.OnRenameVariable значение FRigVMGraphExplorer_OnRenameVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnRenameVariable)
520 Записывает в Delegates.OnCanRenameVariable значение FRigVMGraphExplorer_OnCanRenameVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnCanRenameVariable)
521 Записывает в Delegates.OnSetFunctionCategory значение FRigVMGraphExplorer_OnSetFunctionCategory::CreateSP(this, &SRigVMEditorGraphExplorer::OnSetFunctionCategory)
522 Записывает в Delegates.OnGetFunctionCategory значение FRigVMGraphExplorer_OnGetFunctionCategory::CreateSP(this, &SRigVMEditorGraphExplorer::OnGetFunctionCategory)
523 Записывает в Delegates.OnGetFunctionTooltip значение FRigVMGraphExplorer_OnGetFunctionTooltip::CreateSP(this, &SRigVMEditorGraphExplorer::OnGetFunctionTooltip)
524 Записывает в Delegates.OnGetVariableTooltip значение FRigVMGraphExplorer_OnGetFunctionTooltip::CreateSP(this, &SRigVMEditorGraphExplorer::OnGetVariableTooltip)
525 Записывает в Delegates.OnSetVariableCategory значение FRigVMGraphExplorer_OnSetVariableCategory::CreateSP(this, &SRigVMEditorGraphExplorer::OnSetVariableCategory)
526 Записывает в Delegates.OnGetVariableCategory значение FRigVMGraphExplorer_OnGetVariableCategory::CreateSP(this, &SRigVMEditorGraphExplorer::OnGetVariableCategory)
527 Записывает в Delegates.OnRequestContextMenu значение FRigVMGraphExplorer_OnRequestContextMenu::CreateSP(this, &SRigVMEditorGraphExplorer::OnContextMenuOpening)
528 Записывает в Delegates.OnDragDetected значение FOnDragDetected::CreateSP(this, &SRigVMEditorGraphExplorer::OnDragDetected)
529 Записывает в Delegates.OnGetVariablePinType значение FRigVMGraphExplorer_OnGetVariablePinType::CreateSP(this, &SRigVMEditorGraphExplorer::OnGetVariablePinType)
530 Записывает в Delegates.OnSetVariablePinType значение FRigVMGraphExplorer_OnSetVariablePinType::CreateSP(this, &SRigVMEditorGraphExplorer::OnSetVariablePinType)
531 Записывает в Delegates.OnIsVariablePublic значение FRigVMGraphExplorer_OnIsVariablePublic::CreateSP(this, &SRigVMEditorGraphExplorer::OnIsVariablePublic)
532 Записывает в Delegates.OnToggleVariablePublic значение FRigVMGraphExplorer_OnToggleVariablePublic::CreateSP(this, &SRigVMEditorGraphExplorer::OnToggleVariablePublic)
533 Записывает в Delegates.OnIsFunctionFocused значение FRigVMGraphExplorer_OnIsFunctionFocused::CreateSP(this, &SRigVMEditorGraphExplorer::IsFunctionFocused)
534 Записывает в Delegates.OnGetCustomPinFilters значение FRigVMGraphExplorer_OnGetCustomPinFilters::CreateSP(this, &SRigVMEditorGraphExplorer::GetCustomPinFilters)
535 Записывает в Delegates.OnReorderVariable значение FRigVMGraphExplorer_OnReorderVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnReorderVariable)
536 Записывает в Delegates.OnReorderLocalVariable значение FRigVMGraphExplorer_OnReorderVariable::CreateSP(this, &SRigVMEditorGraphExplorer::OnReorderLocalVariable)
538 Вызывает SAssignNew(TreeView, SRigVMEditorGraphExplorerTreeView, SharedThis(this)) .RigTreeDelegates(Delegates)
543 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ AddNewMenu.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ FilterBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(false) .ContentPadding(0.f) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ ViewOptions.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TreeView.ToSharedRef() ] ]
602 Вызывает Refresh()
```

<a id="sym-741188"></a>

## SRigVMEditorGraphExplorer::CreateWidgets::__anon89d16bfb0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 490 · function

```
SRigVMEditorGraphExplorer::CreateWidgets::__anon89d16bfb0102(const FText& InFilterText)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [this]
490 Записывает в TreeView->FilterText значение InFilterText
490 Вызывает TreeView->RefreshTreeView()
```

<a id="sym-741189"></a>

## SRigVMEditorGraphExplorer::CreateAddNewMenuWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 606 · function

```
TSharedRef<SWidget> SRigVMEditorGraphExplorer::CreateAddNewMenuWidget()
```

AST · строки 606–613

```
608 Объявляет — FMenuBuilder MenuBuilder(/* bShouldCloseWindowAfterMenuSelection= */true, UICommandList);
610 Вызывает BuildAddNewMenu(MenuBuilder)
612 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741190"></a>

## SRigVMEditorGraphExplorer::BuildAddNewMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 616 · function

```
void SRigVMEditorGraphExplorer::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 616–628

```
618 Вызывает MenuBuilder.BeginSection("AddNewItem", LOCTEXT("AddOperations", "Add New"))
619 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().CreateGraph)
620 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().CreateFunction)
621 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().PasteFunction)
622 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().CreateVariable)
623 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().PasteVariable)
624 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().CreateLocalVariable)
625 Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().PasteLocalVariable)
627 Вызывает MenuBuilder.EndSection()
```

<a id="sym-741191"></a>

## SRigVMEditorGraphExplorer::GetRootGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 630 · function

```
TArray<const URigVMGraph * > SRigVMEditorGraphExplorer::GetRootGraphs() const
```

AST · строки 630–647

```
632 Объявляет — TArray<const URigVMGraph*> Graphs;
634 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
635 Если (!Editor)
637   Возвращает Graphs
640 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
641 Перебор — for (URigVMGraph* Graph : RigVMClient->GetModels())
643   Вызывает Graphs.Add(Graph)
646 Возвращает Graphs
```

<a id="sym-741192"></a>

## SRigVMEditorGraphExplorer::GetChildrenGraphs

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 649 · function

```
TArray<const URigVMGraph * > SRigVMEditorGraphExplorer::GetChildrenGraphs(const FString & InParentGraphPath) const
```

AST · строки 649–679

```
651 Объявляет — TArray<const URigVMGraph*> Children;
653 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
654 Если (!Editor)
656   Возвращает Children
659 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
660 Объявляет — URigVMGraph* ParentGraph = RigVMClient->GetModel(InParentGraphPath);
661 Если (!ParentGraph)
663   Возвращает Children
666 Объявляет — TArray<URigVMGraph*> ContainedGraphs = ParentGraph->GetContainedGraphs();
667 Вызывает Children.Reserve(ContainedGraphs.Num())
668 Перебор — for (URigVMGraph* Child : ContainedGraphs)
671   Если (URigVMAggregateNode* CollapseNode = Cast<URigVMAggregateNode>(Child->GetOuter()))
673     Переходит к следующей итерации — continue;
675   Вызывает Children.Add(Child)
678 Возвращает Children
```

<a id="sym-741193"></a>

## SRigVMEditorGraphExplorer::GetEventNodesInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 681 · function

```
TArray<URigVMNode * > SRigVMEditorGraphExplorer::GetEventNodesInGraph(const FString & InParentGraphPath) const
```

AST · строки 681–717

```
683 Объявляет — TArray<URigVMNode*> Events;
685 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
686 Если (!Editor)
688   Возвращает Events
691 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
692 Объявляет — URigVMGraph* ParentGraph = RigVMClient->GetModel(InParentGraphPath);
693 Если (!ParentGraph)
695   Возвращает Events
698 Если (!ParentGraph->IsTopLevelGraph())
700   Возвращает Events
703 Если (ParentGraph->IsA<URigVMFunctionLibrary>())
705   Возвращает Events
708 Перебор — for (URigVMNode* Node : ParentGraph->GetNodes())
710   Если (Node->IsEvent())
712     Вызывает Events.Add(Node)
716 Возвращает Events
```

<a id="sym-741194"></a>

## SRigVMEditorGraphExplorer::GetFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 719 · function

```
TArray<URigVMLibraryNode * > SRigVMEditorGraphExplorer::GetFunctions() const
```

AST · строки 719–736

```
721 Объявляет — TArray<URigVMLibraryNode*> Functions;
723 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
724 Если (!Editor)
726   Возвращает Functions
729 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
730 Если (URigVMFunctionLibrary* Library = RigVMClient->GetFunctionLibrary())
732   Возвращает Library->GetFunctions()
735 Возвращает Functions
```

<a id="sym-741195"></a>

## SRigVMEditorGraphExplorer::GetVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 738 · function

```
TArray<FRigVMGraphVariableDescription> SRigVMEditorGraphExplorer::GetVariables() const
```

AST · строки 738–748

```
740 Объявляет — TArray<FRigVMGraphVariableDescription> Variables;
741 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
742 Если (!Editor)
744   Возвращает Variables
747 Возвращает Editor->GetRigVMAssetInterface()->GetAssetVariables()
```

<a id="sym-741196"></a>

## SRigVMEditorGraphExplorer::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 750 · function

```
TArray<FRigVMGraphVariableDescription> SRigVMEditorGraphExplorer::GetLocalVariables() const
```

AST · строки 750–768

```
752 Объявляет — TArray<FRigVMGraphVariableDescription> Variables;
753 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
754 Если (!Editor)
756   Возвращает Variables
759 Если (FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface())
761   Если (URigVMGraph* Function = Blueprint->GetFocusedModel())
763     Возвращает Function->GetLocalVariables(false)
767 Возвращает Variables
```

<a id="sym-741197"></a>

## SRigVMEditorGraphExplorer::GetGraphDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 770 · function

```
FText SRigVMEditorGraphExplorer::GetGraphDisplayName(const FString & InGraphPath) const
```

AST · строки 770–793

```
772 Объявляет — FText DisplayName;
773 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
774 Если (!Editor)
776   Возвращает DisplayName
779 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
780 Если (const URigVMGraph* Graph = RigVMClient->GetModel(InGraphPath))
782   Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
783   Объявляет — FGraphDisplayInfo DisplayInfo;
784   Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(Graph))
786     Вызывает EdSchema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
789   Записывает в DisplayName значение DisplayInfo.DisplayName
792 Возвращает DisplayName
```

<a id="sym-741198"></a>

## SRigVMEditorGraphExplorer::GetEventDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 795 · function

```
FText SRigVMEditorGraphExplorer::GetEventDisplayName(const FString & InNodePath) const
```

AST · строки 795–811

```
797 Объявляет — FText DisplayName;
798 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
799 Если (!Editor)
801   Возвращает DisplayName
804 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
805 Если (const URigVMNode* Node = RigVMClient->FindNode(InNodePath))
807   Записывает в DisplayName значение FText::FromName(Node->GetEventName())
810 Возвращает DisplayName
```

<a id="sym-741199"></a>

## SRigVMEditorGraphExplorer::GetGraphIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 813 · function

```
const FSlateBrush * SRigVMEditorGraphExplorer::GetGraphIcon(const FString & InGraphPath) const
```

AST · строки 813–835

```
815 Объявляет — const FSlateBrush* Brush = nullptr;
816 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
817 Если (!Editor)
819   Возвращает Brush
822 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
823 Если (const URigVMGraph* Graph = RigVMClient->GetModel(InGraphPath))
825   Если (Graph->IsRootGraph())
827     Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_16x"))
829   Иначе
831     Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.SubGraph_16x"))
834 Возвращает nullptr
```

<a id="sym-741200"></a>

## SRigVMEditorGraphExplorer::GetGraphTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 837 · function

```
FText SRigVMEditorGraphExplorer::GetGraphTooltip(const FString & InGraphPath) const
```

AST · строки 837–865

```
839 Объявляет — FText Tooltip;
840 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
841 Если (!Editor)
843   Возвращает Tooltip
846 Объявляет — FRigVMEditorAssetInterfacePtr Asset = Editor->GetRigVMAssetInterface();
847 Объявляет — FRigVMClient* RigVMClient = Asset->GetRigVMClient();
848 Если (const URigVMGraph* Graph = RigVMClient->GetModel(InGraphPath))
850   Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
851   Объявляет — FGraphDisplayInfo DisplayInfo;
852   Если (UEdGraph* EdGraph = Asset->GetEdGraph(Graph))
854     Вызывает EdSchema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
856   Иначе
858     Вызывает ensure(false)
861   Записывает в Tooltip значение DisplayInfo.Tooltip
864 Возвращает Tooltip
```

<a id="sym-741201"></a>

## SRigVMEditorGraphExplorer::OnGraphClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 867 · function

```
void SRigVMEditorGraphExplorer::OnGraphClicked(const FString & InGraphPath)
```

AST · строки 867–897

```
869 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
870 Если (!Editor)
872   Завершает вызов без значения
875 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
876 Если (const URigVMGraph* Graph = RigVMClient->GetModel(InGraphPath))
878   Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
879   Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(Graph))
881     Объявляет — FGraphDisplayInfo DisplayInfo;
882     Объявляет — const UEdGraphSchema* Schema = EdGraph->GetSchema();
883     Вызывает check(Schema != nullptr)
884     Вызывает Schema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
885     Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
886       Если (TSharedPtr<SKismetInspector> KismetInspector = Editor->GetKismetInspector())
888         Вызывает KismetInspector->ShowDetailsForSingleObject(EdGraph, SKismetInspector::FShowDetailsOptions(DisplayInfo.PlainName))
891     Если (TSharedPtr<SRigVMDetailsInspector> RigVMInspector = Editor->GetRigVMInspector())
893       Вызывает RigVMInspector->ShowDetailsForSingleObject(EdGraph, SRigVMDetailsInspector::FShowDetailsOptions(DisplayInfo.PlainName))
```

<a id="sym-741202"></a>

## SRigVMEditorGraphExplorer::OnEventClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 899 · function

```
void SRigVMEditorGraphExplorer::OnEventClicked(const FString & InEventPath)
```

AST · строки 899–922

```
901 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
902 Если (!Editor)
904   Завершает вызов без значения
906 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
907   Если (TSharedPtr<SKismetInspector> KismetInspector = Editor->GetKismetInspector())
909     Если (KismetInspector.IsValid())
911       Вызывает KismetInspector->ShowDetailsForObjects(TArray<UObject*>())
915 Если (TSharedPtr<SRigVMDetailsInspector> RigVMInspector = Editor->GetRigVMInspector())
917   Если (RigVMInspector.IsValid())
919     Вызывает RigVMInspector->ShowDetailsForObjects(TArray<UObject*>())
```

<a id="sym-741203"></a>

## SRigVMEditorGraphExplorer::OnFunctionClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 924 · function

```
void SRigVMEditorGraphExplorer::OnFunctionClicked(const FString & InFunctionPath)
```

AST · строки 924–957

```
926 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
927 Если (!Editor)
929   Завершает вызов без значения
932 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
933 Если (URigVMFunctionLibrary* FunctionLibrary = RigVMClient->GetFunctionLibrary())
935   Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(*InFunctionPath))
937     Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
938     Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(FunctionNode->GetContainedGraph()))
940       Объявляет — FGraphDisplayInfo DisplayInfo;
941       Объявляет — const UEdGraphSchema* Schema = EdGraph->GetSchema();
942       Вызывает check(Schema != nullptr)
943       Вызывает Schema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
944       Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
945         Если (TSharedPtr<SKismetInspector> KismetInspector = Editor->GetKismetInspector())
947           Вызывает KismetInspector->ShowDetailsForSingleObject(EdGraph, SKismetInspector::FShowDetailsOptions(DisplayInfo.PlainName))
950       Если (TSharedPtr<SRigVMDetailsInspector> RigVMInspector = Editor->GetRigVMInspector())
952         Вызывает RigVMInspector->ShowDetailsForSingleObject(EdGraph, SRigVMDetailsInspector::FShowDetailsOptions(DisplayInfo.PlainName))
```

<a id="sym-741204"></a>

## SRigVMEditorGraphExplorer::OnVariableClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 959 · function

```
void SRigVMEditorGraphExplorer::OnVariableClicked(const FRigVMExplorerElementKey & InVariable)
```

AST · строки 959–1000

```
961 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
962 Если (!Editor)
964   Завершает вызов без значения
967 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
968 Если (InVariable.Type == ERigVMExplorerElementType::Variable)
970   Объявляет — FProperty* Prop = Blueprint->FindGeneratedPropertyByName(*InVariable.Name);
971   Объявляет — UPropertyWrapper* PropWrap = (Prop ? Prop->GetUPropertyWrapper() : nullptr);
972   Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
973     Если (TSharedPtr<SKismetInspector> KismetInspector = Editor->GetKismetInspector())
975       Объявляет — SKismetInspector::FShowDetailsOptions Options(FText::FromString(InVariable.Name));
976       Записывает в Options.bForceRefresh значение true
977       Если (KismetInspector.IsValid())
979         Вызывает KismetInspector->ShowDetailsForSingleObject(PropWrap, Options)
983   Если (TSharedPtr<SRigVMDetailsInspector> RigVMInspector = Editor->GetRigVMInspector())
985     Объявляет — SRigVMDetailsInspector::FShowDetailsOptions Options(FText::FromString(InVariable.Name));
986     Записывает в Options.bForceRefresh значение true
988     Если (RigVMInspector.IsValid())
990       Вызывает RigVMInspector->ShowDetailsForSingleObject(PropWrap, Options)
994 Иначе
994   Если (InVariable.Type == ERigVMExplorerElementType::LocalVariable)
996     Объявляет — URigVMGraph* Graph = Blueprint->GetFocusedModel();
997     Объявляет — UEdGraph* EdGraph = Blueprint->GetEdGraph(Graph);
998     Вызывает Editor->SelectLocalVariable(EdGraph, *InVariable.Name)
```

<a id="sym-741205"></a>

## SRigVMEditorGraphExplorer::OnGraphDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1002 · function

```
void SRigVMEditorGraphExplorer::OnGraphDoubleClicked(const FString & InGraphPath)
```

AST · строки 1002–1019

```
1004 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1005 Если (!Editor)
1007   Завершает вызов без значения
1010 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
1011 Если (const URigVMGraph* Graph = RigVMClient->GetModel(InGraphPath))
1013   Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
1014   Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(Graph))
1016     Вызывает Editor->JumpToHyperlink(EdGraph)
```

<a id="sym-741206"></a>

## SRigVMEditorGraphExplorer::OnEventDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1021 · function

```
void SRigVMEditorGraphExplorer::OnEventDoubleClicked(const FString & InEventPath)
```

AST · строки 1021–1036

```
1023 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1024 Если (!Editor)
1026   Завершает вызов без значения
1029 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1030 Объявляет — FRigVMClient* RigVMClient = Blueprint->GetRigVMClient();
1032 Если (const URigVMNode* ModelNode = RigVMClient->FindNode(InEventPath))
1034   Вызывает Blueprint->OnRequestJumpToHyperlink().Execute(ModelNode)
```

<a id="sym-741207"></a>

## SRigVMEditorGraphExplorer::OnFunctionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1037 · function

```
void SRigVMEditorGraphExplorer::OnFunctionDoubleClicked(const FString & InFunctionPath)
```

AST · строки 1037–1057

```
1039 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1040 Если (!Editor)
1042   Завершает вызов без значения
1045 Объявляет — FRigVMClient* RigVMClient = Editor->GetRigVMAssetInterface()->GetRigVMClient();
1046 Если (URigVMFunctionLibrary* FunctionLibrary = RigVMClient->GetFunctionLibrary())
1048   Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(*InFunctionPath))
1050     Объявляет — const URigVMEdGraphSchema* EdSchema = GetDefault<URigVMEdGraphSchema>();
1051     Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(FunctionNode->GetContainedGraph()))
1053       Вызывает Editor->JumpToHyperlink(EdGraph)
```

<a id="sym-741208"></a>

## SRigVMEditorGraphExplorer::OnSetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1059 · function

```
bool SRigVMEditorGraphExplorer::OnSetFunctionCategory(const FString & InFunctionPath,const FString & InCategory)
```

AST · строки 1059–1083

```
1061 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1062 Если (!Editor.IsValid())
1064   Возвращает false
1067 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetFunctionCategory", "Set Function Category"));
1069 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1070 Если (URigVMFunctionLibrary* Library = Editor->GetRigVMAssetInterface()->GetLocalFunctionLibrary())
1072   Если (URigVMLibraryNode* Function = Library->FindFunction(*InFunctionPath))
1074     Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(Function->GetContainedGraph()))
1076       Вызывает Schema->TrySetGraphCategory(EdGraph, FText::FromString(InCategory))
1077       Возвращает true
1082 Возвращает false
```

<a id="sym-741209"></a>

## SRigVMEditorGraphExplorer::OnGetFunctionCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1085 · function

```
FString SRigVMEditorGraphExplorer::OnGetFunctionCategory(const FString & InFunctionPath) const
```

AST · строки 1085–1102

```
1087 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1088 Если (!Editor.IsValid())
1090   Возвращает FString()
1093 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1094 Если (URigVMFunctionLibrary* Library = Editor->GetRigVMAssetInterface()->GetLocalFunctionLibrary())
1096   Если (URigVMLibraryNode* Function = Library->FindFunction(*InFunctionPath))
1098     Возвращает Function->GetNodeCategory()
1101 Возвращает FString()
```

<a id="sym-741210"></a>

## SRigVMEditorGraphExplorer::OnGetFunctionTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1104 · function

```
FText SRigVMEditorGraphExplorer::OnGetFunctionTooltip(const FString & InFunctionPath) const
```

AST · строки 1104–1121

```
1106 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1107 Если (!Editor.IsValid())
1109   Возвращает FText()
1112 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1113 Если (URigVMFunctionLibrary* Library = Editor->GetRigVMAssetInterface()->GetLocalFunctionLibrary())
1115   Если (URigVMLibraryNode* Function = Library->FindFunction(*InFunctionPath))
1117     Возвращает Function->GetToolTipText()
1120 Возвращает FText()
```

<a id="sym-741211"></a>

## SRigVMEditorGraphExplorer::OnGetVariableTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1123 · function

```
FText SRigVMEditorGraphExplorer::OnGetVariableTooltip(const FString & InVariable) const
```

AST · строки 1123–1132

```
1125 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1126 Если (!Editor.IsValid())
1128   Возвращает FText()
1131 Возвращает Editor->GetRigVMAssetInterface()->GetVariableTooltip(*InVariable)
```

<a id="sym-741212"></a>

## SRigVMEditorGraphExplorer::OnSetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1134 · function

```
bool SRigVMEditorGraphExplorer::OnSetVariableCategory(const FString & InVariable,const FString & InCategory)
```

AST · строки 1134–1145

```
1136 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1137 Если (!Editor.IsValid())
1139   Возвращает false
1142 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetVariableCategory", "Set Variable Category"));
1143 Вызывает Editor->GetRigVMAssetInterface()->SetVariableCategory(*InVariable, InCategory)
1144 Возвращает true
```

<a id="sym-741213"></a>

## SRigVMEditorGraphExplorer::OnGetVariableCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1147 · function

```
FString SRigVMEditorGraphExplorer::OnGetVariableCategory(const FString & InVariable) const
```

AST · строки 1147–1156

```
1149 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1150 Если (!Editor.IsValid())
1152   Возвращает FString()
1155 Возвращает Editor->GetRigVMAssetInterface()->GetVariableCategory(*InVariable)
```

<a id="sym-741214"></a>

## SRigVMEditorGraphExplorer::OnGetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1158 · function

```
FEdGraphPinType SRigVMEditorGraphExplorer::OnGetVariablePinType(const FRigVMExplorerElementKey & InVariable)
```

AST · строки 1158–1192

```
1160 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1161 Если (!Editor.IsValid())
1163   Возвращает FEdGraphPinType()
1166 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1167 Если (InVariable.Type == ERigVMExplorerElementType::Variable)
1169   Перебор — for (FRigVMGraphVariableDescription& Variable : Blueprint->GetAssetVariables())
1171     Если (Variable.Name == *InVariable.Name)
1173       Возвращает RigVMTypeUtils::PinTypeFromRigVMVariableDescription(Variable)
1177 Иначе
1177   Если (InVariable.Type == ERigVMExplorerElementType::LocalVariable)
1179     Если (URigVMGraph* Function = Blueprint->GetFocusedModel())
1181       Перебор — for (FRigVMGraphVariableDescription& Variable : Function->GetLocalVariables())
1183         Если (Variable.Name == *InVariable.Name)
1185           Возвращает RigVMTypeUtils::PinTypeFromRigVMVariableDescription(Variable)
1191 Возвращает FEdGraphPinType()
```

<a id="sym-741215"></a>

## SRigVMEditorGraphExplorer::OnSetVariablePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1194 · function

```
bool SRigVMEditorGraphExplorer::OnSetVariablePinType(const FRigVMExplorerElementKey & InVariable,const FEdGraphPinType & InType)
```

AST · строки 1194–1239

```
1196 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1197 Если (!Editor.IsValid())
1199   Возвращает false
1202 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1204 Если (InVariable.Type == ERigVMExplorerElementType::Variable)
1206   Перебор — for (FRigVMGraphVariableDescription& Variable : Blueprint->GetAssetVariables())
1208     Если (Variable.Name == *InVariable.Name)
1210       Объявляет — FString CPPType;
1211       Объявляет — UObject* CPPTypeObject = nullptr;
1212       Вызывает RigVMTypeUtils::CPPTypeFromPinType(InType, CPPType, &CPPTypeObject)
1213       Вызывает Blueprint->ChangeMemberVariableType(*InVariable.Name, CPPType, Variable.bPublic)
1214       Вызывает SetLastPinTypeUsed(InType)
1215       Вызывает Refresh()
1216       Возвращает true
1220 Иначе
1220   Если (InVariable.Type == ERigVMExplorerElementType::LocalVariable)
1222     Если (URigVMGraph* Function = Blueprint->GetFocusedModel())
1224       Если (URigVMController* Controller = Blueprint->GetRigVMClient()->GetController(Function))
1226         Объявляет — FString NewCPPType;
1227         Объявляет — UObject* NewCPPTypeObject = nullptr;
1228         Вызывает RigVMTypeUtils::CPPTypeFromPinType(InType, NewCPPType, &NewCPPTypeObject)
1229         Вызывает Controller->SetLocalVariableType(*InVariable.Name, NewCPPType, NewCPPTypeObject, true, true)
1230         Вызывает SetLastPinTypeUsed(InType)
1231         Вызывает Refresh()
1232         Вызывает Editor->SelectLocalVariable(Blueprint->GetEdGraph(Function), *InVariable.Name)
1233         Возвращает true
1238 Возвращает false
```

<a id="sym-741216"></a>

## SRigVMEditorGraphExplorer::OnIsVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1241 · function

```
bool SRigVMEditorGraphExplorer::OnIsVariablePublic(const FString & InVariableName) const
```

AST · строки 1241–1256

```
1243 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1244 Если (!Editor.IsValid())
1246   Возвращает false
1249 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1250 Если (const FProperty* Property = Blueprint->FindGeneratedPropertyByName(*InVariableName))
1252   Возвращает !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance)
1255 Возвращает false
```

<a id="sym-741217"></a>

## SRigVMEditorGraphExplorer::OnToggleVariablePublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1258 · function

```
bool SRigVMEditorGraphExplorer::OnToggleVariablePublic(const FString & InVariableName) const
```

AST · строки 1258–1273

```
1260 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1261 Если (!Editor.IsValid())
1263   Возвращает false
1266 Если (FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface())
1269   Объявляет — const bool bVariableIsExposed = OnIsVariablePublic(InVariableName);
1270   Вызывает Blueprint->SetVariablePublic(*InVariableName, !bVariableIsExposed)
1272 Возвращает true
```

<a id="sym-741218"></a>

## SRigVMEditorGraphExplorer::IsFunctionFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1275 · function

```
bool SRigVMEditorGraphExplorer::IsFunctionFocused() const
```

AST · строки 1275–1294

```
1277 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1278 Если (!Editor.IsValid())
1280   Возвращает false
1283 Если (URigVMGraph* Graph = Editor->GetRigVMAssetInterface()->GetFocusedModel())
1285   Если (URigVMCollapseNode* FunctionNode = Cast<URigVMCollapseNode>(Graph->GetOuter()))
1287     Если (URigVMFunctionLibrary* Library = Cast<URigVMFunctionLibrary>(FunctionNode->GetOuter()))
1289       Возвращает true
1293 Возвращает false
```

<a id="sym-741219"></a>

## SRigVMEditorGraphExplorer::GetCustomPinFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1296 · function

```
TArray<TSharedPtr<IPinTypeSelectorFilter>> SRigVMEditorGraphExplorer::GetCustomPinFilters() const
```

AST · строки 1296–1304

```
1298 Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> CustomPinTypeFilters;
1299 Если (RigVMEditor.IsValid())
1301   Вызывает RigVMEditor.Pin()->GetPinTypeSelectorFilters(CustomPinTypeFilters)
1303 Возвращает CustomPinTypeFilters
```

<a id="sym-741220"></a>

## SRigVMEditorGraphExplorer::OnContextMenuOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1306 · function

```
TSharedPtr<SWidget> SRigVMEditorGraphExplorer::OnContextMenuOpening()
```

AST · строки 1306–1406

```
1308 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1309 Если (!Editor.IsValid() || !TreeView.IsValid())
1312   Возвращает TSharedPtr<SWidget>()
1315 Объявляет — FMenuBuilder MenuBuilder(/*Close after selection*/true, UICommandList);
1317 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1319 Если (Selection.Num() == 1)
1321   Объявляет — const FText FindReferencesLabel = LOCTEXT("FindReferencesLabel", "Find References");
1322   Объявляет — const FText FindReferencesTooltip = LOCTEXT("FindReferencesTooltip", "Options for finding references to class members");
1324   Выбор ветви — switch (Selection[0].Type)
1326     Ветка ERigVMExplorerElementType::Section
1328       Объявляет — const ERigVMGraphExplorerSectionType SectionType = TreeView->GetSectionType(Selection[0]);
1329       Если (SectionType == ERigVMGraphExplorerSectionType::Functions)
1331         Вызывает MenuBuilder.BeginSection("BasicOperations")
1332         Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedFunctions)
1333         Вызывает MenuBuilder.EndSection()
1335       Иначе
1335         Если (SectionType == ERigVMGraphExplorerSectionType::Variables || SectionType == ERigVMGraphExplorerSectionType::LocalVariables)
1338           Вызывает MenuBuilder.BeginSection("BasicOperations")
1339           Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedVariables)
1340           Вызывает MenuBuilder.EndSection()
1343       Выходит из ближайшего цикла или switch — break;
1345     Ветка ERigVMExplorerElementType::Graph
1347       Вызывает MenuBuilder.BeginSection("BasicOperations")
1348       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().OpenGraph)
1349       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().OpenGraphInNewTab)
1350       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
1351       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().FindReferences)
1352       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1353       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1354       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1355       Вызывает MenuBuilder.EndSection()
1356       Выходит из ближайшего цикла или switch — break;
1358     Ветка ERigVMExplorerElementType::Event
1360       Возвращает nullptr
1362     Ветка ERigVMExplorerElementType::Function
1364       Вызывает MenuBuilder.BeginSection("BasicOperations")
1365       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().OpenGraph)
1366       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().OpenGraphInNewTab)
1367       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
1368       Вызывает MenuBuilder.AddSubMenu( FindReferencesLabel, FindReferencesTooltip, FNewMenuDelegate::CreateStatic(&FRigVMEditorCommands::BuildFindReferencesMenu))
1372       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1373       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1374       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1375       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().AddFunctionVariant)
1376       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedFunctions)
1377       Вызывает MenuBuilder.EndSection()
1378       Выходит из ближайшего цикла или switch — break;
1380     Ветка ERigVMExplorerElementType::Variable
1381     Ветка ERigVMExplorerElementType::LocalVariable
1383       Вызывает MenuBuilder.BeginSection("BasicOperations")
1384       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
1385       Вызывает MenuBuilder.AddSubMenu( FindReferencesLabel, FindReferencesTooltip, FNewMenuDelegate::CreateStatic(&FRigVMEditorCommands::BuildFindReferencesMenu))
1389       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1390       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1391       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1392       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1393       Вызывает MenuBuilder.AddMenuEntry(FRigVMEditorGraphExplorerCommands::Get().RemoveUnusedVariables)
1394       Вызывает MenuBuilder.EndSection()
1395       Выходит из ближайшего цикла или switch — break;
1400 Иначе
1402   Вызывает BuildAddNewMenu(MenuBuilder)
1405 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741221"></a>

## SRigVMEditorGraphExplorer::OnDragDetected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1408 · function

```
FReply SRigVMEditorGraphExplorer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1408–1421

```
1410 Объявляет — TArray<FRigVMExplorerElementKey> DraggedElements = TreeView->GetSelectedKeys();
1411 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && DraggedElements.Num() > 0)
1413   Если (RigVMEditor.IsValid() && DraggedElements.Num() == 1)
1415     Объявляет — TSharedRef<FRigVMGraphExplorerDragDropOp> DragDropOp = FRigVMGraphExplorerDragDropOp::New(MoveTemp(DraggedElements[0]), RigVMEditor.Pin()->GetRigVMAssetInterface());
1416     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1420 Возвращает FReply::Unhandled()
```

<a id="sym-741222"></a>

## SRigVMEditorGraphExplorer::OnCopy

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1423 · function

```
void SRigVMEditorGraphExplorer::OnCopy()
```

AST · строки 1423–1494

```
1425 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1426 Если (!Editor)
1428   Завершает вызов без значения
1430 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1431 Если (Selection.Num() != 1)
1433   Завершает вызов без значения
1436 Если (Selection[0].Type != ERigVMExplorerElementType::Function && Selection[0].Type != ERigVMExplorerElementType::Variable && Selection[0].Type != ERigVMExplorerElementType::LocalVariable)
1438   Завершает вызов без значения
1441 Объявляет — FString OutputString;
1442 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1443 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1445 Выбор ветви — switch (Selection[0].Type)
1447   Ветка ERigVMExplorerElementType::Function
1449     Если (URigVMFunctionLibrary* FunctionLibrary = Blueprint->GetLocalFunctionLibrary())
1451       Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(*Selection[0].Name))
1453         Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(FunctionNode->GetContainedGraph()))
1455           Вызывает Blueprint->ExportGraphToText(EdGraph, OutputString)
1459     Выходит из ближайшего цикла или switch — break;
1461   Ветка ERigVMExplorerElementType::Variable
1463     Записывает в OutputString значение Blueprint->OnCopyVariable(*Selection[0].Name)
1464     Выходит из ближайшего цикла или switch — break;
1466   Ветка ERigVMExplorerElementType::LocalVariable
1468     Если (URigVMGraph* Graph = Blueprint->GetFocusedModel())
1470       Если (const UEdGraph* FocusedGraph = Blueprint->GetEdGraph(Graph))
1472         Объявляет — TArray<FBPVariableDescription> LocalVariables;
1473         Вызывает Schema->GetLocalVariables(FocusedGraph, LocalVariables)
1474         Перебор — for (const FBPVariableDescription& VariableDescription : LocalVariables)
1476           Если (VariableDescription.VarName == *Selection[0].Name)
1478             Вызывает FBPVariableDescription::StaticStruct()->ExportText(OutputString, &VariableDescription, &VariableDescription, nullptr, 0, nullptr, false)
1479             Записывает в OutputString значение TEXT("BPVar") + OutputString
1480             Выходит из ближайшего цикла или switch — break;
1485     Выходит из ближайшего цикла или switch — break;
1490 Если (!OutputString.IsEmpty())
1492   Вызывает FPlatformApplicationMisc::ClipboardCopy(OutputString.GetCharArray().GetData())
```

<a id="sym-741223"></a>

## SRigVMEditorGraphExplorer::CanCopy

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1496 · function

```
bool SRigVMEditorGraphExplorer::CanCopy() const
```

AST · строки 1496–1507

```
1498 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1499 Если (Selection.Num() == 1)
1501   Если (Selection[0].Type == ERigVMExplorerElementType::Function || Selection[0].Type == ERigVMExplorerElementType::Variable || Selection[0].Type == ERigVMExplorerElementType::LocalVariable)
1503     Возвращает true
1506 Возвращает false
```

<a id="sym-741224"></a>

## SRigVMEditorGraphExplorer::OnCut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1509 · function

```
void SRigVMEditorGraphExplorer::OnCut()
```

AST · строки 1509–1513

```
1511 Вызывает OnCopy()
1512 Вызывает OnDeleteEntry()
```

<a id="sym-741225"></a>

## SRigVMEditorGraphExplorer::CanCut

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1515 · function

```
bool SRigVMEditorGraphExplorer::CanCut() const
```

AST · строки 1515–1518

```
1517 Возвращает CanCopy() && CanDeleteEntry()
```

<a id="sym-741226"></a>

## SRigVMEditorGraphExplorer::OnDuplicate

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1520 · function

```
void SRigVMEditorGraphExplorer::OnDuplicate()
```

AST · строки 1520–1524

```
1522 Вызывает OnCopy()
1523 Вызывает OnPasteGeneric()
```

<a id="sym-741227"></a>

## SRigVMEditorGraphExplorer::CanDuplicate

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1526 · function

```
bool SRigVMEditorGraphExplorer::CanDuplicate() const
```

AST · строки 1526–1552

```
1528 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1529 Если (!Editor)
1531   Возвращает false
1534 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1535 Если (Selection.Num() != 1)
1537   Возвращает false
1540 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1541 Выбор ветви — switch (Selection[0].Type)
1543   Ветка ERigVMExplorerElementType::Function
1544   Ветка ERigVMExplorerElementType::Variable
1545   Ветка ERigVMExplorerElementType::LocalVariable
1547     Возвращает true
1551 Возвращает false
```

<a id="sym-741228"></a>

## SRigVMEditorGraphExplorer::OnPasteGeneric

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1554 · function

```
void SRigVMEditorGraphExplorer::OnPasteGeneric()
```

AST · строки 1554–1586

```
1556 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
1557 Если (Selected.Num() == 1)
1559   Если (Selected[0].Type == ERigVMExplorerElementType::Variable && CanPasteVariable())
1561     Вызывает OnPasteVariable()
1562     Завершает вызов без значения
1564   Если (Selected[0].Type == ERigVMExplorerElementType::LocalVariable && CanPasteLocalVariable())
1566     Вызывает OnPasteLocalVariable()
1567     Завершает вызов без значения
1574 Если (CanPasteVariable())
1576   Вызывает OnPasteVariable()
1578 Иначе
1578   Если (CanPasteLocalVariable())
1580     Вызывает OnPasteLocalVariable()
1582   Иначе
1582     Если (CanPasteFunction())
1584       Вызывает OnPasteFunction()
```

<a id="sym-741229"></a>

## SRigVMEditorGraphExplorer::CanPasteGeneric

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1588 · function

```
bool SRigVMEditorGraphExplorer::CanPasteGeneric() const
```

AST · строки 1588–1593

```
1590 Возвращает CanPasteVariable() || CanPasteLocalVariable() || CanPasteFunction()
```

<a id="sym-741230"></a>

## SRigVMEditorGraphExplorer::OnPasteFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1595 · function

```
void SRigVMEditorGraphExplorer::OnPasteFunction()
```

AST · строки 1595–1607

```
1597 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1598 Если (!Editor)
1600   Завершает вызов без значения
1603 Объявляет — FString ClipboardText;
1604 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1606 Вызывает Editor->GetRigVMAssetInterface()->TryImportGraphFromText(ClipboardText)
```

<a id="sym-741231"></a>

## SRigVMEditorGraphExplorer::CanPasteFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1609 · function

```
bool SRigVMEditorGraphExplorer::CanPasteFunction() const
```

AST · строки 1609–1621

```
1611 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1612 Если (!Editor)
1614   Возвращает false
1617 Объявляет — FString ClipboardText;
1618 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1620 Возвращает Editor->GetRigVMAssetInterface()->CanImportGraphFromText(ClipboardText)
```

<a id="sym-741232"></a>

## SRigVMEditorGraphExplorer::OnPasteVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1623 · function

```
void SRigVMEditorGraphExplorer::OnPasteVariable()
```

AST · строки 1623–1636

```
1625 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1626 Если (!Editor)
1628   Завершает вызов без значения
1630 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1632 Объявляет — FString ClipboardText;
1633 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1634 Вызывает Blueprint->OnPasteVariable(ClipboardText)
1635 Вызывает Refresh()
```

<a id="sym-741233"></a>

## SRigVMEditorGraphExplorer::CanPasteVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1638 · function

```
bool SRigVMEditorGraphExplorer::CanPasteVariable() const
```

AST · строки 1638–1670

```
1640 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1641 Если (!Editor)
1643   Возвращает false
1646 Объявляет — FString ClipboardText;
1647 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1648 Если (ClipboardText.StartsWith(TEXT("BPVar"), ESearchCase::CaseSensitive))
1650   Объявляет — FBPVariableDescription Description;
1651   Объявляет — FStringOutputDevice Errors;
1652   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(TEXT("BPVar"));
1653   Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, 0, &Errors, FBPVariableDescription::StaticStruct()->GetName())
1655   Возвращает Errors.IsEmpty()
1658 Если (ClipboardText.StartsWith(TEXT("RigVMVar"), ESearchCase::CaseSensitive))
1660   Объявляет — FRigVMGraphVariableDescription Description;
1662   Объявляет — FStringOutputDevice Errors;
1663   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(TEXT("RigVMVar"));
1664   Вызывает FRigVMGraphVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, 0, &Errors, FRigVMGraphVariableDescription::StaticStruct()->GetName())
1666   Возвращает Errors.IsEmpty()
1669 Возвращает false
```

<a id="sym-741234"></a>

## SRigVMEditorGraphExplorer::OnPasteLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1672 · function

```
void SRigVMEditorGraphExplorer::OnPasteLocalVariable()
```

AST · строки 1672–1719

```
1674 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1675 Если (!Editor)
1677   Завершает вызов без значения
1679 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1681 Объявляет — FString ClipboardText;
1682 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1683 Если (!ensure(ClipboardText.StartsWith(TEXT("BPVar"), ESearchCase::CaseSensitive) || ClipboardText.StartsWith(TEXT("RigVMVar"), ESearchCase::CaseSensitive)))
1686   Завершает вызов без значения
1689 Если (ClipboardText.StartsWith(TEXT("BPVar"), ESearchCase::CaseSensitive))
1691   Объявляет — FStringOutputDevice Errors;
1692   Объявляет — FBPVariableDescription Description;
1693   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(TEXT("BPVar"));
1694   Вызывает FBPVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, PPF_None, &Errors, FBPVariableDescription::StaticStruct()->GetName())
1695   Если (Errors.IsEmpty())
1697     Вызывает Editor->OnPasteNewLocalVariable(Description)
1698     Вызывает Refresh()
1701 Иначе
1703   Объявляет — FStringOutputDevice Errors;
1704   Объявляет — FRigVMGraphVariableDescription Description;
1705   Объявляет — const TCHAR* Import = ClipboardText.GetCharArray().GetData() + FCString::Strlen(TEXT("RigVMVar"));
1706   Вызывает FRigVMGraphVariableDescription::StaticStruct()->ImportText(Import, &Description, nullptr, PPF_None, &Errors, FRigVMGraphVariableDescription::StaticStruct()->GetName())
1707   Если (Errors.IsEmpty())
1709     Если (URigVMGraph* FocusedGraph = Editor->GetFocusedModel())
1711       Если (URigVMController* Controller = Blueprint->GetRigVMClient()->GetController(FocusedGraph))
1713         Вызывает Controller->AddLocalVariable(Description.Name, Description.CPPType, Description.CPPTypeObject, Description.DefaultValue, true, true)
1716     Вызывает Refresh()
```

<a id="sym-741235"></a>

## SRigVMEditorGraphExplorer::CanPasteLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1721 · function

```
bool SRigVMEditorGraphExplorer::CanPasteLocalVariable() const
```

Возвращает результат CanPasteVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1724

```
1723 Возвращает CanPasteVariable()
```

<a id="sym-741236"></a>

## SRigVMEditorGraphExplorer::OnToggleShowEmptySections

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1726 · function

```
void SRigVMEditorGraphExplorer::OnToggleShowEmptySections()
```

AST · строки 1726–1732

```
1729 Записывает в bShowEmptySections значение !bShowEmptySections
1731 Вызывает Refresh()
```

<a id="sym-741237"></a>

## SRigVMEditorGraphExplorer::IsShowingEmptySections

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1735 · function

```
bool SRigVMEditorGraphExplorer::IsShowingEmptySections() const
```

AST · строки 1735–1738

```
1737 Возвращает bShowEmptySections
```

<a id="sym-741238"></a>

## SRigVMEditorGraphExplorer::OnOpenGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1741 · function

```
void SRigVMEditorGraphExplorer::OnOpenGraph(bool bOnNewTab)
```

AST · строки 1741–1764

```
1743 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1745 Если (Editor)
1747   Объявляет — UEdGraph* GraphToOpen = nullptr;
1748   Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1749   Если (Selection.Num() == 1 && Selection[0].Type == ERigVMExplorerElementType::Graph)
1751     Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1752     Записывает в GraphToOpen значение Editor->GetRigVMAssetInterface()->GetEdGraph(Selection[0].Name)
1755   Если (GraphToOpen)
1757     Объявляет — const FDocumentTracker::EOpenDocumentCause Cause =bOnNewTab ? FDocumentTracker::ForceOpenNewDocument : FDocumentTracker::OpenNewDocument;
1761     Вызывает Editor->OpenDocument(GraphToOpen, Cause)
```

<a id="sym-741239"></a>

## SRigVMEditorGraphExplorer::CanOpenGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1767 · function

```
bool SRigVMEditorGraphExplorer::CanOpenGraph() const
```

AST · строки 1767–1771

```
1769 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1770 Возвращает RigVMEditor.IsValid() && Selection.Num() == 1 && Selection[0].Type == ERigVMExplorerElementType::Graph
```

<a id="sym-741240"></a>

## SRigVMEditorGraphExplorer::OnCreateGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1774 · function

```
void SRigVMEditorGraphExplorer::OnCreateGraph()
```

AST · строки 1774–1781

```
1776 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1777 Если (Editor)
1779   Вызывает Editor->OnNewDocumentClicked(FRigVMEditorBase::CGT_NewEventGraph)
```

<a id="sym-741241"></a>

## SRigVMEditorGraphExplorer::CanCreateGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1784 · function

```
bool SRigVMEditorGraphExplorer::CanCreateGraph() const
```

AST · строки 1784–1793

```
1786 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1787 Если (Editor)
1789   Возвращает Editor->InEditingMode()
1792 Возвращает false
```

<a id="sym-741242"></a>

## SRigVMEditorGraphExplorer::OnCreateFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1795 · function

```
void SRigVMEditorGraphExplorer::OnCreateFunction()
```

AST · строки 1795–1802

```
1797 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1798 Если (Editor)
1800   Вызывает Editor->OnNewDocumentClicked(FRigVMEditorBase::CGT_NewFunctionGraph)
```

<a id="sym-741243"></a>

## SRigVMEditorGraphExplorer::CanCreateFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1804 · function

```
bool SRigVMEditorGraphExplorer::CanCreateFunction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1804–1807

```
1806 Возвращает true
```

<a id="sym-741244"></a>

## SRigVMEditorGraphExplorer::OnCreateVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1809 · function

```
void SRigVMEditorGraphExplorer::OnCreateVariable()
```

AST · строки 1809–1816

```
1811 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1812 Если (Editor)
1814   Вызывает Editor->OnAddNewVariable()
```

<a id="sym-741245"></a>

## SRigVMEditorGraphExplorer::CanCreateVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1818 · function

```
bool SRigVMEditorGraphExplorer::CanCreateVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1818–1821

```
1820 Возвращает true
```

<a id="sym-741246"></a>

## SRigVMEditorGraphExplorer::OnCreateLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1823 · function

```
void SRigVMEditorGraphExplorer::OnCreateLocalVariable()
```

AST · строки 1823–1833

```
1825 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1826 Если (!Editor)
1828   Завершает вызов без значения
1831 Вызывает Editor->OnAddNewLocalVariable()
1832 Записывает в bNeedsRefresh значение true
```

<a id="sym-741247"></a>

## SRigVMEditorGraphExplorer::CanCreateLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1835 · function

```
bool SRigVMEditorGraphExplorer::CanCreateLocalVariable() const
```

AST · строки 1835–1844

```
1837 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1838 Если (!Editor)
1840   Возвращает false
1843 Возвращает Editor->CanAddNewLocalVariable()
```

<a id="sym-741248"></a>

## SRigVMEditorGraphExplorer::OnAddFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1846 · function

```
void SRigVMEditorGraphExplorer::OnAddFunctionVariant()
```

AST · строки 1846–1871

```
1848 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1850 Если (!Editor)
1852   Завершает вызов без значения
1855 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
1856 Если (Selected.Num() != 1 || Selected[0].Type != ERigVMExplorerElementType::Function)
1858   Завершает вызов без значения
1861 Если (URigVMFunctionLibrary* FunctionLibrary = Editor->GetRigVMAssetInterface()->GetLocalFunctionLibrary())
1863   Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(*Selected[0].Name))
1865     Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(FunctionNode->GetContainedGraph()))
1867       Вызывает Editor->AddNewFunctionVariant(EdGraph)
```

<a id="sym-741249"></a>

## SRigVMEditorGraphExplorer::CanAddFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1873 · function

```
bool SRigVMEditorGraphExplorer::CanAddFunctionVariant() const
```

AST · строки 1873–1889

```
1875 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1877 Если (!Editor)
1879   Возвращает false
1882 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
1883 Если (Selected.Num() != 1 || Selected[0].Type != ERigVMExplorerElementType::Function)
1885   Возвращает false
1888 Возвращает true
```

<a id="sym-741250"></a>

## SRigVMEditorGraphExplorer::OnDeleteEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1891 · function

```
void SRigVMEditorGraphExplorer::OnDeleteEntry()
```

AST · строки 1891–1950

```
1893 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1895 Если (Editor)
1897   Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
1898   Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
1899   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
1900   Перебор — for (const FRigVMExplorerElementKey& Key : Selected)
1902     Выбор ветви — switch (Key.Type)
1904       Ветка ERigVMExplorerElementType::Graph
1906         Если (UEdGraph* EdGraph = Blueprint->GetEdGraph(Key.Name))
1908           Вызывает Schema->TryDeleteGraph(EdGraph)
1910         Выходит из ближайшего цикла или switch — break;
1912       Ветка ERigVMExplorerElementType::Function
1914         Если (URigVMFunctionLibrary* Library = Blueprint->GetLocalFunctionLibrary())
1916           Если (URigVMLibraryNode* Function = Library->FindFunction(*Key.Name))
1918             Если (UEdGraph* EdGraph = Blueprint->GetEdGraph(Function->GetContainedGraph()))
1920               Вызывает Schema->TryDeleteGraph(EdGraph)
1924         Выходит из ближайшего цикла или switch — break;
1926       Ветка ERigVMExplorerElementType::Variable
1928         Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RemoveVariable", "Remove Variable" ) );
1930         Вызывает Blueprint->GetObject()->Modify()
1931         Вызывает Blueprint->RemoveMemberVariable(*Key.Name)
1932         Выходит из ближайшего цикла или switch — break;
1934       Ветка ERigVMExplorerElementType::LocalVariable
1936         Если (URigVMGraph* FocusedGraph = Editor->GetFocusedModel())
1938           Если (URigVMController* Controller = Blueprint->GetRigVMClient()->GetController(FocusedGraph))
1940             Вызывает Controller->RemoveLocalVariable(*Key.Name, true, true)
1943         Выходит из ближайшего цикла или switch — break;
1949 Вызывает Refresh()
```

<a id="sym-741251"></a>

## SRigVMEditorGraphExplorer::CanDeleteEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1953 · function

```
bool SRigVMEditorGraphExplorer::CanDeleteEntry() const
```

AST · строки 1953–1985

```
1955 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
1957 Если (!Editor)
1959   Возвращает false
1962 Объявляет — TArray<FRigVMExplorerElementKey> Selected = TreeView->GetSelectedKeys();
1963 Перебор — for (const FRigVMExplorerElementKey& Key : Selected)
1965   Выбор ветви — switch (Key.Type)
1967     Ветка ERigVMExplorerElementType::Section
1968     Ветка ERigVMExplorerElementType::Event
1969     Ветка ERigVMExplorerElementType::FunctionCategory
1970     Ветка ERigVMExplorerElementType::VariableCategory
1972       Возвращает false
1974     Ветка ERigVMExplorerElementType::Graph
1975     Ветка ERigVMExplorerElementType::Function
1976     Ветка ERigVMExplorerElementType::Variable
1977     Ветка ERigVMExplorerElementType::LocalVariable
1979       Возвращает true
1984 Возвращает false
```

<a id="sym-741252"></a>

## SRigVMEditorGraphExplorer::OnRenameEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 1988 · function

```
void SRigVMEditorGraphExplorer::OnRenameEntry()
```

AST · строки 1988–2001

```
1990 Объявляет — TArray<FRigVMExplorerElementKey> Selection = TreeView->GetSelectedKeys();
1991 Если (Selection.Num() != 1)
1993   Завершает вызов без значения
1996 Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Element = TreeView->FindElement(Selection[0]);
1997 Если (Element.IsValid())
1999   Вызывает Element->RequestRename()
```

<a id="sym-741253"></a>

## SRigVMEditorGraphExplorer::CanRenameEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2004 · function

```
bool SRigVMEditorGraphExplorer::CanRenameEntry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2004–2007

```
2006 Возвращает true
```

<a id="sym-741254"></a>

## SRigVMEditorGraphExplorer::OnRenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2009 · function

```
bool SRigVMEditorGraphExplorer::OnRenameGraph(const FString & InOldPath,const FString & InNewPath)
```

AST · строки 2009–2025

```
2011 Объявляет — bool bResult = false;
2012 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2014 Если (Editor)
2016   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
2017   Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(InOldPath))
2019     Записывает в bResult значение Schema->TryRenameGraph(EdGraph, *InNewPath)
2023 Вызывает Refresh()
2024 Возвращает bResult
```

<a id="sym-741255"></a>

## SRigVMEditorGraphExplorer::OnCanRenameGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2027 · function

```
bool SRigVMEditorGraphExplorer::OnCanRenameGraph(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

AST · строки 2027–2056

```
2029 Объявляет — bool bResult = false;
2030 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2032 Если (Editor)
2034   Объявляет — int32 Index = INDEX_NONE;
2035   Объявляет — FString Prefix, NewPath = InNewPath;
2036   Если (InOldPath.FindLastChar(TEXT('|'), Index))
2038     Записывает в Prefix значение InOldPath.Left(Index+1)
2040   Если (!Prefix.IsEmpty())
2042     Записывает в NewPath значение FString::Printf(TEXT("%s%s"), *Prefix, *InNewPath)
2044   Если (Editor->GetRigVMAssetInterface()->GetRigVMClient()->GetModel(NewPath))
2046     Записывает в OutErrorMessage значение FText::FromString(TEXT("Name already in use."))
2047     Записывает в bResult значение false
2049   Иначе
2051     Записывает в bResult значение true
2055 Возвращает bResult
```

<a id="sym-741256"></a>

## SRigVMEditorGraphExplorer::OnRenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2058 · function

```
bool SRigVMEditorGraphExplorer::OnRenameFunction(const FString & InOldPath,const FString & InNewPath)
```

AST · строки 2058–2080

```
2060 Объявляет — bool bResult = false;
2061 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2063 Если (Editor)
2065   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
2066   Если (URigVMFunctionLibrary* FunctionLibrary = Editor->GetRigVMAssetInterface()->GetLocalFunctionLibrary())
2068     Если (const URigVMLibraryNode* FunctionNode = FunctionLibrary->FindFunction(*InOldPath))
2070       Если (UEdGraph* EdGraph = Editor->GetRigVMAssetInterface()->GetEdGraph(FunctionNode->GetContainedGraph()))
2072         Записывает в bResult значение Schema->TryRenameGraph(EdGraph, *InNewPath)
2078 Вызывает Refresh()
2079 Возвращает bResult
```

<a id="sym-741257"></a>

## SRigVMEditorGraphExplorer::OnCanRenameFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2082 · function

```
bool SRigVMEditorGraphExplorer::OnCanRenameFunction(const FString & InOldPath,const FString & InNewPath,FText & OutErrorMessage) const
```

AST · строки 2082–2127

```
2084 Объявляет — bool bResult = false;
2085 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2087 Если (Editor)
2089   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
2090   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = Schema->GetNameValidator(Editor->GetRigVMAssetInterface(), *InOldPath, nullptr);
2091   Объявляет — const EValidatorResult Result = NameValidator->IsValid(InNewPath);
2092   Выбор ветви — switch (Result)
2094     Ветка EValidatorResult::AlreadyInUse
2095     Ветка EValidatorResult::LocallyInUse
2097       Записывает в OutErrorMessage значение FText::FromString(TEXT("Name already in use."))
2098       Записывает в bResult значение false
2099       Выходит из ближайшего цикла или switch — break;
2101     Ветка EValidatorResult::ContainsInvalidCharacters
2103       Записывает в OutErrorMessage значение FText::FromString(TEXT("Name contains invalid characters."))
2104       Записывает в bResult значение false
2105       Выходит из ближайшего цикла или switch — break;
2107     Ветка EValidatorResult::TooLong
2109       Записывает в OutErrorMessage значение FText::FromString(TEXT("Name is too long."))
2110       Записывает в bResult значение false
2111       Выходит из ближайшего цикла или switch — break;
2113     Ветка EValidatorResult::EmptyName
2115       Записывает в OutErrorMessage значение FText::FromString(TEXT("Name is empty."))
2116       Записывает в bResult значение false
2117       Выходит из ближайшего цикла или switch — break;
2119     Ветка default
2121       Записывает в bResult значение true
2126 Возвращает bResult
```

<a id="sym-741258"></a>

## SRigVMEditorGraphExplorer::OnRenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2129 · function

```
bool SRigVMEditorGraphExplorer::OnRenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName)
```

AST · строки 2129–2164

```
2131 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2132 Если (!Editor)
2134   Возвращает false
2138 Если (InNewName.Equals(InOldKey.Name, ESearchCase::CaseSensitive))
2140   Возвращает false
2143 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameVariable", "Rename Variable" ));
2145 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
2147 Если (InOldKey.Type == ERigVMExplorerElementType::Variable)
2149   Вызывает Blueprint->GetObject()->Modify()
2150   Вызывает Blueprint->RenameMemberVariable(*InOldKey.Name, *InNewName)
2152 Иначе
2152   Если (InOldKey.Type == ERigVMExplorerElementType::LocalVariable)
2154     Если (URigVMGraph* Graph = Blueprint->GetFocusedModel())
2156       Если (URigVMController* Controller = Blueprint->GetRigVMClient()->GetController(Graph))
2158         Вызывает Controller->RenameLocalVariable(*InOldKey.Name, *InNewName, true, true)
2162 Вызывает Refresh()
2163 Возвращает true
```

<a id="sym-741259"></a>

## SRigVMEditorGraphExplorer::OnReorderVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2166 · function

```
bool SRigVMEditorGraphExplorer::OnReorderVariable(const FRigVMExplorerElementKey & InVariable,int32 NewIndex)
```

AST · строки 2166–2187

```
2168 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2169 Если (!Editor)
2171   Возвращает false
2174 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
2176 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReorderVariable", "Reorder Variable"));
2179 Объявляет — bool bSuccess = Blueprint->SetVariableIndex(*InVariable.Name, NewIndex);
2181 Если (bSuccess)
2183   Вызывает Refresh()
2186 Возвращает bSuccess
```

<a id="sym-741260"></a>

## SRigVMEditorGraphExplorer::OnReorderLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2189 · function

```
bool SRigVMEditorGraphExplorer::OnReorderLocalVariable(const FRigVMExplorerElementKey & InVariable,int32 NewIndex)
```

AST · строки 2189–2231

```
2191 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2192 Если (!Editor)
2194   Возвращает false
2197 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
2200 Объявляет — URigVMGraph* Graph = Blueprint->GetFocusedModel();
2201 Если (!Graph)
2203   Возвращает false
2206 Объявляет — URigVMController* Controller = Blueprint->GetRigVMClient()->GetController(Graph);
2207 Если (!Controller)
2209   Возвращает false
2213 Объявляет — const TArray<FRigVMGraphVariableDescription>& LocalVars = Graph->GetLocalVariables();
2214 Объявляет — const FRigVMGraphVariableDescription* LocalVar = LocalVars.FindByPredicate( [&InVariable](const FRigVMGraphVariableDescription& Var) { return Var.Name.ToString() == InVariable.Name; });
2219 Если (!LocalVar)
2221   Возвращает false
2224 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReorderLocalVariable", "Reorder Local Variable"));
2225 Объявляет — bool bSuccess = Controller->SetLocalVariableIndex(LocalVar->Guid, NewIndex, true, true);
2226 Если (bSuccess)
2228   Вызывает Refresh()
2230 Возвращает bSuccess
```

<a id="sym-741261"></a>

## SRigVMEditorGraphExplorer::OnReorderLocalVariable::__anon89d16bfb0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2215 · function

```
SRigVMEditorGraphExplorer::OnReorderLocalVariable::__anon89d16bfb0202(const FRigVMGraphVariableDescription& Var)
```

Лямбда AST · строки 2215–2217

```
2215 Захват лямбды — [&InVariable]
2216 Возвращает Var.Name.ToString() == InVariable.Name
```

<a id="sym-741262"></a>

## SRigVMEditorGraphExplorer::OnCanRenameVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2233 · function

```
bool SRigVMEditorGraphExplorer::OnCanRenameVariable(const FRigVMExplorerElementKey & InOldKey,const FString & InNewName,FText & OutErrorMessage) const
```

AST · строки 2233–2272

```
2235 Если (InNewName.Equals(InOldKey.Name, ESearchCase::CaseSensitive))
2237   Возвращает true
2240 Объявляет — TSharedPtr<IRigVMEditor> Editor = RigVMEditor.Pin();
2241 Если (!Editor)
2243   Возвращает false
2246 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = Editor->GetRigVMAssetInterface();
2247 Если (!Blueprint)
2249   Записывает в OutErrorMessage значение LOCTEXT("RenameVariable_NoAsset", "No valid asset context for rename.")
2250   Возвращает false
2253 Объявляет — EValidatorResult Result;
2254 Если (InOldKey.Type == ERigVMExplorerElementType::LocalVariable)
2256   Объявляет — FRigVMLocalVariableNameValidator Validator(Blueprint, Blueprint->GetFocusedModel(), *InOldKey.Name);
2257   Записывает в Result значение Validator.IsValid(InNewName, false)
2259 Иначе
2261   Объявляет — FRigVMNameValidator Validator(Blueprint, nullptr, *InOldKey.Name);
2262   Записывает в Result значение Validator.IsValid(InNewName, false)
2265 Если (Result != EValidatorResult::Ok && Result != EValidatorResult::ExistingName)
2267   Записывает в OutErrorMessage значение INameValidatorInterface::GetErrorText(InNewName, Result)
2268   Возвращает false
2271 Возвращает true
```

<a id="sym-741263"></a>

## SRigVMEditorGraphExplorer::OnFindReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2274 · function

```
void SRigVMEditorGraphExplorer::OnFindReferences(bool bSearchInAllBlueprints)
```

AST · строки 2274–2332

```
2276 Если (!RigVMEditor.IsValid() || !TreeView.IsValid())
2279   Завершает вызов без значения
2281 Объявляет — const TSharedRef<IRigVMEditor> PinnedEditor = RigVMEditor.Pin().ToSharedRef();
2283 Объявляет — const TArray<FRigVMExplorerElementKey> SelectedKeys = TreeView->GetSelectedKeys();
2286 Если (!CanFindReferences() || SelectedKeys.Num() != 1)
2289   Вызывает PinnedEditor->SummonSearchUI(true)
2290   Завершает вызов без значения
2293 Объявляет — FString SearchTerm;
2295 Объявляет — const TScriptInterface<IRigVMEditorAssetInterface> Asset = PinnedEditor->GetRigVMAssetInterface();
2296 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
2297 Если (!Asset || !Schema)
2299   Завершает вызов без значения
2302 Выбор ветви — switch (SelectedKeys[0].Type)
2304   Ветка ERigVMExplorerElementType::Graph
2306     Если (UEdGraph* EdGraph = Asset->GetEdGraph(SelectedKeys[0].Name))
2308       Объявляет — FGraphDisplayInfo DisplayInfo;
2309       Вызывает Schema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
2310       Записывает в SearchTerm значение DisplayInfo.DisplayName.ToString()
2312     Выходит из ближайшего цикла или switch — break;
2314   Ветка ERigVMExplorerElementType::Event
2315   Ветка ERigVMExplorerElementType::Function
2316   Ветка ERigVMExplorerElementType::Variable
2317   Ветка ERigVMExplorerElementType::LocalVariable
2319     Записывает в SearchTerm значение SelectedKeys[0].Name
2320     Выходит из ближайшего цикла или switch — break;
2322   Ветка default
2323     Вызывает ensureMsgf(0, TEXT("Unsupported element type"))
2324     Выходит из ближайшего цикла или switch — break;
2327 Если (!SearchTerm.IsEmpty())
2329   Объявляет — const bool bSetFindWithinBlueprint = !bSearchInAllBlueprints;
2330   Вызывает PinnedEditor->SummonSearchUI(bSetFindWithinBlueprint, SearchTerm)
```

<a id="sym-741264"></a>

## SRigVMEditorGraphExplorer::CanFindReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2334 · function

```
bool SRigVMEditorGraphExplorer::CanFindReferences() const
```

AST · строки 2334–2339

```
2337 Объявляет — const TArray<FRigVMExplorerElementKey> SelectedKeys = TreeView.IsValid() ? TreeView->GetSelectedKeys() : TArray<FRigVMExplorerElementKey>();
2338 Возвращает SelectedKeys.Num() == 1
```

<a id="sym-741265"></a>

## SRigVMEditorGraphExplorer::OnRemoveUnusedFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2341 · function

```
void SRigVMEditorGraphExplorer::OnRemoveUnusedFunctions()
```

AST · строки 2341–2353

```
2343 Объявляет — const TScriptInterface<IRigVMEditorAssetInterface> Asset = RigVMEditor.IsValid() ? RigVMEditor.Pin()->GetRigVMAssetInterface() : nullptr;
2344 Если (Asset)
2346   Вызывает UE::RigVMEditor::RemoveUnusedMembersFromAsset<URigVMFunctionReferenceNode>( Asset, LOCTEXT("RemoveUnusedFunctions", "Remove Unused Functions"), LOCTEXT("AllFunctionsReferencedNotification", "All functions are referenced"))
2351   Вызывает Refresh()
```

<a id="sym-741266"></a>

## SRigVMEditorGraphExplorer::CanRemoveUnusedFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2355 · function

```
bool SRigVMEditorGraphExplorer::CanRemoveUnusedFunctions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2355–2358

```
2357 Возвращает true
```

<a id="sym-741267"></a>

## SRigVMEditorGraphExplorer::OnRemoveUnusedVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2360 · function

```
void SRigVMEditorGraphExplorer::OnRemoveUnusedVariables()
```

AST · строки 2360–2372

```
2362 Объявляет — const TScriptInterface<IRigVMEditorAssetInterface> Asset = RigVMEditor.IsValid() ? RigVMEditor.Pin()->GetRigVMAssetInterface() : nullptr;
2363 Если (Asset)
2365   Вызывает UE::RigVMEditor::RemoveUnusedMembersFromAsset<URigVMVariableNode>( Asset, LOCTEXT("RemoveUnusedVariables", "Remove Unused Variables"), LOCTEXT("AllVariablesReferencedNotification", "All variables are referenced"))
2370   Вызывает Refresh()
```

<a id="sym-741268"></a>

## SRigVMEditorGraphExplorer::CanRemoveUnusedVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorer.cpp, строка 2374 · function

```
bool SRigVMEditorGraphExplorer::CanRemoveUnusedVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2374–2377

```
2376 Возвращает true
```

<a id="sym-741269"></a>

## SRigVMEditorGraphExplorerItem::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 23 · function

```
void SRigVMEditorGraphExplorerItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigVMEditorGraphExplorerTreeElement> InElement,TSharedPtr<SRigVMEditorGraphExplorerTreeView> InTreeView)
```

AST · строки 23–229

```
28 Объявляет — using namespace UE::RigVMEditor;
30 Записывает в WeakExplorerElement значение InElement
31 Записывает в WeakTreeView значение InTreeView
32 Записывает в Delegates значение InTreeView->GetRigTreeDelegates()
33 Записывает в OnAddClickedOnSection значение InArgs._OnAddClickedOnSection
35 Если (const TSharedPtr<UE::RigVMEditor::FRigVMEdGraphNodeRegistry> EdGraphNodeRegistry = GetEdGraphNodeRegistry())
37   Вызывает UpdateIsUsedInGraph()
39   Вызывает EdGraphNodeRegistry->OnPostRegistryUpdated.AddSP(this, &SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph)
42 Если (InElement->Key.Type == ERigVMExplorerElementType::Section)
44   Вызывает STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::Construct( STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::FArguments() .ShowWires(false) .Padding(FMargin(0.0f, 2.0f, .0f, 0.0f)) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) // SCategoryHeaderTableRow::GetBackgroundImage .Padding(FMargin(3.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(FText::FromString(InElement->Key.Name)) .TransformPolicy(ETextTransformPolicy::ToUpper) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(0,0,2,0)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .OnClicked(this, &SRigVMEditorGraphExplorerItem::OnAddButtonClickedOnSection, InElement) // .IsEnabled(this, &SRigVMEditorGraphExplorer::CanAddNewElementToSection, InSectionID) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("AddNewGraphTooltip", "Create a new graph")) ] ] ] ], InOwnerTable)
90 Иначе
90   Если (InElement->Key.Type == ERigVMExplorerElementType::FunctionCategory || InElement->Key.Type == ERigVMExplorerElementType::VariableCategory)
93     Объявляет — int32 LastSeparator;
94     Вызывает InElement->Key.Name.FindLastChar('|', LastSeparator)
95     Объявляет — FString CategoryName = InElement->Key.Name.RightChop(LastSeparator+1);
96     Записывает в CategoryName[0] значение FChar::ToUpper(CategoryName[0])
97     Вызывает STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::Construct( STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::FArguments() .ShowWires(false) .Padding(FMargin(0.0f, 2.0f, .0f, 0.0f)) .OnDragDetected(Delegates.OnDragDetected) .OnCanAcceptDrop(this, &SRigVMEditorGraphExplorerItem::OnCanAcceptDrop) .OnAcceptDrop(this, &SRigVMEditorGraphExplorerItem::OnAcceptDrop) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineRenameWidget, SInlineEditableTextBlock) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 9) ) .Text( FText::FromString(CategoryName )) .ToolTipText( FText::FromString(CategoryName )) .HighlightText( InTreeView->FilterText ) .OnVerifyTextChanged(this, &SRigVMEditorGraphExplorerItem::OnVerifyNameChanged) .OnTextCommitted(this, &SRigVMEditorGraphExplorerItem::OnNameCommitted) ] ], InOwnerTable)
120   Иначе
120     Если (InElement->Key.Type == ERigVMExplorerElementType::Variable || InElement->Key.Type == ERigVMExplorerElementType::LocalVariable)
122       Объявляет — TArray<TSharedPtr<IPinTypeSelectorFilter>> CustomPinTypeFilters = Delegates.GetCustomPinFilters();
124       Вызывает STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::Construct( STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::FArguments() .ShowWires(false) .OnDragDetected(Delegates.OnDragDetected) .OnCanAcceptDrop(this, &SRigVMEditorGraphExplorerItem::OnCanAcceptDrop) .OnAcceptDrop(this, &SRigVMEditorGraphExplorerItem::OnAcceptDrop) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.6f) .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) [ CreateTextSlotWidget(InElement->Key, InTreeView->FilterText) ] +SHorizontalBox::Slot() .FillWidth(0.4f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(GetDefault<UEdGraphSchema_K2>(), &UEdGraphSchema_K2::GetVariableTypeTree)) .Schema(GetDefault<URigVMEdGraphSchema>()) .TargetPinType_Lambda([this, InElement]() { return Delegates.GetVariablePinType(InElement->Key); }) .OnPinTypeChanged_Lambda([this, InElement](const FEdGraphPinType& InType) { Delegates.SetVariablePinType(InElement->Key, InType); }) .TypeTreeFilter(ETypeTreeFilter::None) .SelectorType(SPinTypeSelector::ESelectorType::Partial) .CustomFilters(CustomPinTypeFilters) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.0f, 0.0f, 3.0f, 0.0f)) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(0.0f) .Visibility(InElement->Key.Type == ERigVMExplorerElementType::Variable ? EVisibility::Visible : EVisibility::Collapsed) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SCheckBox) .ToolTipText_Lambda([this, InElement]() { FText ToolTipText = FText::GetEmpty(); if (Delegates.IsVariablePublic(InElement->Key.Name)) { ToolTipText = LOCTEXT("VariablePrivacy_is_public_Tooltip", "Variable is public and is editable on each instance of this Blueprint."); } else { ToolTipText = LOCTEXT("VariablePrivacy_not_public_Tooltip", "Variable is not public and will not be editable on an instance of this Blueprint."); } return ToolTipText; }) .OnCheckStateChanged_Lambda([this, InElement](ECheckBoxState) { Delegates.ToggleVariablePublic(InElement->Key.Name); }) .IsChecked_Lambda([this, InElement]() { return Delegates.IsVariablePublic(InElement->Key.Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Style(FAppStyle::Get(), "TransparentCheckBox") [ SNew(SImage) .Image_Lambda([this, InElement]() { if (Delegates.IsVariablePublic(InElement->Key.Name)) { return FAppStyle::GetBrush( "Kismet.VariableList.ExposeForInstance" ); } return FAppStyle::GetBrush( "Kismet.VariableList.HideForInstance" ); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ], InOwnerTable)
200     Иначе
202       Вызывает STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::Construct( STableRow<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::FArguments() .ShowWires(false) .OnDragDetected(Delegates.OnDragDetected) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateIconWidget(InElement->Key) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(/* horizontal */ 3.0f, /* vertical */ 3.0f) [ CreateTextSlotWidget(InElement->Key, InTreeView->FilterText) ] ], InOwnerTable)
225 Если (WeakExplorerElement.IsValid() && InlineRenameWidget.IsValid())
227   Вызывает WeakExplorerElement.Pin()->OnRenameRequested.BindSP(InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
```

<a id="sym-741270"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 148 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660102()
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [this, InElement]
148 Возвращает Delegates.GetVariablePinType(InElement->Key)
```

<a id="sym-741271"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 149 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660202(const FEdGraphPinType& InType)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this, InElement]
149 Вызывает Delegates.SetVariablePinType(InElement->Key, InType)
```

<a id="sym-741272"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 168 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660302()
```

Лямбда AST · строки 168–179

```
167 Захват лямбды — [this, InElement]
169 Объявляет — FText ToolTipText = FText::GetEmpty();
170 Если (Delegates.IsVariablePublic(InElement->Key.Name))
172   Записывает в ToolTipText значение LOCTEXT("VariablePrivacy_is_public_Tooltip", "Variable is public and is editable on each instance of this Blueprint.")
174 Иначе
176   Записывает в ToolTipText значение LOCTEXT("VariablePrivacy_not_public_Tooltip", "Variable is not public and will not be editable on an instance of this Blueprint.")
178 Возвращает ToolTipText
```

<a id="sym-741273"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 180 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660402(ECheckBoxState)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [this, InElement]
180 Вызывает Delegates.ToggleVariablePublic(InElement->Key.Name)
```

<a id="sym-741274"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 181 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660502()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this, InElement]
181 Возвращает Delegates.IsVariablePublic(InElement->Key.Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-741275"></a>

## SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 186 · function

```
SRigVMEditorGraphExplorerItem::Construct::__anoncfae62660602()
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — [this, InElement]
187 Если (Delegates.IsVariablePublic(InElement->Key.Name))
189   Возвращает FAppStyle::GetBrush( "Kismet.VariableList.ExposeForInstance" )
191 Возвращает FAppStyle::GetBrush( "Kismet.VariableList.HideForInstance" )
```

<a id="sym-741276"></a>

## SRigVMEditorGraphExplorerItem::CreateIconWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 231 · function

```
TSharedRef<SWidget> SRigVMEditorGraphExplorerItem::CreateIconWidget(const FRigVMExplorerElementKey & Key)
```

AST · строки 231–267

```
233 Объявляет — TSharedPtr<SWidget> IconWidget;
235 Выбор ветви — switch (Key.Type)
237   Ветка ERigVMExplorerElementType::Graph
239     Записывает в IconWidget значение SNew(SImage) .Image(Delegates.GetGraphIcon(Key.Name))
241     Выходит из ближайшего цикла или switch — break;
243   Ветка ERigVMExplorerElementType::Event
245     Объявляет — static FSlateIcon EventIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x");
246     Записывает в IconWidget значение SNew(SImage) .Image(EventIcon.GetIcon())
248     Выходит из ближайшего цикла или switch — break;
250   Ветка ERigVMExplorerElementType::Function
252     Объявляет — static FSlateIcon FunctionIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
253     Записывает в IconWidget значение SNew(SImage) .Image(FunctionIcon.GetIcon())
255     Выходит из ближайшего цикла или switch — break;
259 Если (IconWidget.IsValid())
261   Возвращает IconWidget.ToSharedRef()
263 Иначе
265   Возвращает SNullWidget::NullWidget
```

<a id="sym-741277"></a>

## SRigVMEditorGraphExplorerItem::CreateTextSlotWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 269 · function

```
TSharedRef<SWidget> SRigVMEditorGraphExplorerItem::CreateTextSlotWidget(const FRigVMExplorerElementKey & Key,const FText & InHighlightText)
```

AST · строки 269–301

```
273 Записывает в InlineRenameWidget значение SNew(SInlineEditableTextBlock) .Text(this, &SRigVMEditorGraphExplorerItem::GetDisplayText) .HighlightText(InHighlightText) .ToolTipText(this, &SRigVMEditorGraphExplorerItem::GetItemTooltip) .OnVerifyTextChanged(this, &SRigVMEditorGraphExplorerItem::OnVerifyNameChanged) .OnTextCommitted(this, &SRigVMEditorGraphExplorerItem::OnNameCommitted) .OnExitEditingMode_Lambda([this]() { if (TSharedPtr<SRigVMEditorGraphExplorerTreeView> TreeView = WeakTreeView.Pin()) { TreeView->bWasAddNewItemClicked = false; } }) .ColorAndOpacity_Lambda([this]() { if (OptionalIsUsedInGraph.IsSet()) { return OptionalIsUsedInGraph.GetValue() ? FLinearColor::White : FLinearColor::White.CopyWithNewOpacity(.35f); } else { return FLinearColor::White; } })
300 Возвращает InlineRenameWidget.ToSharedRef()
```

<a id="sym-741278"></a>

## SRigVMEditorGraphExplorerItem::CreateTextSlotWidget::__anoncfae62660702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 280 · function

```
SRigVMEditorGraphExplorerItem::CreateTextSlotWidget::__anoncfae62660702()
```

Лямбда AST · строки 280–285

```
279 Захват лямбды — [this]
281 Если (TSharedPtr<SRigVMEditorGraphExplorerTreeView> TreeView = WeakTreeView.Pin())
283   Записывает в TreeView->bWasAddNewItemClicked значение false
```

<a id="sym-741279"></a>

## SRigVMEditorGraphExplorerItem::CreateTextSlotWidget::__anoncfae62660802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 287 · function

```
SRigVMEditorGraphExplorerItem::CreateTextSlotWidget::__anoncfae62660802()
```

Лямбда AST · строки 287–298

```
286 Захват лямбды — [this]
288 Если (OptionalIsUsedInGraph.IsSet())
290   Возвращает OptionalIsUsedInGraph.GetValue() ? FLinearColor::White : FLinearColor::White.CopyWithNewOpacity(.35f)
294 Иначе
296   Возвращает FLinearColor::White
```

<a id="sym-741280"></a>

## SRigVMEditorGraphExplorerItem::GetDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 303 · function

```
FText SRigVMEditorGraphExplorerItem::GetDisplayText() const
```

AST · строки 303–331

```
305 Объявляет — FText DisplayText;
306 Если (!WeakExplorerElement.IsValid())
308   Возвращает DisplayText
310 Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Element = WeakExplorerElement.Pin();
312 Выбор ветви — switch (Element->Key.Type)
314   Ветка ERigVMExplorerElementType::Graph
316     Возвращает Delegates.GetGraphDisplayName(Element->Key.Name)
318   Ветка ERigVMExplorerElementType::Event
320     Возвращает Delegates.GetEventDisplayName(Element->Key.Name)
322   Ветка ERigVMExplorerElementType::Function
323   Ветка ERigVMExplorerElementType::Variable
324   Ветка ERigVMExplorerElementType::LocalVariable
326     Возвращает FText::FromString(Element->Key.Name)
330 Возвращает DisplayText
```

<a id="sym-741281"></a>

## SRigVMEditorGraphExplorerItem::GetItemTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 333 · function

```
FText SRigVMEditorGraphExplorerItem::GetItemTooltip() const
```

AST · строки 333–360

```
335 Объявляет — FText Tooltip;
336 Если (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Element = WeakExplorerElement.Pin())
338   Выбор ветви — switch (Element->Key.Type)
340     Ветка ERigVMExplorerElementType::Graph
342       Возвращает Delegates.GetGraphTooltip(Element->Key.Name)
344     Ветка ERigVMExplorerElementType::Function
346       Возвращает Delegates.GetFunctionTooltip(Element->Key.Name)
348     Ветка ERigVMExplorerElementType::Variable
350       Возвращает Delegates.GetVariableTooltip(Element->Key.Name)
352     Ветка ERigVMExplorerElementType::Event
354       Возвращает Delegates.GetEventDisplayName(Element->Key.Name)
359 Возвращает Tooltip
```

<a id="sym-741282"></a>

## SRigVMEditorGraphExplorerItem::OnVerifyNameChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 362 · function

```
bool SRigVMEditorGraphExplorerItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 362–393

```
364 Объявляет — FString NewName = InText.ToString();
365 Объявляет — const FRigVMExplorerElementKey OldKey = WeakExplorerElement.Pin()->Key;
367 Выбор ветви — switch (OldKey.Type)
369   Ветка ERigVMExplorerElementType::Section
371     Выходит из ближайшего цикла или switch — break;
373   Ветка ERigVMExplorerElementType::FunctionCategory
374   Ветка ERigVMExplorerElementType::VariableCategory
376     Возвращает true
378   Ветка ERigVMExplorerElementType::Graph
380     Возвращает Delegates.CanRenameGraph(OldKey.Name, *NewName, OutErrorMessage)
382   Ветка ERigVMExplorerElementType::Function
384     Возвращает Delegates.CanRenameFunction(OldKey.Name, *NewName, OutErrorMessage)
386   Ветка ERigVMExplorerElementType::Variable
387   Ветка ERigVMExplorerElementType::LocalVariable
389     Возвращает Delegates.CanRenameVariable(OldKey, *NewName, OutErrorMessage)
392 Возвращает false
```

<a id="sym-741283"></a>

## SRigVMEditorGraphExplorerItem::OnNameCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 395 · function

```
void SRigVMEditorGraphExplorerItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 395–475

```
397 Если (!WeakExplorerElement.IsValid())
399   Завершает вызов без значения
403 Если (InCommitType == ETextCommit::OnEnter)
405   Объявляет — FString NewName = InText.ToString();
406   Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Element = WeakExplorerElement.Pin();
407   Объявляет — const FRigVMExplorerElementKey OldKey = Element->Key;
409   Выбор ветви — switch (OldKey.Type)
411     Ветка ERigVMExplorerElementType::Section
413       Выходит из ближайшего цикла или switch — break;
415     Ветка ERigVMExplorerElementType::FunctionCategory
416     Ветка ERigVMExplorerElementType::VariableCategory
418       Объявляет — int32 LastSeparator;
419       Объявляет — FString OldCategoryPath = Element->Key.Name;
420       Вызывает Element->Key.Name.FindLastChar('|', LastSeparator)
421       Объявляет — FString Prefix;
422       Если (LastSeparator != INDEX_NONE)
424         Записывает в Prefix значение Element->Key.Name.LeftChop(Element->Key.Name.Len() - LastSeparator)
426       Если (!Prefix.IsEmpty() && !InText.IsEmpty())
428         Вызывает Prefix.Append(TEXT("|"))
430       Объявляет — FString NewCategoryPath = FString::Printf(TEXT("%s%s"), *Prefix, *InText.ToString());
431       Объявляет — TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> SubElements = Element->Children;
432       Цикл — for (int32 i=0; i<SubElements.Num(); ++i)
434         Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SubElement = SubElements[i];
435         Если (SubElement->Key.Type == ERigVMExplorerElementType::Function || SubElement->Key.Type == ERigVMExplorerElementType::Variable || SubElement->Key.Type == ERigVMExplorerElementType::LocalVariable)
437           Объявляет — FString Category = OldKey.Type == ERigVMExplorerElementType::FunctionCategory ? Delegates.GetFunctionCategory(SubElement->Key.Name) : Delegates.GetVariableCategory(SubElement->Key.Name);
440           Вызывает Category.RemoveFromStart(OldCategoryPath)
441           Вызывает Category.InsertAt(0, NewCategoryPath)
442           Вызывает Category.RemoveFromStart(TEXT("|"))
443           Вызывает Category.RemoveFromEnd(TEXT("|"))
444           Если (OldKey.Type == ERigVMExplorerElementType::FunctionCategory)
446             Вызывает Delegates.SetFunctionCategory(SubElement->Key.Name, Category)
448           Иначе
448             Если (OldKey.Type == ERigVMExplorerElementType::VariableCategory)
450               Вызывает Delegates.SetVariableCategory(SubElement->Key.Name, Category)
453         Вызывает SubElements.Append(SubElement->Children)
455       Выходит из ближайшего цикла или switch — break;
457     Ветка ERigVMExplorerElementType::Graph
459       Вызывает Delegates.RenameGraph(OldKey.Name, *NewName)
460       Выходит из ближайшего цикла или switch — break;
462     Ветка ERigVMExplorerElementType::Function
464       Вызывает Delegates.RenameFunction(OldKey.Name, *NewName)
465       Выходит из ближайшего цикла или switch — break;
467     Ветка ERigVMExplorerElementType::Variable
468     Ветка ERigVMExplorerElementType::LocalVariable
470       Вызывает Delegates.RenameVariable(OldKey, *NewName)
471       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741284"></a>

## SRigVMEditorGraphExplorerItem::OnAddButtonClickedOnSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 477 · function

```
FReply SRigVMEditorGraphExplorerItem::OnAddButtonClickedOnSection(TSharedRef<FRigVMEditorGraphExplorerTreeElement> InElement)
```

AST · строки 477–484

```
479 Если (OnAddClickedOnSection.IsBound())
481   Возвращает OnAddClickedOnSection.Execute(InElement->Key)
483 Возвращает FReply::Unhandled()
```

<a id="sym-741285"></a>

## SRigVMEditorGraphExplorerItem::OnCanAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 486 · function

```
TOptional<EItemDropZone> SRigVMEditorGraphExplorerItem::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigVMEditorGraphExplorerTreeElement> TargetItem)
```

AST · строки 486–636

```
488 Объявляет — static const TOptional<EItemDropZone> InvalidDropZone;
490 Объявляет — TSharedPtr<FRigVMGraphExplorerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FRigVMGraphExplorerDragDropOp>();
491 Если (!DragDropOp.IsValid())
493   Возвращает InvalidDropZone
496 Объявляет — const FRigVMExplorerElementKey& DraggedElement = DragDropOp->GetElement();
497 Объявляет — const ERigVMExplorerElementType::Type DraggedType = DraggedElement.Type;
498 Объявляет — const ERigVMExplorerElementType::Type TargetType = TargetItem->Key.Type;
501 Если (DraggedType != ERigVMExplorerElementType::Variable && DraggedType != ERigVMExplorerElementType::LocalVariable && DraggedType != ERigVMExplorerElementType::VariableCategory && DraggedType != ERigVMExplorerElementType::FunctionCategory)
506   Возвращает InvalidDropZone
510 Если (DraggedElement.Name == TargetItem->Key.Name && DraggedType == TargetType)
512   Возвращает InvalidDropZone
516 Объявляет — bool bSameSection = false;
517 Если (DraggedType == TargetType)
520   Записывает в bSameSection значение true
522 Иначе
522   Если (TargetType == ERigVMExplorerElementType::VariableCategory)
526     Объявляет — TSharedPtr<SRigVMEditorGraphExplorerTreeView> TreeView = WeakTreeView.Pin();
527     Если (TreeView.IsValid())
529       Объявляет — FRigVMExplorerElementKey CurrentKey = TargetItem->Key;
530       Цикл с условием — while (const FRigVMExplorerElementKey* ParentKey = TreeView->ParentMap.Find(CurrentKey))
532         Если (ParentKey->Type == ERigVMExplorerElementType::Section)
535           Если ((DraggedType == ERigVMExplorerElementType::Variable || DraggedType == ERigVMExplorerElementType::VariableCategory) && ParentKey->Name == VariablesSectionName.ToString())
538             Записывает в bSameSection значение true
540           Иначе
540             Если ((DraggedType == ERigVMExplorerElementType::LocalVariable) && ParentKey->Name == LocalVariablesSectionName.ToString())
543               Записывает в bSameSection значение true
545           Выходит из ближайшего цикла или switch — break;
547         Записывает в CurrentKey значение *ParentKey
551   Иначе
551     Если (DraggedType == ERigVMExplorerElementType::VariableCategory || DraggedType == ERigVMExplorerElementType::FunctionCategory)
554       Если (TargetType == ERigVMExplorerElementType::Variable && DraggedType == ERigVMExplorerElementType::VariableCategory)
556         Записывает в bSameSection значение true
558       Иначе
558         Если (TargetType == ERigVMExplorerElementType::LocalVariable && DraggedType == ERigVMExplorerElementType::VariableCategory)
561           Объявляет — TSharedPtr<SRigVMEditorGraphExplorerTreeView> TreeView = WeakTreeView.Pin();
562           Если (TreeView.IsValid())
564             Объявляет — FRigVMExplorerElementKey CurrentKey = DraggedElement;
565             Цикл с условием — while (const FRigVMExplorerElementKey* ParentKey = TreeView->ParentMap.Find(CurrentKey))
567               Если (ParentKey->Type == ERigVMExplorerElementType::Section)
569                 Если (ParentKey->Name == LocalVariablesSectionName.ToString())
571                   Записывает в bSameSection значение true
573                 Выходит из ближайшего цикла или switch — break;
575               Записывает в CurrentKey значение *ParentKey
581 Если (!bSameSection)
583   Возвращает InvalidDropZone
589 Если (DraggedType == TargetType && (DraggedType == ERigVMExplorerElementType::VariableCategory || DraggedType == ERigVMExplorerElementType::FunctionCategory) && DropZone == EItemDropZone::OntoItem)
595   Объявляет — FString DraggedCategoryPath = DraggedElement.Name.TrimStartAndEnd();
596   Объявляет — FString TargetCategoryPath = TargetItem->Key.Name.TrimStartAndEnd();
599   Если (DraggedCategoryPath.Equals(TargetCategoryPath, ESearchCase::IgnoreCase))
601     Возвращает InvalidDropZone
606   Объявляет — FString DraggedWithSeparator = DraggedCategoryPath + TEXT("|");
607   Если (TargetCategoryPath.StartsWith(DraggedWithSeparator, ESearchCase::IgnoreCase))
609     Возвращает InvalidDropZone
616   Возвращает EItemDropZone::OntoItem
621 Если ((DraggedType == ERigVMExplorerElementType::Variable || DraggedType == ERigVMExplorerElementType::LocalVariable) && TargetType == ERigVMExplorerElementType::VariableCategory && DropZone == EItemDropZone::OntoItem)
625   Возвращает EItemDropZone::OntoItem
629 Если (TargetType == DraggedType && (DropZone == EItemDropZone::AboveItem || DropZone == EItemDropZone::BelowItem))
632   Возвращает DropZone
635 Возвращает InvalidDropZone
```

<a id="sym-741286"></a>

## SRigVMEditorGraphExplorerItem::OnAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 638 · function

```
FReply SRigVMEditorGraphExplorerItem::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FRigVMEditorGraphExplorerTreeElement> TargetItem)
```

AST · строки 638–834

```
640 Если (!OnCanAcceptDrop(DragDropEvent, DropZone, TargetItem).IsSet())
642   Возвращает FReply::Unhandled()
645 Объявляет — TSharedPtr<FRigVMGraphExplorerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FRigVMGraphExplorerDragDropOp>();
646 Если (!DragDropOp.IsValid())
648   Возвращает FReply::Unhandled()
651 Объявляет — const FRigVMExplorerElementKey& DraggedElement = DragDropOp->GetElement();
652 Объявляет — const ERigVMExplorerElementType::Type DraggedType = DraggedElement.Type;
653 Объявляет — const ERigVMExplorerElementType::Type TargetType = TargetItem->Key.Type;
655 Объявляет — TSharedPtr<SRigVMEditorGraphExplorerTreeView> TreeView = WeakTreeView.Pin();
656 Если (!TreeView.IsValid())
658   Возвращает FReply::Unhandled()
662 Если ((DraggedType == ERigVMExplorerElementType::VariableCategory || DraggedType == ERigVMExplorerElementType::FunctionCategory) && TargetType == DraggedType && DropZone == EItemDropZone::OntoItem)
667   Объявляет — FString DraggedCategoryPath = DraggedElement.Name;
668   Объявляет — FString TargetCategoryPath = TargetItem->Key.Name;
671   Объявляет — int32 LastPipeIndex;
672   Объявляет — FString LeafCategoryName = DraggedCategoryPath;
673   Если (DraggedCategoryPath.FindLastChar('|', LastPipeIndex))
675     Записывает в LeafCategoryName значение DraggedCategoryPath.RightChop(LastPipeIndex + 1)
679   Объявляет — FString NewCategoryPath = TargetCategoryPath + TEXT("|") + LeafCategoryName;
682   Если (DraggedType == ERigVMExplorerElementType::VariableCategory)
684     Объявляет — TArray<FRigVMGraphVariableDescription> Variables = Delegates.GetVariables();
685     Перебор — for (const FRigVMGraphVariableDescription& Var : Variables)
687       Объявляет — FString VarCategory = Delegates.GetVariableCategory(Var.Name.ToString());
690       Если (VarCategory == DraggedCategoryPath || VarCategory.StartsWith(DraggedCategoryPath + TEXT("|")))
693         Объявляет — FString UpdatedCategory = NewCategoryPath;
694         Если (VarCategory.Len() > DraggedCategoryPath.Len())
697           Записывает в UpdatedCategory значение NewCategoryPath + VarCategory.RightChop(DraggedCategoryPath.Len())
699         Вызывает Delegates.SetVariableCategory(Var.Name.ToString(), UpdatedCategory)
704     Объявляет — TArray<FRigVMGraphVariableDescription> LocalVariables = Delegates.GetLocalVariables();
705     Перебор — for (const FRigVMGraphVariableDescription& Var : LocalVariables)
707       Объявляет — FString VarCategory = Delegates.GetVariableCategory(Var.Name.ToString());
709       Если (VarCategory == DraggedCategoryPath || VarCategory.StartsWith(DraggedCategoryPath + TEXT("|")))
711         Объявляет — FString UpdatedCategory = NewCategoryPath;
712         Если (VarCategory.Len() > DraggedCategoryPath.Len())
714           Записывает в UpdatedCategory значение NewCategoryPath + VarCategory.RightChop(DraggedCategoryPath.Len())
716         Вызывает Delegates.SetVariableCategory(Var.Name.ToString(), UpdatedCategory)
720   Иначе
720     Если (DraggedType == ERigVMExplorerElementType::FunctionCategory)
722       Объявляет — TArray<URigVMLibraryNode*> Functions = Delegates.GetFunctions();
723       Перебор — for (URigVMLibraryNode* Function : Functions)
725         Объявляет — FString FunctionCategory = Delegates.GetFunctionCategory(Function->GetPathName());
727         Если (FunctionCategory == DraggedCategoryPath || FunctionCategory.StartsWith(DraggedCategoryPath + TEXT("|")))
729           Объявляет — FString UpdatedCategory = NewCategoryPath;
730           Если (FunctionCategory.Len() > DraggedCategoryPath.Len())
732             Записывает в UpdatedCategory значение NewCategoryPath + FunctionCategory.RightChop(DraggedCategoryPath.Len())
734           Вызывает Delegates.SetFunctionCategory(Function->GetPathName(), UpdatedCategory)
739   Вызывает TreeView->RefreshTreeView()
740   Возвращает FReply::Handled()
744 Если (TargetType == ERigVMExplorerElementType::VariableCategory && DropZone == EItemDropZone::OntoItem)
748   Объявляет — FString CategoryPath = TargetItem->Key.Name;
750   Вызывает Delegates.SetVariableCategory(DraggedElement.Name, CategoryPath)
751   Вызывает TreeView->RefreshTreeView()
752   Возвращает FReply::Handled()
756 Если (TargetType == DraggedType && (DropZone == EItemDropZone::AboveItem || DropZone == EItemDropZone::BelowItem))
760   Объявляет — TArray<FRigVMGraphVariableDescription> Variables;
761   Если (DraggedType == ERigVMExplorerElementType::Variable)
763     Записывает в Variables значение Delegates.GetVariables()
765   Иначе
765     Если (DraggedType == ERigVMExplorerElementType::LocalVariable)
767       Записывает в Variables значение Delegates.GetLocalVariables()
771   Объявляет — int32 SourceIndex = INDEX_NONE;
772   Цикл — for (int32 i = 0; i < Variables.Num(); ++i)
774     Если (Variables[i].Name.ToString() == DraggedElement.Name)
776       Записывает в SourceIndex значение i
777       Выходит из ближайшего цикла или switch — break;
782   Объявляет — int32 TargetIndex = INDEX_NONE;
783   Цикл — for (int32 i = 0; i < Variables.Num(); ++i)
785     Если (Variables[i].Name.ToString() == TargetItem->Key.Name)
787       Записывает в TargetIndex значение i
789       Если (DropZone == EItemDropZone::BelowItem)
791         Операция — TargetIndex++
793       Выходит из ближайшего цикла или switch — break;
797   Если (SourceIndex != INDEX_NONE && TargetIndex != INDEX_NONE)
801     Объявляет — FString TargetCategory = Delegates.GetVariableCategory(TargetItem->Key.Name);
802     Объявляет — FString CurrentCategory = Delegates.GetVariableCategory(DraggedElement.Name);
803     Если (TargetCategory != CurrentCategory)
805       Вызывает Delegates.SetVariableCategory(DraggedElement.Name, TargetCategory)
810     Если (SourceIndex < TargetIndex)
812       Операция — TargetIndex--
815     Объявляет — bool bSuccess = false;
816     Если (DraggedType == ERigVMExplorerElementType::Variable)
818       Записывает в bSuccess значение Delegates.OnReorderVariable.Execute(DraggedElement, TargetIndex)
820     Иначе
820       Если (DraggedType == ERigVMExplorerElementType::LocalVariable)
822         Записывает в bSuccess значение Delegates.OnReorderLocalVariable.Execute(DraggedElement, TargetIndex)
825     Если (bSuccess)
827       Вызывает TreeView->RefreshTreeView()
828       Возвращает FReply::Handled()
833 Возвращает FReply::Unhandled()
```

<a id="sym-741287"></a>

## SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 836 · function

```
void SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph()
```

AST · строки 836–876

```
838 Объявляет — using namespace UE::RigVMEditor;
840 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRigVMEditorGraphExplorerTreeView::UpdateIsUsedInGraph)
842 Если (!WeakExplorerElement.IsValid())
844   Завершает вызов без значения
847 Если (const TSharedPtr<UE::RigVMEditor::FRigVMEdGraphNodeRegistry> EdGraphNodeRegistry = GetEdGraphNodeRegistry())
849   Вызывает OptionalIsUsedInGraph.Reset()
851   Объявляет — const FRigVMExplorerElementKey& Key = WeakExplorerElement.Pin()->Key;
853   Записывает в OptionalIsUsedInGraph значение EdGraphNodeRegistry->GetConnectedEdGrapNodes().ContainsByPredicate( [&Key](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { const URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr; const URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr; if (VariableNode) { return VariableNode->GetVariableName() == Key.Name; } else if (FunctionReferenceNode) { return FunctionReferenceNode->GetFunctionIdentifier().GetFunctionName() == Key.Name; } return false; })
```

<a id="sym-741288"></a>

## SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph::__anoncfae62660902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 855 · function

```
SRigVMEditorGraphExplorerItem::UpdateIsUsedInGraph::__anoncfae62660902(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 855–874

```
854 Захват лямбды — [&Key]
856 Объявляет — const URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
860 Объявляет — const URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
864 Если (VariableNode)
866   Возвращает VariableNode->GetVariableName() == Key.Name
868 Иначе
868   Если (FunctionReferenceNode)
870     Возвращает FunctionReferenceNode->GetFunctionIdentifier().GetFunctionName() == Key.Name
873 Возвращает false
```

<a id="sym-741289"></a>

## SRigVMEditorGraphExplorerItem::GetEdGraphNodeRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 878 · function

```
TSharedPtr<UE::RigVMEditor::FRigVMEdGraphNodeRegistry> SRigVMEditorGraphExplorerItem::GetEdGraphNodeRegistry() const
```

AST · строки 878–902

```
880 Объявляет — const TSharedPtr<SRigVMEditorGraphExplorer> GraphExplorer = WeakTreeView.IsValid() ? WeakTreeView.Pin()->GetGraphExplorer() : nullptr;
881 Если (!WeakExplorerElement.IsValid() || !GraphExplorer.IsValid())
884   Возвращает nullptr
887 Объявляет — const FRigVMExplorerElementKey& Key = WeakExplorerElement.Pin()->Key;
889 Если (Key.Type == ERigVMExplorerElementType::Variable || Key.Type == ERigVMExplorerElementType::LocalVariable)
892   Возвращает GraphExplorer->GetEdGraphNodeVariableRegistry()
894 Иначе
894   Если (Key.Type == ERigVMExplorerElementType::Function)
896     Возвращает GraphExplorer->GetEdGraphNodeFunctionRegistry()
898   Иначе
900     Возвращает nullptr
```

<a id="sym-741290"></a>

## FRigVMEditorGraphExplorerTreeElement::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 905 · function

```
TSharedRef<ITableRow> FRigVMEditorGraphExplorerTreeElement::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigVMEditorGraphExplorerTreeElement> InElement,TSharedPtr<SRigVMEditorGraphExplorerTreeView> InTreeView)
```

AST · строки 905–910

```
908 Возвращает SNew(SRigVMEditorGraphExplorerItem, InOwnerTable, InElement, InTreeView) .OnAddClickedOnSection(InTreeView.Get(), &SRigVMEditorGraphExplorerTreeView::OnAddButtonClickedOnSection)
```

<a id="sym-741291"></a>

## FRigVMEditorGraphExplorerTreeElement::RequestRename

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 912 · function

```
void FRigVMEditorGraphExplorerTreeElement::RequestRename()
```

AST · строки 912–919

```
915 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { OnRenameRequested.ExecuteIfBound(); })
```

<a id="sym-741292"></a>

## FRigVMEditorGraphExplorerTreeElement::RequestRename::__anoncfae62660a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 916 · function

```
FRigVMEditorGraphExplorerTreeElement::RequestRename::__anoncfae62660a02()
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — [this]
917 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-741293"></a>

## SRigVMEditorGraphExplorerTreeView::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 921 · function

```
void SRigVMEditorGraphExplorerTreeView::Construct(const FArguments & InArgs,const TSharedRef<SRigVMEditorGraphExplorer> & InGraphExplorer)
```

AST · строки 921–942

```
923 Записывает в WeakGraphExplorer значение InGraphExplorer
925 Записывает в Delegates значение InArgs._RigTreeDelegates
927 Объявляет — STreeView<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::FArguments SuperArgs;
928 Вызывает SuperArgs.SelectionMode(ESelectionMode::Single)
929 Вызывает SuperArgs.TreeItemsSource(&RootElements)
930 Вызывает SuperArgs.OnGenerateRow(this, &SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget)
931 Вызывает SuperArgs.OnGetChildren(this, &SRigVMEditorGraphExplorerTreeView::HandleGetChildrenForTree)
932 Вызывает SuperArgs.HighlightParentNodesForSelection(true)
933 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
934 Вызывает SuperArgs.OnGeneratePinnedRow(this, &SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget)
935 Вызывает SuperArgs.OnMouseButtonClick(this, &SRigVMEditorGraphExplorerTreeView::OnItemClicked)
936 Вызывает SuperArgs.OnMouseButtonDoubleClick(this, &SRigVMEditorGraphExplorerTreeView::OnItemDoubleClicked)
937 Вызывает SuperArgs.OnSelectionChanged(FRigVMGraphExplorer_OnSelectionChanged::CreateRaw(&Delegates, &FRigVMEditorGraphExplorerTreeDelegates::HandleSelectionChanged))
938 Вызывает SuperArgs.OnContextMenuOpening(FRigVMGraphExplorer_OnRequestContextMenu::CreateRaw(&Delegates, &FRigVMEditorGraphExplorerTreeDelegates::RequestContextMenu))
941 Вызывает STreeView<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>::Construct(SuperArgs)
```

<a id="sym-741294"></a>

## SRigVMEditorGraphExplorerTreeView::RefreshTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 944 · function

```
void SRigVMEditorGraphExplorerTreeView::RefreshTreeView(bool bRebuildContent)
```

AST · строки 944–1276

```
946 Объявляет — TArray<FRigVMExplorerElementKey> Selection;
947 Объявляет — FString FilterTextStr = FilterText.ToString();
949 Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> NewElement;
950 Если (bRebuildContent)
953   Объявляет — TMap<FRigVMExplorerElementKey, bool> ExpansionState;
954   Перебор — for (TPair<FRigVMExplorerElementKey, TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> Pair : ElementMap)
956     Записывает в ExpansionState.FindOrAdd(Pair.Key) значение IsItemExpanded(Pair.Value)
959   Записывает в Selection значение GetSelectedKeys()
962   Вызывает SaveAndClearSparseItemInfos()
964   Вызывает RootElements.Reset()
965   Вызывает ElementMap.Reset()
966   Вызывает ParentMap.Reset()
972   Объявляет — FRigVMExplorerElementKey SectionKey(ERigVMExplorerElementType::Section, GraphsSectionName.ToString());
973   Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SectionItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(SectionKey, SharedThis(this));
974   Вызывает ElementMap.Add(SectionKey, SectionItem)
975   Вызывает RootElements.Add(SectionItem)
976   Вызывает SetItemExpansion(SectionItem, true)
978   Объявляет — TArray<const URigVMGraph*> Graphs = Delegates.GetRootGraphs();
979   Перебор — for (const URigVMGraph* Graph : Graphs)
981     Объявляет — FRigVMExplorerElementKey Key(ERigVMExplorerElementType::Graph, Graph->GetNodePath());
982     Вызывает ParentMap.Add(Key, SectionKey)
986   Цикл — for (int32 i=0; i<Graphs.Num(); ++i)
988     Объявляет — const URigVMGraph* Graph = Graphs[i];
990     Объявляет — FRigVMExplorerElementKey Key(ERigVMExplorerElementType::Graph, Graph->GetNodePath());
992     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> NewItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(Key, SharedThis(this));
993     Вызывает ElementMap.Add(Key, NewItem)
994     Вызывает SetItemExpansion(NewItem, true)
996     Объявляет — TArray<const URigVMGraph*> ChildrenGraphs = Delegates.GetChildrenGraphs(Key.Name);
997     Перебор — for (const URigVMGraph* Child : ChildrenGraphs)
999       Объявляет — FRigVMExplorerElementKey ChildKey(ERigVMExplorerElementType::Graph, Child->GetNodePath());
1000       Вызывает ParentMap.Add(ChildKey, Key)
1001       Вызывает Graphs.Add(Child)
1004     Объявляет — TArray<URigVMNode*> EventNodes = Delegates.GetEventNodesInGraph(Key.Name);
1005     Перебор — for (const URigVMNode* EventNode : EventNodes)
1008       Объявляет — FRigVMExplorerElementKey EventKey(ERigVMExplorerElementType::Event, EventNode->GetNodePath());
1009       Вызывает ParentMap.Add(EventKey, Key)
1010       Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> EventItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(EventKey, SharedThis(this));
1011       Вызывает ElementMap.Add(EventKey, EventItem)
1012       Вызывает NewItem->Children.Add(EventItem)
1015     Объявляет — FRigVMExplorerElementKey ParentKey = ParentMap.FindChecked(Key);
1016     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> ParentItem = ElementMap.FindChecked(ParentKey);
1018     Вызывает ParentItem->Children.Add(NewItem)
1024   Объявляет — FRigVMExplorerElementKey SectionKey(ERigVMExplorerElementType::Section, FunctionsSectionName.ToString());
1025   Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SectionItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(SectionKey, SharedThis(this));
1026   Вызывает ElementMap.Add(SectionKey, SectionItem)
1027   Вызывает RootElements.Add(SectionItem)
1028   Вызывает SetItemExpansion(SectionItem, true)
1030   Объявляет — TArray<URigVMLibraryNode*> Functions = Delegates.GetFunctions();
1031   Перебор — for (const URigVMLibraryNode* Function : Functions)
1033     Объявляет — const FString Category = Function->GetNodeCategory();
1034     Объявляет — TArray<FString> SingleCategories;
1035     Вызывает Category.ParseIntoArray(SingleCategories, TEXT("|"))
1036     Объявляет — FString CategoryParentPath;
1037     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> PreviousParentItem = SectionItem;
1038     Перебор — for (const FString& SingleCategory : SingleCategories)
1040       Если (!CategoryParentPath.IsEmpty())
1042         Вызывает CategoryParentPath.Append(TEXT("|"))
1044       Вызывает CategoryParentPath.Append(SingleCategory)
1045       Объявляет — FRigVMExplorerElementKey ParentKey(ERigVMExplorerElementType::FunctionCategory, CategoryParentPath);
1046       Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> ParentItem = FindElement(ParentKey);
1047       Если (!ParentItem)
1049         Записывает в ParentItem значение MakeShared<FRigVMEditorGraphExplorerTreeElement>(ParentKey, SharedThis(this))
1050         Вызывает ElementMap.Add(ParentKey, ParentItem)
1051         Вызывает ParentMap.Add(ParentKey, PreviousParentItem->Key)
1052         Вызывает PreviousParentItem->Children.Add(ParentItem)
1053         Вызывает SetItemExpansion(ParentItem, true)
1055       Записывает в PreviousParentItem значение ParentItem
1058     Объявляет — FRigVMExplorerElementKey Key(ERigVMExplorerElementType::Function, Function->GetNodePath());
1060     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> NewItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(Key, SharedThis(this));
1061     Вызывает ElementMap.Add(Key, NewItem)
1062     Вызывает ParentMap.Add(Key, PreviousParentItem->Key)
1063     Вызывает PreviousParentItem->Children.Add(NewItem)
1064     Вызывает SetItemExpansion(NewItem, true)
1070   Объявляет — FRigVMExplorerElementKey SectionKey(ERigVMExplorerElementType::Section, VariablesSectionName.ToString());
1071   Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SectionItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(SectionKey, SharedThis(this));
1072   Вызывает ElementMap.Add(SectionKey, SectionItem)
1073   Вызывает RootElements.Add(SectionItem)
1074   Вызывает SetItemExpansion(SectionItem, true)
1076   Объявляет — TArray<FRigVMGraphVariableDescription> Variables = Delegates.GetVariables();
1077   Перебор — for (const FRigVMGraphVariableDescription& Variable : Variables)
1079     Объявляет — const FString Category = Variable.Category.ToString();
1080     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> PreviousParentItem = SectionItem;
1081     Если (!Category.Equals(UEdGraphSchema_K2::VR_DefaultCategory.ToString()))
1083       Объявляет — TArray<FString> SingleCategories;
1084       Вызывает Category.ParseIntoArray(SingleCategories, TEXT("|"))
1085       Объявляет — FString CategoryParentPath;
1086       Перебор — for (const FString& SingleCategory : SingleCategories)
1088         Если (!CategoryParentPath.IsEmpty())
1090           Вызывает CategoryParentPath.Append(TEXT("|"))
1092         Вызывает CategoryParentPath.Append(SingleCategory)
1093         Объявляет — FRigVMExplorerElementKey ParentKey(ERigVMExplorerElementType::VariableCategory, CategoryParentPath);
1094         Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> ParentItem = FindElement(ParentKey);
1095         Если (!ParentItem)
1097           Записывает в ParentItem значение MakeShared<FRigVMEditorGraphExplorerTreeElement>(ParentKey, SharedThis(this))
1098           Вызывает ElementMap.Add(ParentKey, ParentItem)
1099           Вызывает ParentMap.Add(ParentKey, PreviousParentItem->Key)
1100           Вызывает PreviousParentItem->Children.Add(ParentItem)
1101           Вызывает SetItemExpansion(ParentItem, true)
1103         Записывает в PreviousParentItem значение ParentItem
1107     Объявляет — FRigVMExplorerElementKey Key(ERigVMExplorerElementType::Variable, Variable.Name.ToString());
1109     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> NewItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(Key, SharedThis(this));
1110     Вызывает ElementMap.Add(Key, NewItem)
1111     Вызывает ParentMap.Add(Key, PreviousParentItem->Key)
1112     Вызывает PreviousParentItem->Children.Add(NewItem)
1113     Вызывает SetItemExpansion(NewItem, true)
1118   Если (Delegates.IsFunctionFocused())
1120     Объявляет — FRigVMExplorerElementKey SectionKey(ERigVMExplorerElementType::Section, LocalVariablesSectionName.ToString());
1121     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SectionItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(SectionKey, SharedThis(this));
1122     Вызывает ElementMap.Add(SectionKey, SectionItem)
1123     Вызывает RootElements.Add(SectionItem)
1124     Вызывает SetItemExpansion(SectionItem, true)
1126     Объявляет — TArray<FRigVMGraphVariableDescription> LocalVariables = Delegates.GetLocalVariables();
1127     Перебор — for (const FRigVMGraphVariableDescription& Variable : LocalVariables)
1129       Объявляет — FRigVMExplorerElementKey Key(ERigVMExplorerElementType::LocalVariable, Variable.Name.ToString());
1131       Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> NewItem = MakeShared<FRigVMEditorGraphExplorerTreeElement>(Key, SharedThis(this));
1132       Вызывает ElementMap.Add(Key, NewItem)
1133       Вызывает ParentMap.Add(Key, SectionItem->Key)
1134       Вызывает SectionItem->Children.Add(NewItem)
1135       Вызывает SetItemExpansion(NewItem, true)
1141   Если (!FilterText.IsEmpty())
1143     Перебор — for (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> RootElement : RootElements)
1145       Операция — struct Local { static bool ChildNameSatisfiesFilter(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement, const FString& InFilterText, FRigVMEditorGraphExplorerTreeDelegates& Delegates) { FText DisplayName; switch (InElement->Key.Type) { case ERigVMExplorerElementType::Graph: { DisplayName = Delegates.GetGraphDisplayName(InElement->Key.Name); break; } case ERigVMExplorerElementType::Event: { DisplayName = Delegates.GetEventDisplayName(InElement->Key.Name); break; } case ERigVMExplorerElementType::Function: case ERigVMExplorerElementType::Variable: case ERigVMExplorerElementType::LocalVariable: case ERigVMExplorerElementType::FunctionCategory: case ERigVMExplorerElementType::VariableCategory: { DisplayName = FText::FromString(InElement->Key.Name); break; } } if (InFilterText.IsEmpty() || DisplayName.ToString().Contains(InFilterText)) { return true; } return false; } static bool HasVisibleChildren(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement, const FString& InFilterText, FRigVMEditorGraphExplorerTreeDelegates& Delegates) { TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> NewChildren; NewChildren.Reserve(InElement->Children.Num()); for (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Child : InElement->Children) { if (HasVisibleChildren(Child, InFilterText, Delegates) || ChildNameSatisfiesFilter(Child, InFilterText, Delegates)) { NewChildren.Add(Child); } } InElement->Children = NewChildren; return !NewChildren.IsEmpty(); } }
1195       Объявляет — TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> NewChildren;
1196       Вызывает NewChildren.Reserve(RootElement->Children.Num())
1197       Перебор — for (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Child : RootElement->Children)
1199         Если (Local::HasVisibleChildren(Child, FilterTextStr, Delegates) || Local::ChildNameSatisfiesFilter(Child, FilterTextStr, Delegates))
1201           Вызывает NewChildren.Add(Child)
1204       Записывает в RootElement->Children значение NewChildren
1209   Если (bWasAddNewItemClicked)
1211     Перебор — for (TPair<FRigVMExplorerElementKey, TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>& Element : ElementMap)
1213       Если (!ExpansionState.Contains(Element.Key))
1215         Записывает в NewElement значение Element.Value
1216         Выходит из ближайшего цикла или switch — break;
1223   Если (ExpansionState.Num() == 0)
1225     Перебор — for (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> RootElement : RootElements)
1227       Вызывает SetExpansionRecursive(RootElement, false, true)
1231   Иначе
1231     Если (ExpansionState.Num() < ElementMap.Num())
1233       Перебор — for (const TPair<FRigVMExplorerElementKey, TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>& Element : ElementMap)
1235         Если (!ExpansionState.Contains(Element.Key))
1237           Вызывает SetItemExpansion(Element.Value, true)
1243   Перебор — for (const TPair<FRigVMExplorerElementKey, TSharedPtr<FRigVMEditorGraphExplorerTreeElement>>& Pair : ElementMap)
1245     Вызывает RestoreSparseItemInfos(Pair.Value)
1250 Вызывает RequestTreeRefresh()
1252 Если (!bWasAddNewItemClicked || !NewElement.IsValid())
1254   Объявляет — TGuardValue<bool> Guard(Delegates.bSuspendSelectionDelegate, true);
1255   Вызывает ClearSelection()
1257   Если (!Selection.IsEmpty())
1259     Объявляет — TArray<FRigVMExplorerElementKey> SelectedElements;
1260     Перебор — for(const FRigVMExplorerElementKey& SelectedPath : Selection)
1262       Вызывает SelectedElements.Add(SelectedPath)
1264     Если (!SelectedElements.IsEmpty())
1266       Вызывает SetSelection(SelectedElements)
1270   Записывает в Selection значение GetSelectedKeys()
1272 Иначе
1274   Вызывает NewElement->RequestRename()
```

<a id="sym-741295"></a>

## SRigVMEditorGraphExplorerTreeView::RefreshTreeView::Local::ChildNameSatisfiesFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1147 · function

```
bool SRigVMEditorGraphExplorerTreeView::RefreshTreeView::Local::ChildNameSatisfiesFilter(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement,const FString & InFilterText,FRigVMEditorGraphExplorerTreeDelegates & Delegates)
```

AST · строки 1147–1178

```
1149 Объявляет — FText DisplayName;
1150 Выбор ветви — switch (InElement->Key.Type)
1152   Ветка ERigVMExplorerElementType::Graph
1154     Записывает в DisplayName значение Delegates.GetGraphDisplayName(InElement->Key.Name)
1155     Выходит из ближайшего цикла или switch — break;
1157   Ветка ERigVMExplorerElementType::Event
1159     Записывает в DisplayName значение Delegates.GetEventDisplayName(InElement->Key.Name)
1160     Выходит из ближайшего цикла или switch — break;
1162   Ветка ERigVMExplorerElementType::Function
1163   Ветка ERigVMExplorerElementType::Variable
1164   Ветка ERigVMExplorerElementType::LocalVariable
1165   Ветка ERigVMExplorerElementType::FunctionCategory
1166   Ветка ERigVMExplorerElementType::VariableCategory
1168     Записывает в DisplayName значение FText::FromString(InElement->Key.Name)
1169     Выходит из ближайшего цикла или switch — break;
1173 Если (InFilterText.IsEmpty() || DisplayName.ToString().Contains(InFilterText))
1175   Возвращает true
1177 Возвращает false
```

<a id="sym-741296"></a>

## SRigVMEditorGraphExplorerTreeView::RefreshTreeView::Local::HasVisibleChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1180 · function

```
bool SRigVMEditorGraphExplorerTreeView::RefreshTreeView::Local::HasVisibleChildren(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement,const FString & InFilterText,FRigVMEditorGraphExplorerTreeDelegates & Delegates)
```

AST · строки 1180–1193

```
1182 Объявляет — TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> NewChildren;
1183 Вызывает NewChildren.Reserve(InElement->Children.Num())
1184 Перебор — for (TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Child : InElement->Children)
1186   Если (HasVisibleChildren(Child, InFilterText, Delegates) || ChildNameSatisfiesFilter(Child, InFilterText, Delegates))
1188     Вызывает NewChildren.Add(Child)
1191 Записывает в InElement->Children значение NewChildren
1192 Возвращает !NewChildren.IsEmpty()
```

<a id="sym-741297"></a>

## SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1278 · function

```
TSharedRef<ITableRow> SRigVMEditorGraphExplorerTreeView::MakeTableRowWidget(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1278–1282

```
1281 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this))
```

<a id="sym-741298"></a>

## SRigVMEditorGraphExplorerTreeView::SetExpansionRecursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1284 · function

```
void SRigVMEditorGraphExplorerTreeView::SetExpansionRecursive(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 1284–1305

```
1286 Вызывает SetItemExpansion(InElement, bShouldBeExpanded)
1288 Если (bTowardsParent)
1290   Если (const FRigVMExplorerElementKey* ParentKey = ParentMap.Find(InElement->Key))
1292     Если (TSharedPtr<FRigVMEditorGraphExplorerTreeElement>* ParentItem = ElementMap.Find(*ParentKey))
1294       Вызывает SetExpansionRecursive(*ParentItem, bTowardsParent, bShouldBeExpanded)
1298 Иначе
1300   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
1302     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex], bTowardsParent, bShouldBeExpanded)
```

<a id="sym-741299"></a>

## SRigVMEditorGraphExplorerTreeView::HandleGetChildrenForTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1307 · function

```
void SRigVMEditorGraphExplorerTreeView::HandleGetChildrenForTree(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InItem,TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> & OutChildren)
```

AST · строки 1307–1311

```
1310 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-741300"></a>

## SRigVMEditorGraphExplorerTreeView::GetKeys

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1313 · function

```
TArray<FRigVMExplorerElementKey> SRigVMEditorGraphExplorerTreeView::GetKeys() const
```

AST · строки 1313–1319

```
1315 Объявляет — TArray<FRigVMExplorerElementKey> Keys;
1316 Вызывает ElementMap.GenerateKeyArray(Keys)
1318 Возвращает Keys
```

<a id="sym-741301"></a>

## SRigVMEditorGraphExplorerTreeView::GetSelectedKeys

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1321 · function

```
TArray<FRigVMExplorerElementKey> SRigVMEditorGraphExplorerTreeView::GetSelectedKeys() const
```

AST · строки 1321–1333

```
1323 Объявляет — TArray<FRigVMExplorerElementKey> Keys;
1324 Объявляет — TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> SelectedElements = GetSelectedItems();
1325 Перебор — for(const TSharedPtr<FRigVMEditorGraphExplorerTreeElement>& SelectedElement : SelectedElements)
1327   Если (SelectedElement.IsValid())
1329     Вызывает Keys.AddUnique(SelectedElement->Key)
1332 Возвращает Keys
```

<a id="sym-741302"></a>

## SRigVMEditorGraphExplorerTreeView::SetSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1335 · function

```
void SRigVMEditorGraphExplorerTreeView::SetSelection(TArray<FRigVMExplorerElementKey> & InSelectedKeys)
```

AST · строки 1335–1347

```
1337 Вызывает ClearSelection()
1338 Объявляет — TArray<TSharedPtr<FRigVMEditorGraphExplorerTreeElement>> Selection;
1339 Перебор — for (const FRigVMExplorerElementKey& Key : InSelectedKeys)
1341   Если (TSharedPtr<FRigVMEditorGraphExplorerTreeElement>* Element = ElementMap.Find(Key))
1343     Вызывает Selection.Add(*Element)
1346 Вызывает SetItemSelection(Selection, true, ESelectInfo::Direct)
```

<a id="sym-741303"></a>

## SRigVMEditorGraphExplorerTreeView::FindElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1349 · function

```
TSharedPtr<FRigVMEditorGraphExplorerTreeElement> SRigVMEditorGraphExplorerTreeView::FindElement(const FRigVMExplorerElementKey & Key)
```

AST · строки 1349–1356

```
1351 Если (TSharedPtr<FRigVMEditorGraphExplorerTreeElement>* Element = ElementMap.Find(Key))
1353   Возвращает *Element
1355 Возвращает nullptr
```

<a id="sym-741304"></a>

## SRigVMEditorGraphExplorerTreeView::OnItemClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1358 · function

```
void SRigVMEditorGraphExplorerTreeView::OnItemClicked(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement)
```

AST · строки 1358–1391

```
1360 Выбор ветви — switch(InElement->Key.Type)
1362   Ветка ERigVMExplorerElementType::Section
1364     Объявляет — FRigVMExplorerElementKey SectionKey(ERigVMExplorerElementType::Section, InElement->Key.Name);
1365     Объявляет — TSharedPtr<FRigVMEditorGraphExplorerTreeElement> Section = ElementMap.FindChecked(SectionKey);
1366     Вызывает SetItemExpansion(Section, !IsItemExpanded(Section))
1367     Выходит из ближайшего цикла или switch — break;
1369   Ветка ERigVMExplorerElementType::Graph
1371     Вызывает Delegates.GraphClicked(InElement->Key.Name)
1372     Выходит из ближайшего цикла или switch — break;
1374   Ветка ERigVMExplorerElementType::Event
1376     Вызывает Delegates.EventClicked(InElement->Key.Name)
1377     Выходит из ближайшего цикла или switch — break;
1379   Ветка ERigVMExplorerElementType::Function
1381     Вызывает Delegates.FunctionClicked(InElement->Key.Name)
1382     Выходит из ближайшего цикла или switch — break;
1384   Ветка ERigVMExplorerElementType::Variable
1385   Ветка ERigVMExplorerElementType::LocalVariable
1387     Вызывает Delegates.VariableClicked(InElement->Key)
1388     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741305"></a>

## SRigVMEditorGraphExplorerTreeView::OnItemDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1393 · function

```
void SRigVMEditorGraphExplorerTreeView::OnItemDoubleClicked(TSharedPtr<FRigVMEditorGraphExplorerTreeElement> InElement)
```

AST · строки 1393–1417

```
1395 Выбор ветви — switch(InElement->Key.Type)
1397   Ветка ERigVMExplorerElementType::Section
1398   Ветка ERigVMExplorerElementType::Variable
1399   Ветка ERigVMExplorerElementType::LocalVariable
1401     Выходит из ближайшего цикла или switch — break;
1403   Ветка ERigVMExplorerElementType::Graph
1405     Вызывает Delegates.GraphDoubleClicked(InElement->Key.Name)
1406     Выходит из ближайшего цикла или switch — break;
1408   Ветка ERigVMExplorerElementType::Event
1410     Вызывает Delegates.EventDoubleClicked(InElement->Key.Name)
1412   Ветка ERigVMExplorerElementType::Function
1414     Вызывает Delegates.FunctionDoubleClicked(InElement->Key.Name)
```

<a id="sym-741306"></a>

## SRigVMEditorGraphExplorerTreeView::OnAddButtonClickedOnSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1419 · function

```
FReply SRigVMEditorGraphExplorerTreeView::OnAddButtonClickedOnSection(const FRigVMExplorerElementKey & InSectionKey)
```

AST · строки 1419–1444

```
1421 Записывает в bWasAddNewItemClicked значение true
1422 Если (InSectionKey.Name == GraphsSectionName.ToString())
1424   Вызывает Delegates.CreateGraph()
1425   Возвращает FReply::Handled()
1427 Иначе
1427   Если (InSectionKey.Name == FunctionsSectionName.ToString())
1429     Вызывает Delegates.CreateFunction()
1430     Возвращает FReply::Handled()
1432   Иначе
1432     Если (InSectionKey.Name == VariablesSectionName.ToString())
1434       Вызывает Delegates.CreateVariable()
1435       Возвращает FReply::Handled()
1437     Иначе
1437       Если (InSectionKey.Name == LocalVariablesSectionName.ToString())
1439         Вызывает Delegates.CreateLocalVariable()
1440         Возвращает FReply::Handled()
1442 Записывает в bWasAddNewItemClicked значение false
1443 Возвращает FReply::Unhandled()
```

<a id="sym-741307"></a>

## SRigVMEditorGraphExplorerTreeView::GetSectionType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1446 · function

```
ERigVMGraphExplorerSectionType SRigVMEditorGraphExplorerTreeView::GetSectionType(const FRigVMExplorerElementKey & Key) const
```

AST · строки 1446–1469

```
1448 Если (Key.Type == ERigVMExplorerElementType::Section)
1450   Если (Key.Name == GraphsSectionName.ToString())
1452     Возвращает ERigVMGraphExplorerSectionType::Graphs
1454   Иначе
1454     Если (Key.Name == FunctionsSectionName.ToString())
1456       Возвращает ERigVMGraphExplorerSectionType::Functions
1458     Иначе
1458       Если (Key.Name == VariablesSectionName.ToString())
1460         Возвращает ERigVMGraphExplorerSectionType::Variables
1462       Иначе
1462         Если (Key.Name == LocalVariablesSectionName.ToString())
1464           Возвращает ERigVMGraphExplorerSectionType::LocalVariables
1468 Возвращает ERigVMGraphExplorerSectionType::None
```

<a id="sym-741308"></a>

## SRigVMEditorGraphExplorerTreeView::GetGraphExplorer

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorGraphExplorerTreeView.cpp, строка 1471 · function

```
TSharedPtr<SRigVMEditorGraphExplorer> SRigVMEditorGraphExplorerTreeView::GetGraphExplorer() const
```

AST · строки 1471–1474

```
1473 Возвращает WeakGraphExplorer.IsValid() ? WeakGraphExplorer.Pin() : nullptr
```

<a id="sym-741309"></a>

## SRigVMEditorSelectedDebugObjectWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 23 · function

```
void SRigVMEditorSelectedDebugObjectWidget::Construct(const FArguments & InArgs,TSharedPtr<IRigVMEditor> InEditor)
```

AST · строки 23–105

```
25 Записывает в Editor значение InEditor
27 Вызывает GenerateDebugWorldNames(false)
28 Вызывает GenerateDebugObjectInstances(false)
30 Записывает в LastObjectObserved значение nullptr
32 Записывает в DebugWorldsComboBox значение SNew(STextComboBox) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("RigVMDebugWorldTooltip", "Select a world to debug, will filter what to debug if no specific object selected"), nullptr, FString(), TEXT("DebugWorld"))) .OptionsSource(&DebugWorldNames) .InitiallySelectedItem(GetDebugWorldName()) .Visibility(this, &SRigVMEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible) .OnComboBoxOpening(this, &SRigVMEditorSelectedDebugObjectWidget::GenerateDebugWorldNames, true) .OnSelectionChanged(this, &SRigVMEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged) .ContentPadding(FMargin(0.f, 4.f))
44 Записывает в DebugObjectsComboBox значение SNew(SComboBox<TSharedPtr<FRigVMDebugObjectInstance>>) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("RigVMDebugObjectTooltip", "Select an object to debug, if set to none will debug any object"), nullptr, FString(), TEXT("DebugObject"))) .OptionsSource(&DebugObjects) .InitiallySelectedItem(GetDebugObjectInstance()) .OnComboBoxOpening(this, &SRigVMEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances, true) .OnSelectionChanged(this, &SRigVMEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged) .OnGenerateWidget(this, &SRigVMEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget) .ContentPadding(FMargin(0.f, 4.f)) .AddMetaData<FTagMetaData>(TEXT("SelectDebugObjectCobmo")) [ SNew(STextBlock) .Text(this, &SRigVMEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel) ]
62 Объявляет — const TSharedRef<SWidget> BrowseButton = PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateSP(this, &SRigVMEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked), LOCTEXT("DebugSelectActor", "Select and frame the debug actor in the Level Editor."), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SRigVMEditorSelectedDebugObjectWidget::IsDebugObjectSelected)) );
69 Объявляет — TSharedRef<SWidget> DebugObjectSelectionWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ DebugObjectsComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f) [ BrowseButton ];
86 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ DebugWorldsComboBox.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f) .AutoWidth() [ DebugObjectSelectionWidget ] ]
```

<a id="sym-741310"></a>

## SRigVMEditorSelectedDebugObjectWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 107 · function

```
void SRigVMEditorSelectedDebugObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 107–136

```
109 Если (FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
111   Если (UObject* Object = Blueprint->GetObjectBeingDebugged())
113     Если (Object != LastObjectObserved.Get())
119       Вызывает GenerateDebugObjectInstances(/*bRestoreSelection =*/true)
121       Записывает в LastObjectObserved значение Object
124   Иначе
126     Записывает в LastObjectObserved значение nullptr
129     Объявляет — TSharedPtr<FRigVMDebugObjectInstance> CurrentSelection = DebugObjectsComboBox->GetSelectedItem();
130     Если (CurrentSelection.IsValid() && CurrentSelection->IsEditorObject())
132       Вызывает GenerateDebugObjectInstances(false)
```

<a id="sym-741311"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetNoDebugString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 138 · function

```
const FString & SRigVMEditorSelectedDebugObjectWidget::GetNoDebugString() const
```

Границы Ctags · строки 138–141

```
140 Возвращает NSLOCTEXT("BlueprintEditor", "DebugObjectNothingSelected", "No debug object selected").ToString()
```

<a id="sym-741312"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugAllWorldsString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 143 · function

```
const FString & SRigVMEditorSelectedDebugObjectWidget::GetDebugAllWorldsString() const
```

Границы Ctags · строки 143–146

```
145 Возвращает NSLOCTEXT("BlueprintEditor", "DebugWorldNothingSelected", "All Worlds").ToString()
```

<a id="sym-741313"></a>

## SRigVMEditorSelectedDebugObjectWidget::OnRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 148 · function

```
void SRigVMEditorSelectedDebugObjectWidget::OnRefresh()
```

AST · строки 148–161

```
150 Если (GetRigVMAssetInterface())
152   Вызывает GenerateDebugWorldNames(false)
153   Вызывает GenerateDebugObjectInstances(false)
155   Если (DebugObjectsComboBox.IsValid())
157     Вызывает DebugWorldsComboBox->SetSelectedItem(GetDebugWorldName())
158     Вызывает DebugObjectsComboBox->SetSelectedItem(GetDebugObjectInstance())
```

<a id="sym-741314"></a>

## SRigVMEditorSelectedDebugObjectWidget::GenerateDebugWorldNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 163 · function

```
void SRigVMEditorSelectedDebugObjectWidget::GenerateDebugWorldNames(bool bRestoreSelection)
```

AST · строки 163–259

```
165 Вызывает DebugWorldNames.Empty()
166 Вызывает DebugWorlds.Empty()
168 Вызывает DebugWorlds.Add(nullptr)
169 Вызывает DebugWorldNames.Add(MakeShareable(new FString(GetDebugAllWorldsString())))
171 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
173   Объявляет — UWorld *TestWorld = *It;
176   Объявляет — const bool bIsValidDebugWorld = (TestWorld != nullptr) && TestWorld->WorldType == EWorldType::PIE && TestWorld->PersistentLevel != nullptr && TestWorld->PersistentLevel->OwningWorld == TestWorld;
181   Если (!bIsValidDebugWorld)
183     Переходит к следующей итерации — continue;
186   Объявляет — ENetMode NetMode = TestWorld->GetNetMode();
188   Объявляет — FString WorldName;
190   Выбор ветви — switch (NetMode)
192     Ветка NM_Standalone
193       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldStandalone", "Standalone").ToString()
194       Выходит из ближайшего цикла или switch — break;
196     Ветка NM_ListenServer
197       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldListenServer", "Listen Server").ToString()
198       Выходит из ближайшего цикла или switch — break;
200     Ветка NM_DedicatedServer
201       Записывает в WorldName значение NSLOCTEXT("BlueprintEditor", "DebugWorldDedicatedServer", "Dedicated Server").ToString()
202       Выходит из ближайшего цикла или switch — break;
204     Ветка NM_Client
205       Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(TestWorld))
207         Записывает в WorldName значение FString::Printf(TEXT("%s %d"), *NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString(), PieContext->PIEInstance - 1)
209       Выходит из ближайшего цикла или switch — break;
210   Операция — ;
212   Если (!WorldName.IsEmpty())
214     Если (FWorldContext* PieContext = GEngine->GetWorldContextFromWorld(TestWorld))
216       Если (!PieContext->CustomDescription.IsEmpty())
218         Обновляет WorldName операцией += с TEXT(" ") + PieContext->CustomDescription
226     Вызывает DebugWorlds.Add(TestWorld)
227     Вызывает DebugWorldNames.Add( MakeShareable(new FString(WorldName)) )
231 Если (DebugWorldsComboBox.IsValid())
234   Если (bRestoreSelection)
236     Объявляет — TSharedPtr<FString> CurrentDebugWorld = GetDebugWorldName();
237     Если (CurrentDebugWorld.IsValid())
239       Вызывает DebugWorldsComboBox->SetSelectedItem(CurrentDebugWorld)
244   Объявляет — TSharedPtr<FString> CurrentSelection = DebugWorldsComboBox->GetSelectedItem();
245   Если (DebugWorldNames.Find(CurrentSelection) == INDEX_NONE)
247     Если (DebugWorldNames.Num() > 0)
249       Вызывает DebugWorldsComboBox->SetSelectedItem(DebugWorldNames[0])
251     Иначе
253       Вызывает DebugWorldsComboBox->ClearSelection()
257   Вызывает DebugWorldsComboBox->RefreshOptions()
```

<a id="sym-741315"></a>

## SRigVMEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 261 · function

```
void SRigVMEditorSelectedDebugObjectWidget::GenerateDebugObjectInstances(bool bRestoreSelection)
```

AST · строки 261–468

```
263 Объявляет — TSharedPtr<IRigVMEditor> EditorPtr = Editor.Pin();
264 Если (!EditorPtr)
266   Завершает вызов без значения
270 Объявляет — TSharedPtr<FRigVMDebugObjectInstance> LastSelection = GetDebugObjectInstance();
273 Вызывает DebugObjects.Empty()
274 Вызывает DebugObjects.Add(MakeShareable(new FRigVMDebugObjectInstance(nullptr, GetNoDebugString())))
277 Объявляет — TArray<FRigVMCustomDebugObject> CustomDebugObjects;
278 Вызывает EditorPtr->GetDebugObjects(/*inout*/ CustomDebugObjects)
280 Перебор — for (const FRigVMCustomDebugObject& Entry : CustomDebugObjects)
282   Вызывает AddDebugObject(Entry.Object, Entry.NameOverride)
286 Объявляет — UWorld* DebugWorld = nullptr;
287 Если (DebugWorldsComboBox.IsValid())
289   Объявляет — TSharedPtr<FString> CurrentWorldSelection = DebugWorldsComboBox->GetSelectedItem();
290   Объявляет — int32 SelectedIndex = INDEX_NONE;
291   Цикл — for (int32 WorldIdx = 0; WorldIdx < DebugWorldNames.Num(); ++WorldIdx)
293     Если (DebugWorldNames[WorldIdx].IsValid() && CurrentWorldSelection.IsValid() && (*DebugWorldNames[WorldIdx] == *CurrentWorldSelection))
296       Записывает в SelectedIndex значение WorldIdx
297       Выходит из ближайшего цикла или switch — break;
300   Если (SelectedIndex > 0 && DebugWorldNames.IsValidIndex(SelectedIndex))
302     Записывает в DebugWorld значение DebugWorlds[SelectedIndex].Get()
306 Объявляет — UWorld* PreviewWorld = nullptr;
307 Если (FPreviewScene* PreviewScene = EditorPtr->GetPreviewScene())
309   Записывает в PreviewWorld значение PreviewScene->GetWorld()
312 Если (!EditorPtr->OnlyShowCustomDebugObjects())
317   Объявляет — bool bIncludeDerivedClasses = true;
318   Объявляет — TArray<UObject*> BlueprintInstances = GetRigVMAssetInterface()->GetArchetypeInstances(false, bIncludeDerivedClasses);
320   Цикл — for (auto It = BlueprintInstances.CreateIterator(); It; ++It)
322     Объявляет — UObject* TestObject = *It;
324     Если (PreviewWorld != nullptr && TestObject->IsIn(PreviewWorld))
326       Переходит к следующей итерации — continue;
330     Объявляет — bool bPendingKill = false;
331     Объявляет — UObject* ObjOuter = TestObject;
332     Тело цикла — do
334       Записывает в bPendingKill значение !IsValid(ObjOuter)
335       Записывает в ObjOuter значение ObjOuter->GetOuter()
332     Условие продолжения — (!bPendingKill && ObjOuter != nullptr)
338     Если (!TestObject->HasAnyFlags(RF_ClassDefaultObject) && !bPendingKill)
340       Записывает в ObjOuter значение TestObject
341       Объявляет — UWorld *ObjWorld = nullptr;
342       Объявляет — static bool bUseNewWorldCode = false;
343       Тело цикла — do // Run through at least once in case the TestObject is a UGameInstance
345         Объявляет — UGameInstance *ObjGameInstance = Cast<UGameInstance>(ObjOuter);
347         Записывает в ObjOuter значение ObjOuter->GetOuter()
348         Записывает в ObjWorld значение ObjGameInstance ? ObjGameInstance->GetWorld() : Cast<UWorld>(ObjOuter)
343       Условие продолжения — (ObjWorld == nullptr && ObjOuter != nullptr)
351       Если (ObjWorld)
354         Если (ObjWorld->PersistentLevel && ObjWorld->PersistentLevel->OwningWorld)
356           Записывает в ObjWorld значение ObjWorld->PersistentLevel->OwningWorld
360         Если (DebugWorld && ObjWorld != DebugWorld)
362           Переходит к следующей итерации — continue;
365         Если ((ObjWorld->WorldType == EWorldType::Editor) && (GUnrealEd->GetPIEViewport() == nullptr))
367           Вызывает AddDebugObject(TestObject)
369         Иначе
369           Если (ObjWorld->WorldType == EWorldType::PIE)
371             Вызывает AddDebugObject(TestObject)
434 Если (DebugObjectsComboBox.IsValid())
436   Если (bRestoreSelection)
438     Объявляет — TSharedPtr<FRigVMDebugObjectInstance> NewSelection = GetDebugObjectInstance();
439     Если (NewSelection.IsValid() && !NewSelection->IsEmptyObject())
442       Вызывает DebugObjectsComboBox->SetSelectedItem(NewSelection)
444     Иначе
444       Если (LastSelection.IsValid() && !LastSelection->IsEditorObject() && !LastSelection->IsEmptyObject())
447         Вызывает DebugObjects.Add(LastSelection)
448         Вызывает DebugObjectsComboBox->SetSelectedItem(LastSelection)
453   Объявляет — TSharedPtr<FRigVMDebugObjectInstance> CurrentSelection = DebugObjectsComboBox->GetSelectedItem();
454   Если (DebugObjects.Find(CurrentSelection) == INDEX_NONE)
456     Если (DebugObjects.Num() > 0)
458       Вызывает DebugObjectsComboBox->SetSelectedItem(DebugObjects[0])
460     Иначе
462       Вызывает DebugObjectsComboBox->ClearSelection()
466   Вызывает DebugObjectsComboBox->RefreshOptions()
```

<a id="sym-741316"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugObjectInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 470 · function

```
TSharedPtr<FRigVMDebugObjectInstance> SRigVMEditorSelectedDebugObjectWidget::GetDebugObjectInstance() const
```

AST · строки 470–491

```
472 Вызывает check(GetRigVMAssetInterface())
473 Объявляет — const FString& PathToDebug = GetRigVMAssetInterface()->GetObjectBeingDebuggedPath();
474 Если (!PathToDebug.IsEmpty())
476   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < DebugObjects.Num(); ++ObjectIndex)
478     Если (DebugObjects[ObjectIndex].IsValid() && PathToDebug.Equals(DebugObjects[ObjectIndex]->ObjectPath))
480       Возвращает DebugObjects[ObjectIndex]
485 Если (DebugObjects.Num() > 0)
487   Возвращает DebugObjects[0]
490 Возвращает nullptr
```

<a id="sym-741317"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetDebugWorldName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 493 · function

```
TSharedPtr<FString> SRigVMEditorSelectedDebugObjectWidget::GetDebugWorldName() const
```

AST · строки 493–518

```
495 Вызывает check(GetRigVMAssetInterface())
496 Если (ensure(DebugWorlds.Num() == DebugWorldNames.Num()))
498   Объявляет — UWorld* DebugWorld = GetRigVMAssetInterface()->GetWorldBeingDebugged();
499   Если (DebugWorld != nullptr)
501     Цикл — for (int32 WorldIndex = 0; WorldIndex < DebugWorlds.Num(); ++WorldIndex)
503       Если (DebugWorlds[WorldIndex].IsValid() && (DebugWorlds[WorldIndex].Get() == DebugWorld))
505         Возвращает DebugWorldNames[WorldIndex]
512 Если (DebugWorldNames.Num() > 0)
514   Возвращает DebugWorldNames[0]
517 Возвращает nullptr
```

<a id="sym-741318"></a>

## SRigVMEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 520 · function

```
void SRigVMEditorSelectedDebugObjectWidget::DebugWorldSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 520–539

```
522 Если (NewSelection != GetDebugWorldName())
524   Вызывает check(DebugWorlds.Num() == DebugWorldNames.Num())
525   Цикл — for (int32 WorldIdx = 0; WorldIdx < DebugWorldNames.Num(); ++WorldIdx)
527     Если (DebugWorldNames[WorldIdx] == NewSelection)
529       Вызывает GetRigVMAssetInterface()->SetWorldBeingDebugged(DebugWorlds[WorldIdx].Get())
531       Вызывает GetRigVMAssetInterface()->SetObjectBeingDebugged(nullptr)
532       Вызывает LastObjectObserved.Reset()
534       Вызывает GenerateDebugObjectInstances(false)
535       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741319"></a>

## SRigVMEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 541 · function

```
void SRigVMEditorSelectedDebugObjectWidget::DebugObjectSelectionChanged(TSharedPtr<FRigVMDebugObjectInstance> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 541–555

```
543 Если (NewSelection != GetDebugObjectInstance() && NewSelection.IsValid())
545   Объявляет — UObject* DebugObj = NewSelection->ObjectPtr.Get();
546   Вызывает GetRigVMAssetInterface()->SetObjectBeingDebugged(DebugObj)
548   Если (TSharedPtr<IRigVMEditor> SharedBlueprintEditor = Editor.Pin())
550     Вызывает SharedBlueprintEditor->ForceEditorRefresh()
553   Записывает в LastObjectObserved значение DebugObj
```

<a id="sym-741320"></a>

## SRigVMEditorSelectedDebugObjectWidget::IsDebugObjectSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 557 · function

```
bool SRigVMEditorSelectedDebugObjectWidget::IsDebugObjectSelected() const
```

AST · строки 557–568

```
559 Вызывает check(GetRigVMAssetInterface())
560 Если (UObject* DebugObj = GetRigVMAssetInterface()->GetObjectBeingDebugged())
562   Если (AActor* Actor = Cast<AActor>(DebugObj))
564     Возвращает true
567 Возвращает false
```

<a id="sym-741321"></a>

## SRigVMEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 570 · function

```
void SRigVMEditorSelectedDebugObjectWidget::SelectedDebugObject_OnClicked()
```

AST · строки 570–581

```
572 Если (UObject* DebugObj = GetRigVMAssetInterface()->GetObjectBeingDebugged())
574   Если (AActor* Actor = Cast<AActor>(DebugObj))
576     Вызывает GEditor->SelectNone(false, true, false)
577     Вызывает GEditor->SelectActor(Actor, true, true, true)
578     Вызывает GUnrealEd->Exec(Actor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
```

<a id="sym-741322"></a>

## SRigVMEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 583 · function

```
EVisibility SRigVMEditorSelectedDebugObjectWidget::IsDebugWorldComboVisible() const
```

AST · строки 583–603

```
585 Если (GEditor->PlayWorld != nullptr)
587   Объявляет — int32 LocalWorldCount = 0;
588   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
590     Если (Context.WorldType == EWorldType::PIE && Context.World() != nullptr)
592       Операция — ++LocalWorldCount
596   Если (LocalWorldCount > 1)
598     Возвращает EVisibility::Visible
602 Возвращает EVisibility::Collapsed
```

<a id="sym-741323"></a>

## SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 605 · function

```
FString SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel(UObject * TestObject,bool bAddContextIfSelectedInEditor,bool bAddSpawnedContext) const
```

AST · строки 605–694

```
607 Объявляет — FString CustomLabelFromEditor = Editor.Pin()->GetCustomDebugObjectLabel(TestObject);
608 Если (!CustomLabelFromEditor.IsEmpty())
610   Возвращает CustomLabelFromEditor
613 Объявляет — auto GetActorLabelStringLambda = [](AActor* InActor, bool bIncludeNetModeSuffix, bool bIncludeSelectedSuffix, bool bIncludeSpawnedContext) { FString Label = InActor->GetActorLabel(); FString Context; if (bIncludeNetModeSuffix) { switch (InActor->GetNetMode()) { case ENetMode::NM_Client: { Context = NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString(); FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InActor->GetWorld()); if (WorldContext != nullptr && WorldContext->PIEInstance > 1) { Context += TEXT(" "); Context += FText::AsNumber(WorldContext->PIEInstance - 1).ToString(); } } break; case ENetMode::NM_ListenServer: case ENetMode::NM_DedicatedServer: Context = NSLOCTEXT("BlueprintEditor", "DebugWorldServer", "Server").ToString(); break; } } if (bIncludeSpawnedContext) { if (!Context.IsEmpty()) { Context += TEXT(", "); } Context += NSLOCTEXT("BlueprintEditor", "DebugObjectSpawned", "spawned").ToString(); } if (bIncludeSelectedSuffix && InActor->IsSelected()) { if (!Context.IsEmpty()) { Context += TEXT(", "); } Context += NSLOCTEXT("BlueprintEditor", "DebugObjectSelected", "selected").ToString(); } if (!Context.IsEmpty()) { Label = FString::Printf(TEXT("%s (%s)"), *Label, *Context); } return Label; };
672 Объявляет — const bool bIncludeNetModeSuffix = *GetDebugWorldName() == GetDebugAllWorldsString();
674 Объявляет — FString Label;
675 Если (AActor* Actor = Cast<AActor>(TestObject))
677   Записывает в Label значение GetActorLabelStringLambda(Actor, bIncludeNetModeSuffix, bAddContextIfSelectedInEditor, bAddSpawnedContext)
679 Иначе
681   Если (AActor* ParentActor = TestObject->GetTypedOuter<AActor>())
684     Объявляет — const FString RelativePath = TestObject->GetName();
685     Записывает в Label значение FString::Printf(TEXT("%s in %s"), *RelativePath, *GetActorLabelStringLambda(ParentActor, bIncludeNetModeSuffix, bAddContextIfSelectedInEditor, bAddSpawnedContext))
687   Иначе
689     Записывает в Label значение TestObject->GetName()
693 Возвращает Label
```

<a id="sym-741324"></a>

## SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel::__anonaebfe0e30102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 614 · function

```
SRigVMEditorSelectedDebugObjectWidget::MakeDebugObjectLabel::__anonaebfe0e30102(AActor* InActor, bool bIncludeNetModeSuffix, bool bIncludeSelectedSuffix, bool bIncludeSpawnedContext)
```

Лямбда AST · строки 614–669

```
613 Захват лямбды — []
615 Объявляет — FString Label = InActor->GetActorLabel();
617 Объявляет — FString Context;
619 Если (bIncludeNetModeSuffix)
621   Выбор ветви — switch (InActor->GetNetMode())
623     Ветка ENetMode::NM_Client
625       Записывает в Context значение NSLOCTEXT("BlueprintEditor", "DebugWorldClient", "Client").ToString()
627       Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(InActor->GetWorld());
628       Если (WorldContext != nullptr && WorldContext->PIEInstance > 1)
630         Обновляет Context операцией += с TEXT(" ")
631         Обновляет Context операцией += с FText::AsNumber(WorldContext->PIEInstance - 1).ToString()
634       Выходит из ближайшего цикла или switch — break;
636     Ветка ENetMode::NM_ListenServer
637     Ветка ENetMode::NM_DedicatedServer
638       Записывает в Context значение NSLOCTEXT("BlueprintEditor", "DebugWorldServer", "Server").ToString()
639       Выходит из ближайшего цикла или switch — break;
643 Если (bIncludeSpawnedContext)
645   Если (!Context.IsEmpty())
647     Обновляет Context операцией += с TEXT(", ")
650   Обновляет Context операцией += с NSLOCTEXT("BlueprintEditor", "DebugObjectSpawned", "spawned").ToString()
653 Если (bIncludeSelectedSuffix && InActor->IsSelected())
655   Если (!Context.IsEmpty())
657     Обновляет Context операцией += с TEXT(", ")
660   Обновляет Context операцией += с NSLOCTEXT("BlueprintEditor", "DebugObjectSelected", "selected").ToString()
663 Если (!Context.IsEmpty())
665   Записывает в Label значение FString::Printf(TEXT("%s (%s)"), *Label, *Context)
668 Возвращает Label
```

<a id="sym-741325"></a>

## SRigVMEditorSelectedDebugObjectWidget::FillDebugObjectInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 696 · function

```
void SRigVMEditorSelectedDebugObjectWidget::FillDebugObjectInstance(TSharedPtr<FRigVMDebugObjectInstance> Instance)
```

AST · строки 696–725

```
698 Вызывает check(Instance.IsValid())
699 Объявляет — FRigVMDebugObjectInstance& Ref = *Instance.Get();
701 Если (Ref.ObjectPtr.IsValid())
703   Записывает в Ref.ObjectPath значение Ref.ObjectPtr->GetPathName()
706   Объявляет — FString OriginalPath = UWorld::RemovePIEPrefix(Ref.ObjectPath);
709   Объявляет — UObject* OriginalObject = FindObjectSafe<UObject>(nullptr, *OriginalPath);
711   Если (OriginalObject)
713     Записывает в Ref.EditorObjectPath значение OriginalPath
715   Иначе
718     Записывает в Ref.EditorObjectPath значение FString()
721 Иначе
723   Записывает в Ref.ObjectPath значение Ref.EditorObjectPath = FString()
```

<a id="sym-741326"></a>

## SRigVMEditorSelectedDebugObjectWidget::AddDebugObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 727 · function

```
void SRigVMEditorSelectedDebugObjectWidget::AddDebugObject(UObject * TestObject,const FString & TestObjectName)
```

AST · строки 727–746

```
729 Объявляет — TSharedPtr<FRigVMDebugObjectInstance> NewInstance = MakeShareable(new FRigVMDebugObjectInstance(TestObject, TestObjectName));
730 Вызывает FillDebugObjectInstance(NewInstance)
732 Если (TestObjectName.IsEmpty())
734   Записывает в NewInstance->ObjectLabel значение MakeDebugObjectLabel(TestObject, true, NewInstance->IsSpawnedObject())
737 Если (UWidget* DebugWidget = Cast<UWidget>(TestObject))
739   Если (!DebugWidget->IsConstructed())
741     Обновляет NewInstance->ObjectLabel операцией += с " (No Slate Widget)"
745 Вызывает DebugObjects.Add(NewInstance)
```

<a id="sym-741327"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 748 · function

```
FRigVMEditorAssetInterfacePtr SRigVMEditorSelectedDebugObjectWidget::GetRigVMAssetInterface() const
```

AST · строки 748–751

```
750 Возвращает Editor.Pin()->GetRigVMAssetInterface()
```

<a id="sym-741328"></a>

## SRigVMEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 753 · function

```
TSharedRef<SWidget> SRigVMEditorSelectedDebugObjectWidget::CreateDebugObjectItemWidget(TSharedPtr<FRigVMDebugObjectInstance> InItem)
```

AST · строки 753–767

```
755 Объявляет — FString ItemString;
756 Объявляет — FString ItemTooltip;
758 Если (InItem.IsValid())
760   Записывает в ItemString значение InItem->ObjectLabel
761   Записывает в ItemTooltip значение InItem->ObjectPath
764 Возвращает SNew(STextBlock) .Text(FText::FromString(*ItemString)) .ToolTipText(FText::FromString(*ItemTooltip))
```

<a id="sym-741329"></a>

## SRigVMEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMEditorSelectedDebugObjectWidget.cpp, строка 769 · function

```
FText SRigVMEditorSelectedDebugObjectWidget::GetSelectedDebugObjectTextLabel() const
```

AST · строки 769–791

```
771 Объявляет — FString Label;
773 Объявляет — TSharedPtr<FRigVMDebugObjectInstance> DebugInstance = GetDebugObjectInstance();
774 Если (DebugInstance.IsValid())
776   Записывает в Label значение DebugInstance->ObjectLabel
778   Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface();
779   Если (Blueprint != nullptr)
781     Объявляет — UObject* DebugObj = Blueprint->GetObjectBeingDebugged();
782     Если (DebugObj != nullptr)
785       Записывает в Label значение MakeDebugObjectLabel(DebugObj, false, DebugInstance->IsSpawnedObject())
790 Возвращает FText::FromString(Label)
```

<a id="sym-741330"></a>

## FRigStackEntry::FRigStackEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 29 · function

```
FRigStackEntry::FRigStackEntry(int32 InEntryIndex,ERigStackEntry::Type InEntryType,int32 InSubjectIndex,ERigVMOpCode InOpCode,const FString & InLabel,const FRigVMASTProxy & InProxy)
```

AST · строки 29–40

```
30 Инициализирует — : EntryIndex(InEntryIndex) , EntryType(InEntryType) , SubjectIndex(InSubjectIndex) , CallPath(InProxy.GetCallstack().GetCallPath()) , Callstack(InProxy.GetCallstack()) , OpCode(InOpCode) , Label(InLabel) , MicroSeconds(0.0)
38 Пустое тело функции.
```

<a id="sym-741331"></a>

## FRigStackEntry::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 42 · function

```
TSharedRef<ITableRow> FRigStackEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigStackEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SRigVMExecutionStackView> InStackView,TWeakObjectPtr<UObject> InBlueprint)
```

AST · строки 42–46

```
45 Возвращает SNew(SRigStackItem, InOwnerTable, InEntry, InCommandList, InBlueprint.Get())
```

<a id="sym-741332"></a>

## FRigStackEntry::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 48 · function

```
TSharedRef<ITableRow> FRigStackEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FRigStackEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SRigVMExecutionStackView> InStackView,TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

Возвращает результат SNew с аргументами SRigStackItem, InOwnerTable, InEntry, InCommandList, InBlueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает SNew(SRigStackItem, InOwnerTable, InEntry, InCommandList, InBlueprint)
```

<a id="sym-741333"></a>

## FRigStackEntry::FilterChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 53 · function

```
void FRigStackEntry::FilterChildren(const FString & InSearchText)
```

AST · строки 53–65

```
55 Если (FilteredChildren.IsSet())
57   Завершает вызов без значения
60 Записывает в FilteredChildren значение Children
61 Вызывает FilteredChildren.GetValue().RemoveAll([InSearchText](const TSharedPtr<FRigStackEntry>& InEntry) -> bool { return !InEntry->MatchesFilter(InSearchText); })
```

<a id="sym-741334"></a>

## FRigStackEntry::FilterChildren::__anon299b7eb60102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 62 · function

```
bool FRigStackEntry::FilterChildren::__anon299b7eb60102(const TSharedPtr<FRigStackEntry>& InEntry)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [InSearchText]
63 Возвращает !InEntry->MatchesFilter(InSearchText)
```

<a id="sym-741335"></a>

## FRigStackEntry::MatchesFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 67 · function

```
bool FRigStackEntry::MatchesFilter(const FString & InSearchText)
```

AST · строки 67–81

```
69 Если (Label.Contains(InSearchText))
71   Возвращает true
73 Если (Children.IsEmpty())
75   Возвращает false
78 Вызывает FilterChildren(InSearchText)
79 Вызывает check(FilteredChildren.IsSet())
80 Возвращает !FilteredChildren.GetValue().IsEmpty()
```

<a id="sym-741336"></a>

## SRigStackItem::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 86 · function

```
void SRigStackItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FRigStackEntry> InStackEntry,TSharedRef<FUICommandList> InCommandList,TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

AST · строки 86–225

```
88 Записывает в WeakStackEntry значение InStackEntry
89 Записывает в WeakBlueprint значение InBlueprint
90 Записывает в WeakCommandList значение InCommandList
92 Объявляет — TSharedPtr< STextBlock > NumberWidget;
93 Объявляет — TSharedPtr< STextBlock > TextWidget;
95 Объявляет — const FSlateBrush* Icon = nullptr;
96 Выбор ветви — switch (InStackEntry->EntryType)
98   Ветка ERigStackEntry::Instruction
100     Записывает в Icon значение FSlateIcon(TEXT("RigVMEditor"), "RigVM.Unit").GetIcon()
101     Выходит из ближайшего цикла или switch — break;
103   Ветка ERigStackEntry::Info
105     Записывает в Icon значение FAppStyle::GetBrush("Icons.Info")
106     Выходит из ближайшего цикла или switch — break;
108   Ветка ERigStackEntry::Warning
110     Записывает в Icon значение FAppStyle::GetBrush("Icons.Warning")
111     Выходит из ближайшего цикла или switch — break;
113   Ветка ERigStackEntry::Error
115     Записывает в Icon значение FAppStyle::GetBrush("Icons.Error")
116     Выходит из ближайшего цикла или switch — break;
118   Ветка ERigStackEntry::Callable
120     Записывает в Icon значение FAppStyle::GetBrush("Kismet.AllClasses.FunctionIcon")
121     Выходит из ближайшего цикла или switch — break;
123   Ветка default
125     Выходит из ближайшего цикла или switch — break;
129 Объявляет — const EVisibility InstructionVisibility = ( InStackEntry->EntryType == ERigStackEntry::Instruction ) ? EVisibility::Visible : EVisibility::Collapsed;
134 Объявляет — const EVisibility InstrumentationVisibility = ( InStackEntry->EntryType == ERigStackEntry::Instruction || InStackEntry->EntryType == ERigStackEntry::Callable ) ? EVisibility::Visible : EVisibility::Collapsed;
140 Вызывает STableRow<TSharedPtr<FRigStackEntry>>::Construct( STableRow<TSharedPtr<FRigStackEntry>>::FArguments() .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(35.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(NumberWidget, STextBlock) .Visibility(InstructionVisibility) .Text(this, &SRigStackItem::GetIndexText) .ColorAndOpacity(this, &SRigStackItem::GetLabelColorAndOpacity) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .MaxWidth(22.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Icon) ] + SHorizontalBox::Slot() .FillWidth(1.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TextWidget, STextBlock) .Text(this, &SRigStackItem::GetLabelText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(this, &SRigStackItem::GetLabelColorAndOpacity) .ToolTipText(this, &SRigStackItem::GetTooltip) .Justification(ETextJustify::Left) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(InstrumentationVisibility) .Text(this, &SRigStackItem::GetVisitedCountText) .ColorAndOpacity(this, &SRigStackItem::GetLabelColorAndOpacity) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .Padding(20, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(InstrumentationVisibility) .Text(this, &SRigStackItem::GetDurationText) .ColorAndOpacity(this, &SRigStackItem::GetLabelColorAndOpacity) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ], OwnerTable)
```

<a id="sym-741337"></a>

## SRigStackItem::GetIndexText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 227 · function

```
FText SRigStackItem::GetIndexText() const
```

AST · строки 227–231

```
229 Объявляет — const FString IndexStr = FString::FromInt(WeakStackEntry.Pin()->SubjectIndex) + TEXT(".");
230 Возвращает FText::FromString(IndexStr)
```

<a id="sym-741338"></a>

## SRigStackItem::GetLabelText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 233 · function

```
FText SRigStackItem::GetLabelText() const
```

AST · строки 233–236

```
235 Возвращает (FText::FromString(WeakStackEntry.Pin()->Label))
```

<a id="sym-741339"></a>

## SRigStackItem::GetLabelColorAndOpacity

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 238 · function

```
FSlateColor SRigStackItem::GetLabelColorAndOpacity() const
```

AST · строки 238–248

```
240 Если (TSharedPtr<FRigStackEntry> StackEntry = WeakStackEntry.Pin())
242   Если (StackEntry->ShowAsFadedOut.Get(false))
244     Возвращает FSlateColor::UseSubduedForeground()
247 Возвращает FSlateColor::UseForeground()
```

<a id="sym-741340"></a>

## SRigStackItem::GetTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 250 · function

```
FText SRigStackItem::GetTooltip() const
```

AST · строки 250–253

```
252 Возвращает FText::FromString(WeakStackEntry.Pin()->Callstack.GetCallPath(true))
```

<a id="sym-741341"></a>

## SRigStackItem::GetVisitedCountText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 255 · function

```
FText SRigStackItem::GetVisitedCountText() const
```

AST · строки 255–262

```
257 Если (TSharedPtr<FRigStackEntry> StackEntry = WeakStackEntry.Pin())
259   Возвращает StackEntry->VisitedCountText.Get(FText())
261 Возвращает FText()
```

<a id="sym-741342"></a>

## SRigStackItem::GetDurationText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 264 · function

```
FText SRigStackItem::GetDurationText() const
```

AST · строки 264–271

```
266 Если (TSharedPtr<FRigStackEntry> StackEntry = WeakStackEntry.Pin())
268   Возвращает StackEntry->DurationText.Get(FText())
270 Возвращает FText()
```

<a id="sym-741343"></a>

## SRigVMExecutionStackView::~SRigVMExecutionStackView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 277 · function

```
SRigVMExecutionStackView::~SRigVMExecutionStackView()
```

AST · строки 277–281

```
279 Вызывает UnbindHostDelegates()
280 Вызывает UnbindAssetDelegates()
```

<a id="sym-741344"></a>

## SRigVMExecutionStackView::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 283 · function

```
void SRigVMExecutionStackView::Construct(const FArguments & InArgs,TSharedRef<IRigVMEditor> InRigVMEditor)
```

AST · строки 283–372

```
285 Записывает в WeakEditor значение InRigVMEditor
286 Записывает в WeakRigVMBlueprint значение InRigVMEditor->GetRigVMAssetInterface()
287 Записывает в CommandList значение MakeShared<FUICommandList>()
288 Записывает в bSuspendModelNotifications значение false
289 Записывает в bSuspendControllerSelection значение false
291 Вызывает BindCommands()
293 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) //.Visibility(this, &SRigHierarchy::IsSearchbarVisible) +SHorizontalBox::Slot() .AutoWidth() +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SRigVMExecutionStackView::OnFilterTextChanged) ] ] ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SRigVMExecutionStackTreeView) .TreeItemsSource(&FilteredRootEntries) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SRigVMExecutionStackView::MakeTableRowWidget, WeakRigVMBlueprint) .OnGetChildren(this, &SRigVMExecutionStackView::HandleGetChildrenForTree) .OnSelectionChanged(this, &SRigVMExecutionStackView::OnSelectionChanged) .OnContextMenuOpening(this, &SRigVMExecutionStackView::CreateContextMenu) .OnMouseButtonDoubleClick(this, &SRigVMExecutionStackView::HandleItemMouseDoubleClick) ] ] ]
344 Вызывает RefreshTreeView(nullptr, nullptr, true)
346 Если (TStrongObjectPtr<UObject> StrongPtr = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
348   Объявляет — IRigVMEditorAssetInterface* RigVMBlueprint = WeakRigVMBlueprint.Get();
349   Если (OnVMCompiledHandle.IsValid())
351     Вызывает RigVMBlueprint->OnVMCompiled().Remove(OnVMCompiledHandle)
353   Если (OnModelModified.IsValid())
355     Вызывает RigVMBlueprint->OnModified().Remove(OnModelModified)
357   Записывает в OnVMCompiledHandle значение RigVMBlueprint->OnVMCompiled().AddSP(this, &SRigVMExecutionStackView::OnVMCompiled)
358   Записывает в OnObjectBeingDebuggedChangedHandle значение WeakRigVMBlueprint->OnSetObjectBeingDebugged().AddSP(this, &SRigVMExecutionStackView::OnObjectBeingDebuggedChanged)
360   Записывает в OnModelModified значение RigVMBlueprint->OnModified().AddSP(this, &SRigVMExecutionStackView::HandleModifiedEvent)
362   Вызывает BindHostDelegates()
364   Объявляет — URigVMHost* RigVMHost = PreviouslyDebuggedHost.Get();
365   Вызывает OnObjectBeingDebuggedChanged(RigVMHost)
368 Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
370   Записывает в OnPreviewHostUpdatedHandle значение Editor->OnPreviewHostUpdated().AddSP(this, &SRigVMExecutionStackView::HandlePreviewHostUpdated)
```

<a id="sym-741345"></a>

## SRigVMExecutionStackView::OnSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 374 · function

```
void SRigVMExecutionStackView::OnSelectionChanged(TSharedPtr<FRigStackEntry> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 374–433

```
376 Если (bSuspendModelNotifications || bSuspendControllerSelection)
378   Завершает вызов без значения
380 Объявляет — TGuardValue<bool> SuspendNotifs(bSuspendModelNotifications, true);
382 Объявляет — TArray<TSharedPtr<FRigStackEntry>> SelectedItems = TreeView->GetSelectedItems();
383 Если (SelectedItems.Num() > 0)
385   Если (TStrongObjectPtr<UObject> StrongPtr = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
387     Объявляет — IRigVMEditorAssetInterface* RigVMBlueprint = WeakRigVMBlueprint.Get();
388     Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
389     Если (Host == nullptr || Host->GetVM() == nullptr)
391       Завершает вызов без значения
394     Объявляет — const FRigVMByteCode& ByteCode = Host->GetVM()->GetByteCode();
396     Объявляет — TMap<URigVMGraph*, TArray<FName>> SelectedNodesPerGraph;
397     Перебор — for (TSharedPtr<FRigStackEntry>& Entry : SelectedItems)
399       Цикл — for(int32 StackIndex = 0; StackIndex < Entry->Callstack.Num(); StackIndex++)
401         Объявляет — const UObject* Subject = Entry->Callstack[StackIndex];
402         Объявляет — URigVMGraph* SubjectGraph = nullptr;
404         Объявляет — FName NodeName = NAME_None;
405         Если (const URigVMNode* Node = Cast<URigVMNode>(Subject))
407           Записывает в NodeName значение Node->GetFName()
408           Записывает в SubjectGraph значение Node->GetGraph()
410         Иначе
410           Если (const URigVMPin* Pin = Cast<URigVMPin>(Subject))
412             Записывает в NodeName значение Pin->GetNode()->GetFName()
413             Записывает в SubjectGraph значение Pin->GetGraph()
416         Если (NodeName.IsNone() || SubjectGraph == nullptr)
418           Переходит к следующей итерации — continue;
421         Вызывает SelectedNodesPerGraph.FindOrAdd(SubjectGraph).AddUnique(NodeName)
425     Перебор — for (const TPair< URigVMGraph*, TArray<FName> >& Pair : SelectedNodesPerGraph)
427       Вызывает RigVMBlueprint->GetOrCreateController(Pair.Key)->SetNodeSelection(Pair.Value)
432 Вызывает UpdateTargetItemHighlighting()
```

<a id="sym-741346"></a>

## SRigVMExecutionStackView::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 435 · function

```
FReply SRigVMExecutionStackView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 435–444

```
437 Объявляет — const FInputChord KeyEventAsInputChord = FInputChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
438 Если (CommandList->ProcessCommandBindings(InKeyEvent))
440   Возвращает FReply::Handled()
443 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-741347"></a>

## SRigVMExecutionStackView::BindCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 446 · function

```
void SRigVMExecutionStackView::BindCommands()
```

AST · строки 446–455

```
449 Объявляет — const FRigVMExecutionStackCommands& Commands = FRigVMExecutionStackCommands::Get();
450 Вызывает CommandList->MapAction(Commands.FocusOnSelection, FExecuteAction::CreateSP(this, &SRigVMExecutionStackView::HandleFocusOnSelectedGraphNode))
451 Вызывает CommandList->MapAction(Commands.GoToInstruction, FExecuteAction::CreateSP(this, &SRigVMExecutionStackView::HandleGoToInstruction))
452 Вызывает CommandList->MapAction(Commands.SelectTargetInstructions, FExecuteAction::CreateSP(this, &SRigVMExecutionStackView::HandleSelectTargetInstructions))
453 Вызывает CommandList->MapAction(Commands.ToggleEarlyExitInstruction, FExecuteAction::CreateSP(this, &SRigVMExecutionStackView::HandleToggleEarlyExitInstruction))
454 Вызывает CommandList->MapAction(Commands.StepEarlyExitInstruction, FExecuteAction::CreateSP(this, &SRigVMExecutionStackView::HandleStepEarlyExitInstruction))
```

<a id="sym-741348"></a>

## SRigVMExecutionStackView::MakeTableRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 457 · function

```
TSharedRef<ITableRow> SRigVMExecutionStackView::MakeTableRowWidget(TSharedPtr<FRigStackEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable,TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

AST · строки 457–460

```
459 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), CommandList.ToSharedRef(), SharedThis(this), InBlueprint)
```

<a id="sym-741349"></a>

## SRigVMExecutionStackView::HandleGetChildrenForTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 462 · function

```
void SRigVMExecutionStackView::HandleGetChildrenForTree(TSharedPtr<FRigStackEntry> InItem,TArray<TSharedPtr<FRigStackEntry>> & OutChildren)
```

AST · строки 462–472

```
464 Если (InItem->FilteredChildren.IsSet())
466   Записывает в OutChildren значение InItem->FilteredChildren.GetValue()
468 Иначе
470   Записывает в OutChildren значение InItem->Children
```

<a id="sym-741350"></a>

## SRigVMExecutionStackView::PopulateStackView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 474 · function

```
void SRigVMExecutionStackView::PopulateStackView(URigVM * InVM,FRigVMExtendedExecuteContext * InVMContext)
```

AST · строки 474–983

```
476 Если (InVM && InVMContext)
478   Объявляет — const FRigVMInstructionArray Instructions = InVM->GetInstructions();
479   Если (Instructions.Num() == 0)
481     Завершает вызов без значения
484   Объявляет — const FRigVMByteCode& ByteCode = InVM->GetByteCode();
486   Объявляет — TArray<int32> CallableIndexPerInstruction;
487   Вызывает CallableIndexPerInstruction.AddZeroed(Instructions.Num())
488   Перебор — for (int32& CallableIndex : CallableIndexPerInstruction)
490     Записывает в CallableIndex значение INDEX_NONE
493   Объявляет — TArray<int32> BlockIndexPerInstruction;
494   Вызывает BlockIndexPerInstruction.AddZeroed(Instructions.Num())
495   Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Instructions.Num(); InstructionIndex++)
497     Записывает в BlockIndexPerInstruction[InstructionIndex] значение INDEX_NONE
499   Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Instructions.Num(); InstructionIndex++)
501     Если (Instructions[InstructionIndex].OpCode == ERigVMOpCode::RunInstructions)
503       Объявляет — const FRigVMRunInstructionsOp& Op = ByteCode.GetOpAt<FRigVMRunInstructionsOp>(Instructions[InstructionIndex]);
504       Если (Op.EndInstruction < Op.StartInstruction)
506         Переходит к следующей итерации — continue;
508       Объявляет — const TTuple<int32,int32> Block = {Op.StartInstruction, FMath::Max(Op.StartInstruction, Op.EndInstruction)};
509       Объявляет — int32 BlockIndex = Blocks.AddUnique(Block);
510       Цикл — for (int32 ChildInstructionIndex = Block.Get<0>(); ChildInstructionIndex <= Block.Get<1>(); ChildInstructionIndex++)
512         Если (BlockIndexPerInstruction[ChildInstructionIndex] == INDEX_NONE)
514           Записывает в BlockIndexPerInstruction[ChildInstructionIndex] значение BlockIndex
516         Иначе
518           Объявляет — const TTuple<int32,int32> OldBlock = Blocks[BlockIndexPerInstruction[ChildInstructionIndex]];
519           Объявляет — const int32 NewLen = Block.Get<1>() - Block.Get<0>();
520           Объявляет — const int32 OldLen = OldBlock.Get<1>() - OldBlock.Get<0>();
521           Если (NewLen < OldLen)
523             Записывает в BlockIndexPerInstruction[ChildInstructionIndex] значение BlockIndex
530   Цикл — for (int32 CallableIndex = 0; CallableIndex < ByteCode.NumCallables(); CallableIndex++)
532     Объявляет — const FRigVMCallableInfo* Callable = ByteCode.GetCallable(CallableIndex);
534     Объявляет — FRigVMASTProxy Proxy;
535     Объявляет — FString CallableLabel = Callable->Name.ToString();
536     Объявляет — int32 LastIndex = INDEX_NONE;
537     Если (CallableLabel.FindLastChar(TEXT(':'), LastIndex))
539       Записывает в CallableLabel значение CallableLabel.Mid(LastIndex + 1)
541     Объявляет — TSharedPtr<FRigStackEntry> NewEntry = MakeEntry(ERigStackEntry::Callable, CallableIndex, ERigVMOpCode::Invalid, CallableLabel, Proxy);
542     Вызывает RootEntries.Add(NewEntry)
543     Вызывает CallableToEntry.Add(CallableIndex, NewEntry)
545     Цикл — for (int32 InstructionIndex = Callable->FirstInstruction; InstructionIndex <= Callable->LastInstruction; InstructionIndex++)
547       Вызывает check(CallableIndexPerInstruction.IsValidIndex(InstructionIndex))
548       Записывает в CallableIndexPerInstruction[InstructionIndex] значение CallableIndex
552   Цикл — for (int32 BlockIndex = 0; BlockIndex < Blocks.Num(); BlockIndex++)
554     Объявляет — const TTuple<int32,int32> Block = Blocks[BlockIndex];
555     Объявляет — const FString BlockLabel = FString::Printf(TEXT("Block %04d - %04d"), Block.Get<0>(), Block.Get<1>());
557     Объявляет — FRigVMASTProxy Proxy;
558     Объявляет — TSharedPtr<FRigStackEntry> NewEntry = MakeEntry(ERigStackEntry::Block, BlockIndex, ERigVMOpCode::Invalid, BlockLabel, Proxy);
559     Вызывает BlockToEntry.Add(Block, NewEntry)
562   Объявляет — TArray<URigVMGraph*> RootGraphs;
563   Вызывает RootGraphs.AddZeroed(Instructions.Num())
565   Объявляет — const bool bUseSimpleLabels = !CVarRigVMExecutionStackDetailedLabels.GetValueOnAnyThread();
566   Если (bUseSimpleLabels)
568     Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Instructions.Num(); InstructionIndex++)
570       Объявляет — URigVMNode* Node = Cast<URigVMNode>(ByteCode.GetSubjectForInstruction(InstructionIndex));
572       Объявляет — FString DisplayName;
574       Если (Node)
576         Записывает в DisplayName значение Node->GetName()
577         Записывает в RootGraphs[InstructionIndex] значение Node->GetRootGraph()
580         Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
582           Записывает в DisplayName значение UnitNode->GetNodeTitle()
583           Ветка препроцессора — #if WITH_EDITOR
584             Объявляет — UScriptStruct* Struct = UnitNode->GetScriptStruct();
585             Объявляет — FString MenuDescSuffixMetadata;
586             Если (Struct)
588               Вызывает Struct->GetStringMetaDataHierarchical(FRigVMStruct::MenuDescSuffixMetaName, &MenuDescSuffixMetadata)
590             Если (!MenuDescSuffixMetadata.IsEmpty())
592               Записывает в DisplayName значение FString::Printf(TEXT("%s %s"), *UnitNode->GetNodeTitle(), *MenuDescSuffixMetadata)
595             Если (UnitNode->IsEvent())
597               Записывает в DisplayName значение Node->GetEventName().ToString()
598               Если (!DisplayName.EndsWith(TEXT("Event")))
600                 Обновляет DisplayName операцией += с TEXT(" Event")
607       Объявляет — FString Label;
609       Выбор ветви — switch (Instructions[InstructionIndex].OpCode)
611         Ветка ERigVMOpCode::Execute
613           Объявляет — const FRigVMExecuteOp& Op = ByteCode.GetOpAt<FRigVMExecuteOp>(Instructions[InstructionIndex]);
615           Если (Node)
617             Записывает в Label значение DisplayName
619           Иначе
621             Записывает в Label значение InVM->GetRigVMFunctionName(Op.CallableIndex)
623           Выходит из ближайшего цикла или switch — break;
625         Ветка ERigVMOpCode::InvokeCallable
627           Объявляет — const FRigVMInvokeCallableOp& Op = ByteCode.GetOpAt<FRigVMInvokeCallableOp>(Instructions[InstructionIndex]);
628           Если (const FRigVMCallableInfo* CallableInfo = ByteCode.GetCallable(Op.CallableIndex))
630             Объявляет — FString CallableLabel = CallableInfo->Name.ToString();
631             Объявляет — int32 LastIndex = INDEX_NONE;
632             Если (CallableLabel.FindLastChar(TEXT(':'), LastIndex))
634               Записывает в CallableLabel значение CallableLabel.Mid(LastIndex + 1)
636             Записывает в Label значение FString::Printf(TEXT("Invoke %s"), *CallableLabel)
638           Выходит из ближайшего цикла или switch — break;
640         Ветка ERigVMOpCode::Copy
641         Ветка ERigVMOpCode::Zero
642         Ветка ERigVMOpCode::BoolFalse
643         Ветка ERigVMOpCode::BoolTrue
644         Ветка ERigVMOpCode::Increment
645         Ветка ERigVMOpCode::Decrement
646         Ветка ERigVMOpCode::Equals
647         Ветка ERigVMOpCode::NotEquals
648         Ветка ERigVMOpCode::BeginBlock
649         Ветка ERigVMOpCode::EndBlock
650         Ветка ERigVMOpCode::ChangeType
651         Ветка ERigVMOpCode::ArrayReset
652         Ветка ERigVMOpCode::ArrayGetNum
653         Ветка ERigVMOpCode::ArraySetNum
654         Ветка ERigVMOpCode::ArrayGetAtIndex
655         Ветка ERigVMOpCode::ArraySetAtIndex
656         Ветка ERigVMOpCode::ArrayAdd
657         Ветка ERigVMOpCode::ArrayInsert
658         Ветка ERigVMOpCode::ArrayRemove
659         Ветка ERigVMOpCode::ArrayFind
660         Ветка ERigVMOpCode::ArrayAppend
661         Ветка ERigVMOpCode::ArrayClone
662         Ветка ERigVMOpCode::ArrayIterator
663         Ветка ERigVMOpCode::ArrayUnion
664         Ветка ERigVMOpCode::ArrayDifference
665         Ветка ERigVMOpCode::ArrayIntersection
666         Ветка ERigVMOpCode::ArrayReverse
668           Объявляет — const FText OpCodeText = StaticEnum<ERigVMOpCode>()->GetDisplayNameTextByValue((int32)Instructions[InstructionIndex].OpCode);
669           Если (Node)
671             Записывает в Label значение DisplayName + TEXT(" - ") + OpCodeText.ToString()
673           Иначе
675             Записывает в Label значение OpCodeText.ToString()
677           Выходит из ближайшего цикла или switch — break;
679         Ветка ERigVMOpCode::InvokeEntry
681           Объявляет — const FRigVMInvokeEntryOp& Op = ByteCode.GetOpAt<FRigVMInvokeEntryOp>(Instructions[InstructionIndex]);
682           Записывает в Label значение FString::Printf(TEXT("Run %s Event"), *Op.EntryName.ToString())
683           Выходит из ближайшего цикла или switch — break;
685         Ветка ERigVMOpCode::JumpAbsolute
686         Ветка ERigVMOpCode::JumpForward
687         Ветка ERigVMOpCode::JumpBackward
689           Объявляет — const FRigVMJumpOp& Op = ByteCode.GetOpAt<FRigVMJumpOp>(Instructions[InstructionIndex]);
690           Записывает в Label значение FString::Printf(TEXT("Jump to %d"), FRigVMJumpOp::GetTargetInstruction(Op.OpCode, InstructionIndex, Op.InstructionIndex))
691           Выходит из ближайшего цикла или switch — break;
693         Ветка ERigVMOpCode::JumpAbsoluteIf
694         Ветка ERigVMOpCode::JumpForwardIf
695         Ветка ERigVMOpCode::JumpBackwardIf
697           Объявляет — const FRigVMJumpIfOp& Op = ByteCode.GetOpAt<FRigVMJumpIfOp>(Instructions[InstructionIndex]);
698           Записывает в Label значение FString::Printf(TEXT("Maybe jump to %d"), FRigVMJumpOp::GetTargetInstruction(Op.OpCode, InstructionIndex, Op.InstructionIndex))
699           Выходит из ближайшего цикла или switch — break;
701         Ветка ERigVMOpCode::JumpToBranch
703           Объявляет — const FRigVMJumpToBranchOp& Op = ByteCode.GetOpAt<FRigVMJumpToBranchOp>(Instructions[InstructionIndex]);
704           Записывает в Label значение TEXT("Jump To Branch")
705           Выходит из ближайшего цикла или switch — break;
707         Ветка ERigVMOpCode::RunInstructions
709           Объявляет — const FRigVMRunInstructionsOp& Op = ByteCode.GetOpAt<FRigVMRunInstructionsOp>(Instructions[InstructionIndex]);
710           Записывает в Label значение FString::Printf(TEXT("Run Block %d-%d"), Op.StartInstruction, FMath::Max(Op.StartInstruction, Op.EndInstruction))
711           Выходит из ближайшего цикла или switch — break;
713         Ветка ERigVMOpCode::SetupTraits
715           Записывает в Label значение TEXT("Setup Traits")
716           Выходит из ближайшего цикла или switch — break;
718         Ветка ERigVMOpCode::Exit
720           Записывает в Label значение TEXT("Exit")
721           Выходит из ближайшего цикла или switch — break;
724         Ветка default
726           Вызывает ensure(false)
727           Выходит из ближайшего цикла или switch — break;
732       Объявляет — const FRigVMInstruction& Instruction = Instructions[InstructionIndex];
733       Объявляет — FRigVMASTProxy Proxy;
734       Если (const TArray<TWeakObjectPtr<UObject>>* Callstack = ByteCode.GetCallstackForInstruction(InstructionIndex))
736         Записывает в Proxy значение FRigVMASTProxy::MakeFromCallstack(Callstack)
738       Объявляет — TSharedPtr<FRigStackEntry> NewEntry = MakeEntry(ERigStackEntry::Instruction, InstructionIndex, Instruction.OpCode, Label, Proxy);
739       Вызывает InstructionToEntry.Add(InstructionIndex, NewEntry)
742   Иначе
745     Объявляет — TMap<FString, FString> OperandFormatMap;
746     Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Instructions.Num(); InstructionIndex++)
748       Объявляет — const FRigVMASTProxy Proxy = FRigVMASTProxy::MakeFromCallPath(ByteCode.GetCallPathForInstruction(InstructionIndex), RootGraphs[InstructionIndex]);
749       Если (URigVMNode* Node = Proxy.GetSubject<URigVMNode>())
751         Объявляет — FString DisplayName = Node->GetName();
754         Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
756           Записывает в DisplayName значение UnitNode->GetNodeTitle()
757           Ветка препроцессора — #if WITH_EDITOR
758             Объявляет — UScriptStruct* Struct = UnitNode->GetScriptStruct();
759             Объявляет — FString MenuDescSuffixMetadata;
760             Если (Struct)
762               Вызывает Struct->GetStringMetaDataHierarchical(FRigVMStruct::MenuDescSuffixMetaName, &MenuDescSuffixMetadata)
764             Если (!MenuDescSuffixMetadata.IsEmpty())
766               Записывает в DisplayName значение FString::Printf(TEXT("%s %s"), *UnitNode->GetNodeTitle(), *MenuDescSuffixMetadata)
772         Вызывает OperandFormatMap.Add(Node->GetName(), DisplayName)
777     Объявляет — TArray<FString> Labels = InVM->DumpByteCodeAsTextArray(*InVMContext, TArray<int32>(), false, [OperandFormatMap](const FString& RegisterName, const FString& RegisterOffsetName) { FString NewRegisterName = RegisterName; FString NodeName; FString PinName; if (RegisterName.Split(TEXT("."), &NodeName, &PinName)) { const FString* NodeTitle = OperandFormatMap.Find(NodeName); NewRegisterName = FString::Printf(TEXT("%s.%s"), NodeTitle ? **NodeTitle : *NodeName, *PinName); } FString OperandLabel; OperandLabel = NewRegisterName; if (!RegisterOffsetName.IsEmpty()) { OperandLabel = FString::Printf(TEXT("%s.%s"), *OperandLabel, *RegisterOffsetName); } return OperandLabel; });
796     Если (!ensure(Labels.Num() == Instructions.Num()))
798       Завершает вызов без значения
802     Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Labels.Num(); InstructionIndex++)
804       Объявляет — FString Label = Labels[InstructionIndex];
805       Объявляет — const FRigVMASTProxy Proxy = FRigVMASTProxy::MakeFromCallPath(ByteCode.GetCallPathForInstruction(InstructionIndex), RootGraphs[InstructionIndex]);
807       Если (URigVMNode* Node = Proxy.GetSubject<URigVMNode>())
809         Объявляет — FString Suffix;
810         Выбор ветви — switch(Instructions[InstructionIndex].OpCode)
812           Ветка ERigVMOpCode::Copy
813           Ветка ERigVMOpCode::Zero
814           Ветка ERigVMOpCode::BoolFalse
815           Ветка ERigVMOpCode::BoolTrue
816           Ветка ERigVMOpCode::Increment
817           Ветка ERigVMOpCode::Decrement
818           Ветка ERigVMOpCode::Equals
819           Ветка ERigVMOpCode::NotEquals
820           Ветка ERigVMOpCode::JumpAbsolute
821           Ветка ERigVMOpCode::JumpForward
822           Ветка ERigVMOpCode::JumpBackward
823           Ветка ERigVMOpCode::JumpAbsoluteIf
824           Ветка ERigVMOpCode::JumpForwardIf
825           Ветка ERigVMOpCode::JumpBackwardIf
826           Ветка ERigVMOpCode::BeginBlock
827           Ветка ERigVMOpCode::EndBlock
829             Объявляет — const FText OpCodeText = StaticEnum<ERigVMOpCode>()->GetDisplayNameTextByValue((int32)Instructions[InstructionIndex].OpCode);
830             Записывает в Suffix значение FString::Printf(TEXT(" - %s"), *OpCodeText.ToString())
831             Выходит из ближайшего цикла или switch — break;
833           Ветка default
835             Выходит из ближайшего цикла или switch — break;
839         Записывает в Label значение OperandFormatMap[Node->GetName()] + Suffix
843       Объявляет — const FRigVMInstruction& Instruction = Instructions[InstructionIndex];
844       Объявляет — TSharedPtr<FRigStackEntry> NewEntry = MakeEntry(ERigStackEntry::Instruction, InstructionIndex, Instruction.OpCode, Label, Proxy);
845       Вызывает InstructionToEntry.Add(InstructionIndex, NewEntry)
849   Цикл — for (int32 InstructionIndex = 0; InstructionIndex < Instructions.Num(); InstructionIndex++)
851     Объявляет — TSharedPtr<FRigStackEntry>& NewEntry = InstructionToEntry.FindChecked(InstructionIndex);
852     Если (BlockIndexPerInstruction[InstructionIndex] != INDEX_NONE)
854       Вызывает BlockToEntry.FindChecked(Blocks[BlockIndexPerInstruction[InstructionIndex]])->Children.Add(NewEntry)
856     Иначе
856       Если (CallableIndexPerInstruction[InstructionIndex] != INDEX_NONE)
858         Вызывает CallableToEntry.FindChecked(CallableIndexPerInstruction[InstructionIndex])->Children.Add(NewEntry)
860       Иначе
862         Вызывает RootEntries.Add(NewEntry)
866   Объявляет — TArray<TTuple<int32, int32>> SortedBlocks = Blocks;
867   Вызывает Algo::Sort(SortedBlocks, [](const TTuple<int32,int32>& A, const TTuple<int32,int32>& B) -> bool { const int32 LengthA = FMath::Max(A.Get<0>(), A.Get<1>()) - A.Get<0>(); const int32 LengthB = FMath::Max(B.Get<0>(), B.Get<1>()) - B.Get<0>(); if (LengthA < LengthB) { return true; } if (LengthA > LengthB) { return false; } if (A.Get<0>() == B.Get<0>()) { return A.Get<1>() < B.Get<1>(); } return A.Get<0>() < B.Get<0>(); })
886   Цикл — for (int32 BlockIndexA = 0; BlockIndexA < SortedBlocks.Num(); BlockIndexA++)
888     Объявляет — const TTuple<int32, int32>& BlockA = SortedBlocks[BlockIndexA];
889     Объявляет — TTuple<int32, int32> ParentBlock = {INDEX_NONE, INDEX_NONE};
891     Цикл — for (int32 BlockIndexB = BlockIndexA + 1; BlockIndexB < SortedBlocks.Num(); BlockIndexB++)
893       Объявляет — const TTuple<int32, int32>& BlockB = SortedBlocks[BlockIndexB];
894       Если (BlockB.Get<0>() <= BlockA.Get<0>() && FMath::Max(BlockB.Get<0>(), BlockB.Get<1>()) >= FMath::Max(BlockA.Get<0>(), BlockA.Get<1>()))
897         Вызывает BlockToEntry.FindChecked(BlockB)->Children.Add(BlockToEntry.FindChecked(BlockA))
898         Выходит из ближайшего цикла или switch — break;
902     Объявляет — TSharedPtr<FRigStackEntry> NewEntry = BlockToEntry.FindChecked(BlockA);
903     Если (ParentBlock.Get<0>() != INDEX_NONE)
905       Вызывает BlockToEntry.FindChecked(ParentBlock)->Children.Add(NewEntry)
907     Иначе
907       Если (CallableIndexPerInstruction[BlockA.Get<0>()] != INDEX_NONE)
909         Вызывает CallableToEntry.FindChecked(CallableIndexPerInstruction[BlockA.Get<0>()])->Children.Add(NewEntry)
911       Иначе
913         Вызывает RootEntries.Add(NewEntry)
918   Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
920     Если (Entry->Children.IsEmpty())
922       Переходит к следующей итерации — continue;
925     Вызывает Algo::Sort(Entry->Children, [this](const TSharedPtr<FRigStackEntry>& A, const TSharedPtr<FRigStackEntry>& B) -> bool { const ERigStackEntry::Type TypeA = A->EntryType; const ERigStackEntry::Type TypeB = B->EntryType; if (TypeA == ERigStackEntry::Instruction && TypeB == ERigStackEntry::Block) { const int32 InstructionIndexA = A->SubjectIndex; const TTuple<int32,int32>& BlockB = Blocks[B->SubjectIndex]; if (InstructionIndexA < BlockB.Get<0>()) { return true; } if (InstructionIndexA > FMath::Max(BlockB.Get<0>(), BlockB.Get<1>())) { return false; } // we should never get here since then the instruction should be inside the block checkNoEntry(); } if (TypeA == ERigStackEntry::Block && TypeB == ERigStackEntry::Instruction) { const TTuple<int32,int32>& BlockA = Blocks[A->SubjectIndex]; const int32 InstructionIndexB = B->SubjectIndex; if (InstructionIndexB < BlockA.Get<0>()) { return false; } if (InstructionIndexB > FMath::Max(BlockA.Get<0>(), BlockA.Get<1>())) { return true; } // we should never get here since then the instruction should be inside the block checkNoEntry(); } if (TypeA != TypeB) { return TypeA < TypeB; } if (TypeA == ERigStackEntry::Block) { const TTuple<int32,int32>& BlockA = Blocks[A->SubjectIndex]; const TTuple<int32,int32>& BlockB = Blocks[B->SubjectIndex]; return BlockA.Get<0>() < BlockB.Get<0>(); } if (TypeA == ERigStackEntry::Error || TypeA == ERigStackEntry::Warning || TypeA == ERigStackEntry::Info) { return FCString::Strcmp(*(A->Label), *(B->Label)) < 0; } return A->SubjectIndex < B->SubjectIndex; })
```

<a id="sym-741351"></a>

## SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 778 · function

```
SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60202(const FString& RegisterName, const FString& RegisterOffsetName)
```

Лямбда AST · строки 778–794

```
777 Захват лямбды — [OperandFormatMap]
779 Объявляет — FString NewRegisterName = RegisterName;
780 Объявляет — FString NodeName;
781 Объявляет — FString PinName;
782 Если (RegisterName.Split(TEXT("."), &NodeName, &PinName))
784   Объявляет — const FString* NodeTitle = OperandFormatMap.Find(NodeName);
785   Записывает в NewRegisterName значение FString::Printf(TEXT("%s.%s"), NodeTitle ? **NodeTitle : *NodeName, *PinName)
787 Объявляет — FString OperandLabel;
788 Записывает в OperandLabel значение NewRegisterName
789 Если (!RegisterOffsetName.IsEmpty())
791   Записывает в OperandLabel значение FString::Printf(TEXT("%s.%s"), *OperandLabel, *RegisterOffsetName)
793 Возвращает OperandLabel
```

<a id="sym-741352"></a>

## SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 868 · function

```
bool SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60302(const TTuple<int32,int32>& A, const TTuple<int32,int32>& B)
```

Лямбда AST · строки 868–884

```
867 Захват лямбды — []
869 Объявляет — const int32 LengthA = FMath::Max(A.Get<0>(), A.Get<1>()) - A.Get<0>();
870 Объявляет — const int32 LengthB = FMath::Max(B.Get<0>(), B.Get<1>()) - B.Get<0>();
871 Если (LengthA < LengthB)
873   Возвращает true
875 Если (LengthA > LengthB)
877   Возвращает false
879 Если (A.Get<0>() == B.Get<0>())
881   Возвращает A.Get<1>() < B.Get<1>()
883 Возвращает A.Get<0>() < B.Get<0>()
```

<a id="sym-741353"></a>

## SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 926 · function

```
bool SRigVMExecutionStackView::PopulateStackView::__anon299b7eb60402(const TSharedPtr<FRigStackEntry>& A, const TSharedPtr<FRigStackEntry>& B)
```

Лямбда AST · строки 926–980

```
925 Захват лямбды — [this]
927 Объявляет — const ERigStackEntry::Type TypeA = A->EntryType;
928 Объявляет — const ERigStackEntry::Type TypeB = B->EntryType;
930 Если (TypeA == ERigStackEntry::Instruction && TypeB == ERigStackEntry::Block)
932   Объявляет — const int32 InstructionIndexA = A->SubjectIndex;
933   Объявляет — const TTuple<int32,int32>& BlockB = Blocks[B->SubjectIndex];
934   Если (InstructionIndexA < BlockB.Get<0>())
936     Возвращает true
938   Если (InstructionIndexA > FMath::Max(BlockB.Get<0>(), BlockB.Get<1>()))
940     Возвращает false
943   Вызывает checkNoEntry()
946 Если (TypeA == ERigStackEntry::Block && TypeB == ERigStackEntry::Instruction)
948   Объявляет — const TTuple<int32,int32>& BlockA = Blocks[A->SubjectIndex];
949   Объявляет — const int32 InstructionIndexB = B->SubjectIndex;
950   Если (InstructionIndexB < BlockA.Get<0>())
952     Возвращает false
954   Если (InstructionIndexB > FMath::Max(BlockA.Get<0>(), BlockA.Get<1>()))
956     Возвращает true
959   Вызывает checkNoEntry()
962 Если (TypeA != TypeB)
964   Возвращает TypeA < TypeB
967 Если (TypeA == ERigStackEntry::Block)
969   Объявляет — const TTuple<int32,int32>& BlockA = Blocks[A->SubjectIndex];
970   Объявляет — const TTuple<int32,int32>& BlockB = Blocks[B->SubjectIndex];
971   Возвращает BlockA.Get<0>() < BlockB.Get<0>()
974 Если (TypeA == ERigStackEntry::Error || TypeA == ERigStackEntry::Warning || TypeA == ERigStackEntry::Info)
976   Возвращает FCString::Strcmp(*(A->Label), *(B->Label)) < 0
979 Возвращает A->SubjectIndex < B->SubjectIndex
```

<a id="sym-741354"></a>

## SRigVMExecutionStackView::BindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 985 · function

```
void SRigVMExecutionStackView::BindHostDelegates()
```

AST · строки 985–993

```
987 Вызывает UnbindHostDelegates()
989 Если (TStrongObjectPtr<UObject> Blueprint = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
991   Вызывает BindHostDelegates(WeakRigVMBlueprint->GetObjectBeingDebugged())
```

<a id="sym-741355"></a>

## SRigVMExecutionStackView::BindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 995 · function

```
void SRigVMExecutionStackView::BindHostDelegates(UObject * InObjectBeingDebugged)
```

AST · строки 995–1005

```
997 Вызывает UnbindHostDelegates()
999 Если (URigVMHost* DebuggedHost = Cast<URigVMHost>(InObjectBeingDebugged))
1001   Записывает в PreviouslyDebuggedHost значение DebuggedHost
1002   Записывает в OnHostInitializedHandle значение DebuggedHost->OnInitialized_AnyThread().AddSP(this, &SRigVMExecutionStackView::HandleHostInitializedEvent)
1003   Записывает в OnHostExecutedHandle значение DebuggedHost->OnExecuted_AnyThread().AddSP(this, &SRigVMExecutionStackView::HandleHostExecutedEvent)
```

<a id="sym-741356"></a>

## SRigVMExecutionStackView::UnbindHostDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1007 · function

```
void SRigVMExecutionStackView::UnbindHostDelegates()
```

AST · строки 1007–1023

```
1009 Если (URigVMHost* Host = PreviouslyDebuggedHost.Get())
1011   Если (OnHostInitializedHandle.IsValid())
1013     Вызывает Host->OnInitialized_AnyThread().Remove(OnHostInitializedHandle)
1015   Если (OnHostExecutedHandle.IsValid())
1017     Вызывает Host->OnExecuted_AnyThread().Remove(OnHostExecutedHandle)
1020 Вызывает OnHostInitializedHandle.Reset()
1021 Вызывает OnHostExecutedHandle.Reset()
1022 Вызывает PreviouslyDebuggedHost.Reset()
```

<a id="sym-741357"></a>

## SRigVMExecutionStackView::UnbindAssetDelegates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1025 · function

```
void SRigVMExecutionStackView::UnbindAssetDelegates()
```

AST · строки 1025–1045

```
1027 Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
1029   Если (OnModelModified.IsValid() && Editor->GetRigVMAssetInterface())
1031     Вызывает Editor->GetRigVMAssetInterface()->OnModified().Remove(OnModelModified)
1034 Если (TStrongObjectPtr<UObject> Blueprint = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
1036   Если (OnVMCompiledHandle.IsValid())
1038     Вызывает WeakRigVMBlueprint->OnVMCompiled().Remove(OnVMCompiledHandle)
1040   Если (OnObjectBeingDebuggedChangedHandle.IsValid())
1042     Вызывает WeakRigVMBlueprint->OnSetObjectBeingDebugged().Remove(OnObjectBeingDebuggedChangedHandle)
```

<a id="sym-741358"></a>

## SRigVMExecutionStackView::MakeEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1047 · function

```
TSharedPtr<FRigStackEntry> SRigVMExecutionStackView::MakeEntry(ERigStackEntry::Type InEntryType,int32 InSubjectIndex,ERigVMOpCode InOpCode,const FString & InLabel,const FRigVMASTProxy & InProxy)
```

AST · строки 1047–1053

```
1050 Объявляет — TSharedPtr<FRigStackEntry> Entry = MakeShared<FRigStackEntry>(INDEX_NONE, InEntryType, InSubjectIndex, InOpCode, InLabel, InProxy);
1051 Записывает в Entry->EntryIndex значение AllEntries.Add(Entry)
1052 Возвращает Entry
```

<a id="sym-741359"></a>

## SRigVMExecutionStackView::RefreshTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1055 · function

```
void SRigVMExecutionStackView::RefreshTreeView(URigVM * InVM,FRigVMExtendedExecuteContext * InVMContext,bool bRebuildEntries)
```

AST · строки 1055–1142

```
1057 Вызывает TreeView->SaveAndClearSparseItemInfos()
1059 Если (bRebuildEntries)
1061   Вызывает RootEntries.Reset()
1062   Вызывает FilteredRootEntries.Reset()
1063   Вызывает AllEntries.Reset()
1064   Вызывает InstructionToEntry.Reset()
1065   Вызывает CallableToEntry.Reset()
1066   Вызывает Blocks.Reset()
1067   Вызывает BlockToEntry.Reset()
1070   Вызывает PopulateStackView(InVM, InVMContext)
1072   Если (InVM && InVMContext)
1075     Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
1077       Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
1078       Если (Host && Host->GetLog())
1080         Объявляет — const TArray<FRigVMLog::FLogEntry>& LogEntries = Host->GetLog()->Entries;
1081         Перебор — for (const FRigVMLog::FLogEntry& LogEntry : LogEntries)
1083           Объявляет — TSharedPtr<FRigStackEntry>* StackEntryPtr = InstructionToEntry.Find(LogEntry.InstructionIndex);
1084           Если (!StackEntryPtr)
1086             Переходит к следующей итерации — continue;
1088           Объявляет — TSharedPtr<FRigStackEntry>& StackEntry = *StackEntryPtr;
1089           Вызывает check(StackEntry.IsValid())
1091           Объявляет — int32 ChildIndex = StackEntry->Children.Num();
1092           Выбор ветви — switch (LogEntry.Severity)
1094             Ветка EMessageSeverity::Info
1096               Вызывает StackEntry->Children.Add(MakeEntry(ERigStackEntry::Info, LogEntry.InstructionIndex, ERigVMOpCode::Invalid, LogEntry.Message, FRigVMASTProxy()))
1097               Выходит из ближайшего цикла или switch — break;
1099             Ветка EMessageSeverity::Warning
1100             Ветка EMessageSeverity::PerformanceWarning
1102               Вызывает StackEntry->Children.Add(MakeEntry(ERigStackEntry::Warning, LogEntry.InstructionIndex, ERigVMOpCode::Invalid, LogEntry.Message, FRigVMASTProxy()))
1103               Выходит из ближайшего цикла или switch — break;
1105             Ветка EMessageSeverity::Error
1107               Вызывает StackEntry->Children.Add(MakeEntry(ERigStackEntry::Error, LogEntry.InstructionIndex, ERigVMOpCode::Invalid, LogEntry.Message, FRigVMASTProxy()))
1108               Выходит из ближайшего цикла или switch — break;
1110             Ветка default
1112               Выходит из ближайшего цикла или switch — break;
1121 Записывает в FilteredRootEntries значение RootEntries
1122 Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1124   Вызывает Entry->FilteredChildren.Reset()
1127 Если (!FilterText.IsEmpty())
1129   Объявляет — const FString FilterTextString = FilterText.ToString();
1130   Вызывает FilteredRootEntries.RemoveAll([FilterTextString](TSharedPtr<FRigStackEntry>& Entry) -> bool { return !Entry->MatchesFilter(FilterTextString); })
1136 Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1138   Вызывает TreeView->RestoreSparseItemInfos(Entry)
1141 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-741360"></a>

## SRigVMExecutionStackView::RefreshTreeView::__anon299b7eb60502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1131 · function

```
bool SRigVMExecutionStackView::RefreshTreeView::__anon299b7eb60502(TSharedPtr<FRigStackEntry>& Entry)
```

Лямбда AST · строки 1131–1133

```
1130 Захват лямбды — [FilterTextString]
1132 Возвращает !Entry->MatchesFilter(FilterTextString)
```

<a id="sym-741361"></a>

## SRigVMExecutionStackView::CreateContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1144 · function

```
TSharedPtr<SWidget> SRigVMExecutionStackView::CreateContextMenu()
```

AST · строки 1144–1179

```
1146 Объявляет — TArray<TSharedPtr<FRigStackEntry>> SelectedItems = TreeView->GetSelectedItems();
1147 Если (SelectedItems.Num() == 0)
1149   Возвращает nullptr
1152 Объявляет — const FRigVMExecutionStackCommands& Actions = FRigVMExecutionStackCommands::Get();
1154 Объявляет — const bool CloseAfterSelection = true;
1155 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, CommandList);
1157 Вызывает MenuBuilder.BeginSection("RigStackToolsAction", LOCTEXT("ToolsAction", "Tools"))
1158 Вызывает MenuBuilder.AddMenuEntry(Actions.FocusOnSelection)
1159 Вызывает MenuBuilder.AddMenuEntry(Actions.GoToInstruction)
1161 Если (SelectedItems.ContainsByPredicate([](const TSharedPtr<FRigStackEntry>& InEntry) -> bool { return InEntry->OpCode == ERigVMOpCode::JumpAbsolute || InEntry->OpCode == ERigVMOpCode::JumpBackward || InEntry->OpCode == ERigVMOpCode::JumpForward || InEntry->OpCode == ERigVMOpCode::JumpAbsoluteIf || InEntry->OpCode == ERigVMOpCode::JumpBackwardIf || InEntry->OpCode == ERigVMOpCode::JumpForwardIf || InEntry->OpCode == ERigVMOpCode::RunInstructions; }))
1172   Вызывает MenuBuilder.AddMenuEntry(Actions.SelectTargetInstructions)
1175 Вызывает MenuBuilder.EndSection()
1178 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741362"></a>

## SRigVMExecutionStackView::CreateContextMenu::__anon299b7eb60602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1162 · function

```
bool SRigVMExecutionStackView::CreateContextMenu::__anon299b7eb60602(const TSharedPtr<FRigStackEntry>& InEntry)
```

Лямбда AST · строки 1162–1170

```
1161 Захват лямбды — []
1163 Возвращает InEntry->OpCode == ERigVMOpCode::JumpAbsolute || InEntry->OpCode == ERigVMOpCode::JumpBackward || InEntry->OpCode == ERigVMOpCode::JumpForward || InEntry->OpCode == ERigVMOpCode::JumpAbsoluteIf || InEntry->OpCode == ERigVMOpCode::JumpBackwardIf || InEntry->OpCode == ERigVMOpCode::JumpForwardIf || InEntry->OpCode == ERigVMOpCode::RunInstructions
```

<a id="sym-741363"></a>

## SRigVMExecutionStackView::HandleFocusOnSelectedGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1181 · function

```
void SRigVMExecutionStackView::HandleFocusOnSelectedGraphNode()
```

AST · строки 1181–1222

```
1183 Вызывает OnSelectionChanged(TSharedPtr<FRigStackEntry>(), ESelectInfo::Direct)
1185 Объявляет — TArray<TSharedPtr<FRigStackEntry>> SelectedItems = TreeView->GetSelectedItems();
1186 Если (SelectedItems.Num() > 0)
1188   Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
1190     Если (TStrongObjectPtr<UObject> StrongPtr = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
1192       Объявляет — IRigVMEditorAssetInterface* RigVMBlueprint = WeakRigVMBlueprint.Get();
1193       Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
1194       Если (Host == nullptr || Host->GetVM() == nullptr)
1196         Завершает вызов без значения
1199       Объявляет — const FRigVMByteCode& ByteCode = Host->GetVM()->GetByteCode();
1200       Объявляет — UObject* Subject = ByteCode.GetSubjectForInstruction(SelectedItems[0]->SubjectIndex);
1201       Если (URigVMNode* SelectedNode = Cast<URigVMNode>(Subject))
1203         Объявляет — URigVMGraph* GraphToFocus = SelectedNode->GetGraph();
1204         Если (GraphToFocus && GraphToFocus->GetTypedOuter<URigVMAggregateNode>())
1206           Если (URigVMGraph* ParentGraph = GraphToFocus->GetParentGraph())
1208             Записывает в GraphToFocus значение ParentGraph
1212         Если (UEdGraph* EdGraph = RigVMBlueprint->GetEdGraph(GraphToFocus))
1214           Вызывает Editor->OpenGraphAndBringToFront(EdGraph, true)
1215           Вызывает Editor->ZoomToSelection_Clicked()
1216           Вызывает Editor->HandleModifiedEvent(ERigVMGraphNotifType::NodeSelected, GraphToFocus, SelectedNode)
```

<a id="sym-741364"></a>

## SRigVMExecutionStackView::HandleGoToInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1224 · function

```
void SRigVMExecutionStackView::HandleGoToInstruction()
```

AST · строки 1224–1282

```
1227 Объявляет — int32 Index = 0;
1228 Объявляет — TArray<TSharedPtr<FRigStackEntry>> SelectedItems = TreeView->GetSelectedItems();
1229 Если (SelectedItems.Num() > 0)
1231   Если (SelectedItems[0]->EntryType == ERigStackEntry::Instruction)
1233     Записывает в Index значение SelectedItems[0]->SubjectIndex
1237 Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1239 Объявляет — SWindow::FArguments WindowArguments;
1240 Вызывает WindowArguments.ScreenPosition(MouseCursorLocation)
1241 Вызывает WindowArguments.AutoCenter(EAutoCenter::None)
1242 Вызывает WindowArguments.FocusWhenFirstShown(true)
1244 Объявляет — TSharedPtr<SNumericEntryBox<int32>> NumericBox;
1245 Объявляет — const TSharedRef<SCustomDialog> OptionsDialog = SNew(SCustomDialog) .Title(FText(LOCTEXT("GoToInstructionDialog", "Go to..."))) .WindowArguments(WindowArguments) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SAssignNew(NumericBox, SNumericEntryBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(Index) .MinDesiredValueWidth(250) .MinValue(0) .MaxValue(RootEntries.Num() - 1) .OnValueChanged_Lambda([&Index](const int32& InIndex) { Index = InIndex; }) .IsEnabled(true) ] ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) });
1274 Если (OptionsDialog->ShowModal() == 0)
1276   Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(Index))
1278     Вызывает TreeView->SetSelection(*EntryPtr)
1279     Вызывает TreeView->SetScrollOffset(static_cast<float>(FMath::Max(Index-5, 0)))
```

<a id="sym-741365"></a>

## SRigVMExecutionStackView::HandleGoToInstruction::__anon299b7eb60702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1263 · function

```
SRigVMExecutionStackView::HandleGoToInstruction::__anon299b7eb60702(const int32& InIndex)
```

Лямбда AST · строки 1263–1265

```
1262 Захват лямбды — [&Index]
1264 Записывает в Index значение InIndex
```

<a id="sym-741366"></a>

## SRigVMExecutionStackView::HandleSelectTargetInstructions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1284 · function

```
void SRigVMExecutionStackView::HandleSelectTargetInstructions()
```

AST · строки 1284–1296

```
1286 Объявляет — const TArray<TSharedPtr<FRigStackEntry>> TargetItems = GetTargetItems(TreeView->GetSelectedItems());
1287 Если (!TargetItems.IsEmpty())
1289   Вызывает TreeView->ClearSelection()
1290   Перебор — for(const TSharedPtr<FRigStackEntry>& TargetItem : TargetItems)
1292     Вызывает TreeView->SetItemSelection(TargetItem, true, ESelectInfo::Direct)
1294   Вызывает TreeView->RequestScrollIntoView(TargetItems[0])
```

<a id="sym-741367"></a>

## SRigVMExecutionStackView::HandleToggleEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1298 · function

```
void SRigVMExecutionStackView::HandleToggleEarlyExitInstruction()
```

AST · строки 1298–1343

```
1300 Объявляет — const TArray<TSharedPtr<FRigStackEntry>> TargetItems = TreeView->GetSelectedItems();
1301 Если (TargetItems.IsEmpty())
1303   Завершает вызов без значения
1306 Объявляет — int32 InstructionIndex = TargetItems[0]->SubjectIndex;
1308 Объявляет — TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin();
1309 Если (!Editor)
1311   Завершает вызов без значения
1313 Объявляет — FRigVMEditorAssetInterfacePtr RigBlueprint = Editor->GetRigVMAssetInterface();
1314 Если (!RigBlueprint)
1316   Завершает вызов без значения
1319 Объявляет — URigVMHost* RigVMHost = PreviouslyDebuggedHost.Get();
1320 Если (!RigVMHost)
1322   Завершает вызов без значения
1325 Если (RigVMHost->GetDebugInfo().GetStepCondition().OriginInstruction == INDEX_NONE)
1327   Объявляет — URigVM* VM = RigVMHost->GetVM();
1328   Вызывает check(VM)
1330   Объявляет — const FRigVMInstructionArray Instructions = VM->GetByteCode().GetInstructions();
1331   Цикл с условием — while (Instructions.IsValidIndex(InstructionIndex))
1333     Если (URigVMNode* Node = Cast<URigVMNode>(VM->GetByteCode().GetSubjectForInstruction(InstructionIndex)))
1335       Вызывает RigBlueprint->SetEarlyExitInstruction(Node, InstructionIndex, false)
1336       Завершает вызов без значения
1338     Операция — InstructionIndex++
1342 Вызывает RigBlueprint->ResetEarlyExitInstruction(true)
```

<a id="sym-741368"></a>

## SRigVMExecutionStackView::HandleStepEarlyExitInstruction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1345 · function

```
void SRigVMExecutionStackView::HandleStepEarlyExitInstruction()
```

AST · строки 1345–1365

```
1347 Объявляет — TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin();
1348 Если (!Editor)
1350   Завершает вызов без значения
1352 Объявляет — FRigVMEditorAssetInterfacePtr RigBlueprint = Editor->GetRigVMAssetInterface();
1353 Если (!RigBlueprint)
1355   Завершает вызов без значения
1358 Объявляет — URigVMHost* RigVMHost = PreviouslyDebuggedHost.Get();
1359 Если (!RigVMHost)
1361   Завершает вызов без значения
1364 Вызывает RigVMHost->GetRigVMExtendedExecuteContext().StepInto()
```

<a id="sym-741369"></a>

## SRigVMExecutionStackView::GetTargetItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1367 · function

```
TArray<TSharedPtr<FRigStackEntry>> SRigVMExecutionStackView::GetTargetItems(const TArray<TSharedPtr<FRigStackEntry>> & InItems) const
```

AST · строки 1367–1486

```
1369 Объявляет — TArray<TSharedPtr<FRigStackEntry>> TargetItems;
1371 Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
1372 Если (Host == nullptr || Host->GetVM() == nullptr)
1374   Возвращает TargetItems
1377 Объявляет — const FRigVMByteCode& ByteCode = Host->GetVM()->GetByteCode();
1378 Объявляет — const FRigVMInstructionArray Instructions = ByteCode.GetInstructions();
1380 Объявляет — TArray<TSharedPtr<FRigStackEntry>> TempTargetItems;
1381 Объявляет — const TArray<TSharedPtr<FRigStackEntry>> SelectedItems = TreeView->GetSelectedItems();
1382 Перебор — for(const TSharedPtr<FRigStackEntry>& SelectedItem : SelectedItems)
1384   Если (!Instructions.IsValidIndex(SelectedItem->SubjectIndex))
1386     Переходит к следующей итерации — continue;
1389   Объявляет — const FRigVMInstruction& Instruction = Instructions[SelectedItem->SubjectIndex];
1390   Выбор ветви — switch(SelectedItem->OpCode)
1392     Ветка ERigVMOpCode::JumpAbsolute
1394       Объявляет — const FRigVMJumpOp& Op = ByteCode.GetOpAt<FRigVMJumpOp>(Instruction);
1395       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(Op.InstructionIndex))
1397         Вызывает TargetItems.Add(*EntryPtr)
1399       Выходит из ближайшего цикла или switch — break;
1401     Ветка ERigVMOpCode::JumpAbsoluteIf
1403       Объявляет — const FRigVMJumpIfOp& Op = ByteCode.GetOpAt<FRigVMJumpIfOp>(Instruction);
1404       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(Op.InstructionIndex))
1406         Вызывает TargetItems.Add(*EntryPtr)
1408       Выходит из ближайшего цикла или switch — break;
1410     Ветка ERigVMOpCode::JumpForward
1412       Объявляет — const FRigVMJumpOp& Op = ByteCode.GetOpAt<FRigVMJumpOp>(Instruction);
1413       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(SelectedItem->SubjectIndex + Op.InstructionIndex))
1415         Вызывает TargetItems.Add(*EntryPtr)
1417       Выходит из ближайшего цикла или switch — break;
1419     Ветка ERigVMOpCode::JumpForwardIf
1421       Объявляет — const FRigVMJumpIfOp& Op = ByteCode.GetOpAt<FRigVMJumpIfOp>(Instruction);
1422       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(SelectedItem->SubjectIndex + Op.InstructionIndex))
1424         Вызывает TargetItems.Add(*EntryPtr)
1426       Выходит из ближайшего цикла или switch — break;
1428     Ветка ERigVMOpCode::JumpBackward
1430       Объявляет — const FRigVMJumpOp& Op = ByteCode.GetOpAt<FRigVMJumpOp>(Instruction);
1431       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(SelectedItem->SubjectIndex - Op.InstructionIndex))
1433         Вызывает TargetItems.Add(*EntryPtr)
1435       Выходит из ближайшего цикла или switch — break;
1437     Ветка ERigVMOpCode::JumpBackwardIf
1439       Объявляет — const FRigVMJumpIfOp& Op = ByteCode.GetOpAt<FRigVMJumpIfOp>(Instruction);
1440       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(SelectedItem->SubjectIndex - Op.InstructionIndex))
1442         Вызывает TargetItems.Add(*EntryPtr)
1444       Выходит из ближайшего цикла или switch — break;
1446     Ветка ERigVMOpCode::RunInstructions
1448       Объявляет — const FRigVMRunInstructionsOp& Op = ByteCode.GetOpAt<FRigVMRunInstructionsOp>(Instruction);
1449       Цикл — for(int32 Index = Op.StartInstruction; Index <= FMath::Max(Op.StartInstruction, Op.EndInstruction); Index++)
1451         Если (const TSharedPtr<FRigStackEntry>* EntryPtr = InstructionToEntry.Find(Index))
1453           Вызывает TargetItems.Add(*EntryPtr)
1456       Цикл — for (int32 BlockIndex = 0; BlockIndex < Blocks.Num(); BlockIndex++)
1458         Если (Blocks[BlockIndex].Get<0>() == Op.StartInstruction && Blocks[BlockIndex].Get<1>() == Op.EndInstruction)
1460           Если (const TSharedPtr<FRigStackEntry>* EntryPtr = BlockToEntry.Find(Blocks[BlockIndex]))
1462             Вызывает TargetItems.Add(*EntryPtr)
1466       Выходит из ближайшего цикла или switch — break;
1468     Ветка ERigVMOpCode::InvokeCallable
1470       Объявляет — const FRigVMInvokeCallableOp& Op = ByteCode.GetOpAt<FRigVMInvokeCallableOp>(Instruction);
1471       Вызывает check(ByteCode.IsValidCallableIndex(Op.CallableIndex))
1472       Если (const TSharedPtr<FRigStackEntry>* EntryPtr = CallableToEntry.Find(Op.CallableIndex))
1474         Вызывает TargetItems.Add(*EntryPtr)
1476       Выходит из ближайшего цикла или switch — break;
1478     Ветка default
1480       Выходит из ближайшего цикла или switch — break;
1485 Возвращает TargetItems
```

<a id="sym-741370"></a>

## SRigVMExecutionStackView::UpdateTargetItemHighlighting

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1488 · function

```
void SRigVMExecutionStackView::UpdateTargetItemHighlighting()
```

AST · строки 1488–1500

```
1490 Вызывает TreeView->ClearHighlightedItems()
1492 Объявляет — const TArray<TSharedPtr<FRigStackEntry>> TargetItems = GetTargetItems(TreeView->GetSelectedItems());
1493 Перебор — for(const TSharedPtr<FRigStackEntry>& TargetItem : TargetItems)
1495   Если (!TreeView->IsItemSelected(TargetItem))
1497     Вызывает TreeView->SetItemHighlighted(TargetItem, true)
```

<a id="sym-741371"></a>

## SRigVMExecutionStackView::OnVMCompiled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1502 · function

```
void SRigVMExecutionStackView::OnVMCompiled(UObject * InCompiledObject,URigVM * InCompiledVM,FRigVMExtendedExecuteContext & InVMContext)
```

AST · строки 1502–1506

```
1504 Вызывает BindHostDelegates()
1505 Вызывает RefreshTreeView(InCompiledVM, &InVMContext, true)
```

<a id="sym-741372"></a>

## SRigVMExecutionStackView::OnObjectBeingDebuggedChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1508 · function

```
void SRigVMExecutionStackView::OnObjectBeingDebuggedChanged(UObject * InObjectBeingDebugged)
```

AST · строки 1508–1515

```
1510 Вызывает BindHostDelegates(InObjectBeingDebugged)
1511 Если (URigVMHost* DebuggedHost = Cast<URigVMHost>(InObjectBeingDebugged))
1513   Вызывает RefreshTreeView(DebuggedHost->GetVM(), &DebuggedHost->GetRigVMExtendedExecuteContext(), true)
```

<a id="sym-741373"></a>

## SRigVMExecutionStackView::OnFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1517 · function

```
void SRigVMExecutionStackView::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 1517–1525

```
1519 Записывает в FilterText значение SearchText
1521 Если (URigVMHost* RigVMHost = PreviouslyDebuggedHost.Get())
1523   Вызывает RefreshTreeView(RigVMHost->GetVM(), &RigVMHost->GetRigVMExtendedExecuteContext(), false)
```

<a id="sym-741374"></a>

## SRigVMExecutionStackView::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1527 · function

```
void SRigVMExecutionStackView::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 1527–1585

```
1529 Если (bSuspendModelNotifications)
1531   Завершает вызов без значения
1534 Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
1535 Если (Host == nullptr || Host->GetVM() == nullptr)
1537   Завершает вызов без значения
1540 Объявляет — const FRigVMByteCode& ByteCode = Host->GetVM()->GetByteCode();
1542 Выбор ветви — switch (InNotifType)
1544   Ветка ERigVMGraphNotifType::NodeSelectionChanged
1546     Объявляет — const TGuardValue<bool> SuspendNotifs(bSuspendModelNotifications, true);
1547     Вызывает TreeView->ClearSelection()
1548     Объявляет — TArray<const URigVMNode*> SelectedNodes;
1549     Объявляет — const TArray<FName>& SelectedNames = InGraph->GetSelectNodes();
1550     Перебор — for (const FName& Selected : SelectedNames)
1552       Если (const URigVMNode* Node = InGraph->FindNodeByName(Selected))
1554         Вызывает SelectedNodes.Add(Node)
1558     Объявляет — TArray<TSharedPtr<FRigStackEntry>> SelectedItems;
1559     Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1561       Перебор — for (const URigVMNode* Node : SelectedNodes)
1563         Если (Entry->Callstack.Contains(Node))
1565           Вызывает SelectedItems.Add(Entry)
1566           Выходит из ближайшего цикла или switch — break;
1571     Если (!SelectedItems.IsEmpty())
1573       Вызывает TreeView->SetItemSelection(SelectedItems, true, ESelectInfo::Direct)
1574       Вызывает TreeView->RequestScrollIntoView(SelectedItems[0])
1577     Вызывает UpdateTargetItemHighlighting()
1578     Выходит из ближайшего цикла или switch — break;
1580   Ветка default
1582     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741375"></a>

## SRigVMExecutionStackView::HandleHostInitializedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1587 · function

```
void SRigVMExecutionStackView::HandleHostInitializedEvent(URigVMHost * InHost,const FName & InEventName)
```

AST · строки 1587–1638

```
1589 Объявляет — auto HandleHostInitializedEventLambda = [this, InHost, InEventName] { TGuardValue<bool> SuspendControllerSelection(bSuspendControllerSelection, true); RefreshTreeView(InHost->GetVM(), &InHost->GetRigVMExtendedExecuteContext(), true); OnSelectionChanged(TSharedPtr<FRigStackEntry>(), ESelectInfo::Direct); for (TSharedPtr<FRigStackEntry>& Entry : AllEntries) { for (TSharedPtr<FRigStackEntry>& Child : Entry->Children) { if (Child->EntryType == ERigStackEntry::Warning || Child->EntryType == ERigStackEntry::Error || Child->EntryType == ERigStackEntry::Info) { TreeView->SetItemExpansion(Entry, true); break; } } } if (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin()) { InHost->OnInitialized_AnyThread().Remove(OnHostInitializedHandle); OnHostInitializedHandle.Reset(); if (FRigVMEditorAssetInterfacePtr RigBlueprint = Editor->GetRigVMAssetInterface()) { TArray<URigVMGraph*> Models = RigBlueprint->GetAllModels(); for (URigVMGraph* Model : Models) { for (URigVMNode* ModelNode : Model->GetNodes()) { if (ModelNode->IsSelected()) { HandleModifiedEvent(ERigVMGraphNotifType::NodeSelected, Model, ModelNode); } } } } } };
1630 Если (IsInGameThread())
1632   Вызывает HandleHostInitializedEventLambda()
1634 Иначе
1636   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, HandleHostInitializedEventLambda)
```

<a id="sym-741376"></a>

## SRigVMExecutionStackView::HandleHostInitializedEvent::__anon299b7eb60802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1590 · function

```
SRigVMExecutionStackView::HandleHostInitializedEvent::__anon299b7eb60802
```

Лямбда AST · строки 1590–1628

```
1589 Захват лямбды — [this, InHost, InEventName]
1591 Объявляет — TGuardValue<bool> SuspendControllerSelection(bSuspendControllerSelection, true);
1593 Вызывает RefreshTreeView(InHost->GetVM(), &InHost->GetRigVMExtendedExecuteContext(), true)
1594 Вызывает OnSelectionChanged(TSharedPtr<FRigStackEntry>(), ESelectInfo::Direct)
1596 Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1598   Перебор — for (TSharedPtr<FRigStackEntry>& Child : Entry->Children)
1600     Если (Child->EntryType == ERigStackEntry::Warning || Child->EntryType == ERigStackEntry::Error || Child->EntryType == ERigStackEntry::Info)
1602       Вызывает TreeView->SetItemExpansion(Entry, true)
1603       Выходит из ближайшего цикла или switch — break;
1608 Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
1610   Вызывает InHost->OnInitialized_AnyThread().Remove(OnHostInitializedHandle)
1611   Вызывает OnHostInitializedHandle.Reset()
1613   Если (FRigVMEditorAssetInterfacePtr RigBlueprint = Editor->GetRigVMAssetInterface())
1615     Объявляет — TArray<URigVMGraph*> Models = RigBlueprint->GetAllModels();
1616     Перебор — for (URigVMGraph* Model : Models)
1618       Перебор — for (URigVMNode* ModelNode : Model->GetNodes())
1620         Если (ModelNode->IsSelected())
1622           Вызывает HandleModifiedEvent(ERigVMGraphNotifType::NodeSelected, Model, ModelNode)
```

<a id="sym-741377"></a>

## SRigVMExecutionStackView::HandleHostExecutedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1640 · function

```
void SRigVMExecutionStackView::HandleHostExecutedEvent(URigVMHost * InHost,const FName & InEventName)
```

AST · строки 1640–1737

```
1642 Объявляет — auto HandleHostExecutedEventLambda = [this, InHost, InEventName]() { for (TSharedPtr<FRigStackEntry>& Entry : AllEntries) { Entry->ShowAsFadedOut.Reset(); Entry->VisitedCountText.Reset(); Entry->DurationText.Reset(); } if (WeakRigVMBlueprint.IsValid()) { IRigVMEditorAssetInterface* Blueprint = WeakRigVMBlueprint.Get(); check(Blueprint); if(Blueprint->GetRigGraphDisplaySettings().bShowNodeRunCounts) { if(URigVM* VM = InHost->GetVM()) { for (TSharedPtr<FRigStackEntry>& Entry : AllEntries) { if(Entry->EntryType == ERigStackEntry::Instruction) { const int32 Count = VM->GetInstructionVisitedCount(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex); if(Count > 0) { Entry->VisitedCountText = FText::FromString(FString::FromInt(Count)); } else { Entry->ShowAsFadedOut = true; } } else if(Entry->EntryType == ERigStackEntry::Callable) { const int32 Count = VM->GetCallableVisitedCount(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex); if(Count > 0) { Entry->VisitedCountText = FText::FromString(FString::FromInt(Count)); } else { Entry->ShowAsFadedOut = true; } } } } } if(Blueprint->GetVMRuntimeSettings().bEnableProfiling) { if(URigVM* VM = InHost->GetVM()) { for (TSharedPtr<FRigStackEntry>& Entry : AllEntries) { if(Entry->EntryType == ERigStackEntry::Instruction) { const double CurrentMicroSeconds = VM->GetInstructionMicroSeconds(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex); Entry->MicroSeconds = Blueprint->GetRigGraphDisplaySettings().AggregateAverage(Entry->MicroSecondsFrames, Entry->MicroSeconds, CurrentMicroSeconds); if(Entry->MicroSeconds > 0.0) { Entry->DurationText = FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)Entry->MicroSeconds)); } else { Entry->ShowAsFadedOut = true; } } else if(Entry->EntryType == ERigStackEntry::Callable) { const double CurrentMicroSeconds = VM->GetCallableMicroSeconds(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex); Entry->MicroSeconds = Blueprint->GetRigGraphDisplaySettings().AggregateAverage(Entry->MicroSecondsFrames, Entry->MicroSeconds, CurrentMicroSeconds); if(Entry->MicroSeconds > 0.0) { Entry->DurationText = FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)Entry->MicroSeconds)); } else { Entry->ShowAsFadedOut = true; } } } } } } };
1728 Если (IsInGameThread())
1730   Вызывает HandleHostExecutedEventLambda()
1732 Иначе
1734   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, HandleHostExecutedEventLambda)
```

<a id="sym-741378"></a>

## SRigVMExecutionStackView::HandleHostExecutedEvent::__anon299b7eb60902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1643 · function

```
SRigVMExecutionStackView::HandleHostExecutedEvent::__anon299b7eb60902()
```

Лямбда AST · строки 1643–1726

```
1642 Захват лямбды — [this, InHost, InEventName]
1644 Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1646   Вызывает Entry->ShowAsFadedOut.Reset()
1647   Вызывает Entry->VisitedCountText.Reset()
1648   Вызывает Entry->DurationText.Reset()
1651 Если (WeakRigVMBlueprint.IsValid())
1653   Объявляет — IRigVMEditorAssetInterface* Blueprint = WeakRigVMBlueprint.Get();
1654   Вызывает check(Blueprint)
1656   Если (Blueprint->GetRigGraphDisplaySettings().bShowNodeRunCounts)
1658     Если (URigVM* VM = InHost->GetVM())
1660       Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1662         Если (Entry->EntryType == ERigStackEntry::Instruction)
1664           Объявляет — const int32 Count = VM->GetInstructionVisitedCount(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex);
1665           Если (Count > 0)
1667             Записывает в Entry->VisitedCountText значение FText::FromString(FString::FromInt(Count))
1669           Иначе
1671             Записывает в Entry->ShowAsFadedOut значение true
1674         Иначе
1674           Если (Entry->EntryType == ERigStackEntry::Callable)
1676             Объявляет — const int32 Count = VM->GetCallableVisitedCount(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex);
1677             Если (Count > 0)
1679               Записывает в Entry->VisitedCountText значение FText::FromString(FString::FromInt(Count))
1681             Иначе
1683               Записывает в Entry->ShowAsFadedOut значение true
1690   Если (Blueprint->GetVMRuntimeSettings().bEnableProfiling)
1692     Если (URigVM* VM = InHost->GetVM())
1694       Перебор — for (TSharedPtr<FRigStackEntry>& Entry : AllEntries)
1696         Если (Entry->EntryType == ERigStackEntry::Instruction)
1698           Объявляет — const double CurrentMicroSeconds = VM->GetInstructionMicroSeconds(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex);
1699           Записывает в Entry->MicroSeconds значение Blueprint->GetRigGraphDisplaySettings().AggregateAverage(Entry->MicroSecondsFrames, Entry->MicroSeconds, CurrentMicroSeconds)
1700           Если (Entry->MicroSeconds > 0.0)
1702             Записывает в Entry->DurationText значение FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)Entry->MicroSeconds))
1704           Иначе
1706             Записывает в Entry->ShowAsFadedOut значение true
1709         Иначе
1709           Если (Entry->EntryType == ERigStackEntry::Callable)
1711             Объявляет — const double CurrentMicroSeconds = VM->GetCallableMicroSeconds(InHost->GetRigVMExtendedExecuteContext(), Entry->SubjectIndex);
1712             Записывает в Entry->MicroSeconds значение Blueprint->GetRigGraphDisplaySettings().AggregateAverage(Entry->MicroSecondsFrames, Entry->MicroSeconds, CurrentMicroSeconds)
1713             Если (Entry->MicroSeconds > 0.0)
1715               Записывает в Entry->DurationText значение FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)Entry->MicroSeconds))
1717             Иначе
1719               Записывает в Entry->ShowAsFadedOut значение true
```

<a id="sym-741379"></a>

## SRigVMExecutionStackView::HandlePreviewHostUpdated

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1739 · function

```
void SRigVMExecutionStackView::HandlePreviewHostUpdated(IRigVMEditor * InEditor)
```

AST · строки 1739–1745

```
1741 Если (URigVMHost* RigVMHost = PreviouslyDebuggedHost.Get())
1743   Вызывает RefreshTreeView(RigVMHost->GetVM(), &RigVMHost->GetRigVMExtendedExecuteContext(), true)
```

<a id="sym-741380"></a>

## SRigVMExecutionStackView::HandleItemMouseDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMExecutionStackView.cpp, строка 1747 · function

```
void SRigVMExecutionStackView::HandleItemMouseDoubleClick(TSharedPtr<FRigStackEntry> InItem)
```

AST · строки 1747–1811

```
1749 Если (TSharedPtr<IRigVMEditor> Editor = WeakEditor.Pin())
1751   Если (TStrongObjectPtr<UObject> StrongPtr = WeakRigVMBlueprint.GetWeakObjectPtr().Pin())
1753     Объявляет — IRigVMEditorAssetInterface* RigVMBlueprint = WeakRigVMBlueprint.Get();
1754     Объявляет — URigVMHost* Host = PreviouslyDebuggedHost.Get();
1755     Если (!Host || !Host->GetVM())
1757       Завершает вызов без значения
1760     Объявляет — const FRigVMByteCode& ByteCode = Host->GetVM()->GetByteCode();
1761     Объявляет — URigVMNode* Subject = Cast<URigVMNode>(ByteCode.GetSubjectForInstruction(InItem->SubjectIndex));
1762     Если (!Subject)
1764       Если (InItem->Callstack.Num() > 0)
1766         Записывает в Subject значение Cast<URigVMNode>(const_cast<UObject*>(InItem->Callstack.Last()))
1770     Если (!Subject)
1772       Если (InItem->EntryType == ERigStackEntry::Callable)
1774         Если (ByteCode.IsValidCallableIndex(InItem->SubjectIndex))
1776           Объявляет — const FRigVMCallableInfo* Callable = ByteCode.GetCallable(InItem->SubjectIndex);
1777           Вызывает check(Callable)
1778           Объявляет — const FRigVMGraphFunctionHeader Header = FRigVMGraphFunctionHeader::FindGraphFunctionHeaderFromHash(Callable->Name.ToString());
1779           Если (Header.IsValid())
1781             Если (URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(Header.LibraryPointer.GetNodeSoftPath().TryLoad()))
1783               Записывает в Subject значение LibraryNode->GetEntryNode()
1790     Если (Subject)
1792       Объявляет — URigVMGraph* GraphToFocus = Subject->GetGraph();
1793       Если (GraphToFocus && GraphToFocus->GetTypedOuter<URigVMAggregateNode>())
1795         Если (URigVMGraph* ParentGraph = GraphToFocus->GetParentGraph())
1797           Записывает в GraphToFocus значение ParentGraph
1801       Если (URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(RigVMBlueprint->GetEdGraph(GraphToFocus)))
1803         Если (const UEdGraphNode* Node = EdGraph->FindNodeForModelNodeName(Subject->GetFName()))
1805           Вызывает Editor->JumpToHyperlink(Node, false)
```

<a id="sym-741381"></a>

## SRigVMGraphBreakLinksWidgetRow::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 25 · function

```
SRigVMGraphBreakLinksWidgetRow::SLATE_BEGIN_ARGS(SRigVMGraphBreakLinksWidgetRow)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-741382"></a>

## SRigVMGraphBreakLinksWidgetRow::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 26 · function

```
SRigVMGraphBreakLinksWidgetRow::SLATE_ARGUMENT(URigVMLink *,Item)
```

Границы Ctags · строки 26–34

```
31 Записывает в Link значение InArgs._Item
33 Вызывает SMultiColumnTableRow<URigVMLink*>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-741383"></a>

## SRigVMGraphBreakLinksWidgetRow::GenerateWidgetForColumn

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 36 · function

```
TSharedRef<SWidget> SRigVMGraphBreakLinksWidgetRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 36–63

```
38 Если (InColumnName == TEXT("Source"))
40   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Link->GetSourcePin()->GetPinPath())) ]
48 Иначе
48   Если (InColumnName == TEXT("Target") )
50     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Link->GetTargetPin()->GetPinPath())) ]
58   Иначе
60     Вызывает ensure(false)
61     Возвращает SNew(SBorder)
```

<a id="sym-741384"></a>

## SRigVMGraphBreakLinksWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 73 · function

```
void SRigVMGraphBreakLinksWidget::Construct(const FArguments & InArgs,TArray<URigVMLink * > InLinks)
```

AST · строки 73–107

```
75 Записывает в Links значение InLinks
76 Записывает в OnFocusOnLink значение InArgs._OnFocusOnLink
78 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() .MaxHeight(600.f) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew( SListView< URigVMLink* > ) .ListItemsSource( &Links ) .ListViewStyle( FAppStyle::Get(), "SimpleListView" ) .OnMouseButtonDoubleClick(this, &SRigVMGraphBreakLinksWidget::HandleItemMouseDoubleClick) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(FName(TEXT("Source"))) .DefaultLabel(LOCTEXT("SourceColumnHeader", "Source")) .FillWidth(0.5f) +SHeaderRow::Column(FName(TEXT("Target"))) .DefaultLabel(LOCTEXT("TargetColumnHeader", "Target")) .FillWidth(0.5f) ) .OnGenerateRow(this, &SRigVMGraphBreakLinksWidget::GenerateItemRow) ] ] ]
```

<a id="sym-741385"></a>

## SRigVMGraphBreakLinksWidget::GenerateItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 109 · function

```
TSharedRef<ITableRow> SRigVMGraphBreakLinksWidget::GenerateItemRow(URigVMLink * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 109–113

```
111 Возвращает SNew(SRigVMGraphBreakLinksWidgetRow, OwnerTable) .Item(Item)
```

<a id="sym-741386"></a>

## SRigVMGraphBreakLinksWidget::HandleItemMouseDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 115 · function

```
void SRigVMGraphBreakLinksWidget::HandleItemMouseDoubleClick(URigVMLink * InItem)
```

Передаёт управление OnFocusOnLink.ExecuteIfBound с аргументами InItem. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает OnFocusOnLink.ExecuteIfBound(InItem)
```

<a id="sym-741387"></a>

## SRigVMGraphBreakLinksDialog::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 120 · function

```
void SRigVMGraphBreakLinksDialog::Construct(const FArguments & InArgs)
```

AST · строки 120–193

```
122 Записывает в UserResponse значение EAppReturnType::Cancel
124 Объявляет — static const FString DialogText = TEXT( "This action will break links." );
128 Объявляет — const FString DialogTitle = TEXT("Break Links");
130 Вызывает SWindow::Construct(SWindow::FArguments() .Title(FText::FromString(DialogTitle)) .SizingRule( ESizingRule::Autosized ) //.ClientSize(FVector2D(450, 450)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) //.Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) //.Padding(8) [ SNew(STextBlock) .Text(FText::FromString(DialogText)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(2) [ SAssignNew(BreakLinksWidget, SRigVMGraphBreakLinksWidget, InArgs._Links) .OnFocusOnLink(InArgs._OnFocusOnLink) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SRigVMGraphBreakLinksDialog::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SRigVMGraphBreakLinksDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ] ])
```

<a id="sym-741388"></a>

## SRigVMGraphBreakLinksDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 195 · function

```
FReply SRigVMGraphBreakLinksDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 195–201

```
197 Записывает в UserResponse значение ButtonID
199 Вызывает RequestDestroyWindow()
200 Возвращает FReply::Handled()
```

<a id="sym-741389"></a>

## SRigVMGraphBreakLinksDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphBreakLinksWidget.cpp, строка 203 · function

```
EAppReturnType::Type SRigVMGraphBreakLinksDialog::ShowModal()
```

AST · строки 203–207

```
205 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
206 Возвращает UserResponse
```

<a id="sym-741390"></a>

## SRigVMGraphChangePinType::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 21 · function

```
void SRigVMGraphChangePinType::Construct(const FArguments & InArgs)
```

AST · строки 21–52

```
23 Записывает в this->Types значение InArgs._Types
24 Записывает в this->OnTypeSelected значение InArgs._OnTypeSelected
26 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
28 Вызывает BindingArgs.CurrentBindingText.BindRaw(this, &SRigVMGraphChangePinType::GetBindingText)
29 Вызывает BindingArgs.CurrentBindingImage.BindRaw(this, &SRigVMGraphChangePinType::GetBindingImage)
30 Вызывает BindingArgs.CurrentBindingColor.BindRaw(this, &SRigVMGraphChangePinType::GetBindingColor)
32 Вызывает BindingArgs.OnCanBindPropertyWithBindingChain.BindLambda([](const FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) -> bool { return true; })
33 Вызывает BindingArgs.OnCanBindToClass.BindLambda([](UClass* InClass) -> bool { return false; })
35 Записывает в BindingArgs.bGeneratePureBindings значение true
36 Записывает в BindingArgs.bAllowNewBindings значение true
37 Записывает в BindingArgs.bAllowArrayElementBindings значение false
38 Записывает в BindingArgs.bAllowStructMemberBindings значение false
39 Записывает в BindingArgs.bAllowUObjectFunctions значение false
41 Записывает в BindingArgs.MenuExtender значение MakeShareable(new FExtender)
42 Вызывает BindingArgs.MenuExtender->AddMenuExtension( "Properties", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &SRigVMGraphChangePinType::FillPinTypeMenu))
48 Операция — this->ChildSlot [ PropertyAccessEditor.MakePropertyBindingWidget(nullptr, BindingArgs) ]
```

<a id="sym-741391"></a>

## SRigVMGraphChangePinType::Construct::__anonc569a6720102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 32 · function

```
bool SRigVMGraphChangePinType::Construct::__anonc569a6720102(const FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает true
```

<a id="sym-741392"></a>

## SRigVMGraphChangePinType::Construct::__anonc569a6720202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 33 · function

```
bool SRigVMGraphChangePinType::Construct::__anonc569a6720202(UClass* InClass)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает false
```

<a id="sym-741393"></a>

## SRigVMGraphChangePinType::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 54 · function

```
FText SRigVMGraphChangePinType::GetBindingText(const FRigVMTemplateArgumentType & InType)
```

Возвращает результат RigVMTypeUtils::GetDisplayTextForArgumentType с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает RigVMTypeUtils::GetDisplayTextForArgumentType(InType)
```

<a id="sym-741394"></a>

## SRigVMGraphChangePinType::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 59 · function

```
FText SRigVMGraphChangePinType::GetBindingText() const
```

AST · строки 59–76

```
61 Если (Types.Num() > 0)
63   Объявляет — const FRigVMTemplateArgumentType FirstType = FRigVMRegistry::Get().GetType(Types[0]);
64   Объявляет — const FText FirstText = GetBindingText(FirstType);
65   Цикл — for(int32 Index = 1; Index < Types.Num(); Index++)
67     Объявляет — const FRigVMTemplateArgumentType Type = FRigVMRegistry::Get().GetType(Types[Index]);
68     Если (!GetBindingText(Type).EqualTo(FirstText))
70       Возвращает RigVMEdGraphChangePinTypeMultipleValues
73   Возвращает FirstText
75 Возвращает FText()
```

<a id="sym-741395"></a>

## SRigVMGraphChangePinType::GetBindingImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 78 · function

```
const FSlateBrush * SRigVMGraphChangePinType::GetBindingImage() const
```

AST · строки 78–92

```
80 Объявляет — static const FLazyName TypeIcon(TEXT("Kismet.VariableList.TypeIcon"));
81 Объявляет — static const FLazyName ArrayTypeIcon(TEXT("Kismet.VariableList.ArrayTypeIcon"));
83 Если (Types.Num() > 0)
85   Объявляет — const FRigVMTemplateArgumentType Type = FRigVMRegistry::Get().GetType(Types[0]);
86   Если (Type.IsArray())
88     Возвращает FAppStyle::GetBrush(ArrayTypeIcon)
91 Возвращает FAppStyle::GetBrush(TypeIcon)
```

<a id="sym-741396"></a>

## SRigVMGraphChangePinType::GetBindingColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 94 · function

```
FLinearColor SRigVMGraphChangePinType::GetBindingColor() const
```

AST · строки 94–104

```
96 Если (Types.Num() > 0)
98   Объявляет — const FRigVMTemplateArgumentType Type = FRigVMRegistry::Get().GetType(Types[0]);
99   Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromCPPType(Type.CPPType, Type.CPPTypeObject);
100   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
101   Возвращает Schema->GetPinTypeColor(PinType)
103 Возвращает FLinearColor::White
```

<a id="sym-741397"></a>

## SRigVMGraphChangePinType::FillPinTypeMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 106 · function

```
void SRigVMGraphChangePinType::FillPinTypeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 106–281

```
108 Если (Types.Num() == 0)
110   Завершает вызов без значения
113 Операция — struct FArgumentInfo { static FArgumentInfo Make(const FProperty* InProperty) { FArgumentInfo Info; Info.Property = InProperty; return Info; } static FArgumentInfo Make(const FRigVMTemplateArgumentType& InType) { FArgumentInfo Info; Info.Property = nullptr; Info.Type = InType; return Info; } const FProperty* Property; FRigVMTemplateArgumentType Type; }
134 Операция — typedef TPair<TRigVMTypeIndex, FArgumentInfo> FTypePair;
135 Объявляет — TMap<TRigVMTypeIndex, FArgumentInfo> TypesToInfo;
136 Перебор — for(TRigVMTypeIndex& TypeIndex : Types)
138   Если (TypeIndex == INDEX_NONE)
141     Переходит к следующей итерации — continue;
144   Если (TypeIndex == RigVMTypeUtils::TypeIndex::Float)
146     Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::Double
148   Иначе
148     Если (TypeIndex == RigVMTypeUtils::TypeIndex::FloatArray)
150       Записывает в TypeIndex значение RigVMTypeUtils::TypeIndex::DoubleArray
153   Если (TypesToInfo.Contains(TypeIndex))
155     Переходит к следующей итерации — continue;
158   Объявляет — const FRigVMTemplateArgumentType ArgumentType = FRigVMRegistry::Get().GetType(TypeIndex);
159   Вызывает TypesToInfo.Add(TypeIndex, FArgumentInfo::Make(ArgumentType))
163 Объявляет — static const TArray<FString> SortOrder = { TEXT("bool"), TEXT("int32"), TEXT("float"), TEXT("double"), TEXT("FName"), TEXT("FString"), TEXT("FVector"), TEXT("FRotator"), TEXT("FQuat"), TEXT("FTransform"), TEXT("FEulerTransform"), TEXT("FMatrix") };
177 Объявляет — TArray<FTypePair> SortedTypes;
178 Перебор — for(const FTypePair& Pair : TypesToInfo)
180   Вызывает SortedTypes.Add(Pair)
182 Вызывает SortedTypes.Sort([](const FTypePair& A, const FTypePair& B) -> bool { const FRigVMTemplateArgumentType TypeA = FRigVMRegistry::Get().GetType(A.Key); const FRigVMTemplateArgumentType TypeB = FRigVMRegistry::Get().GetType(B.Key); const FString BaseTypeA = TypeA.GetBaseCPPType(); const FString BaseTypeB = TypeB.GetBaseCPPType(); const int32 IndexA = SortOrder.Find(BaseTypeA); const int32 IndexB = SortOrder.Find(BaseTypeB); if((IndexA == INDEX_NONE) != (IndexB == INDEX_NONE)) { return IndexA != INDEX_NONE; } else if((IndexA != INDEX_NONE) && (IndexB != INDEX_NONE)) { return IndexA < IndexB; } return BaseTypeA.Compare(BaseTypeB) < 0; })
203 Вызывает MenuBuilder.BeginSection("PinTypes", LOCTEXT("PinTypes", "Pin Types"))
205 Объявляет — static const FLazyName PropertyIcon(TEXT("Kismet.VariableList.TypeIcon"));
206 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
208 Объявляет — const bool bHasAllTypes = SortedTypes.Num() >= FRigVMRegistry::Get().GetTypesForCategory(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue).Num();
212 Цикл — for(int32 SortedIndex=0; SortedIndex < SortedTypes.Num(); SortedIndex++)
214   Объявляет — const TRigVMTypeIndex& TypeIndex = SortedTypes[SortedIndex].Key;
215   Объявляет — const FRigVMTemplateArgumentType Type = FRigVMRegistry::Get().GetType(TypeIndex);
216   Если (Type.CPPTypeObject != nullptr && !IsValid(Type.CPPTypeObject))
218     Переходит к следующей итерации — continue;
221   Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromCPPType(Type.CPPType, Type.CPPTypeObject);
223   Если (bHasAllTypes && Type.CPPTypeObject)
225     Если (Type.CPPTypeObject->IsA<UEnum>())
227       Переходит к следующей итерации — continue;
230     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Type.CPPTypeObject))
232       Объявляет — const FRigVMTemplateArgumentType MathType(*RigVMTypeUtils::GetUniqueStructTypeName(ScriptStruct), ScriptStruct);
233       Объявляет — const TRigVMTypeIndex MathTypeIndex = FRigVMRegistry::Get().GetTypeIndex(MathType);
235       Если (!FRigVMRegistry::Get().GetTypesForCategory(FRigVMTemplateArgument::ETypeCategory_SingleMathStructValue).Contains(MathTypeIndex))
237         Переходит к следующей итерации — continue;
242   Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Type.CPPTypeObject))
244     Если (ScriptStruct->IsChildOf(FRigVMExecutePin::StaticStruct()))
246       Переходит к следующей итерации — continue;
250   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SRigVMGraphChangePinType::HandlePinTypeChanged, Type)), SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(GetBindingText(Type)) .ColorAndOpacity(FLinearColor::White) .ToolTipText(LOCTEXT("WildcardAvailableFilterTypeTooltip", "Available filtered type")) ])
280 Вызывает MenuBuilder.EndSection()
```

<a id="sym-741398"></a>

## SRigVMGraphChangePinType::FillPinTypeMenu::FArgumentInfo::Make

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 115 · function

```
FArgumentInfo SRigVMGraphChangePinType::FillPinTypeMenu::FArgumentInfo::Make(const FProperty * InProperty)
```

AST · строки 115–120

```
117 Объявляет — FArgumentInfo Info;
118 Записывает в Info.Property значение InProperty
119 Возвращает Info
```

<a id="sym-741399"></a>

## SRigVMGraphChangePinType::FillPinTypeMenu::FArgumentInfo::Make

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 122 · function

```
FArgumentInfo SRigVMGraphChangePinType::FillPinTypeMenu::FArgumentInfo::Make(const FRigVMTemplateArgumentType & InType)
```

AST · строки 122–128

```
124 Объявляет — FArgumentInfo Info;
125 Записывает в Info.Property значение nullptr
126 Записывает в Info.Type значение InType
127 Возвращает Info
```

<a id="sym-741400"></a>

## SRigVMGraphChangePinType::FillPinTypeMenu::__anonc569a6720302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 183 · function

```
bool SRigVMGraphChangePinType::FillPinTypeMenu::__anonc569a6720302(const FTypePair& A, const FTypePair& B)
```

Лямбда AST · строки 183–201

```
182 Захват лямбды — []
184 Объявляет — const FRigVMTemplateArgumentType TypeA = FRigVMRegistry::Get().GetType(A.Key);
185 Объявляет — const FRigVMTemplateArgumentType TypeB = FRigVMRegistry::Get().GetType(B.Key);
186 Объявляет — const FString BaseTypeA = TypeA.GetBaseCPPType();
187 Объявляет — const FString BaseTypeB = TypeB.GetBaseCPPType();
189 Объявляет — const int32 IndexA = SortOrder.Find(BaseTypeA);
190 Объявляет — const int32 IndexB = SortOrder.Find(BaseTypeB);
191 Если ((IndexA == INDEX_NONE) != (IndexB == INDEX_NONE))
193   Возвращает IndexA != INDEX_NONE
195 Иначе
195   Если ((IndexA != INDEX_NONE) && (IndexB != INDEX_NONE))
197     Возвращает IndexA < IndexB
200 Возвращает BaseTypeA.Compare(BaseTypeB) < 0
```

<a id="sym-741401"></a>

## SRigVMGraphChangePinType::HandlePinTypeChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphChangePinType.cpp, строка 283 · function

```
void SRigVMGraphChangePinType::HandlePinTypeChanged(FRigVMTemplateArgumentType InType)
```

AST · строки 283–290

```
285 Если (OnTypeSelected.IsBound())
287   Вызывает OnTypeSelected.Execute(FRigVMRegistry::Get().GetTypeIndex(InType))
288   Завершает вызов без значения
```

<a id="sym-741402"></a>

## SRigVMGraphFunctionBulkEditWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 26 · function

```
void SRigVMGraphFunctionBulkEditWidget::Construct(const FArguments & InArgs,FRigVMEditorAssetInterfacePtr InBlueprint,URigVMController * InController,URigVMLibraryNode * InFunction,ERigVMControllerBulkEditType InEditType)
```

AST · строки 26–50

```
28 Записывает в Blueprint значение InBlueprint
29 Записывает в Controller значение InController
30 Записывает в Function значение InFunction
31 Записывает в EditType значение InEditType
33 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() .MaxHeight(600.f) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ MakeAssetViewForReferencedAssets() ] ] ]
```

<a id="sym-741403"></a>

## SRigVMGraphFunctionBulkEditWidget::OnGetAssetContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 52 · function

```
TSharedPtr<SWidget> SRigVMGraphFunctionBulkEditWidget::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–55

```
54 Возвращает nullptr
```

<a id="sym-741404"></a>

## SRigVMGraphFunctionBulkEditWidget::OnAssetsActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 57 · function

```
void SRigVMGraphFunctionBulkEditWidget::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 57–61

```
59 Пустое тело функции.
```

<a id="sym-741405"></a>

## SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 63 · function

```
void SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets()
```

AST · строки 63–97

```
65 Объявляет — TArray<FAssetData> FirstLevelReferenceAssets = Controller->GetAffectedAssets(EditType, false);
68 Объявляет — FScopedSlowTask SlowTask((float)FirstLevelReferenceAssets.Num(), LOCTEXT("LoadingAffectedAssets", "Loading Affected Assets"));
69 Вызывает Controller->OnBulkEditProgressDelegate.BindLambda([&SlowTask]( TSoftObjectPtr<URigVMFunctionReferenceNode> InReference, ERigVMControllerBulkEditType InEditType, ERigVMControllerBulkEditProgress InProgress, int32 InIndex, int32 InCount) { if(!InReference.IsValid()) { return; } const FString PackageName = InReference.ToSoftObjectPath().GetLongPackageName(); const FText Message = FText::FromString(FString::Printf(TEXT("Loading '%s' ..."), *PackageName)); if (InIndex == 0) { SlowTask.TotalAmountOfWork += (float)InCount; } SlowTask.EnterProgressFrame(1.f, Message); })
91 Вызывает SlowTask.MakeDialog()
93 Вызывает Controller->GetAffectedAssets(EditType, true)
96 Вызывает Controller->OnBulkEditProgressDelegate.Unbind()
```

<a id="sym-741406"></a>

## SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets::__anon652bbb410102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 75 · function

```
SRigVMGraphFunctionBulkEditWidget::LoadAffectedAssets::__anon652bbb410102( TSoftObjectPtr<URigVMFunctionReferenceNode> InReference, ERigVMControllerBulkEditType InEditType, ERigVMControllerBulkEditProgress InProgress, int32 InIndex, int32 InCount)
```

Лямбда AST · строки 75–89

```
69 Захват лямбды — [&SlowTask]
76 Если (!InReference.IsValid())
78   Завершает вызов без значения
81 Объявляет — const FString PackageName = InReference.ToSoftObjectPath().GetLongPackageName();
82 Объявляет — const FText Message = FText::FromString(FString::Printf(TEXT("Loading '%s' ..."), *PackageName));
84 Если (InIndex == 0)
86   Обновляет SlowTask.TotalAmountOfWork операцией += с (float)InCount
88 Вызывает SlowTask.EnterProgressFrame(1.f, Message)
```

<a id="sym-741407"></a>

## SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 99 · function

```
TSharedRef<SWidget> SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets()
```

AST · строки 99–121

```
101 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
102 Объявляет — FAssetPickerConfig AssetPickerConfig;
104 Записывает в AssetPickerConfig.bAllowDragging значение false
105 Записывает в AssetPickerConfig.bCanShowClasses значение false
106 Записывает в AssetPickerConfig.bAllowNullSelection значение false
107 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
108 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
109 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("InvalidClass")))
110 Записывает в AssetPickerConfig.Filter.bIncludeOnlyOnDiskAssets значение false
111 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SRigVMGraphFunctionBulkEditWidget::OnAssetsActivated)
112 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP( this, &SRigVMGraphFunctionBulkEditWidget::OnGetAssetContextMenu )
114 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
115 Вызывает AssetPickerConfig.OnGetCustomSourceAssets.BindLambda([this](const FARFilter& SourceFilter, TArray<FAssetData>& AddedAssets) { AddedAssets.Append(Controller->GetAffectedAssets(EditType, false)); })
120 Возвращает ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
```

<a id="sym-741408"></a>

## SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets::__anon652bbb410202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 116 · function

```
SRigVMGraphFunctionBulkEditWidget::MakeAssetViewForReferencedAssets::__anon652bbb410202(const FARFilter& SourceFilter, TArray<FAssetData>& AddedAssets)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Вызывает AddedAssets.Append(Controller->GetAffectedAssets(EditType, false))
```

<a id="sym-741409"></a>

## SRigVMGraphFunctionBulkEditDialog::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 124 · function

```
void SRigVMGraphFunctionBulkEditDialog::Construct(const FArguments & InArgs)
```

AST · строки 124–201

```
126 Записывает в UserResponse значение EAppReturnType::Cancel
128 Объявляет — static const FString DialogText = TEXT( "This action will affect other assets.\n\n" "Note that this action is not undoable.\n\n" "All affected assets will be marked as modified\n" "and require re-saving." );
135 Объявляет — const FString DialogTitle = FString::Printf(TEXT("Preparing Bulk-Edit - %s"), *StaticEnum<ERigVMControllerBulkEditType>()->GetDisplayNameTextByValue((int64)InArgs._EditType).ToString());
137 Вызывает SWindow::Construct(SWindow::FArguments() .Title(FText::FromString(DialogTitle)) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8) [ SNew(STextBlock) .Text(FText::FromString(DialogText)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(2) [ SAssignNew(BulkEditWidget, SRigVMGraphFunctionBulkEditWidget, InArgs._Blueprint, InArgs._Controller, InArgs._Function, InArgs._EditType) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SRigVMGraphFunctionBulkEditDialog::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SRigVMGraphFunctionBulkEditDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ] ])
```

<a id="sym-741410"></a>

## SRigVMGraphFunctionBulkEditDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 203 · function

```
FReply SRigVMGraphFunctionBulkEditDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 203–215

```
205 Записывает в UserResponse значение ButtonID
207 Если (UserResponse == EAppReturnType::Ok)
209   Вызывает BulkEditWidget->LoadAffectedAssets()
212 Вызывает RequestDestroyWindow()
214 Возвращает FReply::Handled()
```

<a id="sym-741411"></a>

## SRigVMGraphFunctionBulkEditDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionBulkEditWidget.cpp, строка 217 · function

```
EAppReturnType::Type SRigVMGraphFunctionBulkEditDialog::ShowModal()
```

AST · строки 217–221

```
219 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
220 Возвращает UserResponse
```

<a id="sym-741412"></a>

## SRigVMGraphFunctionLocalizationItem::SRigVMGraphFunctionLocalizationItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 21 · function

```
SRigVMGraphFunctionLocalizationItem::SRigVMGraphFunctionLocalizationItem(const FRigVMGraphFunctionIdentifier & InFunction)
```

AST · строки 21–37

```
22 Инициализирует — : Function(InFunction)
24 Объявляет — FString OuterName;
25 Объявляет — FString FunctionName;
26 Объявляет — bool bIsPublic = false;
28 Если (FRigVMGraphFunctionData* FunctionData = FRigVMGraphFunctionData::FindFunctionData(InFunction, &bIsPublic))
30   Записывает в OuterName значение InFunction.GetNodeSoftPath().GetAssetPathString()
31   Записывает в FunctionName значение FunctionData->Header.Name.ToString()
32   Записывает в DisplayText значение FText::FromString(FString::Printf(TEXT("%s :: %s"), *OuterName, *FunctionName))
33   Записывает в ToolTipText значение bIsPublic ? FText::FromString(FString::Printf(TEXT("%s :: %s is public. Check this to create a local copy."), *OuterName, *FunctionName)) : FText::FromString(FString::Printf(TEXT("%s :: %s is private. A local copy has to be created. To avoid this you can turn it public in the source rig vm."), *OuterName, *FunctionName))
```

<a id="sym-741413"></a>

## SRigVMGraphFunctionLocalizationTableRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 43 · function

```
void SRigVMGraphFunctionLocalizationTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,SRigVMGraphFunctionLocalizationWidget * InLocalizationWidget,TSharedRef<SRigVMGraphFunctionLocalizationItem> InFunctionItem)
```

AST · строки 43–83

```
45 Вызывает STableRow<TSharedPtr<SRigVMGraphFunctionLocalizationItem>>::Construct( STableRow<TSharedPtr<SRigVMGraphFunctionLocalizationItem>>::FArguments() .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.f, 0.f) [ SNew(STextBlock) .Text(InFunctionItem->DisplayText) .ToolTipText(InFunctionItem->ToolTipText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(InLocalizationWidget, &SRigVMGraphFunctionLocalizationWidget::IsFunctionEnabled, InFunctionItem->Function) .OnCheckStateChanged(InLocalizationWidget, &SRigVMGraphFunctionLocalizationWidget::SetFunctionEnabled, InFunctionItem->Function) .IsEnabled(InLocalizationWidget, &SRigVMGraphFunctionLocalizationWidget::IsFunctionPublic, InFunctionItem->Function) .ToolTipText(InFunctionItem->ToolTipText) ] ] ] , OwnerTable )
```

<a id="sym-741414"></a>

## SRigVMGraphFunctionLocalizationWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 89 · function

```
void SRigVMGraphFunctionLocalizationWidget::Construct(const FArguments & InArgs,const FRigVMGraphFunctionIdentifier & InFunctionToLocalize,IRigVMGraphFunctionHost * InTargetFunctionHost)
```

AST · строки 89–161

```
91 Вызывает FunctionsToLocalize.Add(InFunctionToLocalize)
92 Вызывает FunctionItems.Reset()
94 Объявляет — TArray<FRigVMGraphFunctionIdentifier> NodesToVisit;
95 Объявляет — TArray<FRigVMGraphFunctionData*> FunctionsForTable;
98 Объявляет — FRigVMGraphFunctionData* FunctionData = FRigVMGraphFunctionData::FindFunctionData(InFunctionToLocalize);
99 Вызывает FunctionsForTable.Add(FunctionData)
100 Вызывает NodesToVisit.Add(InFunctionToLocalize)
103 Цикл — for(int32 NodeToVisitIndex=0; NodeToVisitIndex<NodesToVisit.Num(); NodeToVisitIndex++)
105   Объявляет — const FRigVMGraphFunctionIdentifier NodeToVisit = NodesToVisit[NodeToVisitIndex];
107   Объявляет — bool bIsPublic;
108   Объявляет — FRigVMGraphFunctionData* FunctionData = FRigVMGraphFunctionData::FindFunctionData(NodeToVisit, &bIsPublic);
109   Если (!FunctionData)
111     Переходит к следующей итерации — continue;
114   Перебор — for (TPair<FRigVMGraphFunctionIdentifier, uint32>& Pair : FunctionData->Header.Dependencies)
116     Вызывает NodesToVisit.AddUnique(Pair.Key)
119   Если (NodeToVisit.HostObject != Cast<UObject>(InTargetFunctionHost))
121     Вызывает FunctionsForTable.AddUnique(FunctionData)
122     Если (bIsPublic)
124       Вызывает FunctionsToLocalize.AddUnique(NodeToVisit)
130 Вызывает Algo::Sort(FunctionsForTable, [](FRigVMGraphFunctionData* A, FRigVMGraphFunctionData* B) -> bool { check(A); check(B); return A->Header.Dependencies.Contains(B->Header.LibraryPointer); })
137 Перебор — for (FRigVMGraphFunctionData* FunctionForTable : FunctionsForTable)
139   Вызывает FunctionItems.Add(MakeShared<SRigVMGraphFunctionLocalizationItem>(FunctionForTable->Header.LibraryPointer))
142 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SListView<TSharedPtr<SRigVMGraphFunctionLocalizationItem>>) .ListItemsSource(&FunctionItems) .OnGenerateRow(this, &SRigVMGraphFunctionLocalizationWidget::GenerateFunctionListRow) .SelectionMode(ESelectionMode::None) ] ] ]
```

<a id="sym-741415"></a>

## SRigVMGraphFunctionLocalizationWidget::Construct::__anonbf66fa160102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 131 · function

```
bool SRigVMGraphFunctionLocalizationWidget::Construct::__anonbf66fa160102(FRigVMGraphFunctionData* A, FRigVMGraphFunctionData* B)
```

Лямбда AST · строки 131–135

```
130 Захват лямбды — []
132 Вызывает check(A)
133 Вызывает check(B)
134 Возвращает A->Header.Dependencies.Contains(B->Header.LibraryPointer)
```

<a id="sym-741416"></a>

## SRigVMGraphFunctionLocalizationWidget::GenerateFunctionListRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 163 · function

```
TSharedRef<ITableRow> SRigVMGraphFunctionLocalizationWidget::GenerateFunctionListRow(TSharedPtr<SRigVMGraphFunctionLocalizationItem> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 163–168

```
165 Объявляет — TSharedRef<SRigVMGraphFunctionLocalizationTableRow> TableRow = SNew(SRigVMGraphFunctionLocalizationTableRow, InOwningTable, this, InItem.ToSharedRef());
166 Вызывает TableRows.Add(InItem->Function, TableRow)
167 Возвращает TableRow
```

<a id="sym-741417"></a>

## SRigVMGraphFunctionLocalizationWidget::IsFunctionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 170 · function

```
ECheckBoxState SRigVMGraphFunctionLocalizationWidget::IsFunctionEnabled(const FRigVMGraphFunctionIdentifier InFunction) const
```

AST · строки 170–173

```
172 Возвращает FunctionsToLocalize.Contains(InFunction) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-741418"></a>

## SRigVMGraphFunctionLocalizationWidget::SetFunctionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 175 · function

```
void SRigVMGraphFunctionLocalizationWidget::SetFunctionEnabled(ECheckBoxState NewState,const FRigVMGraphFunctionIdentifier InFunction)
```

AST · строки 175–185

```
177 Если (NewState == ECheckBoxState::Checked)
179   Вызывает FunctionsToLocalize.AddUnique(InFunction)
181 Иначе
183   Вызывает FunctionsToLocalize.Remove(InFunction)
```

<a id="sym-741419"></a>

## SRigVMGraphFunctionLocalizationWidget::IsFunctionPublic

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 187 · function

```
bool SRigVMGraphFunctionLocalizationWidget::IsFunctionPublic(const FRigVMGraphFunctionIdentifier InFunction) const
```

AST · строки 187–200

```
189 Объявляет — IRigVMGraphFunctionHost* FunctionHost = nullptr;
190 Если (UObject* FunctionHostObj = InFunction.HostObject.TryLoad())
192   Записывает в FunctionHost значение Cast<IRigVMGraphFunctionHost>(FunctionHostObj)
194 Если (FunctionHost)
196   Возвращает FunctionHost->GetRigVMGraphFunctionStore()->IsFunctionPublic(InFunction)
199 Возвращает false
```

<a id="sym-741420"></a>

## SRigVMGraphFunctionLocalizationDialog::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 202 · function

```
void SRigVMGraphFunctionLocalizationDialog::Construct(const FArguments & InArgs)
```

AST · строки 202–279

```
204 Записывает в UserResponse значение EAppReturnType::Cancel
206 Объявляет — static const FString DialogText = TEXT( "This action requires a function to be localized.\n\n" "Check the functions you want to create copies of below.\n\n" "Note that private functions have to be copied,\n" "while public functions can be referenced.\n\n" "Checking all functions removes the dependencies completely." );
214 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SRigVMGraphFunctionLocalizationDialog_Title", "Select function(s) to localize")) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(8) [ SNew(STextBlock) .Text(FText::FromString(DialogText)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(2) [ SAssignNew(FunctionsWidget, SRigVMGraphFunctionLocalizationWidget, InArgs._Function, InArgs._GraphFunctionHost) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SRigVMGraphFunctionLocalizationDialog::OnButtonClick, EAppReturnType::Ok) .IsEnabled(this, &SRigVMGraphFunctionLocalizationDialog::IsOkButtonEnabled) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SRigVMGraphFunctionLocalizationDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ] ])
```

<a id="sym-741421"></a>

## SRigVMGraphFunctionLocalizationDialog::OnButtonClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 281 · function

```
FReply SRigVMGraphFunctionLocalizationDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 281–287

```
283 Записывает в UserResponse значение ButtonID
284 Вызывает RequestDestroyWindow()
286 Возвращает FReply::Handled()
```

<a id="sym-741422"></a>

## SRigVMGraphFunctionLocalizationDialog::IsOkButtonEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 289 · function

```
bool SRigVMGraphFunctionLocalizationDialog::IsOkButtonEnabled() const
```

AST · строки 289–292

```
291 Возвращает FunctionsWidget->FunctionsToLocalize.Num() > 0
```

<a id="sym-741423"></a>

## SRigVMGraphFunctionLocalizationDialog::ShowModal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 294 · function

```
EAppReturnType::Type SRigVMGraphFunctionLocalizationDialog::ShowModal()
```

AST · строки 294–298

```
296 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
297 Возвращает UserResponse
```

<a id="sym-741424"></a>

## SRigVMGraphFunctionLocalizationDialog::GetFunctionsToLocalize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphFunctionLocalizationWidget.cpp, строка 300 · function

```
TArray<FRigVMGraphFunctionIdentifier> & SRigVMGraphFunctionLocalizationDialog::GetFunctionsToLocalize()
```

Границы Ctags · строки 300–303

```
302 Возвращает FunctionsWidget->FunctionsToLocalize
```

<a id="sym-741425"></a>

## FRigVMGraphPinReorderDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 62 · prototype

```
FRigVMGraphPinReorderDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FRigVMGraphPinReorderDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-741426"></a>

## FRigVMGraphPinReorderDragDropOperation::GetDefaultDecorator

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 66 · function

```
TSharedPtr<SWidget> FRigVMGraphPinReorderDragDropOperation::GetDefaultDecorator() const
```

AST · строки 66–69

```
68 Возвращает SNullWidget::NullWidget
```

<a id="sym-741427"></a>

## SRigVMGraphPinReorderHandle::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 72 · function

```
void SRigVMGraphPinReorderHandle::Construct(const FArguments & InArgs)
```

AST · строки 72–96

```
74 Записывает в bIsInput значение InArgs._bIsInput
75 Записывает в Pin значение InArgs._Pin
76 Записывает в LineExtension значение InArgs._LineExtension
77 Записывает в CanReorderDelegate значение InArgs._CanReorder
78 Записывает в ReorderDelegate значение InArgs._OnReorder
79 Записывает в WeakClientHost значение InArgs._WeakClientHost
81 Вызывает SetCursor(EMouseCursor::GrabHand)
83 Операция — ChildSlot [ SNew(SBox) .Padding(0.0f) .HAlign(bIsInput ? HAlign_Left : HAlign_Right) .VAlign(VAlign_Center) .WidthOverride(InArgs._Width) .HeightOverride(InArgs._Height) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ]
```

<a id="sym-741428"></a>

## SRigVMGraphPinReorderHandle::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 98 · function

```
FReply SRigVMGraphPinReorderHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 98–101

```
100 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-741429"></a>

## SRigVMGraphPinReorderHandle::OnDragDetected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 103 · function

```
FReply SRigVMGraphPinReorderHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 103–121

```
105 Если (IsEnabled() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && Pin.IsValid())
107   Если (Pin->IsExecuteContext())
109     Возвращает FReply::Unhandled()
112   Объявляет — TSharedPtr<FRigVMGraphPinReorderDragDropOperation> DragDropOp = MakeShared<FRigVMGraphPinReorderDragDropOperation>();
113   Если (DragDropOp.IsValid())
115     Записывает в DragDropOp->Pin значение Pin
116     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
120 Возвращает FReply::Unhandled()
```

<a id="sym-741430"></a>

## SRigVMGraphPinReorderHandle::OnDragOver

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 123 · function

```
FReply SRigVMGraphPinReorderHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 123–159

```
125 Объявляет — UE::Slate::FDeprecateVector2DResult LocalPosition = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
126 Объявляет — const bool bIsAboveItem = LocalPosition.Y < MyGeometry.Size.Y * 0.5f;
127 Объявляет — const EItemDropZone DesiredDropZone = bIsAboveItem ? EItemDropZone::AboveItem : EItemDropZone::BelowItem;
129 Если (TSharedPtr<FRigVMGraphPinReorderDragDropOperation> ReorderDragDropOp = DragDropEvent.GetOperationAs<FRigVMGraphPinReorderDragDropOperation>())
132   Если (Pin.IsValid() && ReorderDragDropOp->Pin.IsValid() && Pin->GetNode() == ReorderDragDropOp->Pin->GetNode())
134     Записывает в DropZone значение DesiredDropZone
136     Если (CanReorderDelegate.IsBound())
138       Если (CanReorderDelegate.Execute(ReorderDragDropOp->Pin.Get(), Pin.Get(), DropZone.GetValue()) == INDEX_NONE)
140         Вызывает DropZone.Reset()
145     Если (DropZone.IsSet())
147       Возвращает FReply::Handled()
151 Иначе
151   Если (TSharedPtr<FGraphEditorDragDropAction> PinDragDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>())
153     Если (PinDragDropOp->IsOfTypeImpl(TEXT("FDragConnection")))
155       Записывает в DropZone значение DesiredDropZone
158 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-741431"></a>

## SRigVMGraphPinReorderHandle::OnDragLeave

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 161 · function

```
void SRigVMGraphPinReorderHandle::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 161–165

```
163 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
164 Вызывает DropZone.Reset()
```

<a id="sym-741432"></a>

## SRigVMGraphPinReorderHandle::OnDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 167 · function

```
FReply SRigVMGraphPinReorderHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 167–239

```
169 Если (DropZone.IsSet())
171   Если (TSharedPtr<FRigVMGraphPinReorderDragDropOperation> ReorderDragDropOp = DragDropEvent.GetOperationAs<FRigVMGraphPinReorderDragDropOperation>())
174     Если (Pin.IsValid() && ReorderDragDropOp->Pin.IsValid() && Pin->GetNode() == ReorderDragDropOp->Pin->GetNode())
176       Если (ReorderDelegate.IsBound())
178         Вызывает ReorderDelegate.Execute(ReorderDragDropOp->Pin.Get(), Pin.Get(), DropZone.GetValue())
182   Иначе
182     Если (TSharedPtr<FGraphEditorDragDropAction> PinDragDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>())
184       Если (PinDragDropOp->IsOfTypeImpl(TEXT("FDragConnection")) && Pin.IsValid() && WeakClientHost.IsValid())
186         Объявляет — int32 NewIndex = Pin->GetPinIndex();
187         Если (DropZone.GetValue() == EItemDropZone::BelowItem)
189           Операция — NewIndex++
192         Если (URigVMController* Controller = WeakClientHost.Get()->GetOrCreateController(Pin->GetGraph()))
194           Объявляет — FName ExposedPinName = NAME_None;
199           Объявляет — const FDelegateHandle Handle = Controller->OnModified().AddLambda( [Controller, &ExposedPinName](ERigVMGraphNotifType InNotification, URigVMGraph* InGraph, UObject* InSubject) { if (InGraph != Controller->GetGraph()) { return; } if (InNotification == ERigVMGraphNotifType::PinAdded) { if (const URigVMPin* Pin = Cast<URigVMPin>(InSubject)) { if (Pin->IsRootPin()) { ExposedPinName = Pin->GetFName(); } } } } );
220           Объявляет — FReply Reply = PinDragDropOp->DroppedOnNode(DragDropEvent.GetScreenSpacePosition(), FVector2f::ZeroVector);
223           Вызывает Controller->OnModified().Remove(Handle)
225           Если (Reply.IsEventHandled())
228             Вызывает Controller->SetExposedPinIndex(ExposedPinName, NewIndex)
229             Возвращает Reply
235   Вызывает DropZone.Reset()
236   Возвращает FReply::Handled()
238 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-741433"></a>

## SRigVMGraphPinReorderHandle::OnDrop::__anonefb40b690102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 201 · function

```
SRigVMGraphPinReorderHandle::OnDrop::__anonefb40b690102(ERigVMGraphNotifType InNotification, URigVMGraph* InGraph, UObject* InSubject)
```

Лямбда AST · строки 201–217

```
200 Захват лямбды — [Controller, &ExposedPinName]
202 Если (InGraph != Controller->GetGraph())
204   Завершает вызов без значения
207 Если (InNotification == ERigVMGraphNotifType::PinAdded)
209   Если (const URigVMPin* Pin = Cast<URigVMPin>(InSubject))
211     Если (Pin->IsRootPin())
213       Записывает в ExposedPinName значение Pin->GetFName()
```

<a id="sym-741434"></a>

## SRigVMGraphPinReorderHandle::OnPaint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 241 · function

```
int32 SRigVMGraphPinReorderHandle::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 241–285

```
244 Объявляет — int32 LastLayerId = LayerId;
246 Если (IsHovered())
248   Записывает в LastLayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
251 Если (DropZone.IsSet())
253   Объявляет — TArray<FVector2D> ClampLine;
254   Вызывает ClampLine.Emplace(0, DropZone.GetValue() == EItemDropZone::AboveItem ? 0 : AllottedGeometry.Size.Y - 1.f)
255   Вызывает ClampLine.Emplace(AllottedGeometry.Size.X, ClampLine.Last().Y)
257   Если (LineExtension.IsSet() || LineExtension.IsBound())
259     Объявляет — const float Extension = LineExtension.Get();
260     Если (bIsInput)
262       Обновляет ClampLine[0].X операцией -= с Extension
263       Обновляет ClampLine[1].X операцией -= с Extension
265     Иначе
267       Обновляет ClampLine[0].X операцией += с Extension
268       Обновляет ClampLine[1].X операцией += с Extension
272   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), ClampLine, ESlateDrawEffect::None, FSlateColor(EStyleColor::AccentBlue).GetSpecifiedColor(), false, 3 )
284 Возвращает LastLayerId
```

<a id="sym-741435"></a>

## SRigVMGraphNode::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 287 · function

```
void SRigVMGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 287–425

```
289 Если (CachedImg_CR_Pin_Connected == nullptr)
291   Объявляет — static const FLazyName NAME_CR_Pin_Connected("ControlRig.Bug.Solid");
292   Объявляет — static const FLazyName NAME_CR_Pin_Disconnected("ControlRig.Bug.Open");
293   Записывает в CachedImg_CR_Pin_Connected значение FSlateIcon(TEXT("ControlRigEditorStyle"), NAME_CR_Pin_Connected).GetIcon()
294   Записывает в CachedImg_CR_Pin_Disconnected значение FSlateIcon(TEXT("ControlRigEditorStyle"), NAME_CR_Pin_Disconnected).GetIcon()
297 Вызывает check(InArgs._GraphNodeObj)
298 Записывает в this->GraphNode значение InArgs._GraphNodeObj
299 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
301 Вызывает SetEnabled(InArgs._Enabled)
302 Записывает в PinDragDropEnabledAttribute значение InArgs._PinDragDropEnabled
304 Объявляет — URigVMEdGraphNode* EdGraphNode = InArgs._GraphNodeObj;
305 Записывает в ModelNode значение EdGraphNode->GetModelNode()
306 Если (!ModelNode.IsValid())
308   Завершает вызов без значения
310 Объявляет — URigVMController* Controller = EdGraphNode->GetController();
311 Если (!Controller)
313   Завершает вызов без значения
316 Записывает в Blueprint значение FRigVMBlueprintUtils::FindAssetForNode(this->GraphNode)
318 Записывает в NodeErrorType значение int32(EMessageSeverity::Info) + 1
319 Вызывает this->UpdateGraphNode()
321 Записывает в bPreviewHereIndicatorHovered значение false
323 Вызывает SetIsEditable(IsEnabled())
325 Вызывает Controller->OnModified().AddSP(this, &SRigVMGraphNode::HandleModifiedEvent)
327 Вызывает UpdatePinTreeView()
329 Объявляет — const FSlateBrush* ImageBrush = FSlateIcon(TEXT("RigVMEditorStyle"), TEXT("RigVM.Bug.Dot")).GetIcon();
331 Если (const URigVMEdGraphSchema* Schema = Cast<URigVMEdGraphSchema>(EdGraphNode->GetSchema()))
333   Если (Schema->SupportsPreviewFromHereOnNode(EdGraphNode))
335     Записывает в PreviewHereIndicatorWidget значение SNew(SButton) .Visibility(EVisibility::Visible) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("PreviewHereTooltip", "Run the graph up to this node [F9]")) .ContentPadding(0.0f) .OnHovered_Lambda([this] { bPreviewHereIndicatorHovered = true; }) .OnUnhovered_Lambda([this] { bPreviewHereIndicatorHovered = false; }) .OnClicked_Lambda([this, EdGraphNode]() -> FReply { if (ModelNode.IsValid() && Blueprint.IsValid()) { if (ModelNode->HasEarlyExitMarker()) { Blueprint->ResetEarlyExitInstruction(); } else { Blueprint->SetEarlyExitInstruction(ModelNode.Get()); } EdGraphNode->InvalidateNodeTitle(); return FReply::Handled(); } return FReply::Unhandled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Preview"))) .DesiredSizeOverride(FVector2D(10, 10)) .ColorAndOpacity(this, &SRigVMGraphNode::GetPreviewHereColor) .Visibility(EVisibility::Visible) ]
376 Записывает в VisualDebugIndicatorWidget значение SNew(SImage) .Image(ImageBrush) .Visibility(EVisibility::Visible)
381 Записывает в OverrideStatusWidget значение SNew(SOverrideStatusWidget) .Visibility(EVisibility::Visible) .MenuContent(this, &SRigVMGraphNode::OnOverrideWidgetMenu)
386 Объявляет — static const FSlateColorBrush WhiteBrush(FLinearColor::White);
388 Вызывает SAssignNew(InstructionCountTextBlockWidget, STextBlock) .Margin(FMargin(2.0f, 2.0f, 2.0f, 1.0f)) .Text(this, &SRigVMGraphNode::GetInstructionCountText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor(0.1f, 0.1f, 0.1f, 1.f)) .Visibility(EVisibility::Visible) .ToolTipText(LOCTEXT("NodeHitCountToolTip", "This number represents the number of instructions hit for a node.\nIf the node has auxiliary instructions (such as Copies) you'll first see the primary instructions followed by the overall instructions in braces.\nFor functions / collapse nodes it represents the sum of all hit instructions of contained nodes.\n\nYou can enable / disable the display of the number in the Class Settings\n(Rig Graph Display Settings -> Show Node Run Counts)"))
397 Вызывает SAssignNew(InstructionDurationTextBlockWidget, STextBlock) .Margin(FMargin(2.0f, 2.0f, 2.0f, 1.0f)) .Text(this, &SRigVMGraphNode::GetInstructionDurationText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor(0.1f, 0.1f, 0.1f, 1.f)) .Visibility(EVisibility::Visible) .ToolTipText(LOCTEXT("NodeDurationToolTip", "This number represents the duration in microseconds for a node.\nFor functions / collapse nodes it represents the accumulated time of contained nodes.\n\nIf you have more than one node selected you'll see also the overall summed up time of the selection.\n\nYou can enable / disable the display of the number in the Class Settings\n(VM Runtime Settings -> Enable Profiling)"))
406 Вызывает EdGraphNode->OnNodeTitleDirtied().AddSP(this, &SRigVMGraphNode::HandleNodeTitleDirtied)
407 Вызывает EdGraphNode->OnNodePinsChanged().AddSP(this, &SRigVMGraphNode::HandleNodePinsChanged)
408 Вызывает EdGraphNode->OnNodeBeginRemoval().AddSP(this, &SRigVMGraphNode::HandleNodeBeginRemoval)
410 Записывает в LastHighDetailSize значение FVector2D::ZeroVector
412 Вызывает EdGraphNode->RequestRenameDelegate.BindSP(this, &SRigVMGraphNode::RequestRename)
414 Если (EdGraphNode->bRenameIsPending)
416   Объявляет — TWeakObjectPtr<URigVMEdGraphNode> WeakNode = EdGraphNode;
417   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakNode]() { if(WeakNode.IsValid()) { (void)WeakNode->RequestRename(); } })
```

<a id="sym-741436"></a>

## SRigVMGraphNode::Construct::__anonefb40b690202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 342 · function

```
SRigVMGraphNode::Construct::__anonefb40b690202
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [this]
343 Записывает в bPreviewHereIndicatorHovered значение true
```

<a id="sym-741437"></a>

## SRigVMGraphNode::Construct::__anonefb40b690302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 346 · function

```
SRigVMGraphNode::Construct::__anonefb40b690302
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [this]
347 Записывает в bPreviewHereIndicatorHovered значение false
```

<a id="sym-741438"></a>

## SRigVMGraphNode::Construct::__anonefb40b690402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 350 · function

```
FReply SRigVMGraphNode::Construct::__anonefb40b690402()
```

Лямбда AST · строки 350–365

```
349 Захват лямбды — [this, EdGraphNode]
351 Если (ModelNode.IsValid() && Blueprint.IsValid())
353   Если (ModelNode->HasEarlyExitMarker())
355     Вызывает Blueprint->ResetEarlyExitInstruction()
357   Иначе
359     Вызывает Blueprint->SetEarlyExitInstruction(ModelNode.Get())
361   Вызывает EdGraphNode->InvalidateNodeTitle()
362   Возвращает FReply::Handled()
364 Возвращает FReply::Unhandled()
```

<a id="sym-741439"></a>

## SRigVMGraphNode::Construct::__anonefb40b690502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 418 · function

```
SRigVMGraphNode::Construct::__anonefb40b690502()
```

Лямбда AST · строки 418–423

```
417 Захват лямбды — [WeakNode]
419 Если (WeakNode.IsValid())
421   Операция — (void)WeakNode->RequestRename()
```

<a id="sym-741440"></a>

## SRigVMGraphNode::CreateNodeContentArea

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 427 · function

```
TSharedRef<SWidget> SRigVMGraphNode::CreateNodeContentArea()
```

AST · строки 427–440

```
429 Возвращает SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SRigVMGraphNode::UseLowDetailNodeContent) .LowDetail() [ SNew(SSpacer) .Size(this, &SRigVMGraphNode::GetLowDetailDesiredSize) ] .HighDetail() [ SAssignNew(LeftNodeBox, SVerticalBox) ]
```

<a id="sym-741441"></a>

## SRigVMGraphNode::UseLowDetailPinNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 442 · function

```
bool SRigVMGraphNode::UseLowDetailPinNames() const
```

AST · строки 442–449

```
444 Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
446   Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
448 Возвращает false
```

<a id="sym-741442"></a>

## SRigVMGraphNode::UpdateGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 451 · function

```
void SRigVMGraphNode::UpdateGraphNode()
```

AST · строки 451–462

```
453 Если (URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
455   Если (RigGraphNode->DrawAsCompactNode())
457     Вызывает UpdateCompactNode()
458     Завершает вызов без значения
461 Вызывает UpdateStandardNode()
```

<a id="sym-741443"></a>

## SRigVMGraphNode::UpdateStandardNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 464 · function

```
void SRigVMGraphNode::UpdateStandardNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 464–468

```
467 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-741444"></a>

## SRigVMGraphNode::UpdateCompactNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 470 · function

```
void SRigVMGraphNode::UpdateCompactNode()
```

AST · строки 470–552

```
472 Вызывает InputPins.Empty()
473 Вызывает OutputPins.Empty()
476 Вызывает RightNodeBox.Reset()
477 Вызывает LeftNodeBox.Reset()
479 Вызывает SetupErrorReporting()
481 Объявляет — TSharedRef<SOverlay> NodeOverlay = SNew(SOverlay);
484 Объявляет — TSharedPtr<SWidget> OverlayWidget = GraphNode->CreateNodeImage();
485 Если (OverlayWidget.IsValid())
487   Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( 70.f ) .HeightOverride( 70.f ) [ OverlayWidget.ToSharedRef() ] ]
500 Объявляет — TSharedRef<SVerticalBox> InnerVerticalBox = SNew(SVerticalBox) +SVerticalBox::Slot() [ // NODE CONTENT AREA SNew( SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Body") ) ] + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.VarNode.Gloss") ) ] +SOverlay::Slot() .Padding( FMargin(0,3) ) [ NodeOverlay ] ];
523 Операция — NodeOverlay->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(/* left */ 0.f, 0.f, 0.f, /* bottom */ 0.f) [ CreateNodeContentArea() ]
531 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding( FMargin(5.0f, 1.0f) ) [ ErrorReporting->AsWidget() ]
538 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ InnerVerticalBox ]
545 Если (!SWidget::GetToolTip().IsValid())
547   Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip( TAttribute< FText >( this, &SGraphNode::GetNodeTooltip ), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() );
548   Вызывает SetToolTip(DefaultToolTip)
551 Вызывает CreatePinWidgets()
```

<a id="sym-741445"></a>

## SRigVMGraphNode::GetPinTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 554 · function

```
TOptional<FSlateColor> SRigVMGraphNode::GetPinTextColor(const SGraphPin * InGraphPin) const
```

AST · строки 554–602

```
556 Объявляет — TOptional<FSlateColor> Result = SGraphNode::GetPinTextColor(InGraphPin);
558 Объявляет — const UEdGraphPin* PinObj = InGraphPin->GetPinObj();
559 Если (PinObj == nullptr)
561   Возвращает Result
564 Если (!ModelNode.IsValid())
566   Возвращает Result
569 Объявляет — const URigVMFunctionInterfaceNode* FunctionInterfaceNode = Cast<URigVMFunctionInterfaceNode>(ModelNode);
570 Объявляет — const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(ModelNode);
571 Если (!FunctionInterfaceNode && !FunctionReferenceNode)
573   Возвращает Result
576 Объявляет — FString NodeName, PinPath;
577 Если (!URigVMPin::SplitPinPathAtStart(PinObj->GetName(), NodeName, PinPath))
579   Возвращает Result
582 Если (const URigVMPin* ModelPin = ModelNode->FindPin(PinPath))
584   Если (FunctionInterfaceNode && !ModelPin->IsLinked() && !FunctionInterfaceNode->IsInterfacePinUsed(ModelPin->GetRootPin()->GetFName()))
589     Возвращает FSlateColor::UseSubduedForeground()
592   Если (FunctionReferenceNode && ModelPin->GetDirection() == ERigVMPinDirection::Input && ModelPin->IsDefinedAsInputVariable() && ModelPin->GetBoundVariableName().IsEmpty())
597     Возвращает FSlateColor(FLinearColor::Red)
601 Возвращает Result
```

<a id="sym-741446"></a>

## SRigVMGraphNode::OnPaint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 604 · function

```
int32 SRigVMGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 604–615

```
607 Объявляет — FWidgetStyle WidgetStyle = InWidgetStyle;
609 Если (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
611   Вызывает WidgetStyle.BlendOpacity(RigVMEdGraphNode->GetFadedOutState())
614 Возвращает SGraphNode::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, WidgetStyle, bParentEnabled)
```

<a id="sym-741447"></a>

## SRigVMGraphNode::CreateAddPinButton

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 617 · function

```
void SRigVMGraphNode::CreateAddPinButton()
```

AST · строки 617–673

```
619 Если (LeftNodeBox.IsValid() && ModelNode.IsValid())
621   Объявляет — TSharedPtr<SWidget> AddPinButton;
622   Объявляет — FMargin AddPinPadding = Settings->GetInputPinPadding();
623   Обновляет AddPinPadding.Top операцией += с 2.0f
624   Обновляет AddPinPadding.Left операцией -= с 2.0f
625   Объявляет — EHorizontalAlignment HorizontalAlignment = HAlign_Left;
627   Если (URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(ModelNode.Get()))
629     Если (DispatchNode->GetFactory()->GetScriptStruct() == FRigVMDispatch_SwitchEnum::StaticStruct())
631       Завершает вызов без значения
635   Если (ModelNode->IsAggregate() || ModelNode->IsA<URigVMAggregateNode>())
637     Объявляет — const bool bInputAggregate = ModelNode->IsInputAggregate();
638     Записывает в AddPinButton значение AddPinButtonContent( LOCTEXT("RigVMGraphNodeAggregateNodeAddPinButton", "Add pin"), bInputAggregate ? LOCTEXT("RigVMGraphNodeAggregateNodeAddInputPinButton_Tooltip", "Adds an input pin to the node") : LOCTEXT("RigVMGraphNodeAggregateNodeAddOutputPinButton_Tooltip", "Adds an output pin to the node"), !bInputAggregate)
645     Записывает в AddPinPadding значение bInputAggregate ? Settings->GetInputPinPadding() : Settings->GetOutputPinPadding()
646     Обновляет AddPinPadding.Top операцией += с 2.0f
647     Обновляет AddPinPadding.Left операцией -= с bInputAggregate ? 2.f : 0.f
648     Обновляет AddPinPadding.Right операцией -= с bInputAggregate ? 0.f : 2.f
650     Записывает в HorizontalAlignment значение bInputAggregate ? HAlign_Left : HAlign_Right
653   Иначе
653     Если (ModelNode->GetPins().ContainsByPredicate([](const URigVMPin* Pin) { return Pin->IsFixedSizeArray(); }))
655       Записывает в AddPinButton значение AddPinButtonContent( LOCTEXT("RigVMGraphNodeFixedArrayAddPinButton", "Add pin"), LOCTEXT("RigVMGraphNodeFixedArrayAddPinButton_Tooltip", "Adds an input pin to the node"), false)
661   Если (AddPinButton.IsValid())
663     Операция — LeftNodeBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HorizontalAlignment) .Padding(AddPinPadding) [ AddPinButton.ToSharedRef() ]
```

<a id="sym-741448"></a>

## SRigVMGraphNode::CreateAddPinButton::__anonefb40b690602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 653 · function

```
SRigVMGraphNode::CreateAddPinButton::__anonefb40b690602(const URigVMPin* Pin)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — []
653 Возвращает Pin->IsFixedSizeArray()
```

<a id="sym-741449"></a>

## SRigVMGraphNode::OnAddPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 675 · function

```
FReply SRigVMGraphNode::OnAddPin()
```

AST · строки 675–700

```
677 Если (ModelNode.IsValid())
679   Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
681     Если (ModelNode->IsA<URigVMAggregateNode>() || ModelNode->IsAggregate())
683       Вызывает RigVMEdGraphNode->HandleAddAggregateElement(ModelNode->GetNodePath())
685     Иначе
688       Перебор — for(URigVMPin* Pin : ModelNode->GetPins())
690         Если (Pin->IsFixedSizeArray())
692           Вызывает RigVMEdGraphNode->HandleAddArrayElement(Pin->GetPinPath())
693           Выходит из ближайшего цикла или switch — break;
699 Возвращает FReply::Handled()
```

<a id="sym-741450"></a>

## SRigVMGraphNode::CreateWorkflowWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 702 · function

```
void SRigVMGraphNode::CreateWorkflowWidgets()
```

AST · строки 702–756

```
704 Если (!LeftNodeBox.IsValid() || !ModelNode.IsValid())
706   Завершает вызов без значения
709 Объявляет — URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(ModelNode.Get());
710 Если (UnitNode == nullptr)
712   Завершает вызов без значения
715 Объявляет — URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode);
716 Если (EdGraphNode == nullptr)
718   Завершает вызов без значения
721 Объявляет — URigVMController* Controller = EdGraphNode->GetController();
722 Если (Controller == nullptr)
724   Завершает вызов без значения
727 Объявляет — TArray<FRigVMUserWorkflow> Workflows = UnitNode->GetSupportedWorkflows(ERigVMUserWorkflowType::NodeContextButton, UnitNode);
728 Перебор — for(const FRigVMUserWorkflow& Workflow : Workflows)
730   Объявляет — TSharedRef<SButton> WorkflowButton = StaticCastSharedRef<SButton>(AddPinButtonContent( FText::FromString(Workflow.GetTitle()), FText::FromString(Workflow.GetTooltip())));
734   Вызывает WorkflowButton->SetOnClicked(FOnClicked::CreateLambda([UnitNode, Controller, Workflow]() { URigVMUserWorkflowOptions* Options = Controller->MakeOptionsForWorkflow(UnitNode, Workflow); Workflow.Perform(Options, Controller); return FReply::Handled(); }))
741   Вызывает WorkflowButton->SetToolTipText(FText::FromString(Workflow.GetTooltip()))
743   Объявляет — FMargin Padding = Settings->GetInputPinPadding();
744   Обновляет Padding.Top операцией += с 2.0f
745   Обновляет Padding.Left операцией -= с 2.0f
747   Операция — LeftNodeBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(Padding) [ WorkflowButton ]
```

<a id="sym-741451"></a>

## SRigVMGraphNode::CreateWorkflowWidgets::__anonefb40b690702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 735 · function

```
SRigVMGraphNode::CreateWorkflowWidgets::__anonefb40b690702()
```

Лямбда AST · строки 735–739

```
734 Захват лямбды — [UnitNode, Controller, Workflow]
736 Объявляет — URigVMUserWorkflowOptions* Options = Controller->MakeOptionsForWorkflow(UnitNode, Workflow);
737 Вызывает Workflow.Perform(Options, Controller)
738 Возвращает FReply::Handled()
```

<a id="sym-741452"></a>

## SRigVMGraphNode::UseLowDetailNodeContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 758 · function

```
bool SRigVMGraphNode::UseLowDetailNodeContent() const
```

AST · строки 758–770

```
760 Если (LastHighDetailSize.IsNearlyZero())
762   Возвращает false
765 Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
767   Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowestDetail)
769 Возвращает false
```

<a id="sym-741453"></a>

## SRigVMGraphNode::GetLowDetailDesiredSize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 772 · function

```
FVector2D SRigVMGraphNode::GetLowDetailDesiredSize() const
```

AST · строки 772–775

```
774 Возвращает LastHighDetailSize
```

<a id="sym-741454"></a>

## SRigVMGraphNode::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 777 · function

```
void SRigVMGraphNode::EndUserInteraction() const
```

AST · строки 777–795

```
779 Ветка препроцессора — #if WITH_EDITOR
780   Если (GEditor)
782     Вызывает GEditor->CancelTransaction(0)
786 Если (GraphNode)
788   Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
790     Вызывает RigSchema->EndGraphNodeInteraction(GraphNode)
794 Вызывает SGraphNode::EndUserInteraction()
```

<a id="sym-741455"></a>

## SRigVMGraphNode::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 797 · function

```
void SRigVMGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 797–809

```
799 Если (!NodeFilter.Find(SharedThis(this)))
801   Если (GraphNode && !RequiresSecondPassLayout())
803     Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
805       Вызывает RigSchema->SetNodePosition(GraphNode, FVector2D(NewPosition), false)
```

<a id="sym-741456"></a>

## SRigVMGraphNode::AddPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 811 · function

```
void SRigVMGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 811–931

```
813 Если (ModelNode.IsValid())
815   Объявляет — const UEdGraphPin* EdPinObj = PinToAdd->GetPinObj();
818   Объявляет — FString NodeName, PinPath;
819   Если (URigVMPin::SplitPinPathAtStart(EdPinObj->GetName(), NodeName, PinPath))
821     Если (const URigVMPin* ModelPin = ModelNode->FindPin(PinPath))
823       Если (ModelPin->HasInjectedUnitNodes())
825         Вызывает PinToAdd->SetCustomPinIcon(CachedImg_CR_Pin_Connected, CachedImg_CR_Pin_Disconnected)
828       Объявляет — const FText ToolTipText = ModelPin->GetToolTipText();
829       Объявляет — TWeakObjectPtr<const URigVMPin> WeakPin = ModelPin;
830       Вызывает PinToAdd->SetToolTip( FSlateApplicationBase::Get().MakeToolTip( TAttribute<FText>::CreateLambda([ToolTipText, WeakPin]() -> FText { if(WeakPin.IsValid()) { return WeakPin->GetToolTipText(); } return ToolTipText; }) ) )
844       Если (!ModelPin->IsExecuteContext())
846         Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(ModelPin->GetNode()))
848           Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
850             Объявляет — const URigVMPin* RootPin = ModelPin->GetRootPin();
851             Объявляет — FLinearColor PinColorAndOpacity = PinToAdd->GetColorAndOpacity();
853             Объявляет — FRigVMDispatchContext DispatchContext;
854             Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(ModelNode))
856               Записывает в DispatchContext значение DispatchNode->GetDispatchContext()
859             Если (Template->FindArgument(RootPin->GetFName()) == nullptr && Template->FindExecuteArgument(RootPin->GetFName(), DispatchContext) == nullptr)
861               Записывает в PinColorAndOpacity.A значение 0.2f
863             Иначе
865               Записывает в PinColorAndOpacity.A значение 1.0f
867             Вызывает PinToAdd->SetColorAndOpacity(PinColorAndOpacity)
874   Если (!PinsToKeep.Contains(EdPinObj))
879     Объявляет — TSharedPtr<SHorizontalBox> FullPinHorizontalRowWidget = PinToAdd->GetFullPinHorizontalRowWidget().Pin();
880     Объявляет — TSharedPtr<SWrapBox> LabelAndValueWidget = PinToAdd->GetLabelAndValue();
881     Если (FullPinHorizontalRowWidget.IsValid() && LabelAndValueWidget.IsValid())
883       Объявляет — int32 LabelAndValueWidgetIndex = INDEX_NONE;
884       Цикл — for(int32 ChildIndex = 0; ChildIndex < FullPinHorizontalRowWidget->GetChildren()->Num(); ChildIndex++)
886         Объявляет — TSharedRef<SWidget> ChildWidget = FullPinHorizontalRowWidget->GetChildren()->GetChildAt(ChildIndex);
887         Если (ChildWidget == LabelAndValueWidget)
889           Записывает в LabelAndValueWidgetIndex значение ChildIndex
890           Выходит из ближайшего цикла или switch — break;
893       Вызывает check(LabelAndValueWidgetIndex != INDEX_NONE)
895       Вызывает FullPinHorizontalRowWidget->RemoveSlot(LabelAndValueWidget.ToSharedRef())
897       Цикл — for(int32 ChildIndex = 0; ChildIndex < LabelAndValueWidget->GetChildren()->Num(); ChildIndex++)
899         Объявляет — TSharedRef<SWidget> ChildWidget = LabelAndValueWidget->GetChildren()->GetChildAt(ChildIndex);
900         Если (ChildWidget != SNullWidget::NullWidget)
902           Вызывает ChildWidget->AssignParentWidget(FullPinHorizontalRowWidget.ToSharedRef())
904           Операция — FullPinHorizontalRowWidget->InsertSlot(LabelAndValueWidgetIndex + ChildIndex) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(EdPinObj->Direction == EGPD_Input ? 0.f : 2.f, 0.f, EdPinObj->Direction == EGPD_Input ? 2.f : 0.f, 0.f) .AutoWidth() [ ChildWidget ]
916     Вызывает PinToAdd->SetOwner(SharedThis(this))
919   Если (EdPinObj->Direction == EGPD_Input)
921     Вызывает InputPins.Add(PinToAdd)
923   Иначе
925     Вызывает OutputPins.Add(PinToAdd)
928   Объявляет — const bool bPinDragDropEnabled = PinDragDropEnabledAttribute.Get(true);
929   Вызывает PinToAdd->EnableDragAndDrop(bPinDragDropEnabled)
```

<a id="sym-741457"></a>

## SRigVMGraphNode::AddPin::__anonefb40b690802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 833 · function

```
FText SRigVMGraphNode::AddPin::__anonefb40b690802()
```

Лямбда AST · строки 833–839

```
832 Захват лямбды — [ToolTipText, WeakPin]
834 Если (WeakPin.IsValid())
836   Возвращает WeakPin->GetToolTipText()
838 Возвращает ToolTipText
```

<a id="sym-741458"></a>

## SRigVMGraphNode::CreateStandardPinWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 933 · function

```
void SRigVMGraphNode::CreateStandardPinWidget(UEdGraphPin * CurPin)
```

AST · строки 933–1007

```
935 Объявляет — bool bShowPin = true;
936 Объявляет — bool bIsFixedArray = false;
937 Объявляет — bool bIsInputVariable = false;
938 Объявляет — FString CPPType;
939 Объявляет — FString BoundVariableName;
940 Если (const URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
942   Если (const URigVMPin* ModelPin = RigGraphNode->FindModelPinFromGraphPin(CurPin))
944     Записывает в bShowPin значение ModelPin->GetDirection() == ERigVMPinDirection::Visible || ModelPin->GetDirection() == ERigVMPinDirection::Input || ModelPin->GetDirection() == ERigVMPinDirection::Output || ModelPin->GetDirection() == ERigVMPinDirection::IO
950     Записывает в CPPType значение ModelPin->GetCPPType()
951     Записывает в BoundVariableName значение ModelPin->GetBoundVariableName()
952     Записывает в bIsFixedArray значение ModelPin->IsFixedSizeArray()
953     Записывает в bIsInputVariable значение ModelPin->IsDefinedAsInputVariable()
957 Если (bShowPin)
960   Объявляет — TSharedPtr<SGraphPin> NewPin;
961   Объявляет — const TSharedRef<SGraphPin>* RecycledPinPtr = PinsToKeep.Find(CurPin);
962   Если (RecycledPinPtr)
964     Объявляет — const TSharedRef<SGraphPin>& RecycledPin = *RecycledPinPtr;
965     Объявляет — const TSharedPtr<FPinInfoMetaData> PinInfoMetaData = RecycledPin->GetMetaData<FPinInfoMetaData>();
966     Если (PinInfoMetaData.IsValid())
968       Если (PinInfoMetaData->CPPType == CPPType && PinInfoMetaData->BoundVariableName == BoundVariableName && PinInfoMetaData->bIsInputVariable == bIsInputVariable)
972         Записывает в NewPin значение RecycledPin
977   Если (!NewPin.IsValid())
979     Если (RecycledPinPtr)
981       Вызывает (*RecycledPinPtr)->InvalidateGraphData()
983     Записывает в NewPin значение CreatePinWidget(CurPin)
984     Вызывает NewPin->AddMetadata(MakeShared<FPinInfoMetaData>(CPPType, BoundVariableName, bIsInputVariable))
985     Вызывает check(NewPin.IsValid())
986     Вызывает PinsToKeep.Remove(CurPin)
988     Если (bIsFixedArray)
990       Если (TSharedPtr<SWidget> PinImage = NewPin->GetPinImageWidget())
992         Вызывает PinImage->SetVisibility(EVisibility::Collapsed)
997   Если (const URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
999     Если (RigGraphNode->DrawAsCompactNode())
1001       Вызывает NewPin->SetShowLabel(false)
1005   Вызывает AddPin(NewPin.ToSharedRef())
```

<a id="sym-741459"></a>

## SRigVMGraphNode::GetNodeBodyBrush

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1009 · function

```
const FSlateBrush * SRigVMGraphNode::GetNodeBodyBrush() const
```

AST · строки 1009–1023

```
1011 Объявляет — static const FSlateBrush* Brush = FAppStyle::GetBrush("Graph.Node.Body");
1012 Объявляет — static const FSlateBrush* TintedBrush = FAppStyle::GetBrush("Graph.Node.TintedBody");
1014 Если (const URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GetNodeObj()))
1016   Если (RigNode->ProfilingColor.IsSet() || RigNode->HighlightingColor.IsSet())
1019     Возвращает TintedBrush
1022 Возвращает Brush
```

<a id="sym-741460"></a>

## SRigVMGraphNode::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1025 · function

```
FReply SRigVMGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1025–1038

```
1027 Объявляет — FReply Reply = SGraphNode::OnMouseButtonDown(MyGeometry, MouseEvent);
1029 Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GraphNode))
1031   Если (URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(RigNode->GetGraph()))
1033     Вызывает RigGraph->OnGraphNodeClicked.Broadcast(RigNode, MyGeometry, MouseEvent)
1037 Возвращает Reply
```

<a id="sym-741461"></a>

## SRigVMGraphNode::OnMouseButtonDoubleClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1040 · function

```
FReply SRigVMGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1040–1054

```
1042 Если (!InMouseEvent.GetModifierKeys().AnyModifiersDown())
1044   Если (ModelNode.IsValid())
1046     Если (Blueprint.IsValid())
1048       Вызывает Blueprint->BroadcastNodeDoubleClicked(ModelNode.Get())
1049       Возвращает FReply::Handled()
1053 Возвращает SGraphNode::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-741462"></a>

## SRigVMGraphNode::GetTitleVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1056 · function

```
EVisibility SRigVMGraphNode::GetTitleVisibility() const
```

AST · строки 1056–1059

```
1058 Возвращает UseLowDetailNodeTitles() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-741463"></a>

## SRigVMGraphNode::GetArrayPlusButtonVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1061 · function

```
EVisibility SRigVMGraphNode::GetArrayPlusButtonVisibility(URigVMPin * InModelPin) const
```

AST · строки 1061–1080

```
1063 Если (InModelPin)
1065   Если (InModelPin->IsDefinedAsInputVariable())
1067     Возвращает EVisibility::Hidden
1069   Если (Cast<URigVMFunctionReturnNode>(InModelPin->GetNode()))
1071     Возвращает EVisibility::Hidden
1074   Если (InModelPin->GetSourceLinks().Num() == 0)
1076     Возвращает EVisibility::Visible
1079 Возвращает EVisibility::Hidden
```

<a id="sym-741464"></a>

## SRigVMGraphNode::CreateTitleWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1082 · function

```
TSharedRef<SWidget> SRigVMGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

AST · строки 1082–1099

```
1084 Записывает в NodeTitle значение InNodeTitle
1086 Объявляет — TSharedRef<SWidget> WidgetRef = SGraphNode::CreateTitleWidget(NodeTitle);
1087 Вызывает WidgetRef->SetVisibility(MakeAttributeSP(this, &SRigVMGraphNode::GetTitleVisibility))
1088 Если (NodeTitle.IsValid())
1090   Вызывает NodeTitle->SetVisibility(MakeAttributeSP(this, &SRigVMGraphNode::GetTitleVisibility))
1093 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f) [ WidgetRef ]
```

<a id="sym-741465"></a>

## SRigVMGraphNode::GetPinLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1101 · function

```
FText SRigVMGraphNode::GetPinLabel(TWeakPtr<SGraphPin> GraphPin) const
```

AST · строки 1101–1112

```
1103 Если (GraphPin.IsValid())
1105   Если (GraphNode)
1107     Возвращает GraphNode->GetPinDisplayName(GraphPin.Pin()->GetPinObj())
1111 Возвращает FText()
```

<a id="sym-741466"></a>

## SRigVMGraphNode::GetHighlightColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1114 · function

```
TOptional<FSlateColor> SRigVMGraphNode::GetHighlightColor(const SGraphPin * InGraphPin) const
```

AST · строки 1114–1121

```
1116 Если (IsCategoryPin(InGraphPin))
1118   Возвращает FSlateColor(EStyleColor::Hover)
1120 Возвращает SGraphNode::GetHighlightColor(InGraphPin)
```

<a id="sym-741467"></a>

## SRigVMGraphNode::GetVariableLabelTextColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1123 · function

```
FSlateColor SRigVMGraphNode::GetVariableLabelTextColor(TWeakObjectPtr<URigVMFunctionReferenceNode> FunctionReferenceNode,FName InVariableName) const
```

AST · строки 1123–1134

```
1126 Если (FunctionReferenceNode.IsValid())
1128   Если (FunctionReferenceNode->GetOuterVariableName(InVariableName).IsNone())
1130     Возвращает FLinearColor::Red
1133 Возвращает FLinearColor::White
```

<a id="sym-741468"></a>

## SRigVMGraphNode::GetVariableLabelTooltipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1136 · function

```
FText SRigVMGraphNode::GetVariableLabelTooltipText(TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint,FName InVariableName) const
```

AST · строки 1136–1156

```
1139 Если (InBlueprint.IsValid())
1141   Перебор — for(const FRigVMGraphVariableDescription& Variable : InBlueprint->GetAssetVariables())
1143     Если (Variable.Name == InVariableName)
1145       Объявляет — FString Message = FString::Printf(TEXT("Variable from %s"), *InBlueprint->GetObject()->GetPathName());
1146       Если (Variable.Tooltip.IsEmpty())
1148         Объявляет — const FString Tooltip = Variable.Tooltip.ToString();
1149         Записывает в Message значение FString::Printf(TEXT("%s\n%s"), *Message, *Tooltip)
1151       Возвращает FText::FromString(Message)
1155 Возвращает FText()
```

<a id="sym-741469"></a>

## SRigVMGraphNode::HandleAddArrayElement

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1158 · function

```
FReply SRigVMGraphNode::HandleAddArrayElement(FString InModelPinPath)
```

AST · строки 1158–1168

```
1160 Если (!InModelPinPath.IsEmpty())
1162   Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1164     Вызывает RigVMEdGraphNode->HandleAddArrayElement(InModelPinPath)
1167 Возвращает FReply::Handled()
```

<a id="sym-741470"></a>

## SRigVMGraphNode::GetNodeInfoPopups

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1170 · function

```
void SRigVMGraphNode::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 1170–1323

```
1172 Объявляет — FKismetNodeInfoContext* K2Context = (FKismetNodeInfoContext*)Context;
1174 Объявляет — const FLinearColor LatentBubbleColor(1.f, 0.5f, 0.25f);
1175 Объявляет — const FLinearColor PinnedWatchColor(0.35f, 0.25f, 0.25f);
1177 Объявляет — URigVMHost* ActiveObject = Cast<URigVMHost>(K2Context->ActiveObjectBeingDebugged);
1178 Объявляет — URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode);
1179 Объявляет — FRigVMEditorAssetInterfacePtr RigAsset = K2Context->SourceBlueprint;
1181 Если (!RigAsset && RigGraphNode)
1183   Записывает в RigAsset значение RigGraphNode->GetAsset()
1186 Если (!ActiveObject && RigAsset)
1188   Записывает в ActiveObject значение RigAsset->GetDebuggedRigVMHost()
1192 Если (ActiveObject && RigAsset && RigGraphNode)
1195   Если (RigAsset->NodeContainsWatchedPins(GraphNode))
1197     Объявляет — const UEdGraphSchema* Schema = GraphNode->GetSchema();
1199     Объявляет — FString PinnedWatchText;
1200     Объявляет — int32 ValidWatchCount = 0;
1201     Объявляет — int32 InvalidWatchCount = 0;
1202     Цикл — for (int32 PinIndex = 0; PinIndex < GraphNode->Pins.Num(); ++PinIndex)
1204       Объявляет — UEdGraphPin* WatchPin = GraphNode->Pins[PinIndex];
1205       Если (RigAsset->IsPinBeingWatched(WatchPin))
1207         Если (URigVMPin* ModelPin = RigGraphNode->GetModel()->FindPin(WatchPin->GetName()))
1209           Если (ValidWatchCount > 0)
1211             Обновляет PinnedWatchText операцией += с TEXT("\n")
1214           Объявляет — FString PinName = Schema->GetPinDisplayName(WatchPin).ToString();
1215           Обновляет PinName операцией += с TEXT(" (")
1216           Обновляет PinName операцией += с UEdGraphSchema_K2::TypeToText(WatchPin->PinType).ToString()
1217           Обновляет PinName операцией += с TEXT(")")
1219           Объявляет — TArray<FString> DefaultValues;
1221           Если (ModelPin->GetDirection() == ERigVMPinDirection::Input || ModelPin->GetDirection() == ERigVMPinDirection::Visible)
1224             Если (ModelPin->GetSourceLinks(true).Num() == 0)
1226               Объявляет — const FString DefaultValue = ModelPin->GetDefaultValue();
1227               Если (ModelPin->IsArray())
1229                 Записывает в DefaultValues значение URigVMPin::SplitDefaultValue(DefaultValue)
1231               Иначе
1233                 Вызывает DefaultValues.Add(DefaultValue)
1238           Если (DefaultValues.IsEmpty() && ModelNode.IsValid())
1241             Объявляет — const FString PinHash = URigVMCompiler::GetPinHashImpl(ModelPin, nullptr);
1243             Если (const FRigVMOperand* PinOperand = RigAsset->PinToOperandMap.Find(PinHash))
1245               Если (const FRigVMOperand* DebugOperand = ActiveObject->GetDebugOperandForOperand(*PinOperand))
1247                 Объявляет — FRigVMMemoryStorageStruct* Memory = ActiveObject->GetDebugMemory();
1249                 Объявляет — const FString DebugValue = Memory->GetDataAsStringSafe(DebugOperand->GetRegisterIndex(), PPF_ExternalEditor | STRUCT_ExportTextItemNative);
1250                 Если (!DebugValue.IsEmpty())
1252                   Записывает в DefaultValues значение URigVMPin::SplitDefaultValue(DebugValue)
1258           Объявляет — FString WatchText;
1259           Если (DefaultValues.Num() == 1)
1262             Если (ModelPin->GetCPPType() == TEXT("FRotator"))
1264               Объявляет — TArray<FString> Values;
1265               Объявляет — FString TrimmedText = DefaultValues[0].LeftChop(1).RightChop(1);
1266               Вызывает TrimmedText.ParseIntoArray(Values, TEXT(","))
1267               Если (Values.Num() == 3)
1269                 Вызывает Values.Swap(0, 1)
1270                 Вызывает Values.Swap(0, 2)
1272               Записывает в WatchText значение FString(TEXT("(")) + FString::Join(Values, TEXT(",")) + FString(TEXT(")"))
1273               Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
1274               Цикл — for (TFieldIterator<FProperty> It(RotatorStruct); It; ++It)
1276                 Объявляет — FName PropertyName = It->GetFName();
1277                 Вызывает WatchText.ReplaceInline(*PropertyName.ToString(), *It->GetDisplayNameText().ToString())
1280             Иначе
1282               Записывает в WatchText значение DefaultValues[0]
1285           Иначе
1285             Если (DefaultValues.Num() > 1)
1288               Записывает в WatchText значение FString::Printf(TEXT("%s"), *FString::Join(DefaultValues, TEXT("\n")))
1291           Если (!WatchText.IsEmpty())
1293             Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("WatchingAndValidFmt", "{0}\n\t{1}"), FText::FromString(PinName), FText::FromString(WatchText)).ToString()
1295           Иначе
1297             Обновляет PinnedWatchText операцией += с FText::Format(LOCTEXT("InvalidPropertyFmt", "No watch found for {0}"), Schema->GetPinDisplayName(WatchPin)).ToString()
1298             Операция — InvalidWatchCount++
1300           Операция — ValidWatchCount++
1305     Если (ValidWatchCount)
1307       Если (InvalidWatchCount && ModelNode.IsValid())
1309         Если (URigVMHost* DebuggedHost = Cast<URigVMHost>(Blueprint->GetObjectBeingDebugged()))
1311           Объявляет — const int32 Count = ModelNode->GetInstructionVisitedCount(DebuggedHost->GetRigVMExtendedExecuteContext(), DebuggedHost->GetVM(), FRigVMASTProxy());
1312           Если (Count == 0)
1314             Записывает в PinnedWatchText значение FString::Printf(TEXT("Node is not running - wrong event?\n%s"), *PinnedWatchText)
1319       Операция — new (Popups) FGraphInformationPopupInfo(NULL, PinnedWatchColor, PinnedWatchText)
```

<a id="sym-741471"></a>

## SRigVMGraphNode::GetOverlayWidgets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1325 · function

```
TArray<FOverlayWidgetInfo> SRigVMGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 1325–1458

```
1327 Объявляет — TArray<FOverlayWidgetInfo> Widgets = SGraphNode::GetOverlayWidgets(bSelected, WidgetSize);
1329 Если (ModelNode.IsValid())
1331   Объявляет — float HorizontalOffset = 0;
1333   Если (ModelNode->IsMutable() && PreviewHereIndicatorWidget.IsValid())
1335     Объявляет — const FVector2f ImageSize = PreviewHereIndicatorWidget->GetDesiredSize();
1337     Объявляет — FOverlayWidgetInfo Info;
1338     Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - ImageSize.X - 6.f - HorizontalOffset, 8.f)
1339     Обновляет HorizontalOffset операцией += с ImageSize.X + 6.f
1340     Записывает в Info.Widget значение PreviewHereIndicatorWidget
1342     Вызывает Widgets.Add(Info)
1345   Если (CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
1347     Объявляет — EOverrideWidgetStatus::Type Status = GetOverrideStatus();
1348     Вызывает OverrideStatusWidget->SetStatus(Status)
1350     Объявляет — const FVector2f ImageSize = OverrideStatusWidget->GetDesiredSize();
1352     Объявляет — FOverlayWidgetInfo Info;
1353     Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - ImageSize.X - 6.f - HorizontalOffset, 6.f)
1354     Обновляет HorizontalOffset операцией += с ImageSize.X + 6.f
1355     Записывает в Info.Widget значение OverrideStatusWidget
1357     Вызывает Widgets.Add(Info)
1360   Объявляет — bool bSetColor = false;
1361   Объявляет — FLinearColor Color = FLinearColor::Black;
1362   Объявляет — int32 PreviousNumWidgets = Widgets.Num();
1363   Вызывает VisualDebugIndicatorWidget->SetColorAndOpacity(Color)
1365   Перебор — for (URigVMPin* ModelPin : ModelNode->GetPins())
1367     Если (ModelPin->HasInjectedUnitNodes())
1369       Перебор — for (URigVMInjectionInfo* Injection : ModelPin->GetInjectedNodes())
1371         Если (URigVMUnitNode* VisualDebugNode = Cast<URigVMUnitNode>(Injection->Node))
1373           Объявляет — FString TemplateName;
1374           Если (VisualDebugNode->GetScriptStruct()->GetStringMetaDataHierarchical(FRigVMRegistry::TemplateNameMetaName, &TemplateName))
1376             Если (TemplateName == TEXT("VisualDebug"))
1378               Если (!bSetColor)
1380                 Если (VisualDebugNode->FindPin(TEXT("bEnabled"))->GetDefaultValue() == TEXT("True"))
1382                   Если (URigVMPin* ColorPin = VisualDebugNode->FindPin(TEXT("Color")))
1384                     Вызывает TBaseStructure<FLinearColor>::Get()->ImportText(*ColorPin->GetDefaultValue(), &Color, nullptr, PPF_None, nullptr, TBaseStructure<FLinearColor>::Get()->GetName())
1386                   Иначе
1388                     Записывает в Color значение FLinearColor::White
1391                   Вызывает VisualDebugIndicatorWidget->SetColorAndOpacity(Color)
1392                   Записывает в bSetColor значение true
1396               Если (Widgets.Num() == PreviousNumWidgets)
1398                 Объявляет — const FVector2f ImageSize = VisualDebugIndicatorWidget->GetDesiredSize();
1400                 Объявляет — FOverlayWidgetInfo Info;
1401                 Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - ImageSize.X - 6.f - HorizontalOffset, 6.f)
1402                 Обновляет HorizontalOffset операцией += с ImageSize.X + 6.f
1403                 Записывает в Info.Widget значение VisualDebugIndicatorWidget
1405                 Вызывает Widgets.Add(Info)
1414   Если (Blueprint.IsValid())
1416     Объявляет — const bool bShowInstructionIndex = Blueprint->GetRigGraphDisplaySettings().bShowNodeInstructionIndex;
1417     Объявляет — const bool bShowNodeCounts = Blueprint->GetRigGraphDisplaySettings().bShowNodeRunCounts;
1418     Объявляет — const bool bEnableProfiling = Blueprint->GetVMRuntimeSettings().bEnableProfiling;
1420     Если (bShowNodeCounts || bShowInstructionIndex || bEnableProfiling)
1422       Если (URigVMHost* DebuggedHost = Cast<URigVMHost>(Blueprint->GetObjectBeingDebugged()))
1424         Если (bShowNodeCounts || bShowInstructionIndex)
1426           Объявляет — const int32 Count = ModelNode->GetInstructionVisitedCount(DebuggedHost->GetRigVMExtendedExecuteContext(), DebuggedHost->GetVM(), FRigVMASTProxy());
1427           Если ((Count > Blueprint->GetRigGraphDisplaySettings().NodeRunLowerBound) || bShowInstructionIndex)
1429             Объявляет — const float VOffset = bSelected ? -2.f : 2.f;
1430             Объявляет — const FVector2f TextSize = InstructionCountTextBlockWidget->GetDesiredSize();
1431             Объявляет — FOverlayWidgetInfo Info;
1432             Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - TextSize.X - 8.0f, VOffset - TextSize.Y)
1433             Записывает в Info.Widget значение InstructionCountTextBlockWidget
1434             Вызывает Widgets.Add(Info)
1438         Если (bEnableProfiling)
1440           Объявляет — const double MicroSeconds = ModelNode->GetInstructionMicroSeconds(DebuggedHost->GetRigVMExtendedExecuteContext(), DebuggedHost->GetVM(), FRigVMASTProxy());
1441           Если (MicroSeconds >= 0.0)
1443             Объявляет — const float VOffset = bSelected ? -2.f : 2.f;
1444             Объявляет — const FVector2f TextSize = InstructionDurationTextBlockWidget->GetDesiredSize();
1445             Объявляет — FOverlayWidgetInfo Info;
1446             Записывает в Info.OverlayOffset значение FVector2f(8.f, VOffset - TextSize.Y)
1447             Записывает в Info.Widget значение InstructionDurationTextBlockWidget
1448             Вызывает Widgets.Add(Info)
1457 Возвращает Widgets
```

<a id="sym-741472"></a>

## SRigVMGraphNode::OnFocusLost

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1460 · function

```
void SRigVMGraphNode::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 1460–1464

```
1462 Вызывает SGraphNode::OnFocusLost(InFocusEvent)
1463 Вызывает CancelRename()
```

<a id="sym-741473"></a>

## SRigVMGraphNode::RefreshErrorInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1466 · function

```
void SRigVMGraphNode::RefreshErrorInfo()
```

AST · строки 1466–1520

```
1468 Если (GraphNode)
1471   Если (const URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1473     Если (!GraphNode->bHasCompilerMessage && (GraphNode->ErrorType == int32(EMessageSeverity::Info) + 1))
1476       Если (const URigVMNode* RigModelNode = RigGraphNode->GetModelNode())
1478         Объявляет — bool bShowCopyWarning = RigModelNode->IsA<UDEPRECATED_RigVMIfNode>() || RigModelNode->IsA<UDEPRECATED_RigVMSelectNode>();
1479         Если (!bShowCopyWarning)
1481           Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(RigModelNode))
1483             Если (const UScriptStruct* FactoryStruct = DispatchNode->GetScriptStruct())
1485               Если (FactoryStruct == FRigVMDispatch_If::StaticStruct() || FactoryStruct == FRigVMDispatch_SelectInt32::StaticStruct())
1488                 Записывает в bShowCopyWarning значение true
1493         Если (bShowCopyWarning)
1495           Перебор — for(const URigVMPin* Pin : RigModelNode->GetPins())
1497             Если (Pin->IsArray() && !Pin->IsFixedSizeArray())
1499               Записывает в GraphNode->bHasCompilerMessage значение true
1500               Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1502                 Объявляет — static const FString ArrayWarning = TEXT("This node creates a copy of the array.\nThis may cause side effects.");
1503                 Вызывает RigVMEdGraphNode->SetErrorInfo(EMessageSeverity::Info, ArrayWarning)
1506               Выходит из ближайшего цикла или switch — break;
1514   Если (NodeErrorType != GraphNode->ErrorType)
1516     Вызывает SGraphNode::RefreshErrorInfo()
1517     Записывает в NodeErrorType значение GraphNode->ErrorType
```

<a id="sym-741474"></a>

## SRigVMGraphNode::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1522 · function

```
void SRigVMGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1522–1554

```
1524 Если (!ModelNode.IsValid())
1526   Завершает вызов без значения
1529 Вызывает SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1531 Если (GraphNode)
1533   Записывает в GraphNode->NodeWidth значение (int32)AllottedGeometry.Size.X
1534   Записывает в GraphNode->NodeHeight значение (int32)AllottedGeometry.Size.Y
1535   Вызывает RefreshErrorInfo()
1538   Перебор — for (UEdGraphPin *PinToDelete: PinsToDelete)
1540     Вызывает PinToDelete->MarkAsGarbage()
1542   Вызывает PinsToDelete.Reset()
1544   Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1546     Вызывает RigVMEdGraphNode->UpdateVisualSettings()
1550 Если ((!UseLowDetailNodeContent()) && (LeftNodeBox != nullptr))
1552   Записывает в LastHighDetailSize значение LeftNodeBox->GetTickSpaceGeometry().Size
```

<a id="sym-741475"></a>

## SRigVMGraphNode::HandleNodeTitleDirtied

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1556 · function

```
void SRigVMGraphNode::HandleNodeTitleDirtied()
```

AST · строки 1556–1562

```
1558 Если (NodeTitle.IsValid())
1560   Вызывает NodeTitle->MarkDirty()
```

<a id="sym-741476"></a>

## SRigVMGraphNode::HandleNodePinsChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1564 · function

```
void SRigVMGraphNode::HandleNodePinsChanged()
```

AST · строки 1564–1664

```
1566 Объявляет — URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode);
1567 Если (RigVMEdGraphNode == nullptr)
1569   Завершает вызов без значения
1575 Объявляет — TSet<UEdGraphPin *> LocalPinsToDelete;
1576 Вызывает LocalPinsToDelete.Reserve(InputPins.Num() + OutputPins.Num())
1578 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: InputPins)
1580   Если (UEdGraphPin* PinObj = GraphPin->GetPinObj())
1582     Вызывает LocalPinsToDelete.Add(PinObj)
1585 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: OutputPins)
1587   Если (UEdGraphPin* PinObj = GraphPin->GetPinObj())
1589     Вызывает LocalPinsToDelete.Add(PinObj)
1593 Вызывает check(PinsToKeep.IsEmpty())
1595 Перебор — for (const UEdGraphPin* LivePin: RigVMEdGraphNode->Pins)
1597   Объявляет — const FString PinPath = LivePin->GetName();
1599   Объявляет — const FPinInfo* PinInfoPtr = PinInfos.FindByPredicate([PinPath](const FPinInfo& PinInfo) -> bool { return PinInfo.Identifier == PinPath; });
1604   Если (PinInfoPtr)
1606     Если (LivePin->Direction == EGPD_Input && PinInfoPtr->InputPinWidget.IsValid())
1608       Вызывает PinsToKeep.Add(LivePin, PinInfoPtr->InputPinWidget.ToSharedRef())
1609       Вызывает LocalPinsToDelete.Remove(PinInfoPtr->InputPinWidget->GetPinObj())
1611     Если (LivePin->Direction == EGPD_Output && PinInfoPtr->OutputPinWidget.IsValid())
1613       Вызывает PinsToKeep.Add(LivePin, PinInfoPtr->OutputPinWidget.ToSharedRef())
1614       Вызывает LocalPinsToDelete.Remove(PinInfoPtr->OutputPinWidget->GetPinObj())
1617   Вызывает LocalPinsToDelete.Remove(LivePin)
1620 Перебор — for (const UEdGraphPin* DeletingPin: LocalPinsToDelete)
1622   Объявляет — const FString PinPath = DeletingPin->GetName();
1624   Объявляет — const FPinInfo* PinInfoPtr = PinInfos.FindByPredicate([PinPath](const FPinInfo& PinInfo) -> bool { return PinInfo.Identifier == PinPath; });
1629   Если (PinInfoPtr)
1631     Если (DeletingPin->Direction == EGPD_Input && PinInfoPtr->InputPinWidget.IsValid())
1635       Вызывает PinInfoPtr->InputPinWidget->InvalidateGraphData()
1638     Если (DeletingPin->Direction == EGPD_Output && PinInfoPtr->OutputPinWidget.IsValid())
1642       Вызывает PinInfoPtr->OutputPinWidget->InvalidateGraphData()
1648 Вызывает Algo::CopyIf(LocalPinsToDelete, PinsToDelete, [](const UEdGraphPin* PinToDelete) { return !PinToDelete->IsPendingKill(); })
1654 Вызывает InputPins.Reset()
1655 Вызывает OutputPins.Reset()
1656 Вызывает PinInfos.Reset()
1658 Вызывает CreatePinWidgets()
1661 Вызывает PinsToKeep.Reset()
1663 Вызывает UpdatePinTreeView()
```

<a id="sym-741477"></a>

## SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1600 · function

```
bool SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690902(const FPinInfo& PinInfo)
```

Лямбда AST · строки 1600–1602

```
1599 Захват лямбды — [PinPath]
1601 Возвращает PinInfo.Identifier == PinPath
```

<a id="sym-741478"></a>

## SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1625 · function

```
bool SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690a02(const FPinInfo& PinInfo)
```

Лямбда AST · строки 1625–1627

```
1624 Захват лямбды — [PinPath]
1626 Возвращает PinInfo.Identifier == PinPath
```

<a id="sym-741479"></a>

## SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1649 · function

```
SRigVMGraphNode::HandleNodePinsChanged::__anonefb40b690b02(const UEdGraphPin* PinToDelete)
```

Лямбда AST · строки 1649–1651

```
1648 Захват лямбды — []
1650 Возвращает !PinToDelete->IsPendingKill()
```

<a id="sym-741480"></a>

## SRigVMGraphNode::HandleNodeBeginRemoval

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1666 · function

```
void SRigVMGraphNode::HandleNodeBeginRemoval()
```

AST · строки 1666–1695

```
1668 Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GraphNode))
1670   Вызывает RigNode->OnNodeTitleDirtied().RemoveAll(this)
1671   Вызывает RigNode->OnNodePinsChanged().RemoveAll(this)
1672   Вызывает RigNode->OnNodeBeginRemoval().RemoveAll(this)
1674   Если (URigVMController* Controller = RigNode->GetController())
1676     Вызывает Controller->OnModified().RemoveAll(this)
1680 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: InputPins)
1682   Вызывает GraphPin->SetPinObj(nullptr)
1684 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: OutputPins)
1686   Вызывает GraphPin->SetPinObj(nullptr)
1689 Вызывает InputPins.Reset()
1690 Вызывает OutputPins.Reset()
1691 Вызывает PinInfos.Reset()
1692 Вызывает PinsToKeep.Reset()
1694 Вызывает InvalidateGraphData()
```

<a id="sym-741481"></a>

## SRigVMGraphNode::GetInstructionCountText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1697 · function

```
FText SRigVMGraphNode::GetInstructionCountText() const
```

AST · строки 1697–1759

```
1699 Если (Blueprint.IsValid())
1701   Объявляет — bool bShowInstructionIndex = Blueprint->GetRigGraphDisplaySettings().bShowNodeInstructionIndex;
1702   Объявляет — bool bShowNodeRunCount = Blueprint->GetRigGraphDisplaySettings().bShowNodeRunCounts;
1703   Если (bShowInstructionIndex || bShowNodeRunCount)
1705     Если (ModelNode.IsValid())
1707       Если (URigVMHost* DebuggedHost = Cast<URigVMHost>(Blueprint->GetObjectBeingDebugged()))
1709         Объявляет — int32 RunCount = 0;
1710         Объявляет — int32 FirstInstructionIndex = INDEX_NONE;
1711         Если (bShowNodeRunCount)
1713           Записывает в RunCount значение ModelNode->GetInstructionVisitedCount(DebuggedHost->GetRigVMExtendedExecuteContext(), DebuggedHost->GetVM(), FRigVMASTProxy())
1714           Записывает в bShowNodeRunCount значение RunCount > Blueprint->GetRigGraphDisplaySettings().NodeRunLowerBound
1720         Если (bShowInstructionIndex)
1722           Объявляет — const TArray<int32>& Instructions = ModelNode->GetInstructionsForVM(DebuggedHost->GetRigVMExtendedExecuteContext(), DebuggedHost->GetVM());
1723           Записывает в bShowInstructionIndex значение Instructions.Num() > 0
1724           Если (bShowInstructionIndex)
1726             Записывает в FirstInstructionIndex значение Instructions[0]
1730         Если (bShowInstructionIndex || bShowNodeRunCount)
1732           Объявляет — FText NodeRunCountText, NodeInstructionIndexText;
1733           Если (bShowNodeRunCount)
1735             Записывает в NodeRunCountText значение FText::FromString(FString::FromInt(RunCount))
1736             Если (!bShowInstructionIndex)
1738               Возвращает NodeRunCountText
1742           Если (bShowInstructionIndex)
1744             Записывает в NodeInstructionIndexText значение FText::FromString(FString::FromInt(FirstInstructionIndex))
1745             Если (!bShowNodeRunCount)
1747               Возвращает NodeInstructionIndexText
1751           Возвращает FText::Format(LOCTEXT("SRigVMGraphNodeCombinedNodeCountText", "{0}: {1}"), NodeInstructionIndexText, NodeRunCountText)
1758 Возвращает FText()
```

<a id="sym-741482"></a>

## SRigVMGraphNode::GetInstructionDurationText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1761 · function

```
FText SRigVMGraphNode::GetInstructionDurationText() const
```

AST · строки 1761–1797

```
1763 Если (Blueprint.IsValid())
1765   Если (Blueprint->GetVMRuntimeSettings().bEnableProfiling)
1767     Если (const URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1769       Объявляет — const double MicroSeconds = RigGraphNode->MicroSeconds.Get(0);
1770       Если (MicroSeconds >= 0)
1772         Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
1774           Объявляет — const TArray<UEdGraphNode*> SelectedNodes = MyOwnerPanel->GetSelectedGraphNodes();
1775           Если ((SelectedNodes.Num() > 1) && SelectedNodes.Contains(RigGraphNode))
1777             Объявляет — double OverallMicroSeconds = 0;
1778             Перебор — for(const UEdGraphNode* SelectedNode : SelectedNodes)
1780               Если (const URigVMEdGraphNode* SelectedRigGraphNode = Cast<URigVMEdGraphNode>(SelectedNode))
1782                 Обновляет OverallMicroSeconds операцией += с SelectedRigGraphNode->MicroSeconds.Get(0)
1786             Возвращает FText::FromString(FString::Printf(TEXT("%.02f µs of %.02f µs"), (float)MicroSeconds, (float)OverallMicroSeconds))
1790         Возвращает FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)MicroSeconds))
1796 Возвращает FText()
```

<a id="sym-741483"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1799 · function

```
TSharedRef<SWidget> SRigVMGraphNode::OnOverrideWidgetMenu() const
```

AST · строки 1799–1872

```
1801 Если (const URigVMNode* Node = ModelNode.Get())
1803   Объявляет — TSharedPtr<FOverrideStatusWidgetMenuBuilder> MenuBuilder = MakeShared<FOverrideStatusWidgetMenuBuilder>(Node, nullptr /* property path */);
1804   Вызывает MenuBuilder->GetStatusAttribute().Set(GetOverrideStatus())
1805   Вызывает MenuBuilder->OnAddOverride().BindLambda([this](const FOverrideStatusSubject&) -> FReply { if(const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode)) { if(URigVMController* Controller = EdGraphNode->GetController()) { if(Controller->AddOverrideToAllPinsOnNode(GraphNode->GetFName())) { return FReply::Handled(); } } } return FReply::Unhandled(); })
1819   Вызывает MenuBuilder->OnClearOverride().BindLambda([this](const FOverrideStatusSubject&) -> FReply { if(const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode)) { if(URigVMController* Controller = EdGraphNode->GetController()) { if(Controller->ClearOverrideOnAllPinsOnNode(GraphNode->GetFName())) { return FReply::Handled(); } } } return FReply::Unhandled(); })
1833   Вызывает MenuBuilder->OnResetToDefault().BindLambda([this](const FOverrideStatusSubject&) -> FReply { if(const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode)) { if(URigVMController* Controller = EdGraphNode->GetController()) { FRigVMDefaultValueTypeGuard _(Controller, ERigVMPinDefaultValueType::KeepValueType, true); if(Controller->ResetDefaultValueForAllPinsOnNode(GraphNode->GetFName())) { return FReply::Handled(); } } } return FReply::Unhandled(); })
1848   Вызывает MenuBuilder->OnValueDiffersFromDefault().BindLambda([this](const FOverrideStatusSubject&) { if(const URigVMNode* Node = Cast<URigVMNode>(ModelNode.Get())) { for(const URigVMPin* Pin : Node->GetPins()) { if(Pin->CanProvideDefaultValue()) { if(!Pin->HasOriginalDefaultValue()) { return true; } } } } return false; })
1866   Если (const TSharedPtr<SWidget> MenuWidget = MenuBuilder->GenerateWidget())
1868     Возвращает MenuWidget.ToSharedRef()
1871 Возвращает SNullWidget::NullWidget
```

<a id="sym-741484"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1806 · function

```
FReply SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690c02(const FOverrideStatusSubject&)
```

Лямбда AST · строки 1806–1818

```
1805 Захват лямбды — [this]
1807 Если (const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1809   Если (URigVMController* Controller = EdGraphNode->GetController())
1811     Если (Controller->AddOverrideToAllPinsOnNode(GraphNode->GetFName()))
1813       Возвращает FReply::Handled()
1817 Возвращает FReply::Unhandled()
```

<a id="sym-741485"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1820 · function

```
FReply SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690d02(const FOverrideStatusSubject&)
```

Лямбда AST · строки 1820–1832

```
1819 Захват лямбды — [this]
1821 Если (const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1823   Если (URigVMController* Controller = EdGraphNode->GetController())
1825     Если (Controller->ClearOverrideOnAllPinsOnNode(GraphNode->GetFName()))
1827       Возвращает FReply::Handled()
1831 Возвращает FReply::Unhandled()
```

<a id="sym-741486"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1834 · function

```
FReply SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690e02(const FOverrideStatusSubject&)
```

Лямбда AST · строки 1834–1847

```
1833 Захват лямбды — [this]
1835 Если (const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1837   Если (URigVMController* Controller = EdGraphNode->GetController())
1839     Объявляет — FRigVMDefaultValueTypeGuard _(Controller, ERigVMPinDefaultValueType::KeepValueType, true);
1840     Если (Controller->ResetDefaultValueForAllPinsOnNode(GraphNode->GetFName()))
1842       Возвращает FReply::Handled()
1846 Возвращает FReply::Unhandled()
```

<a id="sym-741487"></a>

## SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690f02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1849 · function

```
SRigVMGraphNode::OnOverrideWidgetMenu::__anonefb40b690f02(const FOverrideStatusSubject&)
```

Лямбда AST · строки 1849–1864

```
1848 Захват лямбды — [this]
1850 Если (const URigVMNode* Node = Cast<URigVMNode>(ModelNode.Get()))
1852   Перебор — for(const URigVMPin* Pin : Node->GetPins())
1854     Если (Pin->CanProvideDefaultValue())
1856       Если (!Pin->HasOriginalDefaultValue())
1858         Возвращает true
1863 Возвращает false
```

<a id="sym-741488"></a>

## SRigVMGraphNode::GetNodeTopologyVersion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1874 · function

```
int32 SRigVMGraphNode::GetNodeTopologyVersion() const
```

AST · строки 1874–1881

```
1876 Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1878   Возвращает RigVMEdGraphNode->GetNodeTopologyVersion()
1880 Возвращает INDEX_NONE
```

<a id="sym-741489"></a>

## SRigVMGraphNode::GetPinVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1883 · function

```
EVisibility SRigVMGraphNode::GetPinVisibility(int32 InPinInfoIndex,bool bAskingForSubPin) const
```

AST · строки 1883–1912

```
1885 Если (PinInfos.IsValidIndex(InPinInfoIndex))
1887   Если (PinInfos[InPinInfoIndex].bShowOnlySubPins)
1889     Возвращает bAskingForSubPin ? EVisibility::Visible : EVisibility::Collapsed
1892   Объявляет — const int32 ParentPinIndex = PinInfos[InPinInfoIndex].ParentIndex;
1893   Если (ParentPinIndex != INDEX_NONE)
1895     Объявляет — const EVisibility ParentPinVisibility = GetPinVisibility(ParentPinIndex, true);
1896     Если (ParentPinVisibility != EVisibility::Visible)
1898       Возвращает ParentPinVisibility
1901     Если (!PinInfos[InPinInfoIndex].bShowOnlySubPins)
1903       Если (!PinInfos[ParentPinIndex].bExpanded)
1905         Возвращает EVisibility::Collapsed
1911 Возвращает EVisibility::Visible
```

<a id="sym-741490"></a>

## SRigVMGraphNode::GetExpanderImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1914 · function

```
const FSlateBrush * SRigVMGraphNode::GetExpanderImage(int32 InPinInfoIndex,bool bLeft,bool bHovered) const
```

AST · строки 1914–1963

```
1916 Объявляет — static const FSlateBrush* ExpandedHoveredLeftBrush = nullptr;
1917 Объявляет — static const FSlateBrush* ExpandedHoveredRightBrush = nullptr;
1918 Объявляет — static const FSlateBrush* ExpandedLeftBrush = nullptr;
1919 Объявляет — static const FSlateBrush* ExpandedRightBrush = nullptr;
1920 Объявляет — static const FSlateBrush* CollapsedHoveredLeftBrush = nullptr;
1921 Объявляет — static const FSlateBrush* CollapsedHoveredRightBrush = nullptr;
1922 Объявляет — static const FSlateBrush* CollapsedLeftBrush = nullptr;
1923 Объявляет — static const FSlateBrush* CollapsedRightBrush = nullptr;
1925 Если (ExpandedHoveredLeftBrush == nullptr)
1927   Объявляет — static const TCHAR* ExpandedHoveredLeftName = TEXT("RigVM.Node.PinTree.Arrow_Expanded_Hovered_Left");
1928   Объявляет — static const TCHAR* ExpandedHoveredRightName = TEXT("RigVM.Node.PinTree.Arrow_Expanded_Hovered_Right");
1929   Объявляет — static const TCHAR* ExpandedLeftName = TEXT("RigVM.Node.PinTree.Arrow_Expanded_Left");
1930   Объявляет — static const TCHAR* ExpandedRightName = TEXT("RigVM.Node.PinTree.Arrow_Expanded_Right");
1931   Объявляет — static const TCHAR* CollapsedHoveredLeftName = TEXT("RigVM.Node.PinTree.Arrow_Collapsed_Hovered_Left");
1932   Объявляет — static const TCHAR* CollapsedHoveredRightName = TEXT("RigVM.Node.PinTree.Arrow_Collapsed_Hovered_Right");
1933   Объявляет — static const TCHAR* CollapsedLeftName = TEXT("RigVM.Node.PinTree.Arrow_Collapsed_Left");
1934   Объявляет — static const TCHAR* CollapsedRightName = TEXT("RigVM.Node.PinTree.Arrow_Collapsed_Right");
1936   Записывает в ExpandedHoveredLeftBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), ExpandedHoveredLeftName).GetIcon()
1937   Записывает в ExpandedHoveredRightBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), ExpandedHoveredRightName).GetIcon()
1938   Записывает в ExpandedLeftBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), ExpandedLeftName).GetIcon()
1939   Записывает в ExpandedRightBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), ExpandedRightName).GetIcon()
1940   Записывает в CollapsedHoveredLeftBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), CollapsedHoveredLeftName).GetIcon()
1941   Записывает в CollapsedHoveredRightBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), CollapsedHoveredRightName).GetIcon()
1942   Записывает в CollapsedLeftBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), CollapsedLeftName).GetIcon()
1943   Записывает в CollapsedRightBrush значение FSlateIcon(TEXT("RigVMEditorStyle"), CollapsedRightName).GetIcon()
1946 Если (PinInfos.IsValidIndex(InPinInfoIndex))
1948   Если (PinInfos[InPinInfoIndex].bExpanded)
1950     Если (bHovered)
1952       Возвращает bLeft ? ExpandedHoveredLeftBrush : ExpandedHoveredRightBrush
1954     Возвращает bLeft ? ExpandedLeftBrush : ExpandedRightBrush
1958 Если (bHovered)
1960   Возвращает bLeft ? CollapsedHoveredLeftBrush : CollapsedHoveredRightBrush
1962 Возвращает bLeft ? CollapsedLeftBrush : CollapsedRightBrush
```

<a id="sym-741491"></a>

## SRigVMGraphNode::OnExpanderArrowClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 1965 · function

```
FReply SRigVMGraphNode::OnExpanderArrowClicked(int32 InPinInfoIndex)
```

AST · строки 1965–2013

```
1967 Если (URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
1969   Если (URigVMController* Controller = EdGraphNode->GetController())
1971     Если (!PinInfos.IsValidIndex(InPinInfoIndex))
1973       Возвращает FReply::Unhandled()
1976     Объявляет — const FPinInfo& PinInfo = PinInfos[InPinInfoIndex];
1977     Объявляет — TArray<int32> PinInfoIndicesToModify;
1978     Вызывает PinInfoIndicesToModify.Add(PinInfo.Index)
1981     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1983       Перебор — for(const FPinInfo& OtherPinInfo : PinInfos)
1985         Если (PinInfoIndicesToModify.Contains(OtherPinInfo.ParentIndex))
1987           Вызывает PinInfoIndicesToModify.Emplace(OtherPinInfo.Index)
1988           Вызывает PinInfoIndicesToModify.Add(OtherPinInfo.Index)
1991       Вызывает Algo::Reverse(PinInfoIndicesToModify)
1994     Объявляет — FGuardSkipDirtyBlueprintStatus GuardDirtyBlueprintStatus(Blueprint.GetObject(), true);
1996     Вызывает Controller->OpenUndoBracket(PinInfo.bExpanded ? TEXT("Collapsing Pin") : TEXT("Expanding Pin"))
1997     Перебор — for(const int32& PinInfoIndexToModify : PinInfoIndicesToModify)
1999       Если (PinInfos[PinInfoIndexToModify].bIsCategoryPin)
2001         Вызывает Controller->SetPinCategoryExpansion(EdGraphNode->GetFName(), PinInfos[PinInfoIndexToModify].Identifier, !PinInfo.bExpanded, true, true)
2003       Иначе
2005         Вызывает Controller->SetPinExpansion(PinInfos[PinInfoIndexToModify].Identifier, !PinInfo.bExpanded, true, true)
2008     Вызывает Controller->CloseUndoBracket()
2009     Возвращает FReply::Handled()
2012 Возвращает FReply::Unhandled()
```

<a id="sym-741492"></a>

## SRigVMGraphNode::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2015 · function

```
void SRigVMGraphNode::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 2015–2091

```
2018 Выбор ветви — switch(InNotifType)
2020   Ветка ERigVMGraphNotifType::PinExpansionChanged
2022     Если (!ModelNode.IsValid())
2024       Завершает вызов без значения
2027     Если (URigVMPin* Pin = Cast<URigVMPin>(InSubject))
2029       Если (Pin->GetNode() == ModelNode.Get())
2031         Объявляет — const FString PinPath = Pin->GetPinPath();
2032         Перебор — for(FPinInfo& PinInfo : PinInfos)
2034           Если (PinInfo.Identifier == PinPath)
2036             Записывает в PinInfo.bExpanded значение Pin->IsExpanded()
2037             Выходит из ближайшего цикла или switch — break;
2042     Выходит из ближайшего цикла или switch — break;
2044   Ветка ERigVMGraphNotifType::PinCategoryExpansionChanged
2046     Если (!ModelNode.IsValid())
2048       Завершает вызов без значения
2051     Если (const URigVMNode* ModelNodeFromNotification = Cast<URigVMNode>(InSubject))
2053       Если (ModelNodeFromNotification == ModelNode.Get())
2055         Объявляет — const FString PinCategory = ModelNodeFromNotification->GetLastAffectedPinCategory();
2056         Перебор — for(FPinInfo& PinInfo : PinInfos)
2058           Если (PinInfo.Identifier == PinCategory)
2060             Записывает в PinInfo.bExpanded значение ModelNodeFromNotification->IsPinCategoryExpanded(PinCategory)
2061             Выходит из ближайшего цикла или switch — break;
2066     Выходит из ближайшего цикла или switch — break;
2068   Ветка ERigVMGraphNotifType::LibraryTemplateChanged
2070     Если (!ModelNode.IsValid())
2072       Завершает вызов без значения
2075     Если (URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(InSubject))
2077       Если (LibraryNode == ModelNode.Get() || LibraryNode->GetEntryNode() == ModelNode.Get() || LibraryNode->GetReturnNode() == ModelNode.Get())
2081         Вызывает HandleNodePinsChanged()
2084     Выходит из ближайшего цикла или switch — break;
2086   Ветка default
2088     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-741493"></a>

## SRigVMGraphNode::UpdatePinTreeView

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2093 · function

```
void SRigVMGraphNode::UpdatePinTreeView()
```

AST · строки 2093–2947

```
2095 Объявляет — static const float PinWidgetSidePadding = 6.f;
2096 Объявляет — static const float EmptySidePadding = 60.f;
2097 Объявляет — static const float TopPadding = 2.f;
2098 Объявляет — static const float MaxHeight = 30.f;
2100 Вызывает check(GraphNode)
2103 Вызывает LeftNodeBox->ClearChildren()
2105 Объявляет — URigVMEdGraphNode* RigGraphNode = Cast<URigVMEdGraphNode>(GraphNode);
2106 Объявляет — URigVMNode* Node = RigGraphNode->GetModelNode();
2107 Объявляет — const FRigVMTemplate* Template = nullptr;
2108 Если (URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(Node))
2110   Записывает в Template значение TemplateNode->GetTemplate()
2113 Объявляет — TMap<UEdGraphPin*, int32> EdGraphPinToInputPin;
2114 Цикл — for(int32 InputPinIndex = 0; InputPinIndex < InputPins.Num(); InputPinIndex++)
2116   Вызывает EdGraphPinToInputPin.Add(InputPins[InputPinIndex]->GetPinObj(), InputPinIndex)
2118 Объявляет — TMap<UEdGraphPin*, int32> EdGraphPinToOutputPin;
2119 Цикл — for(int32 OutputPinIndex = 0; OutputPinIndex < OutputPins.Num(); OutputPinIndex++)
2121   Вызывает EdGraphPinToOutputPin.Add(OutputPins[OutputPinIndex]->GetPinObj(), OutputPinIndex)
2124 Объявляет — TArray<URigVMPin*> RootModelPins = ModelNode->GetPins();
2126 Вызывает RootModelPins.Append(ModelNode->GetOrphanedPins())
2128 Объявляет — TArray<TTuple<const URigVMPin*, FString>> ModelPinsOrCategories;
2130 Объявляет — const bool bSupportSubPins = !RigGraphNode->DrawAsCompactNode();
2134 Операция — struct Local { static void VisitPinRecursively(const URigVMPin* InPin, TArray<TTuple<const URigVMPin*, FString>>& OutPinsOrCategories, bool bSupportSubPins) { const TTuple<const URigVMPin*, FString> PinKey(InPin, FString()); if(OutPinsOrCategories.Contains(PinKey)) { return; } OutPinsOrCategories.AddUnique(PinKey); if(!bSupportSubPins) { return; } if(InPin->ShouldHideSubPins()) { return; } if (InPin->GetCPPType() == TEXT("FRotator")) { const TArray<URigVMPin*>& SubPins = InPin->GetSubPins(); if (SubPins.Num() == 3) { VisitPinRecursively(SubPins[2], OutPinsOrCategories, bSupportSubPins); VisitPinRecursively(SubPins[0], OutPinsOrCategories, bSupportSubPins); VisitPinRecursively(SubPins[1], OutPinsOrCategories, bSupportSubPins); } } else { for (URigVMPin* SubPin : InPin->GetSubPins()) { VisitPinRecursively(SubPin, OutPinsOrCategories, bSupportSubPins); } } } }
2176 Объявляет — const FRigVMNodeLayout NodeLayout = ModelNode->GetNodeLayout();
2178 Цикл — for(int32 SortPhase = 0; SortPhase < 4; SortPhase++)
2180   Перебор — for(URigVMPin* RootPin : RootModelPins)
2182     Выбор ветви — switch (SortPhase)
2184       Ветка 0
2186         Если (RootPin->IsExecuteContext() && RootPin->GetDirection() == ERigVMPinDirection::IO)
2188           Вызывает Local::VisitPinRecursively(RootPin, ModelPinsOrCategories, bSupportSubPins)
2190         Выходит из ближайшего цикла или switch — break;
2192       Ветка 1
2194         Если (RootPin->GetDirection() == ERigVMPinDirection::Output)
2196           Вызывает Local::VisitPinRecursively(RootPin, ModelPinsOrCategories, bSupportSubPins)
2198         Выходит из ближайшего цикла или switch — break;
2200       Ветка 2
2202         Если (!RootPin->IsExecuteContext() && RootPin->GetDirection() == ERigVMPinDirection::IO)
2204           Вызывает Local::VisitPinRecursively(RootPin, ModelPinsOrCategories, bSupportSubPins)
2206         Выходит из ближайшего цикла или switch — break;
2208       Ветка 3
2209       Ветка default
2212         Если (!NodeLayout.IsValid())
2214           Если (RootPin->GetDirection() == ERigVMPinDirection::Input || RootPin->GetDirection() == ERigVMPinDirection::Visible)
2216             Вызывает Local::VisitPinRecursively(RootPin, ModelPinsOrCategories, bSupportSubPins)
2219         Выходит из ближайшего цикла или switch — break;
2226 Если (NodeLayout.IsValid())
2228   Перебор — for(const FRigVMPinCategory& Category : NodeLayout.Categories)
2230     Если (!Category.IsDefaultCategory())
2232       Вызывает ModelPinsOrCategories.AddUnique({nullptr, Category.Path})
2234     Перебор — for(const FString& PinPath : Category.Elements)
2236       Если (const URigVMPin* Pin = ModelNode->FindPin(PinPath))
2238         Вызывает Local::VisitPinRecursively(Pin, ModelPinsOrCategories, bSupportSubPins)
2245   Объявляет — const TArray<URigVMLink*> Links = ModelNode->GetLinks();
2246   Перебор — for(const URigVMLink* Link : Links)
2248     Объявляет — const URigVMPin* SourcePin = Link->GetSourcePin();
2249     Объявляет — const URigVMPin* TargetPin = Link->GetTargetPin();
2250     Если (SourcePin == nullptr || TargetPin == nullptr)
2252       Переходит к следующей итерации — continue;
2254     Объявляет — const URigVMPin* PinToShow = SourcePin->GetNode() == ModelNode.Get() ? SourcePin : TargetPin;
2255     Объявляет — const TTuple<const URigVMPin*, FString> Key = {PinToShow, FString()};
2256     Если (ModelPinsOrCategories.Contains(Key))
2258       Переходит к следующей итерации — continue;
2260     Вызывает Local::VisitPinRecursively(PinToShow, ModelPinsOrCategories, bSupportSubPins)
2264 Объявляет — const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(RigGraphNode->GetSchema());
2266 Объявляет — FRigVMDispatchContext DispatchContext;
2267 Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(ModelNode))
2269   Записывает в DispatchContext значение DispatchNode->GetDispatchContext()
2272 Объявляет — TMap<FString, int32> IdentifierToInfoIndex;
2274 Объявляет — auto AddModelPinOrCategoryPinInfo = [this, &IdentifierToInfoIndex, RigSchema, Template, &DispatchContext, RigGraphNode, EdGraphPinToInputPin, EdGraphPinToOutputPin, bSupportSubPins] (const URigVMPin* InModelPin, const FString& InCategory) { const URigVMNode* CurrentModelNode = RigGraphNode->GetModelNode(); check(CurrentModelNode); const bool bIsModelPin = InModelPin != nullptr; const bool bIsCategoryPin = !InCategory.IsEmpty(); check(bIsModelPin != bIsCategoryPin); FPinInfo PinInfo; PinInfo.Index = PinInfos.Num(); PinInfo.ParentIndex = INDEX_NONE; PinInfo.bIsCategoryPin = bIsCategoryPin; if(bIsModelPin) { PinInfo.bHasChildren = InModelPin->GetSubPins().Num() > 0; PinInfo.bIsContainer = InModelPin->IsArray(); PinInfo.bIsInputVariable = InModelPin->IsDefinedAsInputVariable(); PinInfo.bExpanded = InModelPin->IsExpanded(); PinInfo.Identifier = InModelPin->GetPinPath(); PinInfo.bShowOnlySubPins = InModelPin->ShouldOnlyShowSubPins(); } else { PinInfo.bHasChildren = false; TArray<FString> CategoriesWithPins = {InCategory}; CategoriesWithPins.Append(CurrentModelNode->GetSubPinCategories(InCategory, false, true)); for(const FString& CategoryWithPins : CategoriesWithPins) { if(!CurrentModelNode->GetPinsForCategory(CategoryWithPins).IsEmpty()) { PinInfo.bHasChildren = true; break; } } PinInfo.bIsContainer = false; PinInfo.bIsInputVariable = false; PinInfo.bExpanded = CurrentModelNode->IsPinCategoryExpanded(InCategory); PinInfo.Identifier = InCategory; PinInfo.bShowOnlySubPins = false; PinInfo.bHideInputWidget = true; } PinInfo.Depth = 0; PinInfo.bAutoHeight = false; if(!bSupportSubPins && bIsModelPin) { PinInfo.bHasChildren = false; PinInfo.bIsContainer = false; } if(bIsModelPin) { const bool bAskSchemaForEdition = RigSchema && InModelPin->IsStruct() && !InModelPin->IsBoundToVariable(); PinInfo.bHideInputWidget = (!InModelPin->IsBoundToVariable()) && PinInfo.bIsContainer && !PinInfo.bIsInputVariable; if (!PinInfo.bHideInputWidget && !PinInfo.bIsInputVariable) { if (bAskSchemaForEdition && !PinInfo.bHasChildren) { const bool bIsStructEditable = RigSchema->IsStructEditable(InModelPin->GetScriptStruct()); PinInfo.bHideInputWidget = !bIsStructEditable; PinInfo.bAutoHeight = bIsStructEditable; } else if(PinInfo.bHasChildren && !InModelPin->IsBoundToVariable()) { PinInfo.bHideInputWidget = true; } } } if(bIsModelPin) { bool bNeedsParentPin = true; const FString PinCategory = InModelPin->GetCategory(); if(!PinCategory.IsEmpty()) { if(PinCategory.Equals(FRigVMPinCategory::GetDefaultCategoryName(), ESearchCase::IgnoreCase)) { bNeedsParentPin = false; } else if(const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(PinCategory)) { PinInfo.ParentIndex = *ParentIndexPtr; bNeedsParentPin = false; } } // if the pin is not part of a category, add it under its default parent if(bNeedsParentPin) { if(URigVMPin* ParentPin = InModelPin->GetParentPin()) { const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(ParentPin->GetPinPath()); if(ParentIndexPtr == nullptr) { if(InModelPin->GetLinks().IsEmpty()) { // parent pins have to exist for the node to display correctly // but allow pins with links to show up return; } } else { PinInfo.ParentIndex = *ParentIndexPtr; bNeedsParentPin = false; } } } } else { const FString ParentCategory = CurrentModelNode->GetParentPinCategory(InCategory); if(!ParentCategory.IsEmpty()) { const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(ParentCategory); if(ParentIndexPtr == nullptr) { return; } PinInfo.ParentIndex = *ParentIndexPtr; } } if(PinInfo.ParentIndex != INDEX_NONE) { PinInfo.Depth = PinInfos[PinInfo.ParentIndex].Depth + 1; if(PinInfos[PinInfo.ParentIndex].bShowOnlySubPins) { PinInfo.Depth--; } } TAttribute<EVisibility> PinVisibilityAttribute = TAttribute<EVisibility>::CreateSP(this, &SRigVMGraphNode::GetPinVisibility, PinInfo.Index, false); bool bPinWidgetForExpanderLeft = false; TSharedPtr<SGraphPin> PinWidgetForExpander; bool bPinInfoIsValid = false; if(UEdGraphPin* OutputEdGraphPin = RigGraphNode->FindPin(PinInfo.Identifier, EEdGraphPinDirection::EGPD_Output)) { if(const int32* PinIndexPtr = EdGraphPinToOutputPin.Find(OutputEdGraphPin)) { PinInfo.OutputPinWidget = OutputPins[*PinIndexPtr]; PinInfo.OutputPinWidget->SetVisibility(PinVisibilityAttribute); PinWidgetForExpander = PinInfo.OutputPinWidget; bPinWidgetForExpanderLeft = false; bPinInfoIsValid = true; if (bIsModelPin && Template && !InModelPin->IsExecuteContext()) { if (URigVMPin* RootPin = InModelPin->GetRootPin()) { FLinearColor PinColorAndOpacity = PinInfo.OutputPinWidget->GetColorAndOpacity(); if (Template->FindArgument(RootPin->GetFName()) == nullptr && Template->FindExecuteArgument(RootPin->GetFName(), DispatchContext) == nullptr) { PinColorAndOpacity.A = 0.2f; } else { PinColorAndOpacity.A = 1.0f; } PinInfo.OutputPinWidget->SetColorAndOpacity(PinColorAndOpacity); } } } } if(UEdGraphPin* InputEdGraphPin = RigGraphNode->FindPin(PinInfo.Identifier, EEdGraphPinDirection::EGPD_Input)) { if(const int32* PinIndexPtr = EdGraphPinToInputPin.Find(InputEdGraphPin)) { PinInfo.InputPinWidget = InputPins[*PinIndexPtr]; PinInfo.InputPinWidget->SetVisibility(PinVisibilityAttribute); PinWidgetForExpander = PinInfo.InputPinWidget; bPinWidgetForExpanderLeft = true; bPinInfoIsValid = true; if (bIsModelPin && Template && !InModelPin->IsExecuteContext()) { if (URigVMPin* RootPin = InModelPin->GetRootPin()) { FLinearColor PinColorAndOpacity = PinInfo.InputPinWidget->GetColorAndOpacity(); if (Template->FindArgument(RootPin->GetFName()) == nullptr && Template->FindExecuteArgument(RootPin->GetFName(), DispatchContext) == nullptr) { PinColorAndOpacity.A = 0.2f; } else { PinColorAndOpacity.A = 1.0f; } PinInfo.InputPinWidget->SetColorAndOpacity(PinColorAndOpacity); } } } } if(!bPinInfoIsValid) { return; } ERigVMPinDirection PinDirection = ERigVMPinDirection::Invalid; if(bIsModelPin) { PinDirection = InModelPin->GetDirection(); } else { TArray<FString> CategoriesToCheck = {InCategory}; for(int32 CategoryIndex = 0; CategoryIndex < CategoriesToCheck.Num(); CategoryIndex++) { const FString& CategoryToCheck = CategoriesToCheck[CategoryIndex]; const TArray<URigVMPin*> PinsForCategory = CurrentModelNode->GetPinsForCategory(CategoryToCheck); if(!PinsForCategory.IsEmpty()) { PinDirection = PinsForCategory[0]->GetDirection(); break; } CategoriesToCheck.Append(CurrentModelNode->GetSubPinCategories(CategoryToCheck)); } } if(PinDirection == ERigVMPinDirection::Invalid) { return; } IdentifierToInfoIndex.Add(PinInfo.Identifier, PinInfos.Add(PinInfo)); // check if this pin has sub pins TSharedPtr<SHorizontalBox> FullPinHorizontalRowWidget = PinWidgetForExpander->GetFullPinHorizontalRowWidget().Pin(); if(FullPinHorizontalRowWidget.IsValid()) { // indent the pin by padding const float DepthIndentation = 12.f * float(PinInfo.Depth + (PinInfo.bHasChildren ? 0 : 1)); const float LeftIndentation = bPinWidgetForExpanderLeft ? DepthIndentation : 0.f; const float RightIndentation = bPinWidgetForExpanderLeft ? 0.f : DepthIndentation; const FMargin LineIndentation = FMargin(RightIndentation, 0, LeftIndentation, 0); static const TSharedRef<FTagMetaData> ExpanderButtonMetadata = MakeShared<FTagMetaData>(TEXT("SRigVMGraphNode.ExpanderButton")); // check if this pin widget may already have the expander button int32 ExpanderSlotIndex = INDEX_NONE; int32 PaddedSlotIndex = INDEX_NONE; for(int32 SlotIndex=0; SlotIndex<FullPinHorizontalRowWidget->NumSlots(); SlotIndex++) { const TSharedRef<SWidget> Widget = FullPinHorizontalRowWidget->GetSlot(SlotIndex).GetWidget(); const TSharedPtr<FTagMetaData> Metadata = Widget->GetMetaData<FTagMetaData>(); if(Metadata.IsValid()) { if(Metadata->Tag == ExpanderButtonMetadata->Tag) { ExpanderSlotIndex = SlotIndex; break; } } } // The expander needs to be recreated to adjust for PinInfo.Index changes if (FullPinHorizontalRowWidget->IsValidSlotIndex(ExpanderSlotIndex)) { SHorizontalBox::FSlot& Slot = FullPinHorizontalRowWidget->GetSlot(ExpanderSlotIndex); const TSharedRef<SWidget> Widget = Slot.GetWidget(); Widget->RemoveMetaData(ExpanderButtonMetadata); FullPinHorizontalRowWidget->RemoveSlot(Widget); ExpanderSlotIndex = INDEX_NONE; } if(PinInfo.bHasChildren && ExpanderSlotIndex == INDEX_NONE) { // only inject the expander arrow for inputs on input / IO // or for output pins if( ( ( (PinDirection == ERigVMPinDirection::Input) || (PinDirection == ERigVMPinDirection::IO) ) && bPinWidgetForExpanderLeft ) || ( (PinDirection == ERigVMPinDirection::Output) && (!bPinWidgetForExpanderLeft) ) ) { // Add the expander arrow FullPinHorizontalRowWidget->InsertSlot(bPinWidgetForExpanderLeft ? 1 : FullPinHorizontalRowWidget->GetChildren()->Num() - 1) .Padding(FMargin(0, 0, 0, 0)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked(this, &SRigVMGraphNode::OnExpanderArrowClicked, PinInfo.Index) .ToolTipText(LOCTEXT("ExpandSubPin", "Expand Pin")) [ SNew(SImage) .Image(this, &SRigVMGraphNode::GetExpanderImage, PinInfo.Index, bPinWidgetForExpanderLeft, false) .ColorAndOpacity(FSlateColor::UseForeground()) ] .AddMetaData(ExpanderButtonMetadata) ]; } } // adjust the padding { const int32 SlotToAdjustIndex = bPinWidgetForExpanderLeft ? 0 : FullPinHorizontalRowWidget->NumSlots() - 1; SHorizontalBox::FSlot& Slot = FullPinHorizontalRowWidget->GetSlot(SlotToAdjustIndex); Slot.SetPadding(LineIndentation); } } };
2595 Перебор — for(const TTuple<const URigVMPin*,FString>& ModelPinOrCategory : ModelPinsOrCategories)
2597   Вызывает AddModelPinOrCategoryPinInfo(ModelPinOrCategory.Get<0>(), ModelPinOrCategory.Get<1>())
2601 Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SSpacer) .Size(FVector2D(1.f, 2.f)) ]
2611 Объявляет — ERigVMTagDisplayMode TagDisplayMode = ERigVMTagDisplayMode::All;
2612 Если (Blueprint.IsValid())
2614   Записывает в TagDisplayMode значение Blueprint->GetRigGraphDisplaySettings().TagDisplayMode
2616 Если (ModelNode.IsValid() && TagDisplayMode != ERigVMTagDisplayMode::None)
2618   Если (URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(ModelNode.Get()))
2620     Объявляет — const FRigVMVariant Variant = FunctionRefNode->GetReferencedFunctionHeader().Variant;
2622     Объявляет — const bool bContainsAnyTags = Variant.Tags.ContainsByPredicate([TagDisplayMode](const FRigVMTag& InTag) -> bool { if(TagDisplayMode == ERigVMTagDisplayMode::DeprecationOnly) { return InTag.bMarksSubjectAsInvalid; } return true; });
2631     Если (bContainsAnyTags)
2633       Объявляет — TWeakObjectPtr<URigVMFunctionReferenceNode> WeakFunctionRefNode = FunctionRefNode;
2635       Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .Padding(2, 0, 2, 2) [ SNew(SRigVMVariantTagWidget) .Visibility_Lambda([WeakFunctionRefNode]() -> EVisibility { if(WeakFunctionRefNode.IsValid()) { const FRigVMVariant Variant = WeakFunctionRefNode->GetReferencedFunctionHeader().Variant; if(!Variant.Tags.IsEmpty()) { return EVisibility::Visible; } } return EVisibility::Collapsed; }) .Orientation(EOrientation::Orient_Horizontal) .CanAddTags(false) .EnableContextMenu(false) .OnGetTags_Lambda([WeakFunctionRefNode, TagDisplayMode]() -> TArray<FRigVMTag> { if(WeakFunctionRefNode.IsValid()) { const FRigVMVariant Variant = WeakFunctionRefNode->GetReferencedFunctionHeader().Variant; if(TagDisplayMode == ERigVMTagDisplayMode::DeprecationOnly) { return Variant.Tags.FilterByPredicate([TagDisplayMode](const FRigVMTag& InTag) -> bool { return InTag.bMarksSubjectAsInvalid; }); } return Variant.Tags; } return {}; }) ]
2678 Объявляет — auto AddArrayPlusButtonLambda = [this](URigVMPin* InModelPin, TSharedPtr<SHorizontalBox> InSlotLayout, const float InEmptySidePadding) { // add array plus button InSlotLayout->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .Padding(PinWidgetSidePadding, TopPadding, InEmptySidePadding, 0.f) [ SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SRigVMGraphNode::HandleAddArrayElement, InModelPin->GetPinPath()) .IsEnabled(this, &SGraphNode::IsNodeEditable) .Cursor(EMouseCursor::Default) .Visibility(this, &SRigVMGraphNode::GetArrayPlusButtonVisibility, InModelPin) .ToolTipText(LOCTEXT("AddArrayElement", "Add Array Element")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ] ] ]; };
2707 Операция — struct FPinRowInfo { int32 InputPinInfo; int32 OutputPinInfo; FPinRowInfo() : InputPinInfo(INDEX_NONE) , OutputPinInfo(INDEX_NONE) {} }
2718 Объявляет — TArray<FPinRowInfo> Rows;
2719 Вызывает Rows.Reserve(PinInfos.Num())
2722 Перебор — for(const FPinInfo& PinInfo : PinInfos)
2724   Объявляет — FPinRowInfo Row;
2725   Если (PinInfo.InputPinWidget.IsValid())
2727     Записывает в Row.InputPinInfo значение PinInfo.Index
2729   Если (PinInfo.OutputPinWidget.IsValid())
2731     Записывает в Row.OutputPinInfo значение PinInfo.Index
2733   Вызывает Rows.Add(Row)
2738 Если (RigGraphNode->DrawAsCompactNode())
2740   Цикл — for(int32 RowIndex = 0; RowIndex < Rows.Num();)
2742     Если (Rows[RowIndex].OutputPinInfo == INDEX_NONE)
2744       Операция — RowIndex++
2745       Переходит к следующей итерации — continue;
2748     Объявляет — bool bFoundMatch = false;
2749     Цикл — for(int32 InputRowIndex = 0; InputRowIndex < RowIndex; InputRowIndex++)
2751       Если (Rows[InputRowIndex].OutputPinInfo == INDEX_NONE)
2753         Объявляет — const FPinInfo& OutputPinInfo = PinInfos[Rows[RowIndex].OutputPinInfo];
2754         Объявляет — const FPinInfo& InputPinInfo = PinInfos[Rows[InputRowIndex].InputPinInfo];
2755         Если (OutputPinInfo.bHasChildren == false && InputPinInfo.bHasChildren == false)
2758           Записывает в Rows[InputRowIndex].OutputPinInfo значение Rows[RowIndex].OutputPinInfo
2759           Записывает в bFoundMatch значение true
2760           Выходит из ближайшего цикла или switch — break;
2765     Если (bFoundMatch)
2767       Вызывает Rows.RemoveAt(RowIndex)
2769     Иначе
2771       Операция — RowIndex++
2776 Перебор — for(const FPinRowInfo& Row : Rows)
2778   Объявляет — const FPinInfo& InputPinInfo = PinInfos[Row.InputPinInfo == INDEX_NONE ? Row.OutputPinInfo : Row.InputPinInfo];
2779   Объявляет — const FPinInfo& OutputPinInfo = PinInfos[Row.OutputPinInfo == INDEX_NONE ? Row.InputPinInfo : Row.OutputPinInfo];
2781   Объявляет — const bool bIsRootPin = InputPinInfo.InputPinWidget.IsValid() ? InputPinInfo.ParentIndex == INDEX_NONE : OutputPinInfo.ParentIndex == INDEX_NONE;
2785   Объявляет — const bool bUsesReorderWidget = bIsRootPin && ModelNode->IsA<URigVMFunctionInterfaceNode>();
2787   Объявляет — TSharedPtr<SHorizontalBox> SlotLayout;
2789   Если (InputPinInfo.InputPinWidget.IsValid())
2791     Если (InputPinInfo.bHideInputWidget)
2793       Если (InputPinInfo.InputPinWidget->GetValueWidget() != SNullWidget::NullWidget)
2795         Вызывает InputPinInfo.InputPinWidget->GetValueWidget()->SetVisibility(EVisibility::Collapsed)
2800     Если (!OutputPinInfo.OutputPinWidget.IsValid())
2802       Объявляет — SHorizontalBox::FSlot* FirstSlot = nullptr;
2804       Объявляет — const float MyEmptySidePadding = (InputPinInfo.bHideInputWidget && !bUsesReorderWidget) ? EmptySidePadding : 0.f;
2808       Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .MaxHeight(InputPinInfo.bAutoHeight ? TAttribute<float>() : MaxHeight) [ SAssignNew(SlotLayout, SHorizontalBox) .Visibility(this, &SRigVMGraphNode::GetPinVisibility, InputPinInfo.Index, false) +SHorizontalBox::Slot() .Expose(FirstSlot) .FillWidth(1.f) .HAlign(HAlign_Fill) .Padding(PinWidgetSidePadding, TopPadding, InputPinInfo.bIsContainer ? 0.f : MyEmptySidePadding, 0.f) [ InputPinInfo.InputPinWidget.ToSharedRef() ] ]
2827       Если (InputPinInfo.bIsContainer)
2829         Объявляет — URigVMPin* ModelPin = ModelNode->GetGraph()->FindPin(InputPinInfo.Identifier);
2830         Если (ModelPin)
2833           Вызывает FirstSlot->SetAutoWidth()
2834           Вызывает AddArrayPlusButtonLambda(ModelPin, SlotLayout, MyEmptySidePadding)
2839     Иначе
2841       Объявляет — SHorizontalBox::FSlot* FirstSlot = nullptr;
2843       Вызывает OutputPinInfo.OutputPinWidget->SetShowLabel(false)
2845       Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .MaxHeight(InputPinInfo.bAutoHeight ? TAttribute<float>() : MaxHeight) [ SAssignNew(SlotLayout, SHorizontalBox) .Visibility(this, &SRigVMGraphNode::GetPinVisibility, OutputPinInfo.Index, false) +SHorizontalBox::Slot() .Expose(FirstSlot) .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(PinWidgetSidePadding, TopPadding, 0.f, 0.f) [ InputPinInfo.InputPinWidget.ToSharedRef() ] ]
2865       Если (InputPinInfo.bIsContainer)
2867         Объявляет — URigVMPin* ModelPin = ModelNode->GetGraph()->FindPin(InputPinInfo.Identifier);
2868         Если (ModelPin)
2871           Вызывает FirstSlot->SetAutoWidth()
2872           Вызывает AddArrayPlusButtonLambda(ModelPin, SlotLayout, EmptySidePadding)
2876       Операция — SlotLayout->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.f, TopPadding, PinWidgetSidePadding, 0.f) [ OutputPinInfo.OutputPinWidget.ToSharedRef() ]
2887   Иначе
2887     Если (OutputPinInfo.OutputPinWidget.IsValid())
2889       Объявляет — const float MyEmptySidePadding = bUsesReorderWidget ? 0.f : EmptySidePadding;
2891       Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .MaxHeight(OutputPinInfo.bAutoHeight ? TAttribute<float>() : MaxHeight) [ SAssignNew(SlotLayout, SHorizontalBox) .Visibility(this, &SRigVMGraphNode::GetPinVisibility, OutputPinInfo.Index, false) +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(MyEmptySidePadding, TopPadding, PinWidgetSidePadding, 0.f) [ OutputPinInfo.OutputPinWidget.ToSharedRef() ] ]
2911   Если (bUsesReorderWidget)
2913     Объявляет — const bool bIsInput = ModelNode->IsA<URigVMFunctionReturnNode>();
2914     Объявляет — IRigVMClientHost* Host = RigGraphNode->GetImplementingOuter<IRigVMClientHost>();
2915     Объявляет — URigVMPin* ModelPin = ModelNode->GetGraph()->FindPin(bIsInput ? InputPinInfo.Identifier : OutputPinInfo.Identifier);
2917     Операция — SlotLayout->InsertSlot(bIsInput ? SlotLayout->NumSlots() : 0) .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SRigVMGraphPinReorderHandle) .bIsInput(bIsInput) .Width(EmptySidePadding) .Pin(ModelPin) .LineExtension(44.f) .CanReorder(this, &SRigVMGraphNode::CanReorderExposedPin) .OnReorder(this, &SRigVMGraphNode::OnReorderExposedPin) .WeakClientHost(Host) ]
2934 Вызывает CreateAddPinButton()
2936 Вызывает CreateWorkflowWidgets()
2939 Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SSpacer) .Size(FVector2D(1.f, 4.f)) ]
```

<a id="sym-741494"></a>

## SRigVMGraphNode::UpdatePinTreeView::Local::VisitPinRecursively

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2136 · function

```
void SRigVMGraphNode::UpdatePinTreeView::Local::VisitPinRecursively(const URigVMPin * InPin,TArray<TTuple<const URigVMPin *,FString>> & OutPinsOrCategories,bool bSupportSubPins)
```

AST · строки 2136–2173

```
2138 Объявляет — const TTuple<const URigVMPin*, FString> PinKey(InPin, FString());
2139 Если (OutPinsOrCategories.Contains(PinKey))
2141   Завершает вызов без значения
2144 Вызывает OutPinsOrCategories.AddUnique(PinKey)
2146 Если (!bSupportSubPins)
2148   Завершает вызов без значения
2151 Если (InPin->ShouldHideSubPins())
2153   Завершает вызов без значения
2156 Если (InPin->GetCPPType() == TEXT("FRotator"))
2158   Объявляет — const TArray<URigVMPin*>& SubPins = InPin->GetSubPins();
2159   Если (SubPins.Num() == 3)
2161     Вызывает VisitPinRecursively(SubPins[2], OutPinsOrCategories, bSupportSubPins)
2162     Вызывает VisitPinRecursively(SubPins[0], OutPinsOrCategories, bSupportSubPins)
2163     Вызывает VisitPinRecursively(SubPins[1], OutPinsOrCategories, bSupportSubPins)
2166 Иначе
2168   Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
2170     Вызывает VisitPinRecursively(SubPin, OutPinsOrCategories, bSupportSubPins)
```

<a id="sym-741495"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691002

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2277 · function

```
SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691002(const URigVMPin* InModelPin, const FString& InCategory)
```

Лямбда AST · строки 2277–2593

```
2275 Захват лямбды — [this, &IdentifierToInfoIndex, RigSchema, Template, &DispatchContext, RigGraphNode, EdGraphPinToInputPin, EdGraphPinToOutputPin, bSupportSubPins]
2278 Объявляет — const URigVMNode* CurrentModelNode = RigGraphNode->GetModelNode();
2279 Вызывает check(CurrentModelNode)
2281 Объявляет — const bool bIsModelPin = InModelPin != nullptr;
2282 Объявляет — const bool bIsCategoryPin = !InCategory.IsEmpty();
2283 Вызывает check(bIsModelPin != bIsCategoryPin)
2285 Объявляет — FPinInfo PinInfo;
2286 Записывает в PinInfo.Index значение PinInfos.Num()
2287 Записывает в PinInfo.ParentIndex значение INDEX_NONE
2288 Записывает в PinInfo.bIsCategoryPin значение bIsCategoryPin
2289 Если (bIsModelPin)
2291   Записывает в PinInfo.bHasChildren значение InModelPin->GetSubPins().Num() > 0
2292   Записывает в PinInfo.bIsContainer значение InModelPin->IsArray()
2293   Записывает в PinInfo.bIsInputVariable значение InModelPin->IsDefinedAsInputVariable()
2294   Записывает в PinInfo.bExpanded значение InModelPin->IsExpanded()
2295   Записывает в PinInfo.Identifier значение InModelPin->GetPinPath()
2296   Записывает в PinInfo.bShowOnlySubPins значение InModelPin->ShouldOnlyShowSubPins()
2298 Иначе
2300   Записывает в PinInfo.bHasChildren значение false
2301   Объявляет — TArray<FString> CategoriesWithPins = {InCategory};
2302   Вызывает CategoriesWithPins.Append(CurrentModelNode->GetSubPinCategories(InCategory, false, true))
2303   Перебор — for(const FString& CategoryWithPins : CategoriesWithPins)
2305     Если (!CurrentModelNode->GetPinsForCategory(CategoryWithPins).IsEmpty())
2307       Записывает в PinInfo.bHasChildren значение true
2308       Выходит из ближайшего цикла или switch — break;
2311   Записывает в PinInfo.bIsContainer значение false
2312   Записывает в PinInfo.bIsInputVariable значение false
2313   Записывает в PinInfo.bExpanded значение CurrentModelNode->IsPinCategoryExpanded(InCategory)
2314   Записывает в PinInfo.Identifier значение InCategory
2315   Записывает в PinInfo.bShowOnlySubPins значение false
2316   Записывает в PinInfo.bHideInputWidget значение true
2318 Записывает в PinInfo.Depth значение 0
2319 Записывает в PinInfo.bAutoHeight значение false
2321 Если (!bSupportSubPins && bIsModelPin)
2323   Записывает в PinInfo.bHasChildren значение false
2324   Записывает в PinInfo.bIsContainer значение false
2327 Если (bIsModelPin)
2329   Объявляет — const bool bAskSchemaForEdition = RigSchema && InModelPin->IsStruct() && !InModelPin->IsBoundToVariable();
2330   Записывает в PinInfo.bHideInputWidget значение (!InModelPin->IsBoundToVariable()) && PinInfo.bIsContainer && !PinInfo.bIsInputVariable
2331   Если (!PinInfo.bHideInputWidget && !PinInfo.bIsInputVariable)
2333     Если (bAskSchemaForEdition && !PinInfo.bHasChildren)
2335       Объявляет — const bool bIsStructEditable = RigSchema->IsStructEditable(InModelPin->GetScriptStruct());
2336       Записывает в PinInfo.bHideInputWidget значение !bIsStructEditable
2337       Записывает в PinInfo.bAutoHeight значение bIsStructEditable
2339     Иначе
2339       Если (PinInfo.bHasChildren && !InModelPin->IsBoundToVariable())
2341         Записывает в PinInfo.bHideInputWidget значение true
2346 Если (bIsModelPin)
2348   Объявляет — bool bNeedsParentPin = true;
2349   Объявляет — const FString PinCategory = InModelPin->GetCategory();
2350   Если (!PinCategory.IsEmpty())
2352     Если (PinCategory.Equals(FRigVMPinCategory::GetDefaultCategoryName(), ESearchCase::IgnoreCase))
2354       Записывает в bNeedsParentPin значение false
2356     Иначе
2356       Если (const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(PinCategory))
2358         Записывает в PinInfo.ParentIndex значение *ParentIndexPtr
2359         Записывает в bNeedsParentPin значение false
2364   Если (bNeedsParentPin)
2366     Если (URigVMPin* ParentPin = InModelPin->GetParentPin())
2368       Объявляет — const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(ParentPin->GetPinPath());
2369       Если (ParentIndexPtr == nullptr)
2371         Если (InModelPin->GetLinks().IsEmpty())
2375           Завершает вызов без значения
2378       Иначе
2380         Записывает в PinInfo.ParentIndex значение *ParentIndexPtr
2381         Записывает в bNeedsParentPin значение false
2386 Иначе
2388   Объявляет — const FString ParentCategory = CurrentModelNode->GetParentPinCategory(InCategory);
2389   Если (!ParentCategory.IsEmpty())
2391     Объявляет — const int32* ParentIndexPtr = IdentifierToInfoIndex.Find(ParentCategory);
2392     Если (ParentIndexPtr == nullptr)
2394       Завершает вызов без значения
2396     Записывает в PinInfo.ParentIndex значение *ParentIndexPtr
2400 Если (PinInfo.ParentIndex != INDEX_NONE)
2402   Записывает в PinInfo.Depth значение PinInfos[PinInfo.ParentIndex].Depth + 1
2403   Если (PinInfos[PinInfo.ParentIndex].bShowOnlySubPins)
2405     Операция — PinInfo.Depth--
2409 Объявляет — TAttribute<EVisibility> PinVisibilityAttribute = TAttribute<EVisibility>::CreateSP(this, &SRigVMGraphNode::GetPinVisibility, PinInfo.Index, false);
2411 Объявляет — bool bPinWidgetForExpanderLeft = false;
2412 Объявляет — TSharedPtr<SGraphPin> PinWidgetForExpander;
2414 Объявляет — bool bPinInfoIsValid = false;
2415 Если (UEdGraphPin* OutputEdGraphPin = RigGraphNode->FindPin(PinInfo.Identifier, EEdGraphPinDirection::EGPD_Output))
2417   Если (const int32* PinIndexPtr = EdGraphPinToOutputPin.Find(OutputEdGraphPin))
2419     Записывает в PinInfo.OutputPinWidget значение OutputPins[*PinIndexPtr]
2420     Вызывает PinInfo.OutputPinWidget->SetVisibility(PinVisibilityAttribute)
2421     Записывает в PinWidgetForExpander значение PinInfo.OutputPinWidget
2422     Записывает в bPinWidgetForExpanderLeft значение false
2423     Записывает в bPinInfoIsValid значение true
2425     Если (bIsModelPin && Template && !InModelPin->IsExecuteContext())
2427       Если (URigVMPin* RootPin = InModelPin->GetRootPin())
2429         Объявляет — FLinearColor PinColorAndOpacity = PinInfo.OutputPinWidget->GetColorAndOpacity();
2430         Если (Template->FindArgument(RootPin->GetFName()) == nullptr && Template->FindExecuteArgument(RootPin->GetFName(), DispatchContext) == nullptr)
2432           Записывает в PinColorAndOpacity.A значение 0.2f
2434         Иначе
2436           Записывает в PinColorAndOpacity.A значение 1.0f
2438         Вызывает PinInfo.OutputPinWidget->SetColorAndOpacity(PinColorAndOpacity)
2444 Если (UEdGraphPin* InputEdGraphPin = RigGraphNode->FindPin(PinInfo.Identifier, EEdGraphPinDirection::EGPD_Input))
2446   Если (const int32* PinIndexPtr = EdGraphPinToInputPin.Find(InputEdGraphPin))
2448     Записывает в PinInfo.InputPinWidget значение InputPins[*PinIndexPtr]
2449     Вызывает PinInfo.InputPinWidget->SetVisibility(PinVisibilityAttribute)
2450     Записывает в PinWidgetForExpander значение PinInfo.InputPinWidget
2451     Записывает в bPinWidgetForExpanderLeft значение true
2452     Записывает в bPinInfoIsValid значение true
2453     Если (bIsModelPin && Template && !InModelPin->IsExecuteContext())
2455       Если (URigVMPin* RootPin = InModelPin->GetRootPin())
2457         Объявляет — FLinearColor PinColorAndOpacity = PinInfo.InputPinWidget->GetColorAndOpacity();
2458         Если (Template->FindArgument(RootPin->GetFName()) == nullptr && Template->FindExecuteArgument(RootPin->GetFName(), DispatchContext) == nullptr)
2460           Записывает в PinColorAndOpacity.A значение 0.2f
2462         Иначе
2464           Записывает в PinColorAndOpacity.A значение 1.0f
2466         Вызывает PinInfo.InputPinWidget->SetColorAndOpacity(PinColorAndOpacity)
2472 Если (!bPinInfoIsValid)
2474   Завершает вызов без значения
2477 Объявляет — ERigVMPinDirection PinDirection = ERigVMPinDirection::Invalid;
2478 Если (bIsModelPin)
2480   Записывает в PinDirection значение InModelPin->GetDirection()
2482 Иначе
2484   Объявляет — TArray<FString> CategoriesToCheck = {InCategory};
2485   Цикл — for(int32 CategoryIndex = 0; CategoryIndex < CategoriesToCheck.Num(); CategoryIndex++)
2487     Объявляет — const FString& CategoryToCheck = CategoriesToCheck[CategoryIndex];
2488     Объявляет — const TArray<URigVMPin*> PinsForCategory = CurrentModelNode->GetPinsForCategory(CategoryToCheck);
2489     Если (!PinsForCategory.IsEmpty())
2491       Записывает в PinDirection значение PinsForCategory[0]->GetDirection()
2492       Выходит из ближайшего цикла или switch — break;
2494     Вызывает CategoriesToCheck.Append(CurrentModelNode->GetSubPinCategories(CategoryToCheck))
2498 Если (PinDirection == ERigVMPinDirection::Invalid)
2500   Завершает вызов без значения
2503 Вызывает IdentifierToInfoIndex.Add(PinInfo.Identifier, PinInfos.Add(PinInfo))
2506 Объявляет — TSharedPtr<SHorizontalBox> FullPinHorizontalRowWidget = PinWidgetForExpander->GetFullPinHorizontalRowWidget().Pin();
2507 Если (FullPinHorizontalRowWidget.IsValid())
2510   Объявляет — const float DepthIndentation = 12.f * float(PinInfo.Depth + (PinInfo.bHasChildren ? 0 : 1));
2511   Объявляет — const float LeftIndentation = bPinWidgetForExpanderLeft ? DepthIndentation : 0.f;
2512   Объявляет — const float RightIndentation = bPinWidgetForExpanderLeft ? 0.f : DepthIndentation;
2513   Объявляет — const FMargin LineIndentation = FMargin(RightIndentation, 0, LeftIndentation, 0);
2515   Объявляет — static const TSharedRef<FTagMetaData> ExpanderButtonMetadata = MakeShared<FTagMetaData>(TEXT("SRigVMGraphNode.ExpanderButton"));
2518   Объявляет — int32 ExpanderSlotIndex = INDEX_NONE;
2519   Объявляет — int32 PaddedSlotIndex = INDEX_NONE;
2521   Цикл — for(int32 SlotIndex=0; SlotIndex<FullPinHorizontalRowWidget->NumSlots(); SlotIndex++)
2523     Объявляет — const TSharedRef<SWidget> Widget = FullPinHorizontalRowWidget->GetSlot(SlotIndex).GetWidget();
2524     Объявляет — const TSharedPtr<FTagMetaData> Metadata = Widget->GetMetaData<FTagMetaData>();
2525     Если (Metadata.IsValid())
2527       Если (Metadata->Tag == ExpanderButtonMetadata->Tag)
2529         Записывает в ExpanderSlotIndex значение SlotIndex
2530         Выходит из ближайшего цикла или switch — break;
2536   Если (FullPinHorizontalRowWidget->IsValidSlotIndex(ExpanderSlotIndex))
2538     Объявляет — SHorizontalBox::FSlot& Slot = FullPinHorizontalRowWidget->GetSlot(ExpanderSlotIndex);
2539     Объявляет — const TSharedRef<SWidget> Widget = Slot.GetWidget();
2540     Вызывает Widget->RemoveMetaData(ExpanderButtonMetadata)
2541     Вызывает FullPinHorizontalRowWidget->RemoveSlot(Widget)
2542     Записывает в ExpanderSlotIndex значение INDEX_NONE
2545   Если (PinInfo.bHasChildren && ExpanderSlotIndex == INDEX_NONE)
2549     Если ( ( ( (PinDirection == ERigVMPinDirection::Input) || (PinDirection == ERigVMPinDirection::IO) ) && bPinWidgetForExpanderLeft ) || ( (PinDirection == ERigVMPinDirection::Output) && (!bPinWidgetForExpanderLeft) ) )
2564       Операция — FullPinHorizontalRowWidget->InsertSlot(bPinWidgetForExpanderLeft ? 1 : FullPinHorizontalRowWidget->GetChildren()->Num() - 1) .Padding(FMargin(0, 0, 0, 0)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked(this, &SRigVMGraphNode::OnExpanderArrowClicked, PinInfo.Index) .ToolTipText(LOCTEXT("ExpandSubPin", "Expand Pin")) [ SNew(SImage) .Image(this, &SRigVMGraphNode::GetExpanderImage, PinInfo.Index, bPinWidgetForExpanderLeft, false) .ColorAndOpacity(FSlateColor::UseForeground()) ] .AddMetaData(ExpanderButtonMetadata) ]
2588   Объявляет — const int32 SlotToAdjustIndex = bPinWidgetForExpanderLeft ? 0 : FullPinHorizontalRowWidget->NumSlots() - 1;
2589   Объявляет — SHorizontalBox::FSlot& Slot = FullPinHorizontalRowWidget->GetSlot(SlotToAdjustIndex);
2590   Вызывает Slot.SetPadding(LineIndentation)
```

<a id="sym-741496"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2623 · function

```
bool SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691102(const FRigVMTag& InTag)
```

Лямбда AST · строки 2623–2629

```
2622 Захват лямбды — [TagDisplayMode]
2624 Если (TagDisplayMode == ERigVMTagDisplayMode::DeprecationOnly)
2626   Возвращает InTag.bMarksSubjectAsInvalid
2628 Возвращает true
```

<a id="sym-741497"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2643 · function

```
EVisibility SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691202()
```

Лямбда AST · строки 2643–2653

```
2642 Захват лямбды — [WeakFunctionRefNode]
2644 Если (WeakFunctionRefNode.IsValid())
2646   Объявляет — const FRigVMVariant Variant = WeakFunctionRefNode->GetReferencedFunctionHeader().Variant;
2647   Если (!Variant.Tags.IsEmpty())
2649     Возвращает EVisibility::Visible
2652 Возвращает EVisibility::Collapsed
```

<a id="sym-741498"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2658 · function

```
TArray<FRigVMTag> SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691302()
```

Лямбда AST · строки 2658–2672

```
2657 Захват лямбды — [WeakFunctionRefNode, TagDisplayMode]
2659 Если (WeakFunctionRefNode.IsValid())
2661   Объявляет — const FRigVMVariant Variant = WeakFunctionRefNode->GetReferencedFunctionHeader().Variant;
2662   Если (TagDisplayMode == ERigVMTagDisplayMode::DeprecationOnly)
2664     Возвращает Variant.Tags.FilterByPredicate([TagDisplayMode](const FRigVMTag& InTag) -> bool { return InTag.bMarksSubjectAsInvalid; })
2669   Возвращает Variant.Tags
2671 Возвращает {}
```

<a id="sym-741499"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691302::__anonefb40b691402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2665 · function

```
bool SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691302::__anonefb40b691402(const FRigVMTag& InTag)
```

Лямбда AST · строки 2665–2667

```
2664 Захват лямбды — [TagDisplayMode]
2666 Возвращает InTag.bMarksSubjectAsInvalid
```

<a id="sym-741500"></a>

## SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2679 · function

```
SRigVMGraphNode::UpdatePinTreeView::__anonefb40b691502(URigVMPin* InModelPin, TSharedPtr<SHorizontalBox> InSlotLayout, const float InEmptySidePadding)
```

Лямбда AST · строки 2679–2705

```
2678 Захват лямбды — [this]
2681 Операция — InSlotLayout->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .Padding(PinWidgetSidePadding, TopPadding, InEmptySidePadding, 0.f) [ SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SRigVMGraphNode::HandleAddArrayElement, InModelPin->GetPinPath()) .IsEnabled(this, &SGraphNode::IsNodeEditable) .Cursor(EMouseCursor::Default) .Visibility(this, &SRigVMGraphNode::GetArrayPlusButtonVisibility, InModelPin) .ToolTipText(LOCTEXT("AddArrayElement", "Add Array Element")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ] ] ]
```

<a id="sym-741501"></a>

## SRigVMGraphNode::UpdatePinTreeView::FPinRowInfo::FPinRowInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2712 · function

```
SRigVMGraphNode::UpdatePinTreeView::FPinRowInfo::FPinRowInfo()
```

AST · строки 2712–2715

```
2713 Инициализирует — : InputPinInfo(INDEX_NONE) , OutputPinInfo(INDEX_NONE)
2715 Пустое тело функции.
```

<a id="sym-741502"></a>

## SRigVMGraphNode::GetPinDefaultValueOverrideState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2949 · function

```
ERigVMNodeDefaultValueOverrideState::Type SRigVMGraphNode::GetPinDefaultValueOverrideState() const
```

AST · строки 2949–2961

```
2951 Если (!CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
2953   Возвращает ERigVMNodeDefaultValueOverrideState::None
2956 Если (ModelNode.IsValid())
2958   Возвращает ModelNode.Get()->GetPinDefaultValueOverrideState()
2960 Возвращает ERigVMNodeDefaultValueOverrideState::None
```

<a id="sym-741503"></a>

## SRigVMGraphNode::IsCategoryPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2963 · function

```
bool SRigVMGraphNode::IsCategoryPin(const SGraphPin * InGraphPin) const
```

AST · строки 2963–2973

```
2965 Если (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
2967   Если (const UEdGraphPin* Pin = InGraphPin->GetPinObj())
2969     Возвращает RigVMEdGraphNode->CachedCategoryPins.Contains(Pin->GetName())
2972 Возвращает false
```

<a id="sym-741504"></a>

## SRigVMGraphNode::GetOverrideStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2975 · function

```
EOverrideWidgetStatus::Type SRigVMGraphNode::GetOverrideStatus() const
```

AST · строки 2975–2988

```
2977 Объявляет — const ERigVMNodeDefaultValueOverrideState::Type OverrideState = GetPinDefaultValueOverrideState();
2978 Если (OverrideState == ERigVMNodeDefaultValueOverrideState::None)
2980   Возвращает EOverrideWidgetStatus::None
2982 Если (OverrideState == ERigVMNodeDefaultValueOverrideState::SomePins)
2984   Возвращает EOverrideWidgetStatus::ChangedInside
2987 Возвращает EOverrideWidgetStatus::ChangedHere
```

<a id="sym-741505"></a>

## SRigVMGraphNode::GetPreviewHereColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 2990 · function

```
FSlateColor SRigVMGraphNode::GetPreviewHereColor() const
```

AST · строки 2990–3008

```
2992 Если (const URigVMNode* CurrentModelNode = ModelNode.Get())
2994   Если (CurrentModelNode->HasEarlyExitMarker())
2996     Возвращает FSlateColor(EStyleColor::AccentOrange)
2998   Иначе
2998     Если (CurrentModelNode->IsExcludedByEarlyExit())
3000       Возвращает FSlateColor(EStyleColor::SelectInactive)
3003 Если (bPreviewHereIndicatorHovered)
3005   Возвращает FSlateColor(EStyleColor::Hover)
3007 Возвращает FSlateColor::UseForeground()
```

<a id="sym-741506"></a>

## SRigVMGraphNode::CanReorderExposedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 3010 · function

```
int32 SRigVMGraphNode::CanReorderExposedPin(const URigVMPin * InPinToReorder,const URigVMPin * InTargetPin,EItemDropZone InDropZone)
```

AST · строки 3010–3061

```
3012 Если (!InPinToReorder || !InTargetPin || InPinToReorder == InTargetPin)
3014   Возвращает INDEX_NONE
3017 Вызывает check(InPinToReorder->IsRootPin())
3018 Вызывает check(InTargetPin->IsRootPin())
3019 Вызывает check(InPinToReorder->GetNode() == InTargetPin->GetNode())
3021 Объявляет — const URigVMFunctionInterfaceNode* InterfaceNode = Cast<URigVMFunctionInterfaceNode>(InPinToReorder->GetNode());
3022 Если (InterfaceNode == nullptr)
3024   Возвращает INDEX_NONE
3027 Объявляет — const URigVMPin* PinToReorder = InterfaceNode->FindReferencedPin(InPinToReorder);
3028 Объявляет — const URigVMPin* TargetPin = InterfaceNode->FindReferencedPin(InTargetPin);
3029 Если (PinToReorder == nullptr || TargetPin == nullptr)
3031   Возвращает INDEX_NONE
3034 Если (InDropZone == EItemDropZone::OntoItem)
3036   Записывает в InDropZone значение EItemDropZone::BelowItem
3039 Объявляет — int32 NewPinIndex = TargetPin->GetPinIndex();
3040 Если (InDropZone == EItemDropZone::BelowItem)
3042   Если (NewPinIndex < PinToReorder->GetPinIndex())
3044     Операция — NewPinIndex++
3047 Иначе
3047   Если (InDropZone == EItemDropZone::AboveItem)
3049     Если (NewPinIndex > PinToReorder->GetPinIndex())
3051       Операция — NewPinIndex--
3055 Если (PinToReorder->GetPinIndex() == NewPinIndex)
3057   Возвращает INDEX_NONE
3060 Возвращает NewPinIndex
```

<a id="sym-741507"></a>

## SRigVMGraphNode::OnReorderExposedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNode.cpp, строка 3063 · function

```
void SRigVMGraphNode::OnReorderExposedPin(const URigVMPin * InPinToReorder,const URigVMPin * InTargetPin,EItemDropZone InDropZone)
```

AST · строки 3063–3090

```
3065 Объявляет — const int32 NewPinIndex = CanReorderExposedPin(InPinToReorder, InTargetPin, InDropZone);
3066 Если (NewPinIndex == INDEX_NONE)
3068   Завершает вызов без значения
3071 Объявляет — const URigVMNode* InterfaceNode = ModelNode.Get();
3072 Если (!InterfaceNode)
3074   Завершает вызов без значения
3077 Объявляет — URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode);
3078 Если (RigVMEdGraphNode == nullptr)
3080   Завершает вызов без значения
3083 Объявляет — URigVMController* Controller = RigVMEdGraphNode->GetController();
3084 Если (Controller == nullptr)
3086   Завершает вызов без значения
3089 Операция — (void)Controller->SetExposedPinIndex(InPinToReorder->GetFName(), NewPinIndex)
```

<a id="sym-741508"></a>

## SRigVMGraphNodeComment::SRigVMGraphNodeComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 19 · function

```
SRigVMGraphNodeComment::SRigVMGraphNodeComment()
```

AST · строки 19–24

```
20 Инициализирует — : SGraphNodeComment() , CachedNodeCommentColor(FLinearColor(-1.f, -1.f, -1.f, -1.f)) , CachedColorBubble(INDEX_NONE)
23 Пустое тело функции.
```

<a id="sym-741509"></a>

## SRigVMGraphNodeComment::OnMouseButtonUp

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 26 · function

```
FReply SRigVMGraphNodeComment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 26–62

```
28 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && bUserIsDragging)
33   Записывает в UserSize.X значение FMath::RoundToFloat(UserSize.X)
34   Записывает в UserSize.Y значение FMath::RoundToFloat(UserSize.Y)
36   Вызывает GetNodeObj()->ResizeNode(UserSize)
38   Если (GraphNode)
40     Объявляет — UEdGraphNode_Comment* CommentNode = CastChecked<UEdGraphNode_Comment>(GraphNode);
41     Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(CommentNode->GetOuter()))
43       Если (FRigVMEditorAssetInterfacePtr Blueprint = Graph->GetOuter())
45         Объявляет — FVector2D Position(CommentNode->NodePosX, CommentNode->NodePosY);
46         Объявляет — FVector2D Size(CommentNode->NodeWidth, CommentNode->NodeHeight);
47         Если (URigVMController* Controller = Blueprint->GetController(Graph))
49           Вызывает Controller->OpenUndoBracket(TEXT("Resize Comment Box"))
50           Вызывает Controller->SetNodePositionByName(CommentNode->GetFName(), Position, true, false, true)
51           Вызывает Controller->SetNodeSizeByName(CommentNode->GetFName(), Size, true, false, true)
52           Вызывает Controller->CloseUndoBracket()
61 Возвращает SGraphNodeComment::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-741510"></a>

## SRigVMGraphNodeComment::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 64 · function

```
void SRigVMGraphNodeComment::EndUserInteraction() const
```

AST · строки 64–82

```
66 Ветка препроцессора — #if WITH_EDITOR
67   Если (GEditor)
69     Вызывает GEditor->CancelTransaction(0)
73 Если (GraphNode)
75   Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
77     Вызывает RigSchema->EndGraphNodeInteraction(GraphNode)
81 Вызывает SGraphNodeComment::EndUserInteraction()
```

<a id="sym-741511"></a>

## SRigVMGraphNodeComment::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 84 · function

```
void SRigVMGraphNodeComment::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 84–144

```
87 Если (GraphNode)
89   Объявляет — UEdGraphNode_Comment* CommentNode = CastChecked<UEdGraphNode_Comment>(GraphNode);
91   Если (CachedColorBubble == INDEX_NONE)
93     Записывает в CachedColorBubble значение (int8) CommentNode->bColorCommentBubble
96   Объявляет — const FString CurrentCommentTitle = GetNodeComment();
97   Объявляет — const int32 CurrentCommentFontSize = CommentNode->GetFontSize();
98   Объявляет — const bool CurrentCommentBubbleVisible = CommentNode->bCommentBubbleVisible;
99   Объявляет — const bool CurrentCommentColorBubble = CommentNode->bColorCommentBubble;
100   Если (CurrentCommentTitle != CachedCommentTitle || CurrentCommentFontSize != CachedFontSize || CurrentCommentBubbleVisible != bCachedBubbleVisibility || CurrentCommentColorBubble != (bool) CachedColorBubble)
105     Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(CommentNode->GetOuter()))
107       Если (FRigVMEditorAssetInterfacePtr Blueprint = Graph->GetOuter())
109         Если (URigVMController* Controller = Blueprint->GetController(Graph))
111           Вызывает Controller->SetCommentTextByName(CommentNode->GetFName(), CurrentCommentTitle, CurrentCommentFontSize, CurrentCommentBubbleVisible, CurrentCommentColorBubble, true, true)
112           Записывает в CachedColorBubble значение (int8) CurrentCommentColorBubble
118   Если (CachedNodeCommentColor.R < -SMALL_NUMBER)
120     Записывает в CachedNodeCommentColor значение CommentNode->CommentColor
122   Иначе
124     Объявляет — FLinearColor CurrentNodeCommentColor = CommentNode->CommentColor;
125     Если (!FVector4(CachedNodeCommentColor - CurrentNodeCommentColor).IsNearlyZero3())
127       Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(CommentNode->GetOuter()))
129         Если (FRigVMEditorAssetInterfacePtr Blueprint = Graph->GetOuter())
131           Если (URigVMController* Controller = Blueprint->GetController(Graph))
134             Вызывает Controller->SetNodeColorByName(GraphNode->GetFName(), CurrentNodeCommentColor, false, true)
135             Записывает в CachedNodeCommentColor значение CurrentNodeCommentColor
143 Вызывает SGraphNodeComment::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-741512"></a>

## SRigVMGraphNodeComment::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 146 · function

```
void SRigVMGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 146–180

```
148 Если (!NodeFilter.Find(SharedThis(this)))
150   Если (GraphNode && !RequiresSecondPassLayout())
152     Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
154       Объявляет — const FVector2f CommentOldPosition = UE::Slate::CastToVector2f(RigSchema->GetNodePositionAtStartOfInteraction(GraphNode));
155       Объявляет — const FVector2f Delta = NewPosition - CommentOldPosition;
157       Объявляет — TArray<UEdGraphNode*> NodesToMove = URigVMEdGraphSchema::GetNodesToMoveForNode(GraphNode);
158       Перебор — for(UEdGraphNode* NodeToMove : NodesToMove)
161         Если (NodeToMove->IsSelected())
163           Переходит к следующей итерации — continue;
166         Объявляет — const FVector2f OldPosition = UE::Slate::CastToVector2f(RigSchema->GetNodePositionAtStartOfInteraction(NodeToMove));
169         Объявляет — FModifierKeysState KeysState = FSlateApplication::Get().GetModifierKeys();
171         Если ((NodeToMove == GraphNode) || (IsNodeUnderComment(CommentOldPosition, OldPosition) && !KeysState.IsShiftDown()))
173           Объявляет — const FVector2f AccumulatedPosition = OldPosition + Delta;
174           Вызывает RigSchema->SetNodePosition(NodeToMove, FVector2D(AccumulatedPosition), false)
```

<a id="sym-741513"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 207 · function

```
bool SRigVMGraphNodeComment::IsNodeUnderComment(UEdGraphNode_Comment * InCommentNode,const TSharedRef<SGraphNode> InNodeWidget) const
```

AST · строки 207–210

```
209 Возвращает IsNodeUnderComment(InNodeWidget->GetPosition2f())
```

<a id="sym-741514"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 213 · function

```
bool SRigVMGraphNodeComment::IsNodeUnderComment(UEdGraphNode * InNode) const
```

AST · строки 213–216

```
215 Возвращает IsNodeUnderComment(FVector2f(static_cast<float>(InNode->NodePosX), static_cast<float>(InNode->NodePosY)))
```

<a id="sym-741515"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 218 · function

```
bool SRigVMGraphNodeComment::IsNodeUnderComment(const FVector2f & InNodePosition) const
```

AST · строки 218–221

```
220 Возвращает IsNodeUnderComment(GetPosition2f(), InNodePosition)
```

<a id="sym-741516"></a>

## SRigVMGraphNodeComment::IsNodeUnderComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeComment.cpp, строка 223 · function

```
bool SRigVMGraphNodeComment::IsNodeUnderComment(const FVector2f & InCommentPosition,const FVector2f & InNodePosition) const
```

AST · строки 223–229

```
225 Объявляет — const FVector2f NodeSize = GetDesiredSize();
226 Объявляет — const FSlateRect CommentRect(InCommentPosition.X, InCommentPosition.Y, InCommentPosition.X + NodeSize.X, InCommentPosition.Y + NodeSize.Y);
228 Возвращает CommentRect.ContainsPoint(InNodePosition)
```

<a id="sym-741517"></a>

## SRigVMGraphPinKnot::OnPinMouseDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 23 · function

```
FReply SRigVMGraphPinKnot::OnPinMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 23–81

```
26 Объявляет — const UEdGraphNode* OwningNode = GraphPinObj ? GraphPinObj->GetOwningNode() : nullptr;
27 Объявляет — const URigVMEdGraph* RigEdGraph = OwningNode ? Cast<URigVMEdGraph>(OwningNode->GetGraph()) : nullptr;
28 Объявляет — const URigVMGraph* RigGraph = RigEdGraph ? RigEdGraph->GetModel() : nullptr;
29 Объявляет — const IRigVMClientHost* ClientHost = RigGraph ? RigGraph->GetImplementingOuter<IRigVMClientHost>() : nullptr;
30 Объявляет — const UClass* SettingsClass = ClientHost ? ClientHost->GetRigVMEditorSettingsClass() : URigVMEditorSettings::StaticClass();
31 Объявляет — const bool bDirectRerouteNodeEditing = GetDefault<URigVMEditorSettings>(SettingsClass)->bDirectRerouteNodeEditing;
32 Если (!bDirectRerouteNodeEditing)
34   Возвращает SGraphPinKnot::OnPinMouseDown(SenderGeometry, MouseEvent)
37 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && GraphPinObj && !GraphPinObj->bNotConnectable && IsEditingEnabled())
42   Если (MouseEvent.IsControlDown())
45     Возвращает SGraphPin::OnPinMouseDown(SenderGeometry, MouseEvent)
47   Если (MouseEvent.GetModifierKeys().AnyModifiersDown())
50     Возвращает SGraphPinKnot::OnPinMouseDown(SenderGeometry, MouseEvent)
53   Объявляет — const bool bFullyConnected = [this]() -> bool { const UEdGraphNode* OwningNode = GraphPinObj ? GraphPinObj->GetOwningNode() : nullptr; if (!OwningNode) { return false; } for (const UEdGraphPin* SiblingPin : OwningNode->Pins) { if (!SiblingPin || SiblingPin->LinkedTo.IsEmpty()) { return false; } } return true; }();
70   Если (!bFullyConnected)
73     Возвращает SGraphPin::OnPinMouseDown(SenderGeometry, MouseEvent)
77   Возвращает FReply::Unhandled()
80 Возвращает SGraphPinKnot::OnPinMouseDown(SenderGeometry, MouseEvent)
```

<a id="sym-741518"></a>

## SRigVMGraphPinKnot::OnPinMouseDown::__anon887178850102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 54 · function

```
bool SRigVMGraphPinKnot::OnPinMouseDown::__anon887178850102()
```

Лямбда AST · строки 54–68

```
53 Захват лямбды — [this]
55 Объявляет — const UEdGraphNode* OwningNode = GraphPinObj ? GraphPinObj->GetOwningNode() : nullptr;
56 Если (!OwningNode)
58   Возвращает false
60 Перебор — for (const UEdGraphPin* SiblingPin : OwningNode->Pins)
62   Если (!SiblingPin || SiblingPin->LinkedTo.IsEmpty())
64     Возвращает false
67 Возвращает true
```

<a id="sym-741519"></a>

## SRigVMGraphNodeKnot::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 84 · function

```
void SRigVMGraphNodeKnot::Construct(const FArguments & InArgs,UEdGraphNode * InKnot)
```

AST · строки 84–92

```
86 Вызывает SGraphNodeKnot::Construct(SGraphNodeKnot::FArguments(), InKnot)
88 Если (URigVMEdGraphNode* CRNode = Cast<URigVMEdGraphNode>(InKnot))
90   Вызывает CRNode->OnNodeBeginRemoval().AddSP(this, &SRigVMGraphNodeKnot::HandleNodeBeginRemoval)
```

<a id="sym-741520"></a>

## SRigVMGraphNodeKnot::EndUserInteraction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 94 · function

```
void SRigVMGraphNodeKnot::EndUserInteraction() const
```

AST · строки 94–112

```
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (GEditor)
99     Вызывает GEditor->CancelTransaction(0)
103 Если (GraphNode)
105   Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
107     Вызывает RigSchema->EndGraphNodeInteraction(GraphNode)
111 Вызывает SGraphNodeKnot::EndUserInteraction()
```

<a id="sym-741521"></a>

## SRigVMGraphNodeKnot::MoveTo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 114 · function

```
void SRigVMGraphNodeKnot::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 114–126

```
116 Если (!NodeFilter.Find(SharedThis(this)))
118   Если (GraphNode && !RequiresSecondPassLayout())
120     Если (const URigVMEdGraphSchema* RigSchema = Cast<URigVMEdGraphSchema>(GraphNode->GetSchema()))
122       Вызывает RigSchema->SetNodePosition(GraphNode, FVector2D(NewPosition), false)
```

<a id="sym-741522"></a>

## SRigVMGraphNodeKnot::HandleNodeBeginRemoval

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 128 · function

```
void SRigVMGraphNodeKnot::HandleNodeBeginRemoval()
```

AST · строки 128–148

```
130 Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GraphNode))
132   Вызывает RigNode->OnNodeBeginRemoval().RemoveAll(this)
135 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: InputPins)
137   Вызывает GraphPin->SetPinObj(nullptr)
139 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: OutputPins)
141   Вызывает GraphPin->SetPinObj(nullptr)
144 Вызывает InputPins.Reset()
145 Вызывает OutputPins.Reset()
147 Вызывает InvalidateGraphData()
```

<a id="sym-741523"></a>

## SRigVMGraphNodeKnot::CreatePinWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 150 · function

```
TSharedPtr<SGraphPin> SRigVMGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SRigVMGraphPinKnot, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает SNew(SRigVMGraphPinKnot, Pin)
```

<a id="sym-741524"></a>

## SRigVMGraphNodeKnot::UpdateGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphNodeKnot.cpp, строка 155 · function

```
void SRigVMGraphNodeKnot::UpdateGraphNode()
```

AST · строки 155–164

```
157 Вызывает SGraphNodeKnot::UpdateGraphNode()
159 Если (!SWidget::GetToolTip().IsValid())
161   Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip( TAttribute< FText >( this, &SGraphNode::GetNodeTooltip ), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() );
162   Вызывает SetToolTip(DefaultToolTip)
```

<a id="sym-741525"></a>

## SRigVMGraphPinCategory::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCategory.cpp, строка 9 · function

```
void SRigVMGraphPinCategory::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 9–12

```
11 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741526"></a>

## SRigVMGraphPinCategory::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCategory.cpp, строка 14 · function

```
FReply SRigVMGraphPinCategory::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 14–37

```
16 Если (const UEdGraphPin* EdGraphPin = GraphPinObj)
18   Если (const URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(EdGraphPin->GetOwningNode()))
20     Если (URigVMController* Controller = EdGraphNode->GetController())
22       Если (const URigVMGraph* Model = Controller->GetGraph())
24         Если (const URigVMNode* Node = Model->FindNodeByName(EdGraphNode->GetFName()))
26           Объявляет — const bool bIsExpanded = Node->IsPinCategoryExpanded(EdGraphPin->GetName());
27           Если (Controller->SetPinCategoryExpansion(Node->GetFName(), EdGraphPin->GetName(), !bIsExpanded))
29             Возвращает FReply::Handled()
36 Возвращает SGraphPin::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-741527"></a>

## SRigVMGraphPinCategory::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCategory.cpp, строка 39 · function

```
TSharedRef<SWidget> SRigVMGraphPinCategory::GetDefaultValueWidget()
```

AST · строки 39–42

```
41 Возвращает SNullWidget::NullWidget
```

<a id="sym-741528"></a>

## SRigVMGraphPinCurveFloat::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 17 · function

```
void SRigVMGraphPinCurveFloat::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 17–20

```
19 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741529"></a>

## SRigVMGraphPinCurveFloat::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 22 · function

```
TSharedRef<SWidget> SRigVMGraphPinCurveFloat::GetDefaultValueWidget()
```

AST · строки 22–47

```
24 Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(GraphPinObj->GetOwningNode()->GetGraph());
27 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .MinDesiredWidth(360.f) .MaxDesiredWidth(400.f) .MinDesiredHeight(175.f) .MaxDesiredHeight(300.f) [ SAssignNew(CurveEditor, SCurveEditor) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .ViewMinInput(0.f) .ViewMaxInput(1.f) .ViewMinOutput(0.f) .ViewMaxOutput(1.f) .TimelineLength(1.f) .DesiredSize(FVector2D(360, 200)) .HideUI(true) ];
44 Вызывает CurveEditor->SetCurveOwner(this)
46 Возвращает Widget
```

<a id="sym-741530"></a>

## SRigVMGraphPinCurveFloat::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 49 · function

```
void SRigVMGraphPinCurveFloat::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 49–53

```
51 Вызывает UpdateAndGetCurve()
52 Вызывает SGraphPin::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-741531"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FRichCurveEditInfoConst> SRigVMGraphPinCurveFloat::GetCurves() const
```

AST · строки 56–61

```
58 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
59 Вызывает Curves.Add(Curve.GetRichCurveConst())
60 Возвращает Curves
```

<a id="sym-741532"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 64 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SRigVMGraphPinCurveFloat::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 64–67

```
66 Вызывает Curves.Add(Curve.GetRichCurveConst())
```

<a id="sym-741533"></a>

## SRigVMGraphPinCurveFloat::GetCurves

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 69 · function

```
TArray<FRichCurveEditInfo> SRigVMGraphPinCurveFloat::GetCurves()
```

AST · строки 69–74

```
71 Объявляет — TArray<FRichCurveEditInfo> Curves;
72 Вызывает Curves.Add(UpdateAndGetCurve().GetRichCurve())
73 Возвращает Curves
```

<a id="sym-741534"></a>

## SRigVMGraphPinCurveFloat::UpdateAndGetCurve

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 76 · function

```
FRuntimeFloatCurve & SRigVMGraphPinCurveFloat::UpdateAndGetCurve()
```

Границы Ctags · строки 76–90

```
78 Если (UEdGraphPin* Pin = GetPinObj())
80   Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Pin->GetOwningNode()))
82     Если (URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(Pin->GetName()))
84       Объявляет — FString TextToImport = ModelPin->GetDefaultValue();
85       Вызывает FRuntimeFloatCurve::StaticStruct()->ImportText(*TextToImport, &Curve, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRuntimeFloatCurve::StaticStruct()->GetName(), true)
89 Возвращает Curve
```

<a id="sym-741535"></a>

## SRigVMGraphPinCurveFloat::ModifyOwner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 93 · function

```
void SRigVMGraphPinCurveFloat::ModifyOwner()
```

AST · строки 93–99

```
95 Если (UEdGraphPin* Pin = GetPinObj())
97   Вызывает Pin->Modify()
```

<a id="sym-741536"></a>

## SRigVMGraphPinCurveFloat::GetOwners

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 101 · function

```
TArray<const UObject * > SRigVMGraphPinCurveFloat::GetOwners() const
```

AST · строки 101–112

```
103 Объявляет — TArray<const UObject*> Owners;
104 Если (UEdGraphPin* Pin = GetPinObj())
106   Если (UEdGraphNode* Node = Pin->GetOwningNode())
108     Вызывает Owners.Add(Node)
111 Возвращает Owners
```

<a id="sym-741537"></a>

## SRigVMGraphPinCurveFloat::MakeTransactional

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 114 · function

```
void SRigVMGraphPinCurveFloat::MakeTransactional()
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-741538"></a>

## SRigVMGraphPinCurveFloat::IsValidCurve

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 118 · function

```
bool SRigVMGraphPinCurveFloat::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 118–142

```
120 Если (UEdGraphPin* Pin = GetPinObj())
122   Если (URigVMEdGraphNode* Node = Cast<URigVMEdGraphNode>(Pin->GetOwningNode()))
124     Если (URigVMUnitNode* StructModelNode = Cast<URigVMUnitNode>(Node->GetModelNode()))
126       Объявляет — FString NodeName, PropertyName;
127       Вызывает Pin->PinName.ToString().Split(TEXT("."), &NodeName, &PropertyName)
129       Если (FProperty* CurveProperty = StructModelNode->GetScriptStruct()->FindPropertyByName(*PropertyName))
131         Возвращает true
134     Иначе
137       Возвращает true
141 Возвращает false
```

<a id="sym-741539"></a>

## SRigVMGraphPinCurveFloat::OnCurveChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinCurveFloat.cpp, строка 144 · function

```
void SRigVMGraphPinCurveFloat::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 144–157

```
146 Если (UEdGraphPin* Pin = GetPinObj())
148   Если (URigVMEdGraphNode* Node = Cast<URigVMEdGraphNode>(Pin->GetOwningNode()))
150     Объявляет — FString ExportedText;
151     Объявляет — FRuntimeFloatCurve DefaultCurve;
152     Вызывает FRuntimeFloatCurve::StaticStruct()->ExportText(ExportedText, &Curve, &DefaultCurve, nullptr, EPropertyPortFlags::PPF_None, nullptr, true)
153     Вызывает Node->GetController()->SetPinDefaultValue(Pin->GetName(), ExportedText, true, true, true)
156 Вызывает ModifyOwner()
```

<a id="sym-741540"></a>

## SRigVMGraphPinEditableNameValueWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 8 · function

```
void SRigVMGraphPinEditableNameValueWidget::Construct(const FArguments & InArgs)
```

AST · строки 8–78

```
10 Записывает в this->OnComboBoxOpening значение InArgs._OnComboBoxOpening
11 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
12 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
14 Записывает в OptionsSource значение InArgs._OptionsSource
15 Записывает в CustomScrollbar значение InArgs._CustomScrollbar
17 Объявляет — TSharedRef<SWidget> ComboBoxMenuContent = SNew(SBox) .MaxDesiredHeight(InArgs._MaxListHeight) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(this->SearchField, SEditableTextBox) .HintText(LOCTEXT("SearchOrRename", "Search / Rename")) .OnTextChanged(this, &SRigVMGraphPinEditableNameValueWidget::OnSearchTextChanged) .OnTextCommitted(this, &SRigVMGraphPinEditableNameValueWidget::OnSearchTextCommitted) ] + SVerticalBox::Slot() [ SAssignNew(this->ComboListView, SComboListType) .ListItemsSource(OptionsSource) .OnGenerateRow(this, &SRigVMGraphPinEditableNameValueWidget::GenerateMenuItemRow) .OnSelectionChanged(this, &SRigVMGraphPinEditableNameValueWidget::OnSelectionChanged_Internal) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(InArgs._CustomScrollbar) ] ];
44 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
45 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
47   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SRigVMGraphPinEditableNameValueWidget", "ContentWarning", "No Content Provided")) .ColorAndOpacity(FLinearColor::Red)
53 Вызывает SComboButton::Construct(SComboButton::FArguments() .Method(InArgs._Method) .ButtonContent() [ ButtonContent.ToSharedRef() ] .MenuContent() [ ComboBoxMenuContent ] .HasDownArrow(InArgs._HasDownArrow) .ContentPadding(InArgs._ContentPadding) .OnMenuOpenChanged(this, &SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged) .IsFocusable(true) )
68 Вызывает SetMenuContentWidgetToFocus(ComboListView)
72 Записывает в SelectedItem значение InArgs._InitiallySelectedItem
73 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
75   Вызывает ComboListView->Private_SetItemSelection(SelectedItem, true)
```

<a id="sym-741541"></a>

## SRigVMGraphPinEditableNameValueWidget::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 80 · function

```
void SRigVMGraphPinEditableNameValueWidget::ClearSelection()
```

Передаёт управление ComboListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает ComboListView->ClearSelection()
```

<a id="sym-741542"></a>

## SRigVMGraphPinEditableNameValueWidget::SetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 85 · function

```
void SRigVMGraphPinEditableNameValueWidget::SetSelectedItem(TSharedPtr<FString> InSelectedItem)
```

AST · строки 85–95

```
87 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(InSelectedItem))
89   Вызывает ComboListView->SetSelection(InSelectedItem)
91 Иначе
93   Вызывает ComboListView->ClearSelection()
```

<a id="sym-741543"></a>

## SRigVMGraphPinEditableNameValueWidget::GetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 97 · function

```
TSharedPtr<FString> SRigVMGraphPinEditableNameValueWidget::GetSelectedItem()
```

AST · строки 97–100

```
99 Возвращает SelectedItem
```

<a id="sym-741544"></a>

## SRigVMGraphPinEditableNameValueWidget::RefreshOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 102 · function

```
void SRigVMGraphPinEditableNameValueWidget::RefreshOptions()
```

AST · строки 102–108

```
104 Если (!ComboListView->IsPendingRefresh())
106   Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-741545"></a>

## SRigVMGraphPinEditableNameValueWidget::GenerateMenuItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 110 · function

```
TSharedRef<ITableRow> SRigVMGraphPinEditableNameValueWidget::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 110–137

```
112 Если (OnGenerateWidget.IsBound())
114   Объявляет — FString SearchToken = SearchField->GetText().ToString().ToLower();
115   Объявляет — EVisibility WidgetVisibility = EVisibility::Visible;
116   Если (!SearchToken.IsEmpty())
118     Если (InItem->ToLower().Find(SearchToken) < 0)
120       Записывает в WidgetVisibility значение EVisibility::Collapsed
123   Возвращает SNew(SComboRow<TSharedPtr<FString>>, OwnerTable) .Visibility(WidgetVisibility) [ OnGenerateWidget.Execute(InItem) ]
129 Иначе
131   Возвращает SNew(SComboRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock).Text(NSLOCTEXT("SlateCore", "ComboBoxMissingOnGenerateWidgetMethod", "Please provide a .OnGenerateWidget() handler.")) ]
```

<a id="sym-741546"></a>

## SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 139 · function

```
void SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged(bool bOpen)
```

AST · строки 139–163

```
141 Если (bOpen == false)
143   Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
146     Вызывает ComboListView->SetSelection(SelectedItem, ESelectInfo::OnNavigation)
147     Вызывает ComboListView->RequestScrollIntoView(SelectedItem, 0)
151   Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { if (FSlateApplication::Get().HasUserFocusedDescendants(AsShared(), User.GetUserIndex())) { FSlateApplication::Get().SetUserFocus(User.GetUserIndex(), AsShared(), EFocusCause::SetDirectly); } })
159 Иначе
161   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct))
```

<a id="sym-741547"></a>

## SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged::__anonc520ffe60102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 151 · function

```
SRigVMGraphPinEditableNameValueWidget::OnMenuOpenChanged::__anonc520ffe60102(FSlateUser& User)
```

Лямбда AST · строки 151–156

```
151 Захват лямбды — [&]
152 Если (FSlateApplication::Get().HasUserFocusedDescendants(AsShared(), User.GetUserIndex()))
154   Вызывает FSlateApplication::Get().SetUserFocus(User.GetUserIndex(), AsShared(), EFocusCause::SetDirectly)
```

<a id="sym-741548"></a>

## SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 165 · function

```
EActiveTimerReturnType SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 165–184

```
167 Если (SearchField.IsValid())
169   Объявляет — bool bSucceeded = false;
170   Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { if (FSlateApplication::Get().SetUserFocus(User.GetUserIndex(), SearchField->AsShared(), EFocusCause::SetDirectly)) { bSucceeded = true; } })
177   Если (bSucceeded)
179     Возвращает EActiveTimerReturnType::Stop
183 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-741549"></a>

## SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct::__anonc520ffe60202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 170 · function

```
SRigVMGraphPinEditableNameValueWidget::SetFocusPostConstruct::__anonc520ffe60202(FSlateUser& User)
```

Лямбда AST · строки 170–175

```
170 Захват лямбды — [&]
171 Если (FSlateApplication::Get().SetUserFocus(User.GetUserIndex(), SearchField->AsShared(), EFocusCause::SetDirectly))
173   Записывает в bSucceeded значение true
```

<a id="sym-741550"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSelectionChanged_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 186 · function

```
void SRigVMGraphPinEditableNameValueWidget::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 186–200

```
189 Если (SelectInfo != ESelectInfo::OnNavigation)
192   Если (ProposedSelection != SelectedItem)
194     Записывает в SelectedItem значение ProposedSelection
195     Вызывает OnSelectionChanged.ExecuteIfBound(ProposedSelection, SelectInfo)
198   Вызывает this->SetIsOpen(false)
```

<a id="sym-741551"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 202 · function

```
void SRigVMGraphPinEditableNameValueWidget::OnSearchTextChanged(const FText & ChangedText)
```

AST · строки 202–228

```
204 Объявляет — FString SearchToken = ChangedText.ToString().ToLower();
205 Цикл — for (int32 i = 0; i < OptionsSource->Num(); i++)
207   Объявляет — TSharedPtr<ITableRow> Row = ComboListView->WidgetFromItem((*OptionsSource)[i]);
208   Если (Row)
210     Если (SearchToken.IsEmpty())
212       Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
214     Иначе
214       Если ((*OptionsSource)[i]->ToLower().Find(SearchToken) >= 0)
216         Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
218       Иначе
220         Вызывает Row->AsWidget()->SetVisibility(EVisibility::Collapsed)
225 Вызывает ComboListView->RequestListRefresh()
227 Записывает в SelectedItem значение TSharedPtr< FString >()
```

<a id="sym-741552"></a>

## SRigVMGraphPinEditableNameValueWidget::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 230 · function

```
void SRigVMGraphPinEditableNameValueWidget::OnSearchTextCommitted(const FText & ChangedText,ETextCommit::Type CommitType)
```

AST · строки 230–237

```
232 Если (CommitType == ETextCommit::OnEnter)
234   Объявляет — TSharedPtr<FString> ProposedSelection = MakeShared<FString>(ChangedText.ToString());
235   Вызывает OnSelectionChanged_Internal(ProposedSelection, ESelectInfo::OnKeyPress)
```

<a id="sym-741553"></a>

## SRigVMGraphPinEditableNameValueWidget::OnButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEditableNameValueWidget.cpp, строка 239 · function

```
FReply SRigVMGraphPinEditableNameValueWidget::OnButtonClicked()
```

AST · строки 239–258

```
242 Если (this->IsOpen())
245   Объявляет — TArray<TSharedPtr<FString>> SelectedItems = ComboListView->GetSelectedItems();
246   Если (SelectedItems.Num() > 0)
248     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
251 Иначе
253   Вызывает SearchField->SetText(FText::GetEmpty())
254   Вызывает OnComboBoxOpening.ExecuteIfBound()
257 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-741554"></a>

## SRigVMEnumPicker::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 14 · function

```
void SRigVMEnumPicker::Construct(const FArguments & InArgs)
```

AST · строки 14–48

```
16 Записывает в OnEnumChangedDelegate значение InArgs._OnEnumChanged
17 Записывает в bIsEnabled значение InArgs._IsEnabled
18 Записывает в GetCurrentEnumDelegate значение InArgs._GetCurrentEnum
20 Вызывает PopulateEnumOptions()
22 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(150.f) .MaxDesiredWidth(400.f) [ SNew(SSearchableComboBox) .OptionsSource(&EnumOptions) .OnSelectionChanged(this, &SRigVMEnumPicker::HandleControlEnumChanged) .OnGenerateWidget(this, &SRigVMEnumPicker::OnGetEnumNameWidget) .Content() [ SNew(STextBlock) .Text_Lambda([this]() -> FText { const UEnum* ControlEnum = GetCurrentEnum(); if (ControlEnum) { return FText::FromName(ControlEnum->GetFName()); } return FText(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-741555"></a>

## SRigVMEnumPicker::Construct::__anon484e845d0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 36 · function

```
FText SRigVMEnumPicker::Construct::__anon484e845d0102()
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [this]
37 Объявляет — const UEnum* ControlEnum = GetCurrentEnum();
38 Если (ControlEnum)
40   Возвращает FText::FromName(ControlEnum->GetFName())
42 Возвращает FText()
```

<a id="sym-741556"></a>

## SRigVMEnumPicker::OnGetEnumNameWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 50 · function

```
TSharedRef<SWidget> SRigVMEnumPicker::OnGetEnumNameWidget(TSharedPtr<FString> InItem)
```

AST · строки 50–66

```
52 Если (InItem.IsValid())
54   Объявляет — UEnum* Enum = FindObject<UEnum>(nullptr, **InItem.Get(), EFindObjectFlags::None);
55   Если (Enum)
57     Возвращает SNew(STextBlock) .Text(FText::FromString(Enum->GetName())) .ToolTip(FSlateApplication::Get().MakeToolTip(FText::FromString(Enum->GetPathName()))) .Font(IDetailLayoutBuilder::GetDetailFont())
63 Возвращает SNew(STextBlock) .Text(FText::FromString(TEXT("None"))) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-741557"></a>

## SRigVMEnumPicker::PopulateEnumOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 68 · function

```
void SRigVMEnumPicker::PopulateEnumOptions()
```

AST · строки 68–93

```
70 Вызывает EnumOptions.Reset()
71 Вызывает EnumOptions.Add(MakeShareable(new FString(TEXT("None"))))
72 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
74   Объявляет — UEnum* Enum = *EnumIt;
76   Если (Enum->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed) || !Enum->HasAllFlags(RF_Public))
78     Переходит к следующей итерации — continue;
82   Если (!Enum->IsAsset())
85     Если (!Enum->HasMetaData(TEXT("RigVMTypeAllowed")))
87       Переходит к следующей итерации — continue;
91   Вызывает EnumOptions.Add(MakeShareable(new FString(Enum->GetPathName())))
```

<a id="sym-741558"></a>

## SRigVMGraphPinEnumPicker::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 95 · function

```
void SRigVMGraphPinEnumPicker::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 95–99

```
97 Записывает в ModelPin значение InArgs._ModelPin
98 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741559"></a>

## SRigVMGraphPinEnumPicker::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 101 · function

```
TSharedRef<SWidget> SRigVMGraphPinEnumPicker::GetDefaultValueWidget()
```

AST · строки 101–115

```
103 Возвращает SNew(SRigVMEnumPicker) .GetCurrentEnum_Lambda([this]() { UEnum* ControlEnum = nullptr; if (ModelPin) { const FString& Path = ModelPin->GetDefaultValue(); ControlEnum = FindObject<UEnum>(nullptr, *Path, EFindObjectFlags::None); } return ControlEnum; }) .OnEnumChanged(this, &SRigVMGraphPinEnumPicker::HandleControlEnumChanged)
```

<a id="sym-741560"></a>

## SRigVMGraphPinEnumPicker::GetDefaultValueWidget::__anon484e845d0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 105 · function

```
SRigVMGraphPinEnumPicker::GetDefaultValueWidget::__anon484e845d0202()
```

Лямбда AST · строки 105–113

```
104 Захват лямбды — [this]
106 Объявляет — UEnum* ControlEnum = nullptr;
107 Если (ModelPin)
109   Объявляет — const FString& Path = ModelPin->GetDefaultValue();
110   Записывает в ControlEnum значение FindObject<UEnum>(nullptr, *Path, EFindObjectFlags::None)
112 Возвращает ControlEnum
```

<a id="sym-741561"></a>

## SRigVMGraphPinEnumPicker::HandleControlEnumChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinEnumPicker.cpp, строка 117 · function

```
void SRigVMGraphPinEnumPicker::HandleControlEnumChanged(TSharedPtr<FString> InItem,ESelectInfo::Type InSelectionInfo)
```

AST · строки 117–129

```
119 Если (ModelPin)
121   Если (FRigVMEditorAssetInterfacePtr Blueprint = IRigVMEditorAssetInterface::GetInterfaceOuter(ModelPin))
123     Если (URigVMController* Controller = Blueprint->GetOrCreateController(ModelPin->GetGraph()))
125       Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), *InItem.Get())
```

<a id="sym-741562"></a>

## SRigVMGraphPinNameList::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 28 · function

```
void SRigVMGraphPinNameList::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 28–43

```
30 Записывает в this->ModelPin значение InArgs._ModelPin
31 Записывает в this->OnGetNameListContent значение InArgs._OnGetNameListContent
32 Записывает в this->OnGetNameListContentForValidation значение InArgs._OnGetNameListContentForValidation
33 Записывает в this->OnGetNameFromSelection значение InArgs._OnGetNameFromSelection
34 Записывает в this->OnGetSelectedClicked значение InArgs._OnGetSelectedClicked
35 Записывает в this->OnBrowseClicked значение InArgs._OnBrowseClicked
36 Записывает в this->bMarkupInvalidItems значение InArgs._MarkupInvalidItems
37 Записывает в this->EnableNameListCache значение InArgs._EnableNameListCache
38 Записывает в this->SearchHintText значение InArgs._SearchHintText
39 Записывает в this->AllowUserProvidedText значение InArgs._AllowUserProvidedText
41 Вызывает UpdateNameLists()
42 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741563"></a>

## SRigVMGraphPinNameList::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 45 · function

```
TSharedRef<SWidget> SRigVMGraphPinNameList::GetDefaultValueWidget()
```

AST · строки 45–122

```
47 Объявляет — TSharedPtr<FRigVMStringWithTag> InitialSelected;
48 Объявляет — const TArray<TSharedPtr<FRigVMStringWithTag>>* List = GetNameList();
49 Перебор — for (const TSharedPtr<FRigVMStringWithTag>& Item : (*List))
51   Если (Item->Equals(GetNameListText().ToString()))
53     Записывает в InitialSelected значение Item
57 Возвращает SNew(SBox) .MinDesiredWidth(150.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(NameListComboBox, SRigVMGraphPinNameListValueWidget) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .OptionsSource(CurrentList) .OnGenerateWidget(this, &SRigVMGraphPinNameList::MakeNameListItemWidget) .OnSelectionChanged(this, &SRigVMGraphPinNameList::OnNameListChanged) .OnComboBoxOpening(this, &SRigVMGraphPinNameList::OnNameListComboBox) .InitiallySelectedItem(InitialSelected) .SearchHintText(SearchHintText) .AllowUserProvidedText(AllowUserProvidedText) .Content() [ SNew(STextBlock) .Text(this, &SRigVMGraphPinNameList::GetNameListText) .ColorAndOpacity(this, &SRigVMGraphPinNameList::GetNameColor) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) ] ] // Use button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SRigVMGraphPinNameList::OnGetWidgetBackground ) .OnClicked(this, &SRigVMGraphPinNameList::HandleGetSelectedClicked) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("SRigVMGraphPinNameList", "ObjectGraphPin_Use_Tooltip", "Use item selected")) .Visibility(OnGetNameFromSelection.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .ColorAndOpacity( this, &SRigVMGraphPinNameList::OnGetWidgetForeground ) .Image(FAppStyle::GetBrush("Icons.CircleArrowLeft")) ] ] // Browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SRigVMGraphPinNameList::OnGetWidgetBackground ) .OnClicked(this, &SRigVMGraphPinNameList::HandleBrowseClicked) .ContentPadding(0.f) .ToolTipText(NSLOCTEXT("SRigVMGraphPinNameList", "ObjectGraphPin_Browse_Tooltip", "Browse")) .Visibility(OnGetNameFromSelection.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .ColorAndOpacity( this, &SRigVMGraphPinNameList::OnGetWidgetForeground ) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] ]
```

<a id="sym-741564"></a>

## SRigVMGraphPinNameList::GetNameList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 124 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * SRigVMGraphPinNameList::GetNameList(bool bForContent) const
```

AST · строки 124–153

```
126 Объявляет — const TArray<TSharedPtr<FRigVMStringWithTag>>* Result = nullptr;
130 Если (!bForContent)
132   Если (OnGetNameListContentForValidation.IsBound())
134     Записывает в Result значение OnGetNameListContentForValidation.Execute(ModelPin)
135     Если (Result)
137       Возвращает Result
142 Если (OnGetNameListContent.IsBound())
144   Записывает в Result значение OnGetNameListContent.Execute(ModelPin)
147 Если (Result == nullptr)
149   Записывает в Result значение &EmptyList
152 Возвращает Result
```

<a id="sym-741565"></a>

## SRigVMGraphPinNameList::GetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 155 · function

```
FText SRigVMGraphPinNameList::GetNameListText() const
```

AST · строки 155–166

```
157 Объявляет — const FString DefaultString = GraphPinObj->GetDefaultAsString();
158 Перебор — for (const TSharedPtr<FRigVMStringWithTag>& Item : (*CurrentList))
160   Если (Item->Equals(DefaultString))
162     Возвращает FText::FromString(Item->GetStringWithTag())
165 Возвращает FText::FromString( DefaultString )
```

<a id="sym-741566"></a>

## SRigVMGraphPinNameList::SetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 168 · function

```
void SRigVMGraphPinNameList::SetNameListText(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 168–176

```
170 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
172   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeElementNameListPinValue", "Change Element Name Pin Value" ) );
173   Вызывает GraphPinObj->Modify()
174   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-741567"></a>

## SRigVMGraphPinNameList::UpdateNameLists

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 178 · function

```
void SRigVMGraphPinNameList::UpdateNameLists(bool bUpdateCurrent,bool bUpdateValidation)
```

AST · строки 178–188

```
180 Если (CurrentList == nullptr || bUpdateCurrent)
182   Записывает в CurrentList значение GetNameList(true)
184 Если (ValidationList == nullptr || bUpdateValidation)
186   Записывает в ValidationList значение GetNameList(false)
```

<a id="sym-741568"></a>

## SRigVMGraphPinNameList::GetNameColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 190 · function

```
FSlateColor SRigVMGraphPinNameList::GetNameColor() const
```

AST · строки 190–217

```
192 Если (bMarkupInvalidItems)
194   Объявляет — const FString DefaultString = GraphPinObj->GetDefaultAsString();
196   Если (!EnableNameListCache)
198     Вызывает ((SRigVMGraphPinNameList*)this)->UpdateNameLists(false, true)
201   Объявляет — bool bFound = false;
202   Перебор — for (const TSharedPtr<FRigVMStringWithTag>& Item : (*ValidationList))
204     Если (Item->Equals(DefaultString))
206       Записывает в bFound значение true
207       Выходит из ближайшего цикла или switch — break;
211   Если (!bFound || DefaultString.IsEmpty() || DefaultString == FName(NAME_None).ToString())
213     Возвращает FSlateColor(FLinearColor::Red)
216 Возвращает FSlateColor::UseForeground()
```

<a id="sym-741569"></a>

## SRigVMGraphPinNameList::MakeNameListItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 219 · function

```
TSharedRef<SWidget> SRigVMGraphPinNameList::MakeNameListItemWidget(TSharedPtr<FRigVMStringWithTag> InItem)
```

AST · строки 219–223

```
222 Возвращает SNew(STextBlock).Text(FText::FromString(InItem->GetStringWithTag())).Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-741570"></a>

## SRigVMGraphPinNameList::OnNameListChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 225 · function

```
void SRigVMGraphPinNameList::OnNameListChanged(TSharedPtr<FRigVMStringWithTag> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 225–236

```
227 Если (SelectInfo != ESelectInfo::Direct)
229   Объявляет — FString NewValue = FName(NAME_None).ToString();
230   Если (NewSelection.IsValid())
232     Записывает в NewValue значение NewSelection->GetString()
234   Вызывает SetNameListText(FText::FromString(NewValue), ETextCommit::OnEnter)
```

<a id="sym-741571"></a>

## SRigVMGraphPinNameList::OnNameListComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 238 · function

```
void SRigVMGraphPinNameList::OnNameListComboBox()
```

AST · строки 238–256

```
240 Вызывает UpdateNameLists()
242 Объявляет — TSharedPtr<FRigVMStringWithTag> CurrentlySelected;
243 Перебор — for (const TSharedPtr<FRigVMStringWithTag>& Item : (*CurrentList))
245   Если (Item->Equals(GetNameListText().ToString()))
247     Записывает в CurrentlySelected значение Item
248     Выходит из ближайшего цикла или switch — break;
251 Вызывает NameListComboBox->SetOptionsSource(CurrentList)
252 Если (CurrentlySelected.IsValid())
254   Вызывает NameListComboBox->SetSelectedItem(CurrentlySelected)
```

<a id="sym-741572"></a>

## SRigVMGraphPinNameList::OnGetWidgetForeground

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 258 · function

```
FSlateColor SRigVMGraphPinNameList::OnGetWidgetForeground() const
```

AST · строки 258–262

```
260 Объявляет — float Alpha = IsHovered() ? SRigVMGraphPinNameListDefs::ActivePinForegroundAlpha : SRigVMGraphPinNameListDefs::InactivePinForegroundAlpha;
261 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-741573"></a>

## SRigVMGraphPinNameList::OnGetWidgetBackground

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 264 · function

```
FSlateColor SRigVMGraphPinNameList::OnGetWidgetBackground() const
```

AST · строки 264–268

```
266 Объявляет — float Alpha = IsHovered() ? SRigVMGraphPinNameListDefs::ActivePinBackgroundAlpha : SRigVMGraphPinNameListDefs::InactivePinBackgroundAlpha;
267 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-741574"></a>

## SRigVMGraphPinNameList::HandleGetSelectedClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 270 · function

```
FReply SRigVMGraphPinNameList::HandleGetSelectedClicked()
```

AST · строки 270–293

```
272 Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(GetPinObj()->GetOwningNode()->GetGraph()))
274   Если (OnGetNameFromSelection.IsBound() && OnGetSelectedClicked.IsBound())
276     Объявляет — const TArray<TSharedPtr<FRigVMStringWithTag>> Result = OnGetNameFromSelection.Execute();
277     Если (Result.Num() > 0)
279       Если (Result[0].IsValid() && Result[0] != nullptr)
281         Объявляет — const FString DefaultValue = Result[0]->GetString();
282         Объявляет — FReply Reply = OnGetSelectedClicked.Execute(Graph, ModelPin, DefaultValue);
283         Если (Reply.IsEventHandled())
285           Вызывает UpdateNameLists()
287         Возвращает Reply
292 Возвращает FReply::Handled()
```

<a id="sym-741575"></a>

## SRigVMGraphPinNameList::HandleBrowseClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameList.cpp, строка 295 · function

```
FReply SRigVMGraphPinNameList::HandleBrowseClicked()
```

AST · строки 295–310

```
297 Если (URigVMEdGraph* Graph = Cast<URigVMEdGraph>(GetPinObj()->GetOwningNode()->GetGraph()))
299   Если (OnBrowseClicked.IsBound())
301     Объявляет — TSharedPtr<FRigVMStringWithTag> Selected = NameListComboBox->GetSelectedItem();
302     Если (Selected.IsValid() && ModelPin)
304       Возвращает OnBrowseClicked.Execute(Graph, ModelPin, Selected->GetString())
309 Возвращает FReply::Handled()
```

<a id="sym-741576"></a>

## SRigVMGraphPinNameListValueWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 11 · function

```
void SRigVMGraphPinNameListValueWidget::Construct(const FArguments & InArgs)
```

AST · строки 11–93

```
13 Записывает в this->OnComboBoxOpening значение InArgs._OnComboBoxOpening
14 Записывает в this->OnSelectionChanged значение InArgs._OnSelectionChanged
15 Записывает в this->OnGenerateWidget значение InArgs._OnGenerateWidget
16 Записывает в this->AllowUserProvidedText значение InArgs._AllowUserProvidedText
18 Записывает в OptionsSource значение InArgs._OptionsSource
19 Записывает в CustomScrollbar значение InArgs._CustomScrollbar
21 Объявляет — const bool bShouldCloseAfterSelection = true;
22 Объявляет — const TSharedPtr<FUICommandList> NullCommandList = nullptr;
23 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseAfterSelection, NullCommandList);
25 Объявляет — const FName DefaultSection = NAME_None;
26 Вызывает MenuBuilder.BeginSection(DefaultSection)
28 Объявляет — const FText& NoLabel = FText::GetEmpty();
30 Вызывает MenuBuilder.AddWidget( SAssignNew(this->SearchField, SEditableTextBox) .HintText(InArgs._SearchHintText) .OnTextChanged(this, &SRigVMGraphPinNameListValueWidget::OnSearchTextChanged) .OnTextCommitted(this, &SRigVMGraphPinNameListValueWidget::OnSearchTextCommitted) .OnKeyDownHandler(this, &SRigVMGraphPinNameListValueWidget::OnSearchTextKeyDown), NoLabel)
38 Вызывает MenuBuilder.AddWidget( SAssignNew(this->ComboListView, SComboListType) .ListItemsSource(OptionsSource) .OnGenerateRow(this, &SRigVMGraphPinNameListValueWidget::GenerateMenuItemRow) .OnSelectionChanged(this, &SRigVMGraphPinNameListValueWidget::OnSelectionChanged_Internal, false) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(InArgs._CustomScrollbar) .OnKeyDownHandler(this, &SRigVMGraphPinNameListValueWidget::OnComboListKeyDown), NoLabel)
48 Вызывает MenuBuilder.EndSection()
50 Объявляет — const TSharedRef<SWidget> ComboBoxMenuContent = SNew(SBox) .MinDesiredWidth(150.0f) .MaxDesiredHeight(InArgs._MaxListHeight) [ MenuBuilder.MakeWidget() ];
59 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
60 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
62   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SRigVMGraphPinNameListValueWidget", "ContentWarning", "No Content Provided")) .ColorAndOpacity(FLinearColor::Red)
68 Вызывает SComboButton::Construct(SComboButton::FArguments() .Method(InArgs._Method) .ButtonContent() [ ButtonContent.ToSharedRef() ] .MenuContent() [ ComboBoxMenuContent ] .HasDownArrow(InArgs._HasDownArrow) .ContentPadding(InArgs._ContentPadding) .OnMenuOpenChanged(this, &SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged) .IsFocusable(true) )
83 Вызывает SetMenuContentWidgetToFocus(ComboListView)
87 Записывает в SelectedItem значение InArgs._InitiallySelectedItem
88 Если (TListTypeTraits<TSharedPtr<FRigVMStringWithTag>>::IsPtrValid(SelectedItem))
90   Вызывает ComboListView->Private_SetItemSelection(SelectedItem, true)
```

<a id="sym-741577"></a>

## SRigVMGraphPinNameListValueWidget::ClearSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 95 · function

```
void SRigVMGraphPinNameListValueWidget::ClearSelection()
```

Передаёт управление ComboListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает ComboListView->ClearSelection()
```

<a id="sym-741578"></a>

## SRigVMGraphPinNameListValueWidget::SetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 100 · function

```
void SRigVMGraphPinNameListValueWidget::SetSelectedItem(TSharedPtr<FRigVMStringWithTag> InSelectedItem)
```

AST · строки 100–110

```
102 Если (TListTypeTraits<TSharedPtr<FRigVMStringWithTag>>::IsPtrValid(InSelectedItem))
104   Вызывает ComboListView->SetSelection(InSelectedItem)
106 Иначе
108   Вызывает ComboListView->ClearSelection()
```

<a id="sym-741579"></a>

## SRigVMGraphPinNameListValueWidget::SetOptionsSource

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 112 · function

```
void SRigVMGraphPinNameListValueWidget::SetOptionsSource(const TArray<TSharedPtr<FRigVMStringWithTag>> * InOptionsSource)
```

AST · строки 112–117

```
114 Вызывает check(InOptionsSource)
115 Записывает в OptionsSource значение InOptionsSource
116 Вызывает ComboListView->SetItemsSource(OptionsSource)
```

<a id="sym-741580"></a>

## SRigVMGraphPinNameListValueWidget::GetSelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 119 · function

```
TSharedPtr<FRigVMStringWithTag> SRigVMGraphPinNameListValueWidget::GetSelectedItem()
```

AST · строки 119–122

```
121 Возвращает SelectedItem
```

<a id="sym-741581"></a>

## SRigVMGraphPinNameListValueWidget::RefreshOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 124 · function

```
void SRigVMGraphPinNameListValueWidget::RefreshOptions()
```

AST · строки 124–130

```
126 Если (!ComboListView->IsPendingRefresh())
128   Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-741582"></a>

## SRigVMGraphPinNameListValueWidget::GenerateMenuItemRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 132 · function

```
TSharedRef<ITableRow> SRigVMGraphPinNameListValueWidget::GenerateMenuItemRow(TSharedPtr<FRigVMStringWithTag> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 132–161

```
134 Если (OnGenerateWidget.IsBound())
136   Объявляет — FString SearchToken = SearchField->GetText().ToString().ToLower();
137   Объявляет — EVisibility WidgetVisibility = EVisibility::Visible;
138   Если (!SearchToken.IsEmpty())
140     Объявляет — FString SearchTokenUnderscores = SearchToken.Replace(TEXT(" "), TEXT("_"));
141     Если ((InItem->GetString().ToLower().Find(SearchToken) < 0) && (InItem->GetString().ToLower().Find(SearchTokenUnderscores) < 0))
144       Записывает в WidgetVisibility значение EVisibility::Collapsed
147   Возвращает SNew(SComboRow<TSharedPtr<FRigVMStringWithTag>>, OwnerTable) .Visibility(WidgetVisibility) [ OnGenerateWidget.Execute(InItem) ]
153 Иначе
155   Возвращает SNew(SComboRow<TSharedPtr<FRigVMStringWithTag>>, OwnerTable) [ SNew(STextBlock).Text(NSLOCTEXT("SlateCore", "ComboBoxMissingOnGenerateWidgetMethod", "Please provide a .OnGenerateWidget() handler.")) ]
```

<a id="sym-741583"></a>

## SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 163 · function

```
void SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged(bool bOpen)
```

AST · строки 163–188

```
165 Если (bOpen == false)
167   Если (TListTypeTraits<TSharedPtr<FRigVMStringWithTag>>::IsPtrValid(SelectedItem))
170     Вызывает ComboListView->SetSelection(SelectedItem, ESelectInfo::OnNavigation)
171     Вызывает ComboListView->RequestScrollIntoView(SelectedItem, 0)
175   Объявляет — TSharedRef<SWidget> ThisRef = AsShared();
176   Вызывает FSlateApplication::Get().ForEachUser([&ThisRef](FSlateUser& User) { if (User.HasFocusedDescendants(ThisRef)) { User.SetFocus(ThisRef); } })
184 Иначе
186   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct))
```

<a id="sym-741584"></a>

## SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged::__anon974ec4e80102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 176 · function

```
SRigVMGraphPinNameListValueWidget::OnMenuOpenChanged::__anon974ec4e80102(FSlateUser& User)
```

Лямбда AST · строки 176–181

```
176 Захват лямбды — [&ThisRef]
177 Если (User.HasFocusedDescendants(ThisRef))
179   Вызывает User.SetFocus(ThisRef)
```

<a id="sym-741585"></a>

## SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 190 · function

```
EActiveTimerReturnType SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 190–206

```
192 Если (SearchField.IsValid())
194   Объявляет — bool bSucceeded = false;
195   Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { bSucceeded |= User.SetFocus(SearchField.ToSharedRef()); })
199   Если (bSucceeded)
201     Возвращает EActiveTimerReturnType::Stop
205 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-741586"></a>

## SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct::__anon974ec4e80202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 195 · function

```
SRigVMGraphPinNameListValueWidget::SetFocusPostConstruct::__anon974ec4e80202(FSlateUser& User)
```

Лямбда AST · строки 195–197

```
195 Захват лямбды — [&]
196 Обновляет bSucceeded операцией |= с User.SetFocus(SearchField.ToSharedRef())
```

<a id="sym-741587"></a>

## SRigVMGraphPinNameListValueWidget::OnSelectionChanged_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 208 · function

```
void SRigVMGraphPinNameListValueWidget::OnSelectionChanged_Internal(TSharedPtr<FRigVMStringWithTag> ProposedSelection,ESelectInfo::Type SelectInfo,bool bForce)
```

AST · строки 208–222

```
211 Если (SelectInfo != ESelectInfo::OnNavigation || bForce)
214   Если ((ProposedSelection.IsValid() && (ProposedSelection != SelectedItem)) || bForce)
216     Записывает в SelectedItem значение ProposedSelection
217     Вызывает OnSelectionChanged.ExecuteIfBound(ProposedSelection, ESelectInfo::OnMouseClick)
220   Вызывает this->SetIsOpen(false)
```

<a id="sym-741588"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 224 · function

```
void SRigVMGraphPinNameListValueWidget::OnSearchTextChanged(const FText & ChangedText)
```

AST · строки 224–261

```
226 Объявляет — FString SearchToken = ChangedText.ToString().ToLower();
227 Объявляет — FString SearchTokenUnderscores = SearchToken.Replace(TEXT(" "), TEXT("_"));
229 Цикл — for (int32 i = 0; i < OptionsSource->Num(); i++)
231   Объявляет — const TSharedPtr<FRigVMStringWithTag>& Option = (*OptionsSource)[i];
233   Объявляет — TSharedPtr<ITableRow> Row = ComboListView->WidgetFromItem(Option);
234   Если (Row)
236     Если (SearchToken.IsEmpty())
238       Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
240     Иначе
240       Если (Option->GetString().ToLower() == SearchToken)
242         Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
243         Вызывает ComboListView->Private_ClearSelection()
244         Вызывает ComboListView->Private_SetItemSelection(Option, true)
246       Иначе
246         Если ((Option->GetString().ToLower().Find(SearchToken) >= 0) || (Option->GetString().ToLower().Find(SearchTokenUnderscores) >= 0))
249           Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
251         Иначе
253           Вызывает Row->AsWidget()->SetVisibility(EVisibility::Collapsed)
258 Вызывает ComboListView->RequestListRefresh()
260 Записывает в SelectedItem значение TSharedPtr< FRigVMStringWithTag >()
```

<a id="sym-741589"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 263 · function

```
void SRigVMGraphPinNameListValueWidget::OnSearchTextCommitted(const FText & ChangedText,ETextCommit::Type CommitType)
```

AST · строки 263–284

```
265 Если (CommitType == ETextCommit::OnEnter)
267   Объявляет — const FString LowerCaseProposedSelection = ChangedText.ToString().ToLower();
268   Цикл — for (int32 i = 0; i < OptionsSource->Num(); i++)
270     Объявляет — const TSharedPtr<FRigVMStringWithTag>& Option = (*OptionsSource)[i];
271     Если (Option->GetString().ToLower() == LowerCaseProposedSelection)
273       Вызывает OnSelectionChanged_Internal(Option, ESelectInfo::OnKeyPress, true)
274       Завершает вызов без значения
278   Если (AllowUserProvidedText)
280     Объявляет — const TSharedPtr<FRigVMStringWithTag> UserDefinedOption = MakeShareable(new FRigVMStringWithTag(ChangedText.ToString()));
281     Вызывает OnSelectionChanged_Internal(UserDefinedOption, ESelectInfo::OnKeyPress, true)
```

<a id="sym-741590"></a>

## SRigVMGraphPinNameListValueWidget::OnSearchTextKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 286 · function

```
FReply SRigVMGraphPinNameListValueWidget::OnSearchTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 286–312

```
288 Если (InKeyEvent.GetKey() == EKeys::Down)
290   Цикл — for (int32 i = 0; i < OptionsSource->Num(); i++)
292     Объявляет — const TSharedPtr<FRigVMStringWithTag>& Option = (*OptionsSource)[i];
293     Объявляет — TSharedPtr<ITableRow> Row = ComboListView->WidgetFromItem(Option);
294     Если (Row)
296       Если (Row->AsWidget()->GetVisibility() == EVisibility::Visible)
298         Вызывает ComboListView->SetSelection(Option, ESelectInfo::OnNavigation)
299         Вызывает ComboListView->RequestScrollIntoView(Option, 0)
301         Записывает в SelectedItem значение Option
302         Вызывает OnSelectionChanged.ExecuteIfBound(Option, ESelectInfo::OnNavigation)
304         Вызывает FSlateApplication::Get().SetKeyboardFocus(ComboListView.ToSharedRef(), EFocusCause::SetDirectly)
305         Возвращает FReply::Handled()
311 Возвращает FReply::Unhandled()
```

<a id="sym-741591"></a>

## SRigVMGraphPinNameListValueWidget::OnComboListKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 314 · function

```
FReply SRigVMGraphPinNameListValueWidget::OnComboListKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 314–327

```
316 Если (InKeyEvent.GetKey() == EKeys::Enter)
318   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>> SelectedItems = ComboListView->GetSelectedItems();
319   Если (SelectedItems.Num() > 0)
321     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::OnKeyPress)
322     Возвращает FReply::Handled()
326 Возвращает FReply::Unhandled()
```

<a id="sym-741592"></a>

## SRigVMGraphPinNameListValueWidget::OnButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinNameListValueWidget.cpp, строка 330 · function

```
FReply SRigVMGraphPinNameListValueWidget::OnButtonClicked()
```

AST · строки 330–349

```
333 Если (this->IsOpen())
336   Объявляет — TArray<TSharedPtr<FRigVMStringWithTag>> SelectedItems = ComboListView->GetSelectedItems();
337   Если (SelectedItems.Num() > 0)
339     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
342 Иначе
344   Вызывает SearchField->SetText(FText::GetEmpty())
345   Вызывает OnComboBoxOpening.ExecuteIfBound()
348 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-741593"></a>

## SRigVMGraphPinQuat::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 12 · function

```
void SRigVMGraphPinQuat::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 12–16

```
14 Записывает в ModelPin значение InArgs._ModelPin
15 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741594"></a>

## SRigVMGraphPinQuat::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 18 · function

```
TSharedRef<SWidget> SRigVMGraphPinQuat::GetDefaultValueWidget()
```

AST · строки 18–39

```
20 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .MinDesiredWidth(150.f) .MaxDesiredWidth(400.f) [ SNew(SRotatorInputBox) .DisplayToggle(false) .bColorAxisLabels(true) .Pitch(this, &SRigVMGraphPinQuat::GetRotatorComponent, 0) .Yaw(this, &SRigVMGraphPinQuat::GetRotatorComponent, 1) .Roll(this, &SRigVMGraphPinQuat::GetRotatorComponent, 2) .OnPitchChanged(this, &SRigVMGraphPinQuat::OnRotatorComponentChanged, 0) .OnYawChanged(this, &SRigVMGraphPinQuat::OnRotatorComponentChanged, 1) .OnRollChanged(this, &SRigVMGraphPinQuat::OnRotatorComponentChanged, 2) .OnPitchCommitted(this, &SRigVMGraphPinQuat::OnRotatorComponentCommitted, 0, true) .OnYawCommitted(this, &SRigVMGraphPinQuat::OnRotatorComponentCommitted, 1, true) .OnRollCommitted(this, &SRigVMGraphPinQuat::OnRotatorComponentCommitted, 2, true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) ];
38 Возвращает Widget
```

<a id="sym-741595"></a>

## SRigVMGraphPinQuat::GetRotator

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 41 · function

```
TOptional<FRotator> SRigVMGraphPinQuat::GetRotator() const
```

AST · строки 41–74

```
43 Если (IsValid(ModelPin))
45   Объявляет — const FString DefaultValue = ModelPin->GetDefaultValueStoredByUserInterface();
46   Если (!DefaultValue.IsEmpty())
50     Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
51     Объявляет — FQuat Quat = FQuat::Identity;
52     Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
53     Вызывает TBaseStructure<FQuat>::Get()->ImportText(*DefaultValue, &Quat, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FQuat>::Get()->GetName(), true)
54     Если (ErrorPipe.NumErrors == 0)
56       Возвращает Quat.Rotator()
62     Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
63     Объявляет — FRotator Rotator = FRotator::ZeroRotator;
64     Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
65     Вызывает TBaseStructure<FRotator>::Get()->ImportText(*DefaultValue, &Rotator, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FQuat>::Get()->GetName(), true)
66     Если (ErrorPipe.NumErrors == 0)
68       Возвращает Rotator
73 Возвращает TOptional<FRotator>()
```

<a id="sym-741596"></a>

## SRigVMGraphPinQuat::OnRotatorCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 76 · function

```
void SRigVMGraphPinQuat::OnRotatorCommitted(FRotator InRotator,ETextCommit::Type InCommitType,bool bUndoRedo)
```

AST · строки 76–91

```
78 Если (ModelPin)
80   Объявляет — FString NewDefaultValue;
81   Вызывает TBaseStructure<FRotator>::Get()->ExportText(NewDefaultValue, &InRotator, &InRotator, nullptr, PPF_None, nullptr)
83   Если (FRigVMEditorAssetInterfacePtr Blueprint = IRigVMEditorAssetInterface::GetInterfaceOuter(ModelPin))
85     Если (URigVMController* Controller = Blueprint->GetOrCreateController(ModelPin->GetGraph()))
87       Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), NewDefaultValue, true, bUndoRedo, false, bUndoRedo, true)
```

<a id="sym-741597"></a>

## SRigVMGraphPinQuat::GetRotatorComponent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 93 · function

```
TOptional<float> SRigVMGraphPinQuat::GetRotatorComponent(int32 InComponent) const
```

AST · строки 93–109

```
95 Объявляет — TOptional<FRotator> Rotator = GetRotator();
96 Если (Rotator.IsSet())
98   Если (InComponent == 0)
100     Возвращает static_cast<float>(Rotator.GetValue().Pitch)
102   Если (InComponent == 1)
104     Возвращает static_cast<float>(Rotator.GetValue().Yaw)
106   Возвращает static_cast<float>(Rotator.GetValue().Roll)
108 Возвращает TOptional<float>()
```

<a id="sym-741598"></a>

## SRigVMGraphPinQuat::OnRotatorComponentChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 111 · function

```
void SRigVMGraphPinQuat::OnRotatorComponentChanged(float InValue,int32 InComponent)
```

Возвращает результат OnRotatorComponentCommitted с аргументами InValue, ETextCommit::Default, InComponent, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает OnRotatorComponentCommitted(InValue, ETextCommit::Default, InComponent, false)
```

<a id="sym-741599"></a>

## SRigVMGraphPinQuat::OnRotatorComponentCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinQuat.cpp, строка 116 · function

```
void SRigVMGraphPinQuat::OnRotatorComponentCommitted(float InValue,ETextCommit::Type InCommitType,int32 InComponent,bool bUndoRedo)
```

AST · строки 116–136

```
118 Объявляет — const TOptional<FRotator> OptionalRotator = GetRotator();
119 Если (OptionalRotator.IsSet())
121   Объявляет — FRotator Rotator = OptionalRotator.GetValue();
122   Если (InComponent == 0)
124     Записывает в Rotator.Pitch значение InValue
126   Иначе
126     Если (InComponent == 1)
128       Записывает в Rotator.Yaw значение InValue
130     Иначе
132       Записывает в Rotator.Roll значение InValue
134   Вызывает OnRotatorCommitted(Rotator, InCommitType, bUndoRedo)
```

<a id="sym-741600"></a>

## SRigVMGraphPinUserDataNameSpace::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 10 · function

```
void SRigVMGraphPinUserDataNameSpace::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 10–13

```
12 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741601"></a>

## SRigVMGraphPinUserDataNameSpace::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 15 · function

```
TSharedRef<SWidget> SRigVMGraphPinUserDataNameSpace::GetDefaultValueWidget()
```

AST · строки 15–44

```
17 Объявляет — TSharedPtr<FString> InitialSelected;
18 Объявляет — TArray<TSharedPtr<FString>>& LocalNameSpaces = GetNameSpaces();
19 Перебор — for (TSharedPtr<FString> Item : LocalNameSpaces)
21   Если (Item->Equals(GetNameSpaceText().ToString()))
23     Записывает в InitialSelected значение Item
27 Возвращает SNew(SBox) .MinDesiredWidth(150.f) .MaxDesiredWidth(400.f) [ SAssignNew(NameComboBox, SRigVMGraphPinEditableNameValueWidget) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .OptionsSource(&NameSpaces) .OnGenerateWidget(this, &SRigVMGraphPinUserDataNameSpace::MakeNameSpaceItemWidget) .OnSelectionChanged(this, &SRigVMGraphPinUserDataNameSpace::OnNameSpaceChanged) .OnComboBoxOpening(this, &SRigVMGraphPinUserDataNameSpace::OnNameSpaceComboBox) .InitiallySelectedItem(InitialSelected) .Content() [ SNew(STextBlock) .Text(this, &SRigVMGraphPinUserDataNameSpace::GetNameSpaceText) ] ]
```

<a id="sym-741602"></a>

## SRigVMGraphPinUserDataNameSpace::GetNameSpaceText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 46 · function

```
FText SRigVMGraphPinUserDataNameSpace::GetNameSpaceText() const
```

AST · строки 46–49

```
48 Возвращает FText::FromString( GraphPinObj->GetDefaultAsString() )
```

<a id="sym-741603"></a>

## SRigVMGraphPinUserDataNameSpace::SetNameSpaceText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 51 · function

```
void SRigVMGraphPinUserDataNameSpace::SetNameSpaceText(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 51–59

```
53 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
55   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeNameSpacePinValue", "Change Bone Name Pin Value" ) );
56   Вызывает GraphPinObj->Modify()
57   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-741604"></a>

## SRigVMGraphPinUserDataNameSpace::MakeNameSpaceItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 61 · function

```
TSharedRef<SWidget> SRigVMGraphPinUserDataNameSpace::MakeNameSpaceItemWidget(TSharedPtr<FString> InItem)
```

AST · строки 61–64

```
63 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-741605"></a>

## SRigVMGraphPinUserDataNameSpace::OnNameSpaceChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 66 · function

```
void SRigVMGraphPinUserDataNameSpace::OnNameSpaceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 66–73

```
68 Если (SelectInfo != ESelectInfo::Direct)
70   Объявляет — FString NewValue = *NewSelection.Get();
71   Вызывает SetNameSpaceText(FText::FromString(NewValue), ETextCommit::OnEnter)
```

<a id="sym-741606"></a>

## SRigVMGraphPinUserDataNameSpace::OnNameSpaceComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 75 · function

```
void SRigVMGraphPinUserDataNameSpace::OnNameSpaceComboBox()
```

AST · строки 75–88

```
77 Объявляет — TSharedPtr<FString> CurrentlySelected;
78 Объявляет — TArray<TSharedPtr<FString>>& LocalNameSpaces = GetNameSpaces();
79 Перебор — for (TSharedPtr<FString> Item : LocalNameSpaces)
81   Если (Item->Equals(GetNameSpaceText().ToString()))
83     Записывает в CurrentlySelected значение Item
87 Вызывает NameComboBox->SetSelectedItem(CurrentlySelected)
```

<a id="sym-741607"></a>

## SRigVMGraphPinUserDataNameSpace::GetNameSpaces

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataNameSpace.cpp, строка 90 · function

```
TArray<TSharedPtr<FString>> & SRigVMGraphPinUserDataNameSpace::GetNameSpaces()
```

Границы Ctags · строки 90–122

```
92 Вызывает NameSpaces.Reset()
94 Объявляет — TArray<FString> NameSpaceLookup;
95 Если (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(GraphPinObj->GetOwningNode()))
97   Если (const UObject* DebuggedObject = EditorAsset->GetObjectBeingDebugged())
99     Если (DebuggedObject->Implements<UInterface_AssetUserData>())
101       Объявляет — const IInterface_AssetUserData* AssetUserDataHost = CastChecked<IInterface_AssetUserData>(DebuggedObject);
102       Если (const TArray<UAssetUserData*>* UserDataArray = AssetUserDataHost->GetAssetUserDataArray())
104         Перебор — for(const UAssetUserData* UserData : *UserDataArray)
106           Если (const UNameSpacedUserData* NameSpacedUserData = Cast<UNameSpacedUserData>(UserData))
108             Объявляет — const FString& NameSpace = NameSpacedUserData->NameSpace;
109             Если (!NameSpaceLookup.Contains(NameSpace))
111               Вызывает NameSpaceLookup.Add(NameSpace)
112               Вызывает NameSpaces.Add(MakeShared<FString>(NameSpace))
121 Возвращает NameSpaces
```

<a id="sym-741608"></a>

## SRigVMUserDataPath::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 23 · function

```
void SRigVMUserDataPath::Construct(const FArguments & InArgs)
```

AST · строки 23–95

```
25 Записывает в ModelPins значение InArgs._ModelPins
26 Если (ModelPins.IsEmpty())
28   Завершает вызов без значения
31 Записывает в bAllowUObjects значение false
32 Перебор — for(const URigVMPin* ModelPin : ModelPins)
34   Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(ModelPin->GetNode()))
36     Если (const UScriptStruct* ScriptStruct = UnitNode->GetScriptStruct())
38       Если (const FProperty* Property = ScriptStruct->FindPropertyByName(ModelPin->GetFName()))
40         Записывает в bAllowUObjects значение Property->HasMetaData(TEXT("AllowUObjects"))
46 Записывает в MenuAnchor значение SNew(SMenuAnchor) .OnGetMenuContent(this, &SRigVMUserDataPath::GetTopLevelMenuContent) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton").ButtonStyle) .OnClicked_Lambda([this]() { MenuAnchor->SetIsOpen(true); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(this, &SRigVMUserDataPath::GetUserDataIcon) .ColorAndOpacity_Lambda([this]() -> FSlateColor { return GetUserDataColor(); }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SRigVMUserDataPath::GetUserDataPathText) ] + SHorizontalBox::Slot() .Padding(2, 0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronDown")) ] ] ]
91 Операция — this->ChildSlot [ MenuAnchor.ToSharedRef() ]
```

<a id="sym-741609"></a>

## SRigVMUserDataPath::Construct::__anonc99414500102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 52 · function

```
SRigVMUserDataPath::Construct::__anonc99414500102()
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [this]
53 Вызывает MenuAnchor->SetIsOpen(true)
54 Возвращает FReply::Handled()
```

<a id="sym-741610"></a>

## SRigVMUserDataPath::Construct::__anonc99414500202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 66 · function

```
FSlateColor SRigVMUserDataPath::Construct::__anonc99414500202()
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Возвращает GetUserDataColor()
```

<a id="sym-741611"></a>

## SRigVMUserDataPath::GetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 97 · function

```
FString SRigVMUserDataPath::GetUserDataPath(URigVMPin * ModelPin) const
```

AST · строки 97–104

```
99 Если (ModelPin)
101   Возвращает ModelPin->GetDefaultValue()
103 Возвращает FString()
```

<a id="sym-741612"></a>

## SRigVMUserDataPath::GetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 106 · function

```
FString SRigVMUserDataPath::GetUserDataPath() const
```

AST · строки 106–121

```
108 Если (ModelPins.Num() > 0)
110   Объявляет — const FString FirstPath = GetUserDataPath(ModelPins[0]);
111   Цикл — for(int32 Index = 1; Index < ModelPins.Num(); Index++)
113     Если (!GetUserDataPath(ModelPins[Index]).Equals(FirstPath, ESearchCase::CaseSensitive))
115       Возвращает FString()
118   Возвращает FirstPath
120 Возвращает FString()
```

<a id="sym-741613"></a>

## SRigVMUserDataPath::GetUserDataIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 123 · function

```
const FSlateBrush * SRigVMUserDataPath::GetUserDataIcon() const
```

AST · строки 123–130

```
125 Если (const UNameSpacedUserData::FUserData* UserData = GetUserData())
127   Возвращает GetUserDataIcon(UserData)
129 Возвращает nullptr
```

<a id="sym-741614"></a>

## SRigVMUserDataPath::GetUserDataIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 132 · function

```
const FSlateBrush * SRigVMUserDataPath::GetUserDataIcon(const UNameSpacedUserData::FUserData * InUserData) const
```

AST · строки 132–145

```
134 Объявляет — static const FLazyName TypeIcon(TEXT("Kismet.VariableList.TypeIcon"));
135 Объявляет — static const FLazyName ArrayTypeIcon(TEXT("Kismet.VariableList.ArrayTypeIcon"));
137 Если (InUserData)
139   Если (InUserData->IsArray())
141     Возвращает FAppStyle::GetBrush(ArrayTypeIcon)
144 Возвращает FAppStyle::GetBrush(TypeIcon)
```

<a id="sym-741615"></a>

## SRigVMUserDataPath::GetUserDataColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 147 · function

```
FLinearColor SRigVMUserDataPath::GetUserDataColor() const
```

AST · строки 147–154

```
149 Если (const UNameSpacedUserData::FUserData* UserData = GetUserData())
151   Возвращает GetUserDataColor(UserData)
153 Возвращает FLinearColor::White
```

<a id="sym-741616"></a>

## SRigVMUserDataPath::GetUserDataColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 156 · function

```
FLinearColor SRigVMUserDataPath::GetUserDataColor(const UNameSpacedUserData::FUserData * InUserData) const
```

AST · строки 156–173

```
158 Если (InUserData)
160   Объявляет — const FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(FGuid(), InUserData->GetProperty(), nullptr);
161   Если (ExternalVariable.IsValid(true))
163     Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
164     Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(ExternalVariable);
165     Возвращает Schema->GetPinTypeColor(PinType)
167   Если (bAllowUObjects && InUserData->IsUObject())
169     Возвращает FLinearColor::Blue
172 Возвращает FLinearColor::White
```

<a id="sym-741617"></a>

## SRigVMUserDataPath::GetTopLevelMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 175 · function

```
TSharedRef<SWidget> SRigVMUserDataPath::GetTopLevelMenuContent()
```

AST · строки 175–180

```
177 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
178 Вызывает FillUserDataPathMenu(MenuBuilder, FString())
179 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741618"></a>

## SRigVMUserDataPath::FillUserDataPathMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 182 · function

```
void SRigVMUserDataPath::FillUserDataPathMenu(FMenuBuilder & InMenuBuilder,FString InParentPath)
```

AST · строки 182–270

```
184 Объявляет — const UNameSpacedUserData* UserDataObject = GetUserDataObject();
185 Если (UserDataObject == nullptr)
187   Завершает вызов без значения
190 Если (InParentPath.IsEmpty())
192   Вызывает InMenuBuilder.BeginSection("UserData", LOCTEXT("UserData", "User Data"))
195 Объявляет — static const FLazyName PropertyIcon(TEXT("Kismet.VariableList.TypeIcon"));
196 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
198 Объявляет — const TArray<const UNameSpacedUserData::FUserData*> UserDataArray = UserDataObject->GetUserDataArray(InParentPath);
200 Перебор — for(const UNameSpacedUserData::FUserData* UserData : UserDataArray)
202   Объявляет — const FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(FGuid(), UserData->GetProperty(),nullptr);
204   Объявляет — FEdGraphPinType PinType;
206   Объявляет — bool bIsCompatible = ExternalVariable.IsValid(true);
207   Если (bIsCompatible)
209     Записывает в PinType значение RigVMTypeUtils::PinTypeFromExternalVariable(ExternalVariable)
211   Если (!bIsCompatible)
213     Если (bAllowUObjects && UserData->IsUObject())
215       Объявляет — UClass* PropertyClass = CastField<FObjectProperty>(UserData->GetProperty())->PropertyClass;
216       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
217       Записывает в PinType.PinSubCategoryObject значение TWeakObjectPtr<UClass>(PropertyClass)
218       Записывает в bIsCompatible значение true
222   Если (!bIsCompatible)
224     Переходит к следующей итерации — continue;
227   Объявляет — const FUIAction Action(FExecuteAction::CreateSP(this, &SRigVMUserDataPath::HandleSetUserDataPath, UserData->GetPath()));
229   Объявляет — TSharedRef<SWidget> Content = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(2.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(GetUserDataIcon(UserData)) .ColorAndOpacity(GetUserDataColor(UserData)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(UserData->GetDisplayName())) ];
255   Объявляет — const FString& UserDataPath = UserData->GetPath();
256   Если (UserDataObject->GetUserDataArray(UserDataPath).Num() > 0)
258     Вызывает InMenuBuilder.AddSubMenu(Action, Content, FNewMenuDelegate::CreateSP(this, &SRigVMUserDataPath::FillUserDataPathMenu, UserDataPath))
260   Иначе
262     Вызывает InMenuBuilder.AddMenuEntry(Action, Content)
266 Если (InParentPath.IsEmpty())
268   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-741619"></a>

## SRigVMUserDataPath::HandleSetUserDataPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 272 · function

```
void SRigVMUserDataPath::HandleSetUserDataPath(FString InUserDataPath)
```

AST · строки 272–323

```
274 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface();
275 Если (ModelPins.IsEmpty() || (Blueprint == nullptr))
277   Завершает вызов без значения
280 Перебор — for(const URigVMPin* ModelPin : ModelPins)
282   Объявляет — URigVMGraph* Model = ModelPin->GetGraph();
283   Если (Model == nullptr)
285     Переходит к следующей итерации — continue;
288   Объявляет — URigVMController* Controller = Blueprint->GetOrCreateController(Model);
289   Если (Controller == nullptr)
291     Переходит к следующей итерации — continue;
294   Вызывает Controller->OpenUndoBracket(TEXT("Set User Data Path"))
295   Вызывает Controller->SetPinDefaultValue(ModelPin->GetPinPath(), InUserDataPath)
297   Если (const UNameSpacedUserData::FUserData* UserData = GetUserData())
299     Объявляет — const FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(FGuid(), UserData->GetProperty(), nullptr);
300     Если (ExternalVariable.IsValid(true))
302       Объявляет — const TRigVMTypeIndex ExpectedTypeIndex = FRigVMRegistry::Get().GetTypeIndexFromCPPType(ExternalVariable.GetExtendedCPPType().ToString());
303       Объявляет — static const TArray<FString> PinPathsToCheck = {TEXT("Default"), TEXT("Result")};
304       Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(ModelPin->GetNode()))
306         Перебор — for(const FString& PinPathToCheck : PinPathsToCheck)
308           Если (const URigVMPin* PinToCheck = TemplateNode->FindPin(PinPathToCheck))
310             Если (!FRigVMRegistry::Get().CanMatchTypes(PinToCheck->GetTypeIndex(), ExpectedTypeIndex, true))
312               Вызывает Controller->UnresolveTemplateNodes({TemplateNode->GetFName()})
313               Вызывает Controller->ResolveWildCardPin(PinToCheck->GetPinPath(), ExpectedTypeIndex)
321   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-741620"></a>

## SRigVMUserDataPath::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 325 · function

```
FRigVMEditorAssetInterfacePtr SRigVMUserDataPath::GetRigVMAssetInterface() const
```

AST · строки 325–332

```
327 Если (!ModelPins.IsEmpty())
329   Возвращает IRigVMEditorAssetInterface::GetInterfaceOuter(ModelPins[0])
331 Возвращает nullptr
```

<a id="sym-741621"></a>

## SRigVMUserDataPath::GetUserDataNameSpace

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 334 · function

```
FString SRigVMUserDataPath::GetUserDataNameSpace(URigVMPin * ModelPin) const
```

AST · строки 334–345

```
336 Если (const URigVMNode* Node = ModelPin->GetNode())
338   Объявляет — static constexpr TCHAR NameSpaceName[] = TEXT("NameSpace");
339   Если (const URigVMPin* NameSpacePin = Node->FindPin(NameSpaceName))
341     Возвращает NameSpacePin->GetDefaultValue()
344 Возвращает FString()
```

<a id="sym-741622"></a>

## SRigVMUserDataPath::GetUserDataNameSpace

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 347 · function

```
FString SRigVMUserDataPath::GetUserDataNameSpace() const
```

AST · строки 347–362

```
349 Если (ModelPins.Num() > 0)
351   Объявляет — const FString FirstNameSpace = GetUserDataNameSpace(ModelPins[0]);
352   Цикл — for(int32 Index = 1; Index < ModelPins.Num(); Index++)
354     Если (!GetUserDataNameSpace(ModelPins[Index]).Equals(FirstNameSpace, ESearchCase::CaseSensitive))
356       Возвращает FString()
359   Возвращает FirstNameSpace
361 Возвращает FString()
```

<a id="sym-741623"></a>

## SRigVMUserDataPath::GetUserDataObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 364 · function

```
const UNameSpacedUserData * SRigVMUserDataPath::GetUserDataObject() const
```

AST · строки 364–398

```
366 Объявляет — const FString NameSpace = GetUserDataNameSpace();
367 Если (NameSpace.IsEmpty())
369   Возвращает nullptr
372 Если (const FRigVMEditorAssetInterfacePtr Blueprint = GetRigVMAssetInterface())
374   Если (const UObject* DebuggedObject = Blueprint->GetObjectBeingDebugged())
376     Если (DebuggedObject->Implements<UInterface_AssetUserData>())
378       Объявляет — const IInterface_AssetUserData* AssetUserDataHost = CastChecked<IInterface_AssetUserData>(DebuggedObject);
379       Если (const TArray<UAssetUserData*>* UserDataArray = AssetUserDataHost->GetAssetUserDataArray())
381         Цикл — for(int32 Index = UserDataArray->Num() - 1; UserDataArray->IsValidIndex(Index); Index--)
383           Объявляет — const UAssetUserData* UserData = (*UserDataArray)[Index];
384           Если (const UNameSpacedUserData* NameSpacedUserData = Cast<UNameSpacedUserData>(UserData))
386             Если (NameSpace.Equals(NameSpacedUserData->NameSpace, ESearchCase::CaseSensitive))
388               Возвращает NameSpacedUserData
397 Возвращает nullptr
```

<a id="sym-741624"></a>

## SRigVMUserDataPath::GetUserData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 400 · function

```
const UNameSpacedUserData::FUserData * SRigVMUserDataPath::GetUserData() const
```

AST · строки 400–412

```
402 Объявляет — const FString UserDataPath = GetUserDataPath();
403 Если (UserDataPath.IsEmpty())
405   Возвращает nullptr
407 Если (const UNameSpacedUserData* UserDataObject = GetUserDataObject())
409   Возвращает UserDataObject->GetUserData(UserDataPath)
411 Возвращает nullptr
```

<a id="sym-741625"></a>

## SRigVMGraphPinUserDataPath::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 416 · function

```
void SRigVMGraphPinUserDataPath::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 416–420

```
418 Записывает в this->ModelPins значение InArgs._ModelPins
419 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741626"></a>

## SRigVMGraphPinUserDataPath::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinUserDataPath.cpp, строка 422 · function

```
TSharedRef<SWidget> SRigVMGraphPinUserDataPath::GetDefaultValueWidget()
```

AST · строки 422–427

```
424 Возвращает SNew(SRigVMUserDataPath) .ModelPins(ModelPins) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-741627"></a>

## SRigVMGraphVariableBinding::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 23 · function

```
void SRigVMGraphVariableBinding::Construct(const FArguments & InArgs)
```

AST · строки 23–69

```
25 Записывает в this->ModelPins значение InArgs._ModelPins
26 Записывает в this->Blueprint значение InArgs._Asset
27 Записывает в this->bCanRemoveBinding значение InArgs._CanRemoveBinding
29 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
31 Вызывает BindingArgs.CurrentBindingText.BindRaw(this, &SRigVMGraphVariableBinding::GetBindingText)
32 Вызывает BindingArgs.CurrentBindingImage.BindRaw(this, &SRigVMGraphVariableBinding::GetBindingImage)
33 Вызывает BindingArgs.CurrentBindingColor.BindRaw(this, &SRigVMGraphVariableBinding::GetBindingColor)
35 Записывает в BindingArgs.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda([this](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { return OnCanBindProperty(InProperty); })
40 Вызывает BindingArgs.OnCanBindToClass.BindSP(this, &SRigVMGraphVariableBinding::OnCanBindToClass)
42 Вызывает BindingArgs.OnAddBinding.BindSP(this, &SRigVMGraphVariableBinding::OnAddBinding)
43 Вызывает BindingArgs.OnCanRemoveBinding.BindSP(this, &SRigVMGraphVariableBinding::OnCanRemoveBinding)
44 Вызывает BindingArgs.OnRemoveBinding.BindSP(this, &SRigVMGraphVariableBinding::OnRemoveBinding)
46 Записывает в BindingArgs.bGeneratePureBindings значение true
47 Записывает в BindingArgs.bAllowNewBindings значение true
48 Записывает в BindingArgs.bAllowArrayElementBindings значение false
49 Записывает в BindingArgs.bAllowStructMemberBindings значение false
50 Записывает в BindingArgs.bAllowUObjectFunctions значение false
52 Записывает в BindingArgs.MenuExtender значение MakeShareable(new FExtender)
53 Вызывает BindingArgs.MenuExtender->AddMenuExtension( "Properties", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &SRigVMGraphVariableBinding::FillLocalVariableMenu))
59 Если (Blueprint)
61   Объявляет — TArray<FBindingContextStruct> BindingContexts;
62   Объявляет — const UStruct* Struct = Blueprint->GetVariablesStruct();
63   Вызывает BindingContexts.Add(const_cast<UStruct*>(Struct))
64   Операция — this->ChildSlot [ PropertyAccessEditor.MakePropertyBindingWidget(BindingContexts, BindingArgs) ]
```

<a id="sym-741628"></a>

## SRigVMGraphVariableBinding::Construct::__anon99c2752b0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 36 · function

```
SRigVMGraphVariableBinding::Construct::__anon99c2752b0102(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает OnCanBindProperty(InProperty)
```

<a id="sym-741629"></a>

## SRigVMGraphVariableBinding::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 71 · function

```
FText SRigVMGraphVariableBinding::GetBindingText(URigVMPin * ModelPin) const
```

AST · строки 71–79

```
73 Если (ModelPin && ModelPin->GetGraph())
75   Объявляет — const FString VariablePath = ModelPin->GetBoundVariablePath();
76   Возвращает FText::FromString(VariablePath)
78 Возвращает FText()
```

<a id="sym-741630"></a>

## SRigVMGraphVariableBinding::GetBindingText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 81 · function

```
FText SRigVMGraphVariableBinding::GetBindingText() const
```

AST · строки 81–96

```
83 Если (ModelPins.Num() > 0)
85   Объявляет — const FText FirstText = GetBindingText(ModelPins[0]);
86   Цикл — for(int32 Index = 1; Index < ModelPins.Num(); Index++)
88     Если (!GetBindingText(ModelPins[Index]).EqualTo(FirstText))
90       Возвращает RigVMGraphVariableBindingMultipleValues
93   Возвращает FirstText
95 Возвращает FText()
```

<a id="sym-741631"></a>

## SRigVMGraphVariableBinding::GetBindingImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 98 · function

```
const FSlateBrush * SRigVMGraphVariableBinding::GetBindingImage() const
```

AST · строки 98–111

```
100 Объявляет — static const FLazyName TypeIcon(TEXT("Kismet.VariableList.TypeIcon"));
101 Объявляет — static const FLazyName ArrayTypeIcon(TEXT("Kismet.VariableList.ArrayTypeIcon"));
103 Если (ModelPins.Num() > 0)
105   Если (ModelPins[0]->IsArray())
107     Возвращает FAppStyle::GetBrush(ArrayTypeIcon)
110 Возвращает FAppStyle::GetBrush(TypeIcon)
```

<a id="sym-741632"></a>

## SRigVMGraphVariableBinding::GetBindingColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 113 · function

```
FLinearColor SRigVMGraphVariableBinding::GetBindingColor() const
```

AST · строки 113–180

```
115 Если (Blueprint)
117   Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
118   Объявляет — FName BoundVariable(NAME_None);
120   Если (ModelPins.Num() > 0)
122     Записывает в BoundVariable значение *ModelPins[0]->GetBoundVariableName()
125   Перебор — for (const FRigVMGraphVariableDescription& VariableDescription : Blueprint->GetAssetVariables())
127     Если (VariableDescription.Name == BoundVariable)
129       Объявляет — const FEdGraphPinType EdPinType = RigVMTypeUtils::PinTypeFromRigVMVariableDescription(VariableDescription);
130       Возвращает Schema->GetPinTypeColor(EdPinType)
134   Если (ModelPins.Num() > 0)
136     Объявляет — URigVMGraph* Model = ModelPins[0]->GetGraph();
137     Если (Model == nullptr)
139       Возвращает FLinearColor::Red
141     Если (BoundVariable.IsNone() && ModelPins[0]->IsDefinedAsInputVariable())
143       Возвращает FLinearColor::Red
146     Объявляет — const TArray<FRigVMGraphVariableDescription>& LocalVariables = Model->GetLocalVariables(true);
147     Перебор — for(const FRigVMGraphVariableDescription& LocalVariable : LocalVariables)
149       Объявляет — const FRigVMExternalVariable ExternalVariable = LocalVariable.ToExternalVariable();
150       Если (!ExternalVariable.IsValid(true))
152         Переходит к следующей итерации — continue;
155       Если (ExternalVariable.GetName() == BoundVariable)
157         Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(ExternalVariable);
158         Возвращает Schema->GetPinTypeColor(PinType)
162     Объявляет — const TArray<FRigVMGraphVariableDescription>& InputVariables = Model->GetInputVariables();
163     Перебор — for(const FRigVMGraphVariableDescription& InputVariable : InputVariables)
165       Объявляет — const FRigVMExternalVariable ExternalVariable = InputVariable.ToExternalVariable();
166       Если (!ExternalVariable.IsValid(true))
168         Переходит к следующей итерации — continue;
171       Если (ExternalVariable.GetName() == BoundVariable)
173         Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(ExternalVariable);
174         Возвращает Schema->GetPinTypeColor(PinType)
179 Возвращает FLinearColor::White
```

<a id="sym-741633"></a>

## SRigVMGraphVariableBinding::OnCanBindProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 182 · function

```
bool SRigVMGraphVariableBinding::OnCanBindProperty(FProperty * InProperty) const
```

AST · строки 182–199

```
184 Если (InProperty == BindingArgs.Property)
186   Возвращает true
189 Если (InProperty)
191   Объявляет — const FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(FGuid(), InProperty, nullptr);
192   Если (ModelPins.Num() > 0)
194     Возвращает ModelPins[0]->CanBeBoundToVariable(ExternalVariable)
198 Возвращает false
```

<a id="sym-741634"></a>

## SRigVMGraphVariableBinding::OnCanBindToClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 201 · function

```
bool SRigVMGraphVariableBinding::OnCanBindToClass(UClass * InClass) const
```

AST · строки 201–208

```
203 Если (InClass)
205   Возвращает InClass->ClassGeneratedBy == Blueprint.GetObject()
207 Возвращает true
```

<a id="sym-741635"></a>

## SRigVMGraphVariableBinding::OnAddBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 210 · function

```
void SRigVMGraphVariableBinding::OnAddBinding(FName InPropertyName,const TArray<FBindingChainElement> & InBindingChain)
```

AST · строки 210–232

```
212 Если (Blueprint)
214   Объявляет — TArray<FString> Parts;
215   Перебор — for (const FBindingChainElement& ChainElement : InBindingChain)
218     Если (!ChainElement.Field.GetFName().IsNone())
220       Вызывает Parts.Add(ChainElement.Field.GetName())
224   Если (ModelPins.Num() > 0)
226     Перебор — for(URigVMPin* ModelPin : ModelPins)
228       Вызывает Blueprint->GetController(ModelPin->GetGraph())->BindPinToVariable(ModelPin->GetPinPath(), FString::Join(Parts, TEXT(".")), true /* undo */, true /* python */)
```

<a id="sym-741636"></a>

## SRigVMGraphVariableBinding::OnCanRemoveBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 234 · function

```
bool SRigVMGraphVariableBinding::OnCanRemoveBinding(FName InPropertyName)
```

AST · строки 234–237

```
236 Возвращает bCanRemoveBinding
```

<a id="sym-741637"></a>

## SRigVMGraphVariableBinding::OnRemoveBinding

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 239 · function

```
void SRigVMGraphVariableBinding::OnRemoveBinding(FName InPropertyName)
```

AST · строки 239–251

```
241 Если (Blueprint)
243   Если (ModelPins.Num() > 0)
245     Перебор — for(URigVMPin* ModelPin : ModelPins)
247       Вызывает Blueprint->GetController(ModelPin->GetGraph())->UnbindPinFromVariable(ModelPin->GetPinPath(), true /* undo */, true /* python */)
```

<a id="sym-741638"></a>

## SRigVMGraphVariableBinding::FillLocalVariableMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 253 · function

```
void SRigVMGraphVariableBinding::FillLocalVariableMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 253–343

```
255 Если (ModelPins.Num() == 0)
257   Завершает вызов без значения
260 Объявляет — URigVMGraph* Model = ModelPins[0]->GetGraph();
261 Если (Model == nullptr)
263   Завершает вызов без значения
266 Объявляет — const bool bAllowInputArguments = !ModelPins[0]->IsDefinedAsInputVariable();
267 Объявляет — constexpr bool bAllowInputVariables = true;
269 Объявляет — TArray<FRigVMGraphVariableDescription> ValidVariables;
270 Объявляет — const TArray<FRigVMGraphVariableDescription>& LocalVariables = Model->GetLocalVariables(bAllowInputArguments);
271 Перебор — for(const FRigVMGraphVariableDescription& LocalVariable : LocalVariables)
273   Объявляет — const FRigVMExternalVariable ExternalVariable = LocalVariable.ToExternalVariable();
274   Если (!ExternalVariable.IsValid(true))
276     Переходит к следующей итерации — continue;
278   Если (!ModelPins[0]->CanBeBoundToVariable(ExternalVariable))
280     Переходит к следующей итерации — continue;
282   Вызывает ValidVariables.Add(LocalVariable)
284 Объявляет — const TArray<FRigVMGraphVariableDescription>& InputVariables = Model->GetInputVariables();
285 Перебор — for(const FRigVMGraphVariableDescription& InputVariable : InputVariables)
287   Объявляет — const FRigVMExternalVariable ExternalVariable = InputVariable.ToExternalVariable();
288   Если (!ExternalVariable.IsValid(true))
290     Переходит к следующей итерации — continue;
292   Если (!ModelPins[0]->CanBeBoundToVariable(ExternalVariable))
294     Переходит к следующей итерации — continue;
296   Вызывает ValidVariables.Add(InputVariable)
299 Если (ValidVariables.IsEmpty())
301   Завершает вызов без значения
304 Вызывает MenuBuilder.BeginSection("Variables", LOCTEXT("Variables", "Variables"))
306 Объявляет — static const FLazyName PropertyIcon(TEXT("Kismet.VariableList.TypeIcon"));
307 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
309 Перебор — for(const FRigVMGraphVariableDescription& ValidVariable : ValidVariables)
311   Объявляет — const FRigVMExternalVariable ExternalVariable = ValidVariable.ToExternalVariable();
312   Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromExternalVariable(ExternalVariable);
314   Вызывает MenuBuilder.AddMenuEntry( FUIAction(FExecuteAction::CreateSP(this, &SRigVMGraphVariableBinding::HandleBindToLocalVariable, ValidVariable)), SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(18.0f, 0.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType, true)) .ColorAndOpacity(Schema->GetPinTypeColor(PinType)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(ValidVariable.Name)) ])
342 Вызывает MenuBuilder.EndSection()
```

<a id="sym-741639"></a>

## SRigVMGraphVariableBinding::HandleBindToLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 345 · function

```
void SRigVMGraphVariableBinding::HandleBindToLocalVariable(FRigVMGraphVariableDescription InLocalVariable)
```

AST · строки 345–368

```
347 Если (ModelPins.IsEmpty() || (Blueprint == nullptr))
349   Завершает вызов без значения
352 Перебор — for(URigVMPin* ModelPin : ModelPins)
354   Объявляет — URigVMGraph* Model = ModelPin->GetGraph();
355   Если (Model == nullptr)
357     Переходит к следующей итерации — continue;
360   Объявляет — URigVMController* Controller = Blueprint->GetOrCreateController(Model);
361   Если (Controller == nullptr)
363     Переходит к следующей итерации — continue;
366   Вызывает Controller->BindPinToVariable(ModelPin->GetPinPath(), InLocalVariable.Name.ToString(), true, true)
```

<a id="sym-741640"></a>

## SRigVMGraphPinVariableBinding::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 372 · function

```
void SRigVMGraphPinVariableBinding::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 372–378

```
374 Записывает в this->ModelPins значение InArgs._ModelPins
375 Записывает в this->Blueprint значение InArgs._Asset
377 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741641"></a>

## SRigVMGraphPinVariableBinding::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableBinding.cpp, строка 380 · function

```
TSharedRef<SWidget> SRigVMGraphPinVariableBinding::GetDefaultValueWidget()
```

AST · строки 380–385

```
382 Возвращает SNew(SRigVMGraphVariableBinding) .Asset(Blueprint) .ModelPins(ModelPins)
```

<a id="sym-741642"></a>

## SRigVMGraphPinVariableName::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 13 · function

```
void SRigVMGraphPinVariableName::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 13–16

```
15 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-741643"></a>

## SRigVMGraphPinVariableName::GetDefaultValueWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 18 · function

```
TSharedRef<SWidget> SRigVMGraphPinVariableName::GetDefaultValueWidget()
```

AST · строки 18–51

```
20 Объявляет — URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GraphPinObj->GetOwningNode());
21 Объявляет — URigVMGraph* Model = RigNode->GetModelNode()->GetGraph();
23 Объявляет — TSharedPtr<FString> InitialSelected;
25 Объявляет — TArray<TSharedPtr<FString>>& LocalVariableNames = GetVariableNames();
26 Перебор — for (TSharedPtr<FString> Item : LocalVariableNames)
28   Если (Item->Equals(GetVariableNameText().ToString()))
30     Записывает в InitialSelected значение Item
34 Возвращает SNew(SBox) .MinDesiredWidth(150.f) .MaxDesiredWidth(400.f) [ SAssignNew(NameComboBox, SRigVMGraphPinEditableNameValueWidget) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .OptionsSource(&VariableNames) .OnGenerateWidget(this, &SRigVMGraphPinVariableName::MakeVariableNameItemWidget) .OnSelectionChanged(this, &SRigVMGraphPinVariableName::OnVariableNameChanged) .OnComboBoxOpening(this, &SRigVMGraphPinVariableName::OnVariableNameComboBox) .InitiallySelectedItem(InitialSelected) .Content() [ SNew(STextBlock) .Text(this, &SRigVMGraphPinVariableName::GetVariableNameText) ] ]
```

<a id="sym-741644"></a>

## SRigVMGraphPinVariableName::GetVariableNameText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 53 · function

```
FText SRigVMGraphPinVariableName::GetVariableNameText() const
```

AST · строки 53–56

```
55 Возвращает FText::FromString( GraphPinObj->GetDefaultAsString() )
```

<a id="sym-741645"></a>

## SRigVMGraphPinVariableName::SetVariableNameText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 58 · function

```
void SRigVMGraphPinVariableName::SetVariableNameText(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 58–66

```
60 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
62   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeVariableNamePinValue", "Change Bone Name Pin Value" ) );
63   Вызывает GraphPinObj->Modify()
64   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-741646"></a>

## SRigVMGraphPinVariableName::MakeVariableNameItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 68 · function

```
TSharedRef<SWidget> SRigVMGraphPinVariableName::MakeVariableNameItemWidget(TSharedPtr<FString> InItem)
```

AST · строки 68–71

```
70 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-741647"></a>

## SRigVMGraphPinVariableName::OnVariableNameChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 73 · function

```
void SRigVMGraphPinVariableName::OnVariableNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 73–80

```
75 Если (SelectInfo != ESelectInfo::Direct)
77   Объявляет — FString NewValue = *NewSelection.Get();
78   Вызывает SetVariableNameText(FText::FromString(NewValue), ETextCommit::OnEnter)
```

<a id="sym-741648"></a>

## SRigVMGraphPinVariableName::OnVariableNameComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 82 · function

```
void SRigVMGraphPinVariableName::OnVariableNameComboBox()
```

AST · строки 82–95

```
84 Объявляет — TSharedPtr<FString> CurrentlySelected;
85 Объявляет — TArray<TSharedPtr<FString>>& LocalVariableNames = GetVariableNames();
86 Перебор — for (TSharedPtr<FString> Item : LocalVariableNames)
88   Если (Item->Equals(GetVariableNameText().ToString()))
90     Записывает в CurrentlySelected значение Item
94 Вызывает NameComboBox->SetSelectedItem(CurrentlySelected)
```

<a id="sym-741649"></a>

## SRigVMGraphPinVariableName::GetVariableNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 97 · function

```
TArray<TSharedPtr<FString>> & SRigVMGraphPinVariableName::GetVariableNames()
```

Границы Ctags · строки 97–140

```
99 Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(GraphPinObj->GetOwningNode()))
101   Если (URigVMVariableNode* ModelNode = Cast<URigVMVariableNode>(RigNode->GetModelNode()))
103     Вызывает VariableNames.Reset()
105     Объявляет — FRigVMGraphVariableDescription MyDescription = ModelNode->GetVariableDescription();
107     Объявляет — TArray<FRigVMGraphVariableDescription> VariableDescriptions = ModelNode->GetGraph()->GetVariableDescriptions();
108     Вызывает Algo::SortBy(VariableDescriptions, &FRigVMGraphVariableDescription::Name, FNameLexicalLess())
110     Перебор — for (FRigVMGraphVariableDescription& VariableDescription : VariableDescriptions)
112       Если (VariableDescription.CPPType == MyDescription.CPPType)
114         Вызывает VariableNames.Add(MakeShared<FString>(VariableDescription.Name.ToString()))
118     Если (FRigVMEditorAssetInterfacePtr Blueprint = ModelNode->GetGraph()->GetOuter())
120       Перебор — for (FRigVMGraphVariableDescription& BPVariable : Blueprint->GetAssetVariables())
122         Объявляет — FRigVMGraphVariableDescription* Found = VariableDescriptions.FindByPredicate([&BPVariable](const FRigVMGraphVariableDescription& Description) { if (Description.Name == BPVariable.Name) { return true; } return false; });
130         Если (!Found)
132           Вызывает VariableNames.Add(MakeShared<FString>(BPVariable.Name.ToString()))
139 Возвращает VariableNames
```

<a id="sym-741650"></a>

## SRigVMGraphPinVariableName::GetVariableNames::__anon6c2c8ed10102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMGraphPinVariableName.cpp, строка 122 · function

```
SRigVMGraphPinVariableName::GetVariableNames::__anon6c2c8ed10102(const FRigVMGraphVariableDescription& Description)
```

Лямбда AST · строки 122–128

```
122 Захват лямбды — [&BPVariable]
123 Если (Description.Name == BPVariable.Name)
125   Возвращает true
127 Возвращает false
```

<a id="sym-741651"></a>

## SRigVMLogWidget::SRigVMLogWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 11 · function

```
SRigVMLogWidget::SRigVMLogWidget()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-741652"></a>

## SRigVMLogWidget::~SRigVMLogWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 15 · function

```
SRigVMLogWidget::~SRigVMLogWidget()
```

AST · строки 15–24

```
17 Перебор — for(const TWeakPtr<IMessageLogListing>& Listing : BoundListings)
19   Если (Listing.IsValid())
21     Вызывает Listing.Pin()->OnDataChanged().RemoveAll(this)
```

<a id="sym-741653"></a>

## SRigVMLogWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 26 · function

```
void SRigVMLogWidget::Construct(const FArguments & InArgs)
```

AST · строки 26–44

```
29 Записывает в ListingModel значение FMessageLogListingModel::Create(InArgs._LogName)
30 Записывает в ListingView значение FMessageLogListingViewModel::Create(ListingModel.ToSharedRef(), InArgs._LogLabel)
31 Вызывает ListingView->SetShowFilters(InArgs._ShowFilters)
32 Вызывает ListingView->SetAllowClear(InArgs._AllowClear)
33 Вызывает ListingView->SetDiscardDuplicates(InArgs._DiscardDuplicates)
34 Вызывает ListingView->SetScrollToBottom(InArgs._ScrollToBottom)
36 Операция — ChildSlot [ SNew(SBox) .HeightOverride(InArgs._HeightOverride) [ SNew(SMessageLogListing, ListingView.ToSharedRef()) ] ]
```

<a id="sym-741654"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 46 · function

```
void SRigVMLogWidget::BindLog(const FName & InLogName)
```

AST · строки 46–54

```
48 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
49 Если (MessageLogModule.IsRegisteredLogListing(InLogName))
51   Объявляет — const TSharedRef<IMessageLogListing> Listing = MessageLogModule.GetLogListing(InLogName);
52   Вызывает BindLog(Listing)
```

<a id="sym-741655"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 56 · function

```
void SRigVMLogWidget::UnbindLog(const FName & InLogName)
```

AST · строки 56–64

```
58 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
59 Если (MessageLogModule.IsRegisteredLogListing(InLogName))
61   Объявляет — const TSharedRef<IMessageLogListing> Listing = MessageLogModule.GetLogListing(InLogName);
62   Вызывает UnbindLog(Listing)
```

<a id="sym-741656"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 66 · function

```
void SRigVMLogWidget::BindLog(TSharedPtr<IMessageLogListing> InListing)
```

AST · строки 66–78

```
68 Если (InListing.IsValid())
70   Объявляет — const TWeakPtr<IMessageLogListing> WeakListing = InListing.ToWeakPtr();
71   Если (!BoundListings.Contains(WeakListing))
73     Вызывает BoundListings.Add(WeakListing)
74     Записывает в ListingInfo.FindOrAdd(InListing->GetName()) значение FBoundListingInfo(*InListing.Get())
75     Операция — (void)InListing->OnDataChanged().AddSP(this, &SRigVMLogWidget::OnBoundListingChanged, WeakListing)
```

<a id="sym-741657"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 80 · function

```
void SRigVMLogWidget::UnbindLog(TSharedPtr<IMessageLogListing> InListing)
```

AST · строки 80–88

```
82 Если (InListing.IsValid())
84   Вызывает BoundListings.Remove(InListing.ToWeakPtr())
85   Вызывает ListingInfo.Remove(InListing->GetName())
86   Операция — (void)InListing->OnDataChanged().RemoveAll(this)
```

<a id="sym-741658"></a>

## SRigVMLogWidget::BindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 90 · function

```
void SRigVMLogWidget::BindLog(const FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

AST · строки 90–113

```
92 Объявляет — TSharedPtr<IMessageLogListing> Listing = nullptr;
93 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
95 Объявляет — const FName LogName = InRigVMBlueprint->GetCompileLog().GetLogName();
98 Если (MessageLogModule.IsRegisteredLogListing(LogName))
100   Записывает в Listing значение MessageLogModule.GetLogListing(LogName)
102 Иначе
104   Объявляет — FMessageLogInitializationOptions LogInitOptions;
105   Записывает в LogInitOptions.bShowInLogWindow значение false
106   Записывает в Listing значение MessageLogModule.CreateLogListing(LogName, LogInitOptions)
109 Если (Listing)
111   Вызывает BindLog(Listing)
```

<a id="sym-741659"></a>

## SRigVMLogWidget::UnbindLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 115 · function

```
void SRigVMLogWidget::UnbindLog(const FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

AST · строки 115–138

```
117 Объявляет — TSharedPtr<IMessageLogListing> Listing = nullptr;
118 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
120 Объявляет — const FName LogName = InRigVMBlueprint->GetCompileLog().GetLogName();
123 Если (MessageLogModule.IsRegisteredLogListing(LogName))
125   Записывает в Listing значение MessageLogModule.GetLogListing(LogName)
127 Иначе
129   Объявляет — FMessageLogInitializationOptions LogInitOptions;
130   Записывает в LogInitOptions.bShowInLogWindow значение false
131   Записывает в Listing значение MessageLogModule.CreateLogListing(LogName, LogInitOptions)
134 Если (Listing)
136   Вызывает UnbindLog(Listing)
```

<a id="sym-741660"></a>

## SRigVMLogWidget::OnBoundListingChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 140 · function

```
void SRigVMLogWidget::OnBoundListingChanged(TWeakPtr<IMessageLogListing> InWeakListing)
```

AST · строки 140–156

```
142 Если (!InWeakListing.IsValid())
144   Завершает вызов без значения
147 Объявляет — const IMessageLogListing* Listing = InWeakListing.Pin().Get();
149 Объявляет — FBoundListingInfo& Info = ListingInfo.FindChecked(Listing->GetName());
151 Объявляет — const TArray< TSharedRef<class FTokenizedMessage> >& Messages = Listing->GetFilteredMessages();
152 Цикл с условием — while(Messages.Num() > Info.NumMessages)
154   Вызывает ListingModel->AddMessage(Messages[Info.NumMessages++])
```

<a id="sym-741661"></a>

## SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMLogWidget.cpp, строка 158 · function

```
SRigVMLogWidget::FBoundListingInfo::FBoundListingInfo(const IMessageLogListing & InListing)
```

Границы Ctags · строки 158–161

```
160 Пустое тело функции.
```

<a id="sym-741662"></a>

## SRigVMNodeLayoutWidget::SRigVMNodeLayoutWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 18 · function

```
SRigVMNodeLayoutWidget::SRigVMNodeLayoutWidget()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-741663"></a>

## SRigVMNodeLayoutWidget::~SRigVMNodeLayoutWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 22 · function

```
SRigVMNodeLayoutWidget::~SRigVMNodeLayoutWidget()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-741664"></a>

## SRigVMNodeLayoutWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 26 · function

```
void SRigVMNodeLayoutWidget::Construct(const FArguments & InArgs)
```

AST · строки 26–100

```
29 Записывает в OnGetUncategorizedPins значение InArgs._OnGetUncategorizedPins
30 Записывает в OnGetCategories значение InArgs._OnGetCategories
31 Записывает в OnCategoryAdded значение InArgs._OnCategoryAdded
32 Записывает в OnCategoryRemoved значение InArgs._OnCategoryRemoved
33 Записывает в OnCategoryRenamed значение InArgs._OnCategoryRenamed
34 Записывает в OnGetElementLabel значение InArgs._OnGetElementLabel
35 Записывает в OnElementLabelChanged значение InArgs._OnElementLabelChanged
36 Записывает в OnGetElementCategory значение InArgs._OnGetElementCategory
37 Записывает в OnGetElementIndexInCategory значение InArgs._OnGetElementIndexInCategory
38 Записывает в OnGetElementColor значение InArgs._OnGetElementColor
39 Записывает в OnGetElementIcon значение InArgs._OnGetElementIcon
40 Записывает в OnElementIndexInCategoryChanged значение InArgs._OnElementIndexInCategoryChanged
41 Записывает в OnElementCategoryChanged значение InArgs._OnElementCategoryChanged
42 Записывает в OnGetStructuralHash значение InArgs._OnGetStructuralHash
43 Записывает в OnValidateCategoryName значение InArgs._OnValidateCategoryName
44 Записывает в OnValidateElementName значение InArgs._OnValidateElementName
46 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 4, 4, 0) [ SNew(SPositiveActionButton) .OnClicked(this, &SRigVMNodeLayoutWidget::HandleAddCategory) .Cursor(EMouseCursor::Default) .Visibility_Lambda([this]() { return IsNodeLayoutEditable() ? EVisibility::Visible : EVisibility::Collapsed; }) .ToolTipText(LOCTEXT("AddCategory", "Add Category")) .Text(LOCTEXT("AddCategory", "Add Category")) ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) .Padding(4, 4, 4, 4) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxScrollBoxSize) [ SNew(SScrollBox) +SScrollBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<TSharedPtr<FNodeLayoutRow>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&NodeLayoutRows) .OnGenerateRow(this, &SRigVMNodeLayoutWidget::GenerateRow) .OnGetChildren(this, &SRigVMNodeLayoutWidget::GetChildrenForRow) .OnExpansionChanged(this, &SRigVMNodeLayoutWidget::OnItemExpansionChanged) .OnSelectionChanged(this, &SRigVMNodeLayoutWidget::OnItemSelectionChanged) ] ] ] ] ]
94 Вызывает Refresh()
96 Если (OnGetStructuralHash.IsBound())
98   Вызывает SetCanTick(true)
```

<a id="sym-741665"></a>

## SRigVMNodeLayoutWidget::Construct::__anonf8006ed90102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 59 · function

```
SRigVMNodeLayoutWidget::Construct::__anonf8006ed90102()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this]
60 Возвращает IsNodeLayoutEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741666"></a>

## SRigVMNodeLayoutWidget::Refresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 102 · function

```
void SRigVMNodeLayoutWidget::Refresh()
```

AST · строки 102–268

```
104 Операция — struct FItemState : FNodeLayoutRow::FState { static void RecordItemState(const TSharedPtr<FNodeLayoutRow>& InRow, TMap<FString, FItemState>& OutItemStates) { FItemState State; *static_cast<FNodeLayoutRow::FState*>(&State) = InRow->State; OutItemStates.FindOrAdd(InRow->Path, State); RecordItemStates(InRow->ChildRows, OutItemStates); } static void RecordItemStates(const TArray<TSharedPtr<FNodeLayoutRow>>& InRows, TMap<FString, FItemState>& OutItemStates) { for(const TSharedPtr<FNodeLayoutRow>& Row : InRows) { RecordItemState(Row, OutItemStates); } } static void ApplyItemState(const TSharedPtr<FNodeLayoutRow>& InOutRow, const TMap<FString, FItemState>& InItemStates) { if(const FItemState* State = InItemStates.Find(InOutRow->Path)) { InOutRow->State = *State; } ApplyItemStates(InOutRow->ChildRows, InItemStates); } static void ApplyItemStates(const TArray<TSharedPtr<FNodeLayoutRow>>& InOutRows, const TMap<FString, FItemState>& InItemStates) { for(const TSharedPtr<FNodeLayoutRow>& Row : InOutRows) { ApplyItemState(Row, InItemStates); } } }
140 Объявляет — TMap<FString, FItemState> ItemStates;
141 Вызывает FItemState::RecordItemStates(NodeLayoutRows, ItemStates)
142 Вызывает NodeLayoutRows.Reset()
144 Объявляет — TMap<FString, TSharedPtr<FNodeLayoutRow>> PathToRow;
146 Объявляет — auto AddElement = [&PathToRow, this](const FString& InElementPath, bool bAddToList) -> TSharedPtr<FNodeLayoutRow> { TSharedPtr<FNodeLayoutRow> Row = MakeShareable(new FNodeLayoutRow); Row->bIsCategory = false; Row->bIsUncategorized = true; Row->Path = Row->Label = InElementPath; if(bAddToList) { FString ParentPath; if(RigVMStringUtils::SplitPinPathAtEnd(Row->Path, ParentPath, Row->Label)) { if(const TSharedPtr<FNodeLayoutRow>* ParentRow = PathToRow.Find(ParentPath)) { (*ParentRow)->ChildRows.Add(Row); } else { NodeLayoutRows.Add(Row); } } else { NodeLayoutRows.Add(Row); } } PathToRow.Add(Row->Path, Row); // use the user defined label if need be if(OnGetElementLabel.IsBound()) { const FString Label = OnGetElementLabel.Execute(Row->Path); if(!Label.IsEmpty()) { Row->Label = Label; } } if(OnGetElementColor.IsBound()) { Row->Color = OnGetElementColor.Execute(Row->Path); } if(OnGetElementIcon.IsBound()) { Row->Icon = OnGetElementIcon.Execute(Row->Path); } return Row; };
195 Если (OnGetCategories.IsBound())
197   Объявляет — const TArray<FRigVMPinCategory> Categories = OnGetCategories.Execute();
198   Перебор — for(const FRigVMPinCategory& Category : Categories)
200     Объявляет — TSharedPtr<FNodeLayoutRow> Row = MakeShareable(new FNodeLayoutRow);
201     Записывает в Row->bIsCategory значение true
202     Записывает в Row->bIsUncategorized значение true
203     Записывает в Row->Path значение Category.Path
204     Записывает в Row->Label значение Category.GetName()
206     Записывает в Row->State.bExpanded значение true
208     Объявляет — FString ParentPath, LastBit;
208     Операция — ;
209     Если (RigVMStringUtils::SplitNodePathAtEnd(Row->Path, ParentPath, LastBit))
211       Если (const TSharedPtr<FNodeLayoutRow>* ParentRow = PathToRow.Find(ParentPath))
213         Вызывает (*ParentRow)->ChildRows.Add(Row)
215       Иначе
217         Вызывает NodeLayoutRows.Add(Row)
220     Иначе
222       Вызывает NodeLayoutRows.Add(Row)
224     Вызывает PathToRow.Add(Row->Path, Row)
226     Перебор — for(const FString& Element : Category.Elements)
228       Объявляет — TSharedPtr<FNodeLayoutRow> ElementRow = AddElement(Element, false);
229       Записывает в ElementRow->bIsUncategorized значение false
230       Вызывает Row->ChildRows.Add(ElementRow)
233     Если (!ItemStates.Contains(Row->Path))
235       Объявляет — FItemState State;
236       Записывает в *static_cast<FNodeLayoutRow::FState*>(&State) значение Row->State
237       Вызывает ItemStates.Add(Row->Path, State)
242 Если (OnGetUncategorizedPins.IsBound())
244   Объявляет — const TArray<FString> PinPaths = OnGetUncategorizedPins.Execute();
245   Перебор — for(const FString& PinPath : PinPaths)
247     Операция — (void)AddElement(PinPath, true)
251 Вызывает TreeView->RequestTreeRefresh()
253 Вызывает FItemState::ApplyItemStates(NodeLayoutRows, ItemStates)
254 Вызывает TreeView->ClearSelection()
256 Перебор — for(const TPair<FString, FItemState>& Pair : ItemStates)
258   Если (const TSharedPtr<FNodeLayoutRow>* RowPtr = PathToRow.Find(Pair.Key))
260     Объявляет — const TSharedPtr<FNodeLayoutRow>& Row = *RowPtr;
261     Если (Row)
263       Вызывает TreeView->SetItemExpansion(Row, Pair.Value.bExpanded)
264       Вызывает TreeView->SetItemSelection(Row, Pair.Value.bSelected)
```

<a id="sym-741667"></a>

## SRigVMNodeLayoutWidget::Refresh::FItemState::RecordItemState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 106 · function

```
void SRigVMNodeLayoutWidget::Refresh::FItemState::RecordItemState(const TSharedPtr<FNodeLayoutRow> & InRow,TMap<FString,FItemState> & OutItemStates)
```

AST · строки 106–112

```
108 Объявляет — FItemState State;
109 Записывает в *static_cast<FNodeLayoutRow::FState*>(&State) значение InRow->State
110 Вызывает OutItemStates.FindOrAdd(InRow->Path, State)
111 Вызывает RecordItemStates(InRow->ChildRows, OutItemStates)
```

<a id="sym-741668"></a>

## SRigVMNodeLayoutWidget::Refresh::FItemState::RecordItemStates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 114 · function

```
void SRigVMNodeLayoutWidget::Refresh::FItemState::RecordItemStates(const TArray<TSharedPtr<FNodeLayoutRow>> & InRows,TMap<FString,FItemState> & OutItemStates)
```

AST · строки 114–120

```
116 Перебор — for(const TSharedPtr<FNodeLayoutRow>& Row : InRows)
118   Вызывает RecordItemState(Row, OutItemStates)
```

<a id="sym-741669"></a>

## SRigVMNodeLayoutWidget::Refresh::FItemState::ApplyItemState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 122 · function

```
void SRigVMNodeLayoutWidget::Refresh::FItemState::ApplyItemState(const TSharedPtr<FNodeLayoutRow> & InOutRow,const TMap<FString,FItemState> & InItemStates)
```

AST · строки 122–129

```
124 Если (const FItemState* State = InItemStates.Find(InOutRow->Path))
126   Записывает в InOutRow->State значение *State
128 Вызывает ApplyItemStates(InOutRow->ChildRows, InItemStates)
```

<a id="sym-741670"></a>

## SRigVMNodeLayoutWidget::Refresh::FItemState::ApplyItemStates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 131 · function

```
void SRigVMNodeLayoutWidget::Refresh::FItemState::ApplyItemStates(const TArray<TSharedPtr<FNodeLayoutRow>> & InOutRows,const TMap<FString,FItemState> & InItemStates)
```

AST · строки 131–137

```
133 Перебор — for(const TSharedPtr<FNodeLayoutRow>& Row : InOutRows)
135   Вызывает ApplyItemState(Row, InItemStates)
```

<a id="sym-741671"></a>

## SRigVMNodeLayoutWidget::Refresh::__anonf8006ed90202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 147 · function

```
TSharedPtr<FNodeLayoutRow> SRigVMNodeLayoutWidget::Refresh::__anonf8006ed90202(const FString& InElementPath, bool bAddToList)
```

Лямбда AST · строки 147–193

```
146 Захват лямбды — [&PathToRow, this]
148 Объявляет — TSharedPtr<FNodeLayoutRow> Row = MakeShareable(new FNodeLayoutRow);
149 Записывает в Row->bIsCategory значение false
150 Записывает в Row->bIsUncategorized значение true
151 Записывает в Row->Path значение Row->Label = InElementPath
153 Если (bAddToList)
155   Объявляет — FString ParentPath;
156   Если (RigVMStringUtils::SplitPinPathAtEnd(Row->Path, ParentPath, Row->Label))
158     Если (const TSharedPtr<FNodeLayoutRow>* ParentRow = PathToRow.Find(ParentPath))
160       Вызывает (*ParentRow)->ChildRows.Add(Row)
162     Иначе
164       Вызывает NodeLayoutRows.Add(Row)
167   Иначе
169     Вызывает NodeLayoutRows.Add(Row)
172 Вызывает PathToRow.Add(Row->Path, Row)
175 Если (OnGetElementLabel.IsBound())
177   Объявляет — const FString Label = OnGetElementLabel.Execute(Row->Path);
178   Если (!Label.IsEmpty())
180     Записывает в Row->Label значение Label
183 Если (OnGetElementColor.IsBound())
185   Записывает в Row->Color значение OnGetElementColor.Execute(Row->Path)
187 Если (OnGetElementIcon.IsBound())
189   Записывает в Row->Icon значение OnGetElementIcon.Execute(Row->Path)
192 Возвращает Row
```

<a id="sym-741672"></a>

## SRigVMNodeLayoutWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 270 · function

```
void SRigVMNodeLayoutWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 270–283

```
272 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
274 Если (OnGetStructuralHash.IsBound())
276   Объявляет — const uint32 CurrentStructuralHash = OnGetStructuralHash.Execute();
277   Если (!LastStructuralHash.IsSet() || LastStructuralHash.GetValue() != CurrentStructuralHash)
279     Записывает в LastStructuralHash значение CurrentStructuralHash
280     Вызывает Refresh()
```

<a id="sym-741673"></a>

## SRigVMNodeLayoutWidget::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 285 · function

```
FReply SRigVMNodeLayoutWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 285–297

```
287 Если (InKeyEvent.GetKey() == EKeys::F2)
289   Объявляет — const TArray<TSharedPtr<FNodeLayoutRow>> SelectedRows = TreeView->GetSelectedItems();
290   Если (!SelectedRows.IsEmpty())
292     Вызывает SelectedRows[0]->RequestRename()
293     Возвращает FReply::Handled()
296 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-741674"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::~SRigVMNowLayoutRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 299 · function

```
SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::~SRigVMNowLayoutRow()
```

Границы Ctags · строки 299–301

```
300 Пустое тело функции.
```

<a id="sym-741675"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 303 · function

```
void SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

Границы Ctags · строки 303–401

```
305 Записывает в NodeLayoutRow значение InArgs._NodeLayoutRow
306 Вызывает check(NodeLayoutRow.IsValid())
307 Записывает в OnGetCategories значение InArgs._OnGetCategories
308 Записывает в OnCategoryRenamed значение InArgs._OnCategoryRenamed
309 Записывает в OnElementLabelChanged значение InArgs._OnElementLabelChanged
310 Записывает в OnElementCategoryChanged значение InArgs._OnElementCategoryChanged
311 Записывает в OnCategoryRemoved значение InArgs._OnCategoryRemoved
312 Записывает в OnValidateCategoryName значение InArgs._OnValidateCategoryName
313 Записывает в OnValidateElementName значение InArgs._OnValidateElementName
315 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
317 Записывает в LabelEditWidget значение ConstructLabel(NodeLayoutRow, HorizontalBox, this)
319 Если (NodeLayoutRow->IsCategory() || NodeLayoutRow->IsCategorizedPin())
321   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) [ SNew(SSpacer) ]
327   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ToolTipText_Lambda([this]() { if(NodeLayoutRow->IsCategory()) { return LOCTEXT("RemoveCategory", "Remove category"); } return LOCTEXT("RemoveFromCategory", "Remove from category"); }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .Visibility_Lambda([this]() { if(NodeLayoutRow->IsCategory()) { if(OnGetCategories.IsBound()) { if(OnGetCategories.Execute().Num() > 1) { return EVisibility::Collapsed; } } } return EVisibility::Visible; }) .OnClicked_Lambda([this]() -> FReply { if(NodeLayoutRow->IsCategory()) { if(OnCategoryRemoved.IsBound()) { OnCategoryRemoved.Execute(NodeLayoutRow->Path); return FReply::Handled(); } } else { if(OnElementCategoryChanged.IsBound()) { OnElementCategoryChanged.Execute(NodeLayoutRow->Path, FString()); return FReply::Handled(); } } return FReply::Unhandled(); }) .ContentPadding(0.0f) [ SNew(SImage) .Image( FAppStyle::GetBrush("Icons.X") ) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
387 Объявляет — STableRow<TSharedPtr<FNodeLayoutRow>>::FArguments SuperArguments;
388 Операция — SuperArguments.Content() [ HorizontalBox ]
392 Вызывает SuperArguments.Padding(0.f)
393 Вызывает SuperArguments.OnCanAcceptDrop(InArgs._OnCanAcceptDrop)
394 Вызывает SuperArguments.OnAcceptDrop(InArgs._OnAcceptDrop)
395 Вызывает SuperArguments.OnPaintDropIndicator(InArgs._OnPaintDropIndicator)
396 Вызывает SuperArguments.OnDragDetected(InArgs._OnDragDetected)
397 Вызывает SuperArguments.OnDragEnter(InArgs._OnDragEnter)
398 Вызывает SuperArguments.OnDragLeave(InArgs._OnDragLeave)
399 Вызывает SuperArguments.OnDrop(InArgs._OnDrop)
400 Вызывает STableRow< TSharedPtr<FNodeLayoutRow> >::Construct(SuperArguments, OwnerTableView)
```

<a id="sym-741676"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 334 · function

```
SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90302()
```

Лямбда AST · строки 334–341

```
333 Захват лямбды — [this]
335 Если (NodeLayoutRow->IsCategory())
337   Возвращает LOCTEXT("RemoveCategory", "Remove category")
340 Возвращает LOCTEXT("RemoveFromCategory", "Remove from category")
```

<a id="sym-741677"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 344 · function

```
SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90402()
```

Лямбда AST · строки 344–356

```
343 Захват лямбды — [this]
345 Если (NodeLayoutRow->IsCategory())
347   Если (OnGetCategories.IsBound())
349     Если (OnGetCategories.Execute().Num() > 1)
351       Возвращает EVisibility::Collapsed
355 Возвращает EVisibility::Visible
```

<a id="sym-741678"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 358 · function

```
FReply SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::Construct::__anonf8006ed90502()
```

Лямбда AST · строки 358–376

```
357 Захват лямбды — [this]
359 Если (NodeLayoutRow->IsCategory())
361   Если (OnCategoryRemoved.IsBound())
363     Вызывает OnCategoryRemoved.Execute(NodeLayoutRow->Path)
364     Возвращает FReply::Handled()
367 Иначе
369   Если (OnElementCategoryChanged.IsBound())
371     Вызывает OnElementCategoryChanged.Execute(NodeLayoutRow->Path, FString())
372     Возвращает FReply::Handled()
375 Возвращает FReply::Unhandled()
```

<a id="sym-741679"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::ConstructLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 403 · function

```
TSharedPtr<SInlineEditableTextBlock> SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::ConstructLabel(TSharedPtr<FNodeLayoutRow> InNodeLayoutRow,TSharedRef<SHorizontalBox> OutHorizontalBox,SRigVMNowLayoutRow * InRow)
```

Границы Ctags · строки 403–457

```
405 Если (InNodeLayoutRow->Icon)
407   Операция — OutHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SImage) .Image(InNodeLayoutRow->Icon) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(InNodeLayoutRow->Color) ]
420 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineEditableTextBlock;
422 Если (InRow && ( (InNodeLayoutRow->IsCategory() && !InNodeLayoutRow->Path.Equals(FRigVMPinCategory::GetDefaultCategoryName(), ESearchCase::IgnoreCase) ) || InNodeLayoutRow->IsCategorizedPin()))
427   Операция — OutHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Text(FText::FromString(InNodeLayoutRow->Label)) .OnVerifyTextChanged(InRow, &SRigVMNowLayoutRow::OnVerifyLabelChanged) .OnTextCommitted(InRow, &SRigVMNowLayoutRow::OnLabelCommitted) .IsSelected(InRow, &SRigVMNowLayoutRow::IsSelected) .MultiLine(false) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
441   Вызывает InNodeLayoutRow->OnRequestRename.BindSP(InlineEditableTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
443 Иначе
445   Операция — OutHorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InNodeLayoutRow->Label)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
456 Возвращает InlineEditableTextBlock
```

<a id="sym-741680"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnLabelCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 459 · function

```
void SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnLabelCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

Границы Ctags · строки 459–478

```
461 Если (NodeLayoutRow->IsCategory())
463   Если (OnCategoryRenamed.IsBound())
465     Объявляет — FString NewPath = InText.ToString();
466     Объявляет — FString Left, Right = NodeLayoutRow->Path;
467     Если (RigVMStringUtils::SplitNodePathAtEnd(NodeLayoutRow->Path, Left, Right))
469       Записывает в NewPath значение RigVMStringUtils::JoinNodePath(Left, NewPath)
471     Вызывает OnCategoryRenamed.Execute(NodeLayoutRow->Path, NewPath)
474 Иначе
474   Если (OnElementLabelChanged.IsBound())
476     Вызывает OnElementLabelChanged.Execute(NodeLayoutRow->Path, InText.ToString())
```

<a id="sym-741681"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnVerifyLabelChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 480 · function

```
bool SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::OnVerifyLabelChanged(const FText & InText,FText & OutErrorMessage)
```

Границы Ctags · строки 480–494

```
482 Если (NodeLayoutRow->IsCategory())
484   Если (OnValidateCategoryName.IsBound())
486     Возвращает OnValidateCategoryName.Execute(NodeLayoutRow->Path, InText.ToString(), OutErrorMessage)
489 Если (OnValidateElementName.IsBound())
491   Возвращает OnValidateElementName.Execute(NodeLayoutRow->Path, InText.ToString(), OutErrorMessage)
493 Возвращает true
```

<a id="sym-741682"></a>

## SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::IsSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 496 · function

```
bool SRigVMNodeLayoutWidget::SRigVMNowLayoutRow::IsSelected() const
```

Границы Ctags · строки 496–499

```
498 Возвращает OwnerTablePtr.Pin()->Private_IsItemSelected(NodeLayoutRow)
```

<a id="sym-741683"></a>

## SRigVMNodeLayoutWidget::GenerateRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 501 · function

```
TSharedRef<ITableRow> SRigVMNodeLayoutWidget::GenerateRow(TSharedPtr<FNodeLayoutRow> InNodeLayoutRow,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 501–530

```
503 Возвращает SNew(SRigVMNowLayoutRow, OwnerTable) .NodeLayoutRow(InNodeLayoutRow) .OnElementLabelChanged(OnElementLabelChanged) .OnElementCategoryChanged(OnElementCategoryChanged) .OnCategoryRemoved(OnCategoryRemoved) .OnCategoryRenamed(OnCategoryRenamed) .OnValidateCategoryName(OnValidateCategoryName) .OnValidateElementName(OnValidateElementName) .OnDragDetected_Lambda([this, InNodeLayoutRow](const FGeometry&, const FPointerEvent&) -> FReply { return OnDragDetectedForRow(InNodeLayoutRow); }) .OnCanAcceptDrop_Lambda( [this](const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FNodeLayoutRow> InTargetRow) -> TOptional<EItemDropZone> { return OnCanAcceptDrop(InDragDropEvent, InTargetRow, InDropZone); }) .OnAcceptDrop_Lambda( [this](const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FNodeLayoutRow> InTargetRow) -> FReply { return OnAcceptDrop(InDragDropEvent, InTargetRow, InDropZone); }) .ToolTipText_Lambda([InNodeLayoutRow]() { return FText::FromString(InNodeLayoutRow->Path); })
```

<a id="sym-741684"></a>

## SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 512 · function

```
FReply SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90602(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [this, InNodeLayoutRow]
513 Возвращает OnDragDetectedForRow(InNodeLayoutRow)
```

<a id="sym-741685"></a>

## SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 517 · function

```
TOptional<EItemDropZone> SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90702(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FNodeLayoutRow> InTargetRow)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [this]
518 Возвращает OnCanAcceptDrop(InDragDropEvent, InTargetRow, InDropZone)
```

<a id="sym-741686"></a>

## SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 522 · function

```
FReply SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90802(const FDragDropEvent& InDragDropEvent, EItemDropZone InDropZone, TSharedPtr<FNodeLayoutRow> InTargetRow)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [this]
523 Возвращает OnAcceptDrop(InDragDropEvent, InTargetRow, InDropZone)
```

<a id="sym-741687"></a>

## SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 526 · function

```
SRigVMNodeLayoutWidget::GenerateRow::__anonf8006ed90902()
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [InNodeLayoutRow]
527 Возвращает FText::FromString(InNodeLayoutRow->Path)
```

<a id="sym-741688"></a>

## SRigVMNodeLayoutWidget::GetChildrenForRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 532 · function

```
void SRigVMNodeLayoutWidget::GetChildrenForRow(TSharedPtr<FNodeLayoutRow> InNodeLayoutRow,TArray<TSharedPtr<FNodeLayoutRow>> & OutChildren)
```

Выполняет присваивание OutChildren из InNodeLayoutRow->ChildRows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–535

```
534 Записывает в OutChildren значение InNodeLayoutRow->ChildRows
```

<a id="sym-741689"></a>

## SRigVMNodeLayoutWidget::OnItemExpansionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 537 · function

```
void SRigVMNodeLayoutWidget::OnItemExpansionChanged(TSharedPtr<FNodeLayoutRow> InRow,bool bExpanded)
```

AST · строки 537–543

```
539 Если (InRow)
541   Записывает в InRow->State.bExpanded значение bExpanded
```

<a id="sym-741690"></a>

## SRigVMNodeLayoutWidget::OnItemSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 545 · function

```
void SRigVMNodeLayoutWidget::OnItemSelectionChanged(TSharedPtr<FNodeLayoutRow> InRow,ESelectInfo::Type InSelectInfo)
```

AST · строки 545–564

```
547 Операция — struct Local { static void SyncSelectionState(TSharedPtr<STreeView<TSharedPtr<FNodeLayoutRow>>>& InTreeView, const TSharedPtr<FNodeLayoutRow>& InRow) { InRow->State.bSelected = InTreeView->IsItemSelected(InRow); SyncSelectionStates(InTreeView, InRow->ChildRows); } static void SyncSelectionStates(TSharedPtr<STreeView<TSharedPtr<FNodeLayoutRow>>>& InTreeView, const TArray<TSharedPtr<FNodeLayoutRow>>& InRows) { for(const TSharedPtr<FNodeLayoutRow>& Row : InRows) { SyncSelectionState(InTreeView, Row); } } }
563 Вызывает Local::SyncSelectionStates(TreeView, NodeLayoutRows)
```

<a id="sym-741691"></a>

## SRigVMNodeLayoutWidget::OnItemSelectionChanged::Local::SyncSelectionState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 549 · function

```
void SRigVMNodeLayoutWidget::OnItemSelectionChanged::Local::SyncSelectionState(TSharedPtr<STreeView<TSharedPtr<FNodeLayoutRow>>> & InTreeView,const TSharedPtr<FNodeLayoutRow> & InRow)
```

AST · строки 549–553

```
551 Записывает в InRow->State.bSelected значение InTreeView->IsItemSelected(InRow)
552 Вызывает SyncSelectionStates(InTreeView, InRow->ChildRows)
```

<a id="sym-741692"></a>

## SRigVMNodeLayoutWidget::OnItemSelectionChanged::Local::SyncSelectionStates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 555 · function

```
void SRigVMNodeLayoutWidget::OnItemSelectionChanged::Local::SyncSelectionStates(TSharedPtr<STreeView<TSharedPtr<FNodeLayoutRow>>> & InTreeView,const TArray<TSharedPtr<FNodeLayoutRow>> & InRows)
```

AST · строки 555–561

```
557 Перебор — for(const TSharedPtr<FNodeLayoutRow>& Row : InRows)
559   Вызывает SyncSelectionState(InTreeView, Row)
```

<a id="sym-741693"></a>

## SRigVMNodeLayoutWidget::IsNodeLayoutEditable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 566 · function

```
bool SRigVMNodeLayoutWidget::IsNodeLayoutEditable() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает IsEnabled()
```

<a id="sym-741694"></a>

## SRigVMNodeLayoutWidget::HandleAddCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 571 · function

```
FReply SRigVMNodeLayoutWidget::HandleAddCategory()
```

AST · строки 571–587

```
573 Если (OnCategoryAdded.IsBound())
575   Объявляет — FString NewCategoryName = TEXT("Category");
576   Если (OnGetCategories.IsBound())
578     Если (OnGetCategories.Execute().IsEmpty())
580       Записывает в NewCategoryName значение FRigVMPinCategory::GetDefaultCategoryName()
583   Вызывает OnCategoryAdded.Execute(NewCategoryName)
584   Возвращает FReply::Handled()
586 Возвращает FReply::Unhandled()
```

<a id="sym-741695"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::New

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 589 · function

```
TSharedRef<SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp> SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::New(const TArray<TSharedPtr<FNodeLayoutRow>> & InNodeLayoutRows)
```

Границы Ctags · строки 589–594

```
591 Объявляет — TSharedRef<FRigVMNodeLayoutDragDropOp> Op = MakeShared<FRigVMNodeLayoutDragDropOp>();
592 Записывает в Op->NodeLayoutRows значение InNodeLayoutRows
593 Возвращает Op
```

<a id="sym-741696"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDefaultDecorator

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 596 · function

```
TSharedPtr<SWidget> SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDefaultDecorator() const
```

Границы Ctags · строки 596–608

```
598 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
599 Объявляет — TSharedPtr<SWidget> Result = SNew(SBorder) .Padding(2) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(HorizontalBox, SHorizontalBox) ];
606 Вызывает SRigVMNowLayoutRow::ConstructLabel(NodeLayoutRows[0], HorizontalBox.ToSharedRef(), nullptr)
607 Возвращает Result
```

<a id="sym-741697"></a>

## SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDecoratorPosition

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 610 · function

```
FVector2D SRigVMNodeLayoutWidget::FRigVMNodeLayoutDragDropOp::GetDecoratorPosition() const
```

Границы Ctags · строки 610–613

```
612 Возвращает FSlateApplication::Get().GetCursorPos()
```

<a id="sym-741698"></a>

## SRigVMNodeLayoutWidget::OnDragDetectedForRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 615 · function

```
FReply SRigVMNodeLayoutWidget::OnDragDetectedForRow(TSharedPtr<FNodeLayoutRow> InSourceRow)
```

AST · строки 615–626

```
617 Если (IsNodeLayoutEditable())
619   Если (InSourceRow.IsValid())
621     Объявляет — const TSharedRef<FRigVMNodeLayoutDragDropOp> DragDropOp = FRigVMNodeLayoutDragDropOp::New({InSourceRow});
622     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
625 Возвращает FReply::Unhandled()
```

<a id="sym-741699"></a>

## SRigVMNodeLayoutWidget::OnCanAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 628 · function

```
TOptional<EItemDropZone> SRigVMNodeLayoutWidget::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,TSharedPtr<FNodeLayoutRow> InTargetRow,EItemDropZone InDropZone)
```

AST · строки 628–684

```
630 Объявляет — static const TOptional<EItemDropZone> InvalidDropZone;
632 Объявляет — const TSharedPtr<FRigVMNodeLayoutDragDropOp> NodeLayoutDragDropOp = InDragDropEvent.GetOperationAs<FRigVMNodeLayoutDragDropOp>();
633 Если (!NodeLayoutDragDropOp.IsValid())
635   Возвращает InvalidDropZone
638 Если (NodeLayoutDragDropOp->GetNodeLayoutRows().IsEmpty())
640   Возвращает InvalidDropZone
643 Объявляет — const TSharedPtr<FNodeLayoutRow> SourceRow = NodeLayoutDragDropOp->GetNodeLayoutRows()[0];
644 Если (SourceRow.Get() == InTargetRow.Get())
646   Возвращает InvalidDropZone
649 Если (SourceRow->IsCategory() && InTargetRow->IsPin())
651   Возвращает InvalidDropZone
654 Если (InTargetRow->IsCategory())
656   Если (SourceRow->IsPin())
658     Возвращает EItemDropZone::OntoItem
660   Если (SourceRow->IsCategory())
664     Если (InDropZone == EItemDropZone::AboveItem || InDropZone == EItemDropZone::BelowItem)
667       Возвращает InDropZone
671 Иначе
671   Если (InTargetRow->IsPin())
673     Если (SourceRow->IsPin())
675       Если (InDropZone == EItemDropZone::AboveItem || InDropZone == EItemDropZone::BelowItem)
678         Возвращает InDropZone
683 Возвращает InvalidDropZone
```

<a id="sym-741700"></a>

## SRigVMNodeLayoutWidget::OnAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 686 · function

```
FReply SRigVMNodeLayoutWidget::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,TSharedPtr<FNodeLayoutRow> InTargetRow,EItemDropZone InDropZone)
```

AST · строки 686–784

```
688 Если (!OnCanAcceptDrop(InDragDropEvent, InTargetRow, InDropZone).IsSet())
690   Возвращает FReply::Unhandled()
693 Объявляет — const TSharedPtr<FRigVMNodeLayoutDragDropOp> NodeLayoutDragDropOp = InDragDropEvent.GetOperationAs<FRigVMNodeLayoutDragDropOp>();
694 Если (!NodeLayoutDragDropOp.IsValid())
696   Возвращает FReply::Unhandled()
699 Если (NodeLayoutDragDropOp->GetNodeLayoutRows().IsEmpty())
701   Возвращает FReply::Unhandled()
704 Объявляет — const TSharedPtr<FNodeLayoutRow> SourceRow = NodeLayoutDragDropOp->GetNodeLayoutRows()[0];
706 Если (InTargetRow->IsCategory())
708   Если (SourceRow->IsPin())
710     Если (OnElementCategoryChanged.IsBound())
712       Объявляет — int32 IndexInCategory = INDEX_NONE;
713       Объявляет — const TArray<FRigVMPinCategory> Categories = OnGetCategories.Execute();
714       Перебор — for(const FRigVMPinCategory& Category : Categories)
716         Если (Category.Path == InTargetRow->Path)
718           Записывает в IndexInCategory значение Category.Elements.Num()
719           Выходит из ближайшего цикла или switch — break;
723       Вызывает OnElementCategoryChanged.Execute(SourceRow->Path, InTargetRow->Path)
725       Если (OnElementIndexInCategoryChanged.IsBound())
727         Вызывает OnElementIndexInCategoryChanged.Execute(SourceRow->Path, IndexInCategory)
729       Возвращает FReply::Handled()
732   Если (SourceRow->IsCategory())
734     Если (InDropZone == EItemDropZone::AboveItem || InDropZone == EItemDropZone::BelowItem)
739       Возвращает FReply::Handled()
743 Иначе
743   Если (InTargetRow->IsPin())
745     Если (SourceRow->IsPin())
747       Если (InDropZone == EItemDropZone::AboveItem || InDropZone == EItemDropZone::BelowItem)
750         Если (OnElementCategoryChanged.IsBound())
752           Если (InTargetRow->IsUncategorizedPin())
755             Вызывает OnElementCategoryChanged.Execute(SourceRow->Path, FString())
756             Возвращает FReply::Handled()
758           Если (OnGetElementCategory.IsBound())
761             Объявляет — const FString TargetCategory = OnGetElementCategory.Execute(InTargetRow->Path);
762             Если (!TargetCategory.IsEmpty())
764               Вызывает OnElementCategoryChanged.Execute(SourceRow->Path, TargetCategory)
766               Если (OnGetElementIndexInCategory.IsBound() && OnElementIndexInCategoryChanged.IsBound())
768                 Объявляет — const int32 TargetIndex = OnGetElementIndexInCategory.Execute(InTargetRow->Path);
769                 Если (TargetIndex != INDEX_NONE)
771                   Вызывает OnElementIndexInCategoryChanged.Execute( SourceRow->Path, InDropZone == EItemDropZone::AboveItem ? TargetIndex : TargetIndex + 1)
776               Возвращает FReply::Handled()
783 Возвращает FReply::Unhandled()
```

<a id="sym-741701"></a>

## SRigVMNodeLayoutWidget::OnDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodeLayoutWidget.cpp, строка 786 · function

```
FReply SRigVMNodeLayoutWidget::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–790

```
789 Возвращает FReply::Unhandled()
```

<a id="sym-741702"></a>

## SRigVMNodePreviewWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodePreviewWidget.cpp, строка 7 · function

```
void SRigVMNodePreviewWidget::Construct(const FArguments & InArgs)
```

AST · строки 7–19

```
9 Записывает в Environment значение InArgs._Environment
10 Вызывает check(Environment)
11 Вызывает Environment->OnChanged().BindSP(this, &SRigVMNodePreviewWidget::UpdateNodeWidget)
12 Записывает в NodeEnabledAttribute значение InArgs._NodeEnabled
13 Записывает в PinDragAndDropEnabledAttribute значение InArgs._PinDragAndDropEnabled
15 Вызывает ChildSlot .Padding(InArgs._Padding)
18 Вызывает UpdateNodeWidget()
```

<a id="sym-741703"></a>

## SRigVMNodePreviewWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodePreviewWidget.cpp, строка 21 · function

```
void SRigVMNodePreviewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 21–25

```
23 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
24 Вызывает Environment->Tick_GameThead(InDeltaTime)
```

<a id="sym-741704"></a>

## SRigVMNodePreviewWidget::UpdateNodeWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMNodePreviewWidget.cpp, строка 27 · function

```
void SRigVMNodePreviewWidget::UpdateNodeWidget()
```

AST · строки 27–39

```
29 Вызывает ChildSlot.DetachWidget()
31 Если (URigVMEdGraphNode* EdGraphNode = Environment->GetEdGraphNode())
33   Вызывает ChildSlot.AttachWidget(SNew(SRigVMGraphNode) .GraphNodeObj(EdGraphNode) .Enabled(NodeEnabledAttribute) .PinDragDropEnabled(PinDragAndDropEnabledAttribute) )
```

<a id="sym-741705"></a>

## FRigVMSwapAssetReferencesContext::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 18 · function

```
uint32 FRigVMSwapAssetReferencesContext::GetVisibleChildrenHash() const
```

AST · строки 18–21

```
20 Возвращает HashCombine(FRigVMTreeContext::GetVisibleChildrenHash(), GetTypeHash(SourceAsset))
```

<a id="sym-741706"></a>

## FRigVMTreeAssetRefAssetNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 23 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeAssetRefAssetNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 23–44

```
25 Если (AssetRefNodes.IsEmpty())
27   Если (const TSharedPtr<FRigVMSwapAssetReferencesContext> SwapContext = Cast<FRigVMSwapAssetReferencesContext>(InContext))
29     Перебор — for (const FSoftObjectPath& Reference : SwapContext->GetReferences())
31       Если (SoftObjectPath == Reference.GetWithoutSubPath())
33         Объявляет — TSharedRef<FRigVMTreeReferenceNode> RefNode = FRigVMTreeReferenceNode::Create(Reference);
34         Если (GetCheckState() == ECheckBoxState::Checked)
36           Вызывает RefNode->SetCheckState(ECheckBoxState::Checked)
38         Вызывает AssetRefNodes.Add(RefNode)
43 Возвращает AssetRefNodes
```

<a id="sym-741707"></a>

## FRigVMTreeTargetAssetFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 46 · function

```
bool FRigVMTreeTargetAssetFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 46–56

```
48 Если (const TSharedPtr<FRigVMTreePackageNode> AssetNode = Cast<FRigVMTreePackageNode>(InNode))
50   Если (const TSharedPtr<FRigVMSwapAssetReferencesContext> AssetSwapContext = Cast<FRigVMSwapAssetReferencesContext>(InContext))
52     Возвращает AssetNode->GetAssetData() == AssetSwapContext->GetSourceAsset()
55 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741708"></a>

## FRigVMTreeAssetVariantFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 58 · function

```
FText FRigVMTreeAssetVariantFilter::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "OnlyShowVariants", "Only Show Variants". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("OnlyShowVariants", "Only Show Variants")
```

<a id="sym-741709"></a>

## FRigVMTreeAssetVariantFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 63 · function

```
bool FRigVMTreeAssetVariantFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 63–99

```
65 Если (const TSharedPtr<FRigVMTreeCategoryNode> TargetAssetNode = Cast<FRigVMTreeCategoryNode>(InNode))
67   Если (const TSharedPtr<FRigVMSwapAssetReferencesContext> SwapContext = Cast<FRigVMSwapAssetReferencesContext>(InContext))
69     Если (!SourceVariants.Contains(SwapContext->GetSourceAsset().GetFullName()))
71       Объявляет — static const FName AssetVariantPropertyName = TEXT("AssetVariant");
72       Объявляет — const FProperty* AssetVariantProperty = CastField<FProperty>(SwapContext->GetSourceAsset().GetClass()->FindPropertyByName(AssetVariantPropertyName));
73       Объявляет — const FString VariantStr = SwapContext->GetSourceAsset().GetTagValueRef<FString>(AssetVariantPropertyName);
74       Объявляет — FRigVMVariant AssetVariant;
75       Если (!VariantStr.IsEmpty())
77         Вызывает AssetVariantProperty->ImportText_Direct(*VariantStr, &AssetVariant, nullptr, EPropertyPortFlags::PPF_None)
80       Если (!AssetVariant.Guid.IsValid())
82         Записывает в AssetVariant.Guid значение FRigVMVariant::GenerateGUID(SwapContext->GetSourceAsset().PackageName.ToString())
85       Записывает в SourceVariants.FindOrAdd(SwapContext->GetSourceAsset().GetFullName()) значение URigVMBuildData::Get()->FindAssetVariantRefs(AssetVariant.Guid)
88     Объявляет — TArray<FRigVMVariantRef>& VariantRefs = SourceVariants.FindChecked(SwapContext->GetSourceAsset().GetFullName());
89     Если (!VariantRefs.IsEmpty())
91       Возвращает !VariantRefs.ContainsByPredicate([InNode](const FRigVMVariantRef& VariantRef) { return VariantRef.ObjectPath.GetWithoutSubPath() == InNode->GetAssetData().GetSoftObjectPath(); })
98 Возвращает true
```

<a id="sym-741710"></a>

## FRigVMTreeAssetVariantFilter::Filters::__anon1c393b320102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 92 · function

```
FRigVMTreeAssetVariantFilter::Filters::__anon1c393b320102(const FRigVMVariantRef& VariantRef)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [InNode]
93 Возвращает VariantRef.ObjectPath.GetWithoutSubPath() == InNode->GetAssetData().GetSoftObjectPath()
```

<a id="sym-741711"></a>

## FRigVMSwapAssetReferenceTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 101 · function

```
bool FRigVMSwapAssetReferenceTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

AST · строки 101–114

```
103 Если (SwapFunction.IsBound())
105   Объявляет — const TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
106   Вызывает Message->AddText(LOCTEXT("Swap", "Swapping"))
107   Вызывает Message->AddToken(FAssetNameToken::Create(ReferencePath.GetWithoutSubPath().ToString()))
108   Вызывает Message->AddText(FText::FromString(ReferencePath.GetSubPathString()))
109   Вызывает InPhase->GetContext()->LogMessage(Message)
111   Возвращает SwapFunction.Execute(ReferencePath, NewAsset)
113 Возвращает false
```

<a id="sym-741712"></a>

## SRigVMSwapAssetReferencesWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 116 · function

```
void SRigVMSwapAssetReferencesWidget::Construct(const FArguments & InArgs)
```

AST · строки 116–308

```
118 Объявляет — static const TArray<TSharedRef<FRigVMTreeFilter>> DefaultFilters = { FRigVMTreeEngineContentFilter::Create(), FRigVMTreeDeveloperContentFilter::Create() };
122 Объявляет — static const TSharedRef<FRigVMTreeFilter> DefaultPathFilter = FRigVMTreePathFilter::Create();
125 Вызывает DefaultFilters[0]->SetEnabled(false)
127 Записывает в OnGetReferences значение InArgs._OnGetReferences
128 Записывает в OnSwapReference значение InArgs._OnSwapReference
129 Записывает в SourceAssetFilters значение InArgs._SourceAssetFilters
130 Записывает в TargetAssetFilters значение InArgs._TargetAssetFilters
131 Записывает в PickTargetContext значение FRigVMSwapAssetReferencesContext::Create()
132 Записывает в PickAssetRefsContext значение FRigVMSwapAssetReferencesContext::Create()
133 Записывает в bSkipPickingRefs значение InArgs._SkipPickingRefs
135 Объявляет — TOptional<int32> PhaseToActivate;
137 Вызывает SetSourceAsset(InArgs._Source)
138 Вызывает SetTargetAsset(InArgs._Target)
139 Вызывает PickAssetRefsContext->SetReferences(InArgs._ReferencePaths)
141 Объявляет — TArray<TSharedRef<FRigVMTreePhase>> Phases;
142 Если (!InArgs._Source.IsValid())
144   Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKSOURCE, TEXT("Pick Source Asset"), FRigVMTreeContext::Create());
145   Записывает в Phase->GetContext()->Filters значение DefaultFilters
146   Вызывает Phase->GetContext()->Filters.Add(DefaultPathFilter)
147   Вызывает Phase->SetNodes(GetAssetNodes(InArgs, PHASE_PICKSOURCE))
148   Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("Next", "Next"))
149   Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); return Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreePackageNode>(); }); })
157   Вызывает Phase->OnPrimaryAction().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); check(Selection.Num() == 1); if(Cast<FRigVMTreePackageNode>(Selection[0])) { GetBulkEditWidget()->ActivatePhase(PHASE_PICKTARGET); return FReply::Handled(); } return FReply::Unhandled(); })
168   Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
169   Вызывает Phases.Add(Phase)
172 Если (!InArgs._Target.IsValid())
174   Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKTARGET, TEXT("Pick Target Asset"), PickTargetContext.ToSharedRef());
175   Записывает в Phase->GetContext()->Filters значение DefaultFilters
176   Вызывает Phase->GetContext()->Filters.Add(DefaultPathFilter)
177   Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeTargetAssetFilter::Create())
178   Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeAssetVariantFilter::Create())
179   Вызывает Phase->SetNodes(GetAssetNodes(InArgs, PHASE_PICKTARGET))
180   Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("Next", "Next"))
181   Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); return Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreePackageNode>(); }); })
189   Вызывает Phase->OnPrimaryAction().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); check(Selection.Num() == 1); if(Cast<FRigVMTreePackageNode>(Selection[0])) { GetBulkEditWidget()->ActivatePhase(PHASE_PICKASSETREFS); return FReply::Handled(); } return FReply::Unhandled(); })
200   Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
201   Вызывает Phases.Add(Phase)
205 Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKASSETREFS, TEXT("Pick Asset References"), PickAssetRefsContext.ToSharedRef());
206 Вызывает Phase->SetAllowsMultiSelection(true)
207 Записывает в Phase->GetContext()->Filters значение DefaultFilters
208 Вызывает Phase->GetContext()->Filters.Add(FRigVMTreePathFilter::Create())
210 Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("SwapAssetRefs", "Swap Asset References"))
211 Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { return true; })
215 Вызывает Phase->PrimaryButtonText().BindLambda([this]() { if(GetBulkEditWidget()->HasAnyVisibleCheckedNode()) { return LOCTEXT("SwapAssetRefs", "Swap Asset References"); } return LOCTEXT("Done", "Done"); })
223 Вызывает Phase->OnPrimaryAction().BindLambda([this, Phase]() { GetBulkEditWidget()->GetTreeView()->GetTreeView()->ClearSelection(); TArray<TSharedRef<FRigVMTreeNode>> AllCheckedNodes = GetBulkEditWidget()->GetCheckedNodes(); if(AllCheckedNodes.IsEmpty()) { GetBulkEditWidget()->CloseDialog(); return FReply::Handled(); } const TSharedPtr<FRigVMSwapAssetReferencesContext> Context = Cast<FRigVMSwapAssetReferencesContext>(Phase->GetContext()); check(Context); for(int32 Index = 0; Index < AllCheckedNodes.Num(); Index++) { AllCheckedNodes.Append(AllCheckedNodes[Index]->GetChildren(Context.ToSharedRef())); } const TArray<TSharedRef<FRigVMTreeNode>> ModuleRefs = AllCheckedNodes.FilterByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeReferenceNode>(); }); if(ModuleRefs.IsEmpty()) { return FReply::Handled(); } TSet<FSoftObjectPath> VisitedPackages; TArray<TSharedRef<FRigVMTreeTask>> Tasks; for(const TSharedRef<FRigVMTreeNode>& Node : ModuleRefs) { const TSharedPtr<FRigVMTreeReferenceNode> ModuleRefNode = Cast<FRigVMTreeReferenceNode>(Node); check(ModuleRefNode); TSharedPtr<FRigVMTreeAssetRefAssetNode> AssetNode = Cast<FRigVMTreeAssetRefAssetNode>(ModuleRefNode->GetRoot()); if(!VisitedPackages.Contains(AssetNode->GetPackagePath())) { Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(AssetNode.ToSharedRef())); VisitedPackages.Add(AssetNode->GetPackagePath()); } Tasks.Add(FRigVMSwapAssetReferenceTask::Create(ModuleRefNode->GetReferencePath(), Context->GetTargetAsset(), OnSwapReference)); } if(Tasks.IsEmpty()) { return FReply::Unhandled(); } GetBulkEditWidget()->QueueTasks(Tasks); return FReply::Handled(); })
276 Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
277 Вызывает Phases.Add(Phase)
280 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0) [ SAssignNew(BulkEditWidget, SRigVMBulkEditWidget) .Phases(Phases) .PhaseToActivate(PhaseToActivate.GetValue()) .OnPhaseActivated(this, &SRigVMSwapAssetReferencesWidget::OnPhaseActivated) .OnNodeSelected(this, &SRigVMSwapAssetReferencesWidget::OnNodeSelected) .OnNodeDoubleClicked(this, &SRigVMSwapAssetReferencesWidget::OnNodeDoubleClicked) //.RightWidget(FunctionPreviewBox) .BulkEditTitle(LOCTEXT("SwapAssetReference", "Swap Asset Reference")) .BulkEditConfirmMessage(LOCTEXT("SwapAssetReferencesConfirmMessage", "This edit is going to swap asset references without support for undo. Are you sure?")) .BulkEditConfirmIniField(TEXT("RigVMSwapAssetReferences_Warning")) .EnableUndo(InArgs._EnableUndo) .CloseOnSuccess(InArgs._CloseOnSuccess) ] ] ]
```

<a id="sym-741713"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 150 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320202()
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — [this]
151 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
152 Возвращает Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreePackageNode>(); })
```

<a id="sym-741714"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320202::__anon1c393b320302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 153 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320202::__anon1c393b320302(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает Node->IsA<FRigVMTreePackageNode>()
```

<a id="sym-741715"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 158 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320402()
```

Лямбда AST · строки 158–167

```
157 Захват лямбды — [this]
159 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
160 Вызывает check(Selection.Num() == 1)
161 Если (Cast<FRigVMTreePackageNode>(Selection[0]))
163   Вызывает GetBulkEditWidget()->ActivatePhase(PHASE_PICKTARGET)
164   Возвращает FReply::Handled()
166 Возвращает FReply::Unhandled()
```

<a id="sym-741716"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 182 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320502()
```

Лямбда AST · строки 182–188

```
181 Захват лямбды — [this]
183 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
184 Возвращает Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreePackageNode>(); })
```

<a id="sym-741717"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320502::__anon1c393b320602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 185 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320502::__anon1c393b320602(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — []
186 Возвращает Node->IsA<FRigVMTreePackageNode>()
```

<a id="sym-741718"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 190 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320702()
```

Лямбда AST · строки 190–199

```
189 Захват лямбды — [this]
191 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
192 Вызывает check(Selection.Num() == 1)
193 Если (Cast<FRigVMTreePackageNode>(Selection[0]))
195   Вызывает GetBulkEditWidget()->ActivatePhase(PHASE_PICKASSETREFS)
196   Возвращает FReply::Handled()
198 Возвращает FReply::Unhandled()
```

<a id="sym-741719"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 212 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320802()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this]
213 Возвращает true
```

<a id="sym-741720"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 216 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320902()
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [this]
217 Если (GetBulkEditWidget()->HasAnyVisibleCheckedNode())
219   Возвращает LOCTEXT("SwapAssetRefs", "Swap Asset References")
221 Возвращает LOCTEXT("Done", "Done")
```

<a id="sym-741721"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 224 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320a02()
```

Лямбда AST · строки 224–275

```
223 Захват лямбды — [this, Phase]
225 Вызывает GetBulkEditWidget()->GetTreeView()->GetTreeView()->ClearSelection()
227 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> AllCheckedNodes = GetBulkEditWidget()->GetCheckedNodes();
228 Если (AllCheckedNodes.IsEmpty())
230   Вызывает GetBulkEditWidget()->CloseDialog()
231   Возвращает FReply::Handled()
234 Объявляет — const TSharedPtr<FRigVMSwapAssetReferencesContext> Context = Cast<FRigVMSwapAssetReferencesContext>(Phase->GetContext());
235 Вызывает check(Context)
237 Цикл — for(int32 Index = 0; Index < AllCheckedNodes.Num(); Index++)
239   Вызывает AllCheckedNodes.Append(AllCheckedNodes[Index]->GetChildren(Context.ToSharedRef()))
242 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> ModuleRefs = AllCheckedNodes.FilterByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeReferenceNode>(); });
246 Если (ModuleRefs.IsEmpty())
248   Возвращает FReply::Handled()
251 Объявляет — TSet<FSoftObjectPath> VisitedPackages;
252 Объявляет — TArray<TSharedRef<FRigVMTreeTask>> Tasks;
254 Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : ModuleRefs)
256   Объявляет — const TSharedPtr<FRigVMTreeReferenceNode> ModuleRefNode = Cast<FRigVMTreeReferenceNode>(Node);
257   Вызывает check(ModuleRefNode)
259   Объявляет — TSharedPtr<FRigVMTreeAssetRefAssetNode> AssetNode = Cast<FRigVMTreeAssetRefAssetNode>(ModuleRefNode->GetRoot());
261   Если (!VisitedPackages.Contains(AssetNode->GetPackagePath()))
263     Вызывает Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(AssetNode.ToSharedRef()))
264     Вызывает VisitedPackages.Add(AssetNode->GetPackagePath())
266   Вызывает Tasks.Add(FRigVMSwapAssetReferenceTask::Create(ModuleRefNode->GetReferencePath(), Context->GetTargetAsset(), OnSwapReference))
269 Если (Tasks.IsEmpty())
271   Возвращает FReply::Unhandled()
273 Вызывает GetBulkEditWidget()->QueueTasks(Tasks)
274 Возвращает FReply::Handled()
```

<a id="sym-741722"></a>

## SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320a02::__anon1c393b320b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 242 · function

```
SRigVMSwapAssetReferencesWidget::Construct::__anon1c393b320a02::__anon1c393b320b02(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 242–244

```
242 Захват лямбды — []
243 Возвращает Node->IsA<FRigVMTreeReferenceNode>()
```

<a id="sym-741723"></a>

## SRigVMSwapAssetReferencesWidget::GetAssetNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 310 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapAssetReferencesWidget::GetAssetNodes(const FArguments & InArgs,const int32 & InPhase)
```

AST · строки 310–338

```
312 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes;
314 Объявляет — auto AssetFilter = [this, InPhase] (const FAssetData& AssetData) { TArray<FRigVMAssetDataFilter>& Filters = (InPhase == PHASE_PICKSOURCE) ? SourceAssetFilters : TargetAssetFilters; for (const FRigVMAssetDataFilter& Filter : Filters) { if (!Filter.Execute(AssetData)) { return false; } } return true; };
327 Объявляет — TArray<FAssetData> Assets = URigVMEditorBlueprintLibrary::GetAssetsWithFilter(nullptr, FRigVMAssetDataFilter::CreateLambda(AssetFilter));
328 Вызывает Assets.Append(URigVMEditorBlueprintLibrary::GetAssetsWithFilter(URigVMBlueprintGeneratedClass::StaticClass(), FRigVMAssetDataFilter::CreateLambda(AssetFilter)))
329 Перебор — for(const FAssetData& Asset : Assets)
331   Если (Asset.IsValid())
333     Вызывает Nodes.Add(FRigVMTreePackageNode::Create(Asset)->ToSharedRef())
337 Возвращает Nodes
```

<a id="sym-741724"></a>

## SRigVMSwapAssetReferencesWidget::GetAssetNodes::__anon1c393b320c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 315 · function

```
SRigVMSwapAssetReferencesWidget::GetAssetNodes::__anon1c393b320c02(const FAssetData& AssetData)
```

Лямбда AST · строки 315–325

```
314 Захват лямбды — [this, InPhase]
316 Объявляет — TArray<FRigVMAssetDataFilter>& Filters = (InPhase == PHASE_PICKSOURCE) ? SourceAssetFilters : TargetAssetFilters;
317 Перебор — for (const FRigVMAssetDataFilter& Filter : Filters)
319   Если (!Filter.Execute(AssetData))
321     Возвращает false
324 Возвращает true
```

<a id="sym-741725"></a>

## SRigVMSwapAssetReferencesWidget::OnPhaseActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 340 · function

```
void SRigVMSwapAssetReferencesWidget::OnPhaseActivated(TSharedRef<FRigVMTreePhase> Phase)
```

AST · строки 340–409

```
342 Выбор ветви — switch(Phase->GetID())
344   Ветка PHASE_PICKSOURCE
346     Если (PickTargetContext->GetSourceAsset().IsValid())
348       Если (const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(PickTargetContext->GetSourceAsset().PackageName.ToString()))
350         Объявляет — const TSharedPtr<SRigVMChangesTreeView> TreeView = GetBulkEditWidget()->GetTreeView();
351         Вызывает TreeView->SetSelection(Node.ToSharedRef(), true)
354     Выходит из ближайшего цикла или switch — break;
356   Ветка PHASE_PICKTARGET
358     Если (PickTargetContext->GetSourceAsset().IsValid())
360       Если (const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(PickTargetContext->GetSourceAsset().PackageName.ToString()))
362         Объявляет — const TSharedPtr<SRigVMChangesTreeView> TreeView = GetBulkEditWidget()->GetTreeView();
363         Вызывает TreeView->SetSelection(Node.ToSharedRef(), true)
366     Выходит из ближайшего цикла или switch — break;
368   Ветка PHASE_PICKASSETREFS
370     Объявляет — TArray<FSoftObjectPath> References = PickAssetRefsContext->GetReferences();
371     Если (OnGetReferences.IsBound())
373       Записывает в References значение OnGetReferences.Execute(PickAssetRefsContext->GetSourceAsset())
374       Вызывает PickAssetRefsContext->SetReferences(References)
377     Объявляет — TSet<FAssetData> Assets;
378     Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes;
379     Перебор — for (const FSoftObjectPath& Reference : References)
381       Объявляет — const FAssetData ReferenceAssetData = IAssetRegistry::Get()->GetAssetByObjectPath(Reference.GetWithoutSubPath());
382       Если (!Assets.Contains(ReferenceAssetData))
384         Объявляет — TSharedRef<FRigVMTreeAssetRefAssetNode> NewAssetNode = FRigVMTreeAssetRefAssetNode::Create(ReferenceAssetData);
385         Если (bSkipPickingRefs)
387           Вызывает NewAssetNode->SetCheckState(ECheckBoxState::Checked)
389         Вызывает Nodes.Add(NewAssetNode)
390         Вызывает Assets.Add(ReferenceAssetData)
394     Вызывает Phase->SetNodes(Nodes)
396     Если (bSkipPickingRefs)
399       Вызывает GetBulkEditWidget()->OnPrimaryButtonClicked()
402     Выходит из ближайшего цикла или switch — break;
404   Ветка default
406     Завершает вызов без значения
```

<a id="sym-741726"></a>

## SRigVMSwapAssetReferencesWidget::OnNodeSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 411 · function

```
FReply SRigVMSwapAssetReferencesWidget::OnNodeSelected(TSharedRef<FRigVMTreeNode> Node)
```

AST · строки 411–427

```
413 Если (const TSharedPtr<FRigVMTreePackageNode> AssetNode = Cast<FRigVMTreePackageNode>(Node))
415   Если (BulkEditWidget->GetActivePhase()->GetID() == PHASE_PICKSOURCE)
417     Вызывает SetSourceAsset(AssetNode->GetAssetData())
418     Возвращает FReply::Handled()
420   Если (BulkEditWidget->GetActivePhase()->GetID() == PHASE_PICKTARGET)
422     Вызывает SetTargetAsset(AssetNode->GetAssetData())
423     Возвращает FReply::Handled()
426 Возвращает FReply::Unhandled()
```

<a id="sym-741727"></a>

## SRigVMSwapAssetReferencesWidget::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 429 · function

```
FReply SRigVMSwapAssetReferencesWidget::OnNodeDoubleClicked(TSharedRef<FRigVMTreeNode> Node)
```

AST · строки 429–465

```
431 Если (Node->IsA<FRigVMTreePackageNode>())
433   Объявляет — const FAssetData AssetData = Node->GetAssetData();
434   Если (AssetData.IsValid())
437     Если (UObject* TopLevelObject = AssetData.GetSoftObjectPath().GetWithoutSubPath().TryLoad())
439       Объявляет — const bool bValidAsset = TopLevelObject->GetClass()->ImplementsInterface(URigVMEditorAssetInterface::StaticClass()) || TopLevelObject->GetClass()->ImplementsInterface(URigVMRuntimeAssetInterface::StaticClass());
441       Если (bValidAsset)
443         Если (const UObject* ObjectReference = StaticLoadObject(UObject::StaticClass(), nullptr, *Node->GetPath(), nullptr))
445           Объявляет — UObject* EditorObject = TopLevelObject;
446           Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = TopLevelObject)
448             Записывает в EditorObject значение RuntimeAsset->GetEditorOnlyData()
450           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(TopLevelObject)
451           Если (IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorObject, true))
453             Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor))
455               Вызывает RigVMEditor->HandleJumpToHyperlink(ObjectReference)
456               Возвращает FReply::Handled()
464 Возвращает FReply::Unhandled()
```

<a id="sym-741728"></a>

## SRigVMSwapAssetReferencesWidget::SetSourceAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 467 · function

```
void SRigVMSwapAssetReferencesWidget::SetSourceAsset(const FAssetData & InAsset)
```

AST · строки 467–472

```
469 Вызывает PickTargetContext->SetSourceAsset(InAsset)
470 Вызывает PickAssetRefsContext->SetSourceAsset(InAsset)
471 Вызывает PickAssetRefsContext->ClearReferences()
```

<a id="sym-741729"></a>

## SRigVMSwapAssetReferencesWidget::SetTargetAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapAssetReferencesWidget.cpp, строка 474 · function

```
void SRigVMSwapAssetReferencesWidget::SetTargetAsset(const FAssetData & InAsset)
```

Передаёт управление PickAssetRefsContext->SetTargetAsset с аргументами InAsset. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает PickAssetRefsContext->SetTargetAsset(InAsset)
```

<a id="sym-741730"></a>

## FRigVMSwapFunctionContext::GetVisibleChildrenHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 19 · function

```
uint32 FRigVMSwapFunctionContext::GetVisibleChildrenHash() const
```

AST · строки 19–22

```
21 Возвращает HashCombine(FRigVMTreeContext::GetVisibleChildrenHash(), GetTypeHash(SourceIdentifier))
```

<a id="sym-741731"></a>

## FRigVMTreeFunctionRefNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 24 · function

```
const FSlateBrush * FRigVMTreeFunctionRefNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 24–28

```
26 Объявляет — static const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
27 Возвращает Icon.GetIcon()
```

<a id="sym-741732"></a>

## FRigVMTreeFunctionRefGraphNode::FRigVMTreeFunctionRefGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 30 · function

```
FRigVMTreeFunctionRefGraphNode::FRigVMTreeFunctionRefGraphNode(const URigVMGraph * InFunctionGraph)
```

AST · строки 30–78

```
31 Инициализирует — : FRigVMTreeNode(InFunctionGraph->GetPathName()) , WeakGraph(InFunctionGraph)
34 Если (const URigVMGraph* ParentGraph = InFunctionGraph->GetParentGraph())
36   Если (ParentGraph->IsA<URigVMFunctionLibrary>())
38     Объявляет — static const FString FunctionPrefix = TEXT("Function ");
39     Записывает в OptionalLabel значение FText::FromString(FunctionPrefix + InFunctionGraph->GetTypedOuter<URigVMNode>()->GetName())
43 Если (InFunctionGraph->IsRootGraph())
46   Объявляет — FString EventName;
47   Если (Algo::CountIf(InFunctionGraph->GetNodes(), [&EventName](const URigVMNode* NodeToCount) -> bool { if(NodeToCount->IsEvent() && NodeToCount->CanOnlyExistOnce()) { if(EventName.IsEmpty()) { if(const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(NodeToCount)) { if(UnitNode->GetScriptStruct()) { EventName = UnitNode->GetScriptStruct()->GetDisplayNameText().ToString(); } } } return true; } return false; }) == 1)
66     Объявляет — static constexpr TCHAR EventGraphNameFormat[] = TEXT("%s Graph");
67     Объявляет — const FString DesiredGraphName = FString::Printf(EventGraphNameFormat, *EventName);
68     Записывает в OptionalLabel значение FText::FromString(DesiredGraphName)
70   Иначе
72     Если (InFunctionGraph->GetName() == FRigVMClient::RigVMModelPrefix)
74       Записывает в OptionalLabel значение LOCTEXT("MainGraph", "Main Graph")
```

<a id="sym-741733"></a>

## FRigVMTreeFunctionRefGraphNode::FRigVMTreeFunctionRefGraphNode::__anon154281690102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 48 · function

```
bool FRigVMTreeFunctionRefGraphNode::FRigVMTreeFunctionRefGraphNode::__anon154281690102(const URigVMNode* NodeToCount)
```

Лямбда AST · строки 48–64

```
47 Захват лямбды — [&EventName]
49 Если (NodeToCount->IsEvent() && NodeToCount->CanOnlyExistOnce())
51   Если (EventName.IsEmpty())
53     Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(NodeToCount))
55       Если (UnitNode->GetScriptStruct())
57         Записывает в EventName значение UnitNode->GetScriptStruct()->GetDisplayNameText().ToString()
61   Возвращает true
63 Возвращает false
```

<a id="sym-741734"></a>

## FRigVMTreeFunctionRefGraphNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 80 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeFunctionRefGraphNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 80–104

```
82 Если (FunctionRefNodes.IsEmpty())
84   Если (const URigVMGraph* Graph = WeakGraph.Get())
86     Перебор — for(const URigVMNode* Node : Graph->GetNodes())
88       Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(Node))
90         Если (const TSharedPtr<FRigVMSwapFunctionContext> SwapContext = Cast<FRigVMSwapFunctionContext>(InContext))
92           Если (FunctionReferenceNode->GetFunctionIdentifier() != SwapContext->GetSourceIdentifier())
94             Переходит к следующей итерации — continue;
97         Объявляет — TSharedRef<FRigVMTreeFunctionRefNode> FunctionRefNode = FRigVMTreeFunctionRefNode::Create(FunctionReferenceNode);
98         Вызывает FunctionRefNodes.Add(FunctionRefNode)
103 Возвращает FunctionRefNodes
```

<a id="sym-741735"></a>

## FRigVMTreeFunctionRefGraphNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 106 · function

```
FText FRigVMTreeFunctionRefGraphNode::GetLabel() const
```

AST · строки 106–123

```
108 Если (OptionalLabel.IsSet())
110   Возвращает OptionalLabel.GetValue()
113 Объявляет — static const FString ContainedGraphSuffix = TEXT(".ContainedGraph");
115 Объявляет — const FText Label = FRigVMTreeNode::GetLabel();
116 Объявляет — FString LabelString = Label.ToString();
117 Если (LabelString.EndsWith(ContainedGraphSuffix))
119   Записывает в LabelString значение LabelString.LeftChop(ContainedGraphSuffix.Len())
122 Возвращает FText::FromString(LabelString)
```

<a id="sym-741736"></a>

## FRigVMTreeFunctionRefGraphNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 125 · function

```
const FSlateBrush * FRigVMTreeFunctionRefGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 125–129

```
127 Объявляет — static const FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x");
128 Возвращает Icon.GetIcon()
```

<a id="sym-741737"></a>

## FRigVMTreeFunctionRefGraphNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 131 · function

```
void FRigVMTreeFunctionRefGraphNode::DirtyChildren()
```

AST · строки 131–135

```
133 Вызывает FRigVMTreeNode::DirtyChildren()
134 Вызывает FunctionRefNodes.Reset()
```

<a id="sym-741738"></a>

## FRigVMTreeFunctionRefGraphNode::ContainsFunctionReference

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 137 · function

```
bool FRigVMTreeFunctionRefGraphNode::ContainsFunctionReference(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 137–155

```
139 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> NewChildren = GetVisibleChildren(InContext);
140 Перебор — for(const TSharedRef<FRigVMTreeNode>& NewChild : NewChildren)
142   Если (NewChild->IsA<FRigVMTreeFunctionRefNode>())
144     Возвращает true
146   Если (NewChild->IsA<FRigVMTreeFunctionRefGraphNode>())
148     Если (Cast<FRigVMTreeFunctionRefGraphNode>(NewChild)->ContainsFunctionReference(InContext))
150       Возвращает true
154 Возвращает false
```

<a id="sym-741739"></a>

## FRigVMTreeFunctionRefAssetNode::FRigVMTreeFunctionRefAssetNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 157 · function

```
FRigVMTreeFunctionRefAssetNode::FRigVMTreeFunctionRefAssetNode(const FAssetData & InAssetData)
```

AST · строки 157–160

```
158 Инициализирует — : FRigVMTreePackageNode(InAssetData)
159 Пустое тело функции.
```

<a id="sym-741740"></a>

## FRigVMTreeFunctionRefAssetNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 162 · function

```
void FRigVMTreeFunctionRefAssetNode::DirtyChildren()
```

AST · строки 162–168

```
164 Вызывает FRigVMTreePackageNode::DirtyChildren()
165 Вызывает LoadedGraphNodes.Reset()
166 Вызывает MetaDataBasedNodes.Reset()
167 Вызывает ReferenceNodeDatas.Reset()
```

<a id="sym-741741"></a>

## FRigVMTreeFunctionRefAssetNode::GetChildrenImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 170 · function

```
TArray<TSharedRef<FRigVMTreeNode>> FRigVMTreeFunctionRefAssetNode::GetChildrenImpl(const TSharedRef<FRigVMTreeContext> & InContext) const
```

AST · строки 170–251

```
172 Если (LoadedGraphNodes.IsEmpty())
174   Объявляет — const TSoftObjectPtr<UObject> SoftObject(SoftObjectPath);
175   Если (const UObject* AssetObject = SoftObject.Get())
177     Объявляет — const IRigVMClientHost* ClientHost = Cast<IRigVMClientHost>(AssetObject);
178     Если (!ClientHost)
180       Если (TScriptInterface<const IRigVMRuntimeAssetInterface> RuntimeAsset = AssetObject)
182         Записывает в ClientHost значение Cast<IRigVMClientHost>(RuntimeAsset->GetEditorOnlyData())
185     Если (ClientHost)
187       Если (const FRigVMClient* Client = ClientHost->GetRigVMClient())
189         Объявляет — TArray<URigVMGraph*> Models = Client->GetAllModels(true, true);
190         Перебор — for(const URigVMGraph* Graph : Models)
192           Объявляет — TSharedRef<FRigVMTreeFunctionRefGraphNode> GraphNode = FRigVMTreeFunctionRefGraphNode::Create(Graph);
193           Если (GraphNode->ContainsFunctionReference(InContext))
195             Вызывает LoadedGraphNodes.Add(GraphNode)
203   Если (LoadedGraphNodes.IsEmpty() && !IsLoaded())
205     Если (MetaDataBasedNodes.IsEmpty())
207       Если (ReferenceNodeDatas.IsEmpty())
209         Объявляет — const FAssetData AssetData = GetAssetData();
210         Если (AssetData.IsValid())
212           Если (const UClass* Class = AssetData.GetClass())
214             Объявляет — static const FLazyName FunctionReferenceNodeDataName = TEXT("FunctionReferenceNodeData");
216             Объявляет — const FArrayProperty* ReferenceNodeDataProperty = CastField<FArrayProperty>(Class->FindPropertyByName(FunctionReferenceNodeDataName));
218             Если (ReferenceNodeDataProperty)
220               Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = AssetData.TagsAndValues.FindTag(FunctionReferenceNodeDataName);
221               Если (FoundValue.IsSet())
223                 Объявляет — const FString ReferenceNodeDataString = FoundValue.AsString();
224                 Если (!ReferenceNodeDataString.IsEmpty())
226                   Вызывает ReferenceNodeDataProperty->ImportText_Direct(*ReferenceNodeDataString, &ReferenceNodeDatas, nullptr, EPropertyPortFlags::PPF_None)
234       Перебор — for(const FRigVMReferenceNodeData& ReferenceNodeData : ReferenceNodeDatas)
236         Если (const TSharedPtr<FRigVMSwapFunctionContext> SwapContext = Cast<FRigVMSwapFunctionContext>(InContext))
238           Если (ReferenceNodeData.ReferencedFunctionIdentifier != SwapContext->GetSourceIdentifier())
240             Переходит к следующей итерации — continue;
243         Объявляет — TSharedRef<FRigVMTreeFunctionRefNode> RefNode = FRigVMTreeFunctionRefNode::Create(ReferenceNodeData);
244         Вызывает MetaDataBasedNodes.Add(RefNode)
247     Возвращает MetaDataBasedNodes
250 Возвращает LoadedGraphNodes
```

<a id="sym-741742"></a>

## FRigVMTreeFunctionIdentifierNode::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 253 · function

```
FText FRigVMTreeFunctionIdentifierNode::GetLabel() const
```

AST · строки 253–263

```
255 Объявляет — static const FString RigVMFunctionLibraryPrefix = TEXT("RigVMFunctionLibrary.");
256 Объявляет — FText Label = FRigVMTreeNode::GetLabel();
257 Объявляет — const FString LabelString = Label.ToString();
258 Если (LabelString.StartsWith(RigVMFunctionLibraryPrefix))
260   Записывает в Label значение FText::FromString(LabelString.Mid(RigVMFunctionLibraryPrefix.Len()))
262 Возвращает Label
```

<a id="sym-741743"></a>

## FRigVMTreeFunctionIdentifierNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 265 · function

```
const FSlateBrush * FRigVMTreeFunctionIdentifierNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 265–269

```
267 Объявляет — static const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
268 Возвращает Icon.GetIcon()
```

<a id="sym-741744"></a>

## FRigVMTreeFunctionIdentifierNode::GetTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 271 · function

```
const TArray<FRigVMTag> & FRigVMTreeFunctionIdentifierNode::GetTags() const
```

Границы Ctags · строки 271–279

```
273 Объявляет — const FRigVMGraphFunctionHeader Header = URigVMBuildData::Get()->FindFunctionHeader(Identifier);
274 Если (Header.IsValid())
276   Записывает в Tags значение Header.Variant.Tags
278 Возвращает FRigVMTreeNode::GetTags()
```

<a id="sym-741745"></a>

## FRigVMTreeFunctionIdentifierAssetNode::AddChildNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 281 · function

```
void FRigVMTreeFunctionIdentifierAssetNode::AddChildNode(const TSharedRef<FRigVMTreeNode> & InNode)
```

Передаёт управление AddChildImpl с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает AddChildImpl(InNode)
```

<a id="sym-741746"></a>

## FRigVMTreeFunctionIdentifierAssetNode::DirtyChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 286 · function

```
void FRigVMTreeFunctionIdentifierAssetNode::DirtyChildren()
```

AST · строки 286–290

```
287 Пустое тело функции.
```

<a id="sym-741747"></a>

## FRigVMTreeEmptyFunctionRefGraphFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 292 · function

```
bool FRigVMTreeEmptyFunctionRefGraphFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 292–302

```
294 Если (InNode->IsA<FRigVMTreeFunctionRefGraphNode>())
296   Если (InNode->GetVisibleChildren(InContext).IsEmpty())
298     Возвращает true
301 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741748"></a>

## FRigVMTreeEmptyFunctionRefAssetFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 304 · function

```
bool FRigVMTreeEmptyFunctionRefAssetFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 304–314

```
306 Если (InNode->IsA<FRigVMTreeFunctionRefAssetNode>())
308   Если (InNode->GetVisibleChildren(InContext).IsEmpty())
310     Возвращает true
313 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741749"></a>

## FRigVMTreeFunctionWithNoRefsFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 316 · function

```
FText FRigVMTreeFunctionWithNoRefsFilter::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "ShowFunctionsWithoutReferences", "Show Unused Functions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает LOCTEXT("ShowFunctionsWithoutReferences", "Show Unused Functions")
```

<a id="sym-741750"></a>

## FRigVMTreeFunctionWithNoRefsFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 321 · function

```
bool FRigVMTreeFunctionWithNoRefsFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 321–332

```
323 Если (const TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(InNode))
325   Объявляет — const FRigVMFunctionReferenceArray* References = URigVMBuildData::Get()->FindFunctionReferences(FunctionIdentifierNode->GetIdentifier());
326   Если ((References == nullptr) || (References->Num() == 0))
328     Возвращает true
331 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741751"></a>

## FRigVMTreeSourceFunctionFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 334 · function

```
bool FRigVMTreeSourceFunctionFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 334–347

```
336 Если (const TSharedPtr<FRigVMTreeFunctionRefNode> FunctionRefNode = Cast<FRigVMTreeFunctionRefNode>(InNode))
338   Если (const TSharedPtr<FRigVMSwapFunctionContext> FunctionSwapContext = Cast<FRigVMSwapFunctionContext>(InContext))
340     Если (FunctionRefNode->GetIdentifier() != FunctionSwapContext->GetSourceIdentifier())
342       Возвращает true
346 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741752"></a>

## FRigVMTreeTargetFunctionFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 349 · function

```
bool FRigVMTreeTargetFunctionFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 349–362

```
351 Если (const TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(InNode))
353   Если (const TSharedPtr<FRigVMSwapFunctionContext> FunctionSwapContext = Cast<FRigVMSwapFunctionContext>(InContext))
355     Если (FunctionIdentifierNode->GetIdentifier() == FunctionSwapContext->GetSourceIdentifier())
357       Возвращает true
361 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741753"></a>

## FRigVMTreeFunctionVariantFilter::GetLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 364 · function

```
FText FRigVMTreeFunctionVariantFilter::GetLabel() const
```

Возвращает результат LOCTEXT с аргументами "OnlyShowVariants", "Only Show Variants". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает LOCTEXT("OnlyShowVariants", "Only Show Variants")
```

<a id="sym-741754"></a>

## FRigVMTreeFunctionVariantFilter::Filters

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 369 · function

```
bool FRigVMTreeFunctionVariantFilter::Filters(TSharedRef<FRigVMTreeNode> & InNode,const TSharedRef<FRigVMTreeContext> & InContext)
```

AST · строки 369–387

```
371 Если (const TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(InNode))
373   Если (const TSharedPtr<FRigVMSwapFunctionContext> FunctionSwapContext = Cast<FRigVMSwapFunctionContext>(InContext))
375     Если (IsFunctionVariant(FunctionSwapContext->GetSourceIdentifier()))
377       Если (!IsFunctionVariantOf( FunctionIdentifierNode->GetIdentifier(), FunctionSwapContext->GetSourceIdentifier()))
381         Возвращает true
386 Возвращает FRigVMTreeFilter::Filters(InNode, InContext)
```

<a id="sym-741755"></a>

## FRigVMTreeFunctionVariantFilter::IsFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 389 · function

```
bool FRigVMTreeFunctionVariantFilter::IsFunctionVariant(const FRigVMGraphFunctionIdentifier & InIdentifier) const
```

AST · строки 389–398

```
391 Если (const bool* bResult = LibraryNodePathToIsVariant.Find(InIdentifier.GetLibraryNodePath()))
393   Возвращает *bResult
395 Объявляет — const bool bResult = InIdentifier.IsVariant();
396 Вызывает LibraryNodePathToIsVariant.Add(InIdentifier.GetLibraryNodePath(), bResult)
397 Возвращает bResult
```

<a id="sym-741756"></a>

## FRigVMTreeFunctionVariantFilter::IsFunctionVariantOf

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 400 · function

```
bool FRigVMTreeFunctionVariantFilter::IsFunctionVariantOf(const FRigVMGraphFunctionIdentifier & InIdentifier,const FRigVMGraphFunctionIdentifier & InSourceIdentifier) const
```

AST · строки 400–409

```
402 Если (const TArray<FRigVMGraphFunctionIdentifier>* Identifiers = LibraryNodePathToVariants.Find(InSourceIdentifier.GetLibraryNodePath()))
404   Возвращает Identifiers->Contains(InIdentifier)
406 Объявляет — const TArray<FRigVMGraphFunctionIdentifier> Identifiers = InSourceIdentifier.GetVariantIdentifiers();
407 Вызывает LibraryNodePathToVariants.Add(InSourceIdentifier.GetLibraryNodePath(), Identifiers)
408 Возвращает Identifiers.Contains(InIdentifier)
```

<a id="sym-741757"></a>

## FRigVMSwapFunctionTask::Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 411 · function

```
bool FRigVMSwapFunctionTask::Execute(const TSharedRef<FRigVMTreePhase> & InPhase)
```

AST · строки 411–458

```
413 Объявляет — URigVMFunctionReferenceNode* ReferenceNode = GetReferenceNode(InPhase);
414 Если (ReferenceNode == nullptr)
416   Возвращает false
419 Объявляет — URigVMGraph* Graph = ReferenceNode->GetGraph();
420 Вызывает check(Graph)
421 Объявляет — IRigVMClientHost* RigVMClientHost = Graph->GetImplementingOuter<IRigVMClientHost>();
422 Вызывает check(RigVMClientHost)
424 Объявляет — URigVMController* Controller = RigVMClientHost->GetOrCreateController(Graph);
425 Вызывает check(Controller)
427 Объявляет — const TSharedRef<FUObjectToken> ReferenceNodeToken = FUObjectToken::Create(ReferenceNode);
429 Объявляет — TWeakObjectPtr<URigVMFunctionReferenceNode> WeakRefNode(ReferenceNode);
430 Вызывает ReferenceNodeToken->OnMessageTokenActivated(FOnMessageTokenActivated::CreateLambda([WeakRefNode](const TSharedRef<IMessageToken>&) { if(WeakRefNode.IsValid()) { if (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakRefNode.Get())) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor()); if(IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true)) { if (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor)) { RigVMEditor->HandleJumpToHyperlink(WeakRefNode.Get()); } } } } }))
449 Объявляет — const TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
450 Вызывает Message->AddText(LOCTEXT("Swapping", "Swapping"))
451 Вызывает Message->AddToken(ReferenceNodeToken)
452 Вызывает InPhase->GetContext()->LogMessage(Message)
455 Операция — (void)Controller->SwapFunctionReference(ReferenceNode, Identifier, true, IsUndoEnabled(), true)
456 Операция — (void)ReferenceNode->MarkPackageDirty()
457 Возвращает true
```

<a id="sym-741758"></a>

## FRigVMSwapFunctionTask::Execute::__anon154281690202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 431 · function

```
FRigVMSwapFunctionTask::Execute::__anon154281690202(const TSharedRef<IMessageToken>&)
```

Лямбда AST · строки 431–447

```
430 Захват лямбды — [WeakRefNode]
432 Если (WeakRefNode.IsValid())
434   Если (FRigVMEditorAssetInterfacePtr EditorAsset = IRigVMEditorAssetInterface::GetInterfaceOuter(WeakRefNode.Get()))
436     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorAsset->GetAssetObjectForEditor())
438     Если (IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(EditorAsset.GetObject(), true))
440       Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor))
442         Вызывает RigVMEditor->HandleJumpToHyperlink(WeakRefNode.Get())
```

<a id="sym-741759"></a>

## FRigVMSwapFunctionTask::GetReferenceNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 460 · function

```
URigVMFunctionReferenceNode * FRigVMSwapFunctionTask::GetReferenceNode(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

AST · строки 460–477

```
463 Объявляет — UObject* NodeObject = StaticFindObject(UObject::StaticClass(), NULL, *ObjectPath, EFindObjectFlags::None);
464 Если (NodeObject == nullptr)
466   Вызывает InPhase->GetContext()->LogError(FString::Printf(TEXT("Cannot find reference node '%s'."), *ObjectPath))
467   Возвращает nullptr
470 Объявляет — URigVMFunctionReferenceNode* ReferenceNode = Cast<URigVMFunctionReferenceNode>(NodeObject);
471 Если (ReferenceNode == nullptr)
473   Вызывает InPhase->GetContext()->LogError(FString::Printf(TEXT("ObjectPath '%s' doesn't refer to a reference node."), *ObjectPath))
474   Возвращает nullptr
476 Возвращает ReferenceNode
```

<a id="sym-741760"></a>

## FRigVMSwapFunctionTask::GetRigVMAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 479 · function

```
FRigVMEditorAssetInterfacePtr FRigVMSwapFunctionTask::GetRigVMAsset(const TSharedRef<FRigVMTreePhase> & InPhase) const
```

AST · строки 479–487

```
481 Объявляет — URigVMFunctionReferenceNode* ReferenceNode = GetReferenceNode(InPhase);
482 Если (ReferenceNode == nullptr)
484   Возвращает nullptr
486 Возвращает IRigVMEditorAssetInterface::GetInterfaceOuter(ReferenceNode)
```

<a id="sym-741761"></a>

## SRigVMSwapFunctionsWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 489 · function

```
void SRigVMSwapFunctionsWidget::Construct(const FArguments & InArgs)
```

AST · строки 489–709

```
491 Объявляет — static const TArray<TSharedRef<FRigVMTreeFilter>> DefaultFilters = { FRigVMTreeEngineContentFilter::Create(), FRigVMTreeDeveloperContentFilter::Create() };
495 Объявляет — static const TSharedRef<FRigVMTreeFilter> DefaultPathFilter = FRigVMTreePathFilter::Create();
498 Вызывает DefaultFilters[0]->SetEnabled(false)
500 Записывает в PickTargetContext значение FRigVMSwapFunctionContext::Create()
501 Записывает в PickFunctionRefsContext значение FRigVMSwapFunctionContext::Create()
502 Записывает в SourcePreviewEnvironment значение MakeShareable(new FRigVMMinimalEnvironment())
503 Записывает в TargetPreviewEnvironment значение MakeShareable(new FRigVMMinimalEnvironment())
504 Записывает в bSkipPickingFunctionRefs значение InArgs._SkipPickingFunctionRefs
506 Объявляет — TOptional<int32> PhaseToActivate;
508 Вызывает SetSourceFunction(InArgs._Source)
509 Вызывает SetTargetFunction(InArgs._Target)
511 Объявляет — TArray<TSharedRef<FRigVMTreePhase>> Phases;
512 Если (!InArgs._Source.IsValid())
514   Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKSOURCE, TEXT("Pick Source Function"), FRigVMTreeContext::Create());
515   Записывает в Phase->GetContext()->Filters значение DefaultFilters
516   Вызывает Phase->GetContext()->Filters.Add(DefaultPathFilter)
517   Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeFunctionWithNoRefsFilter::Create())
518   Вызывает Phase->SetNodes(GetFunctionIdentifierNodes(InArgs))
519   Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("Next", "Next"))
520   Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); return Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionIdentifierNode>(); }); })
528   Вызывает Phase->OnPrimaryAction().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); check(Selection.Num() == 1); if(Cast<FRigVMTreeFunctionIdentifierNode>(Selection[0])) { GetBulkEditWidget()->ActivatePhase(PHASE_PICKTARGET); return FReply::Handled(); } return FReply::Unhandled(); })
539   Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
540   Вызывает Phases.Add(Phase)
543 Если (!InArgs._Target.IsValid())
545   Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKTARGET, TEXT("Pick Target Function"), PickTargetContext.ToSharedRef());
546   Записывает в Phase->GetContext()->Filters значение DefaultFilters
547   Вызывает Phase->GetContext()->Filters.Add(DefaultPathFilter)
548   Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeTargetFunctionFilter::Create())
549   Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeFunctionVariantFilter::Create())
550   Вызывает Phase->SetNodes(GetFunctionIdentifierNodes(InArgs))
551   Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("Next", "Next"))
552   Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); return Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionIdentifierNode>(); }); })
560   Вызывает Phase->OnPrimaryAction().BindLambda([this]() { const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes(); check(Selection.Num() == 1); if(TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(Selection[0])) { GetBulkEditWidget()->ActivatePhase(PHASE_PICKFUNCTIONREFS); return FReply::Handled(); } return FReply::Unhandled(); })
571   Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
572   Вызывает Phases.Add(Phase)
576 Объявляет — TSharedRef<FRigVMTreePhase> Phase = FRigVMTreePhase::Create(PHASE_PICKFUNCTIONREFS, TEXT("Pick Function References"), PickFunctionRefsContext.ToSharedRef());
577 Вызывает Phase->SetAllowsMultiSelection(true)
578 Записывает в Phase->GetContext()->Filters значение DefaultFilters
579 Вызывает Phase->GetContext()->Filters.Add(FRigVMTreePathFilter::Create())
580 Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeEmptyFunctionRefGraphFilter::Create())
581 Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeEmptyFunctionRefAssetFilter::Create())
582 Вызывает Phase->GetContext()->Filters.Add(FRigVMTreeSourceFunctionFilter::Create())
584 Вызывает Phase->SetNodes(GetFunctionRefNodes(InArgs))
585 Вызывает Phase->PrimaryButtonText().Set(LOCTEXT("SwapFunctions", "Swap Functions"))
586 Вызывает Phase->IsPrimaryButtonVisible().BindLambda([this]() { return true; })
590 Вызывает Phase->PrimaryButtonText().BindLambda([this]() { if(GetBulkEditWidget()->HasAnyVisibleCheckedNode()) { return LOCTEXT("SwapFunction", "Swap Function"); } return LOCTEXT("Done", "Done"); })
598 Вызывает Phase->OnPrimaryAction().BindLambda([this, Phase]() { GetBulkEditWidget()->GetTreeView()->GetTreeView()->ClearSelection(); const TArray<TSharedRef<FRigVMTreeNode>> AllCheckedNodes = GetBulkEditWidget()->GetCheckedNodes(); if(AllCheckedNodes.IsEmpty()) { GetBulkEditWidget()->CloseDialog(); return FReply::Handled(); } const TArray<TSharedRef<FRigVMTreeNode>> FunctionRefs = AllCheckedNodes.FilterByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionRefNode>(); }); if(FunctionRefs.IsEmpty()) { return FReply::Handled(); } const TSharedPtr<FRigVMSwapFunctionContext> Context = Cast<FRigVMSwapFunctionContext>(Phase->GetContext()); check(Context); TSet<FString> VisitedPackages; TArray<TSharedRef<FRigVMTreeTask>> Tasks; for(const TSharedRef<FRigVMTreeNode>& Node : FunctionRefs) { const TSharedPtr<FRigVMTreeFunctionRefNode> FunctionRefNode = Cast<FRigVMTreeFunctionRefNode>(Node); check(FunctionRefNode); if(FunctionRefNode->GetIdentifier() != Context->GetSourceIdentifier()) { continue; } const FAssetData AssetData = FunctionRefNode->GetAssetData(); const FString PackagePath = AssetData.ToSoftObjectPath().GetLongPackageName(); if(!VisitedPackages.Contains(PackagePath)) { Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(FunctionRefNode->GetRoot())); VisitedPackages.Add(PackagePath); } Tasks.Add(FRigVMSwapFunctionTask::Create(FunctionRefNode->GetPath(), Context->GetTargetIdentifier())); } if(Tasks.IsEmpty()) { return FReply::Unhandled(); } GetBulkEditWidget()->QueueTasks(Tasks); return FReply::Handled(); })
651 Записывает в PhaseToActivate значение PhaseToActivate.Get(Phase->GetID())
652 Вызывает Phases.Add(Phase)
655 Объявляет — const TSharedRef<SWidget> FunctionPreviewBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SRigVMNodePreviewWidget) .Environment(SourcePreviewEnvironment) .Visibility_Lambda([this]() { return PickTargetContext->GetSourceIdentifier().IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SRigVMNodePreviewWidget) .Environment(TargetPreviewEnvironment) .Visibility_Lambda([this]() { return PickFunctionRefsContext->GetTargetIdentifier().IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) ];
681 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0) [ SAssignNew(BulkEditWidget, SRigVMBulkEditWidget) .Phases(Phases) .PhaseToActivate(PhaseToActivate.GetValue()) .OnPhaseActivated(this, &SRigVMSwapFunctionsWidget::OnPhaseActivated) .OnNodeSelected(this, &SRigVMSwapFunctionsWidget::OnNodeSelected) .OnNodeDoubleClicked(this, &SRigVMSwapFunctionsWidget::OnNodeDoubleClicked) .RightWidget(FunctionPreviewBox) .BulkEditTitle(LOCTEXT("SwapFunctions", "Swap Functions")) .BulkEditConfirmMessage(LOCTEXT("SwapFunctionsConfirmMessage", "This edit is going to swap functions without support for undo. Are you sure?")) .BulkEditConfirmIniField(TEXT("RigVMSwapFunctions_Warning")) .EnableUndo(InArgs._EnableUndo) .CloseOnSuccess(InArgs._CloseOnSuccess) ] ] ]
```

<a id="sym-741762"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 521 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690302()
```

Лямбда AST · строки 521–527

```
520 Захват лямбды — [this]
522 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
523 Возвращает Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionIdentifierNode>(); })
```

<a id="sym-741763"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690302::__anon154281690402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 524 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690302::__anon154281690402(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 524–526

```
523 Захват лямбды — []
525 Возвращает Node->IsA<FRigVMTreeFunctionIdentifierNode>()
```

<a id="sym-741764"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 529 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690502()
```

Лямбда AST · строки 529–538

```
528 Захват лямбды — [this]
530 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
531 Вызывает check(Selection.Num() == 1)
532 Если (Cast<FRigVMTreeFunctionIdentifierNode>(Selection[0]))
534   Вызывает GetBulkEditWidget()->ActivatePhase(PHASE_PICKTARGET)
535   Возвращает FReply::Handled()
537 Возвращает FReply::Unhandled()
```

<a id="sym-741765"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 553 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690602()
```

Лямбда AST · строки 553–559

```
552 Захват лямбды — [this]
554 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
555 Возвращает Selection.ContainsByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionIdentifierNode>(); })
```

<a id="sym-741766"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690602::__anon154281690702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 556 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690602::__anon154281690702(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — []
557 Возвращает Node->IsA<FRigVMTreeFunctionIdentifierNode>()
```

<a id="sym-741767"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 561 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690802()
```

Лямбда AST · строки 561–570

```
560 Захват лямбды — [this]
562 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> Selection = GetBulkEditWidget()->GetSelectedNodes();
563 Вызывает check(Selection.Num() == 1)
564 Если (TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(Selection[0]))
566   Вызывает GetBulkEditWidget()->ActivatePhase(PHASE_PICKFUNCTIONREFS)
567   Возвращает FReply::Handled()
569 Возвращает FReply::Unhandled()
```

<a id="sym-741768"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 587 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690902()
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [this]
588 Возвращает true
```

<a id="sym-741769"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 591 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690a02()
```

Лямбда AST · строки 591–597

```
590 Захват лямбды — [this]
592 Если (GetBulkEditWidget()->HasAnyVisibleCheckedNode())
594   Возвращает LOCTEXT("SwapFunction", "Swap Function")
596 Возвращает LOCTEXT("Done", "Done")
```

<a id="sym-741770"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 599 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690b02()
```

Лямбда AST · строки 599–650

```
598 Захват лямбды — [this, Phase]
600 Вызывает GetBulkEditWidget()->GetTreeView()->GetTreeView()->ClearSelection()
602 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> AllCheckedNodes = GetBulkEditWidget()->GetCheckedNodes();
603 Если (AllCheckedNodes.IsEmpty())
605   Вызывает GetBulkEditWidget()->CloseDialog()
606   Возвращает FReply::Handled()
609 Объявляет — const TArray<TSharedRef<FRigVMTreeNode>> FunctionRefs = AllCheckedNodes.FilterByPredicate([](const TSharedRef<FRigVMTreeNode>& Node) { return Node->IsA<FRigVMTreeFunctionRefNode>(); });
613 Если (FunctionRefs.IsEmpty())
615   Возвращает FReply::Handled()
618 Объявляет — const TSharedPtr<FRigVMSwapFunctionContext> Context = Cast<FRigVMSwapFunctionContext>(Phase->GetContext());
619 Вызывает check(Context)
621 Объявляет — TSet<FString> VisitedPackages;
622 Объявляет — TArray<TSharedRef<FRigVMTreeTask>> Tasks;
624 Перебор — for(const TSharedRef<FRigVMTreeNode>& Node : FunctionRefs)
626   Объявляет — const TSharedPtr<FRigVMTreeFunctionRefNode> FunctionRefNode = Cast<FRigVMTreeFunctionRefNode>(Node);
627   Вызывает check(FunctionRefNode)
628   Если (FunctionRefNode->GetIdentifier() != Context->GetSourceIdentifier())
630     Переходит к следующей итерации — continue;
633   Объявляет — const FAssetData AssetData = FunctionRefNode->GetAssetData();
634   Объявляет — const FString PackagePath = AssetData.ToSoftObjectPath().GetLongPackageName();
636   Если (!VisitedPackages.Contains(PackagePath))
638     Вызывает Tasks.Add(FRigVMTreeLoadPackageForNodeTask::Create(FunctionRefNode->GetRoot()))
639     Вызывает VisitedPackages.Add(PackagePath)
641   Вызывает Tasks.Add(FRigVMSwapFunctionTask::Create(FunctionRefNode->GetPath(), Context->GetTargetIdentifier()))
644 Если (Tasks.IsEmpty())
646   Возвращает FReply::Unhandled()
648 Вызывает GetBulkEditWidget()->QueueTasks(Tasks)
649 Возвращает FReply::Handled()
```

<a id="sym-741771"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690b02::__anon154281690c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 609 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690b02::__anon154281690c02(const TSharedRef<FRigVMTreeNode>& Node)
```

Лямбда AST · строки 609–611

```
609 Захват лямбды — []
610 Возвращает Node->IsA<FRigVMTreeFunctionRefNode>()
```

<a id="sym-741772"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 664 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690d02()
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [this]
665 Возвращает PickTargetContext->GetSourceIdentifier().IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741773"></a>

## SRigVMSwapFunctionsWidget::Construct::__anon154281690e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 676 · function

```
SRigVMSwapFunctionsWidget::Construct::__anon154281690e02()
```

Лямбда AST · строки 676–678

```
675 Захват лямбды — [this]
677 Возвращает PickFunctionRefsContext->GetTargetIdentifier().IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741774"></a>

## SRigVMSwapFunctionsWidget::GetFunctionIdentifierNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 711 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapFunctionsWidget::GetFunctionIdentifierNodes(const FArguments & InArgs)
```

AST · строки 711–775

```
713 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes;
714 Объявляет — TMap<FString, TSharedRef<FRigVMTreeFunctionIdentifierAssetNode>> VisitedAssets;
716 Вызывает URigVMBuildData::Get()->InitializeIfNeeded()
717 Объявляет — TArray<FRigVMGraphFunctionIdentifier> Identifiers = URigVMBuildData::Get()->GetAllFunctionIdentifiers();
720 Перебор — for (const FAssetData& AssetData : InArgs._Assets)
722   Если (AssetData.IsAssetLoaded())
724     Объявляет — UObject* AssetObj = AssetData.FastGetAsset();
725     Объявляет — TScriptInterface<IRigVMGraphFunctionHost> FunctionHost = AssetObj;
726     Если (!FunctionHost)
728       Если (TScriptInterface<IRigVMClientHost> ClientHost = AssetObj)
730         Записывает в FunctionHost значение ClientHost->GetRigVMGraphFunctionHost()
734     Если (FunctionHost)
736       Перебор — for (const FRigVMGraphFunctionData& FuncData : FunctionHost->GetRigVMGraphFunctionStore()->PrivateFunctions)
738         Вызывает Identifiers.Add(FuncData.Header.LibraryPointer)
744 Перебор — for(const FRigVMGraphFunctionIdentifier& Identifier : Identifiers)
746   Объявляет — FString PackagePath = Identifier.HostObject.GetLongPackageName();
747   Объявляет — TSharedPtr<FRigVMTreeFunctionIdentifierAssetNode> PackageCategory;
748   Если (!VisitedAssets.Contains(PackagePath))
750     Объявляет — FAssetData AssetData = FRigVMTreeContext::FindAssetFromAnyPath(PackagePath, false);
751     Если (!AssetData.IsValid())
753       Записывает в AssetData значение FRigVMTreeContext::FindAssetFromAnyPath( Identifier.HostObject.GetAssetPath().ToString(), false)
756     Если (AssetData.IsValid())
758       Записывает в PackageCategory значение FRigVMTreeFunctionIdentifierAssetNode::Create(AssetData)
759       Вызывает VisitedAssets.Add(PackagePath, PackageCategory.ToSharedRef())
760       Вызывает Nodes.Add(PackageCategory.ToSharedRef())
762     Иначе
764       Переходит к следующей итерации — continue;
767   Иначе
769     Записывает в PackageCategory значение VisitedAssets.FindChecked(PackagePath)
771   Вызывает PackageCategory->AddChildNode(FRigVMTreeFunctionIdentifierNode::Create(Identifier))
774 Возвращает Nodes
```

<a id="sym-741775"></a>

## SRigVMSwapFunctionsWidget::GetFunctionRefNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 777 · function

```
TArray<TSharedRef<FRigVMTreeNode>> SRigVMSwapFunctionsWidget::GetFunctionRefNodes(const FArguments & InArgs)
```

AST · строки 777–802

```
779 Объявляет — TArray<TSharedRef<FRigVMTreeNode>> Nodes;
781 Перебор — for(const URigVMFunctionReferenceNode* FunctionReferenceNode : InArgs._FunctionReferenceNodes)
783   Вызывает Nodes.Add(FRigVMTreeFunctionRefNode::Create(FunctionReferenceNode))
784   Если (InArgs._SkipPickingFunctionRefs)
786     Вызывает Nodes.Last()->SetCheckState(ECheckBoxState::Checked)
790 Если (!InArgs._SkipPickingFunctionRefs)
792   Перебор — for(const URigVMGraph* Graph : InArgs._Graphs)
794     Вызывает Nodes.Add(FRigVMTreeFunctionRefGraphNode::Create(Graph))
796   Перебор — for(const FAssetData& AssetData : InArgs._Assets)
798     Вызывает Nodes.Add(FRigVMTreeFunctionRefAssetNode::Create(AssetData))
801 Возвращает Nodes
```

<a id="sym-741776"></a>

## SRigVMSwapFunctionsWidget::OnPhaseActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 804 · function

```
void SRigVMSwapFunctionsWidget::OnPhaseActivated(TSharedRef<FRigVMTreePhase> Phase)
```

AST · строки 804–846

```
806 Выбор ветви — switch(Phase->GetID())
808   Ветка PHASE_PICKSOURCE
810     Если (PickTargetContext->GetSourceIdentifier().IsValid())
812       Если (const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(PickTargetContext->GetSourceIdentifier().GetLibraryNodePath()))
814         Объявляет — const TSharedPtr<SRigVMChangesTreeView> TreeView = GetBulkEditWidget()->GetTreeView();
815         Вызывает TreeView->SetSelection(Node.ToSharedRef(), true)
818     Выходит из ближайшего цикла или switch — break;
820   Ветка PHASE_PICKTARGET
822     Если (PickFunctionRefsContext->GetTargetIdentifier().IsValid())
824       Если (const TSharedPtr<FRigVMTreeNode> Node = Phase->FindVisibleNode(PickFunctionRefsContext->GetTargetIdentifier().GetLibraryNodePath()))
826         Объявляет — const TSharedPtr<SRigVMChangesTreeView> TreeView = GetBulkEditWidget()->GetTreeView();
827         Вызывает TreeView->SetSelection(Node.ToSharedRef(), true)
830     Выходит из ближайшего цикла или switch — break;
832   Ветка PHASE_PICKFUNCTIONREFS
834     Если (bSkipPickingFunctionRefs)
837       Вызывает GetBulkEditWidget()->OnPrimaryButtonClicked()
839     Выходит из ближайшего цикла или switch — break;
841   Ветка default
843     Завершает вызов без значения
```

<a id="sym-741777"></a>

## SRigVMSwapFunctionsWidget::OnNodeSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 848 · function

```
FReply SRigVMSwapFunctionsWidget::OnNodeSelected(TSharedRef<FRigVMTreeNode> Node)
```

AST · строки 848–864

```
850 Если (const TSharedPtr<FRigVMTreeFunctionIdentifierNode> FunctionIdentifierNode = Cast<FRigVMTreeFunctionIdentifierNode>(Node))
852   Если (BulkEditWidget->GetActivePhase()->GetID() == PHASE_PICKSOURCE)
854     Вызывает SetSourceFunction(FunctionIdentifierNode->GetIdentifier())
855     Возвращает FReply::Handled()
857   Если (BulkEditWidget->GetActivePhase()->GetID() == PHASE_PICKTARGET)
859     Вызывает SetTargetFunction(FunctionIdentifierNode->GetIdentifier())
860     Возвращает FReply::Handled()
863 Возвращает FReply::Unhandled()
```

<a id="sym-741778"></a>

## SRigVMSwapFunctionsWidget::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 866 · function

```
FReply SRigVMSwapFunctionsWidget::OnNodeDoubleClicked(TSharedRef<FRigVMTreeNode> Node)
```

AST · строки 866–901

```
868 Если (Node->IsA<FRigVMTreeFunctionIdentifierNode>() || Node->IsA<FRigVMTreeFunctionRefNode>())
870   Объявляет — const FAssetData AssetData = Node->GetRoot()->GetAssetData();
871   Если (AssetData.IsValid())
874     Если (UObject* TopLevelObject = AssetData.GetSoftObjectPath().GetWithoutSubPath().TryLoad())
876       Если (TopLevelObject->GetClass()->ImplementsInterface(URigVMEditorAssetInterface::StaticClass()) || TopLevelObject->GetClass()->ImplementsInterface(URigVMRuntimeAssetInterface::StaticClass()))
879         Если (const UObject* ObjectReference = StaticLoadObject(UObject::StaticClass(), nullptr, *Node->GetPath(), nullptr))
881           Объявляет — UObject* EditorObject = TopLevelObject;
882           Если (TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = TopLevelObject)
884             Записывает в EditorObject значение RuntimeAsset->GetEditorOnlyData()
886           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(EditorObject)
887           Если (IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(TopLevelObject, true))
889             Если (FRigVMEditorBase* RigVMEditor = FRigVMEditorBase::GetFromAssetEditorInstance(Editor))
891               Вызывает RigVMEditor->HandleJumpToHyperlink(ObjectReference)
892               Возвращает FReply::Handled()
900 Возвращает FReply::Unhandled()
```

<a id="sym-741779"></a>

## SRigVMSwapFunctionsWidget::SetSourceFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 903 · function

```
void SRigVMSwapFunctionsWidget::SetSourceFunction(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

AST · строки 903–911

```
905 Вызывает PickTargetContext->SetSourceIdentifier(InIdentifier)
906 Вызывает PickFunctionRefsContext->SetSourceIdentifier(InIdentifier)
907 Если (SourcePreviewEnvironment && InIdentifier.IsValid())
909   Вызывает SourcePreviewEnvironment->SetFunctionNode(InIdentifier)
```

<a id="sym-741780"></a>

## SRigVMSwapFunctionsWidget::SetTargetFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMSwapFunctionsWidget.cpp, строка 913 · function

```
void SRigVMSwapFunctionsWidget::SetTargetFunction(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

AST · строки 913–920

```
915 Вызывает PickFunctionRefsContext->SetTargetIdentifier(InIdentifier)
916 Если (TargetPreviewEnvironment && InIdentifier.IsValid())
918   Вызывает TargetPreviewEnvironment->SetFunctionNode(InIdentifier)
```

<a id="sym-741781"></a>

## SRigVMVariableMappingTreeRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 14 · function

```
void SRigVMVariableMappingTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 14–124

```
16 Записывает в Item значение InArgs._Item
17 Записывает в OnVariableMappingChanged значение InArgs._OnVariableMappingChanged
18 Записывает в OnGetVariableMapping значение InArgs._OnGetVariableMapping
19 Записывает в OnGetAvailableMapping значение InArgs._OnGetAvailableMapping
20 Записывает в OnGetFilteredText значение InArgs._OnGetFilteredText
21 Записывает в OnVariableOptionAvailable значение InArgs._OnVariableOptionAvailable
22 Записывает в OnPinCheckStateChanged значение InArgs._OnPinCheckStateChanged
23 Записывает в OnPinGetCheckState значение InArgs._OnPinGetCheckState
24 Записывает в OnPinIsEnabledCheckState значение InArgs._OnPinIsEnabledCheckState
26 Вызывает check(Item.IsValid())
28 Вызывает VariableOptionList.Reset()
29 Если (OnGetAvailableMapping.IsBound())
31   Объявляет — TArray<FName> ListOfMappingVars;
33   Вызывает OnGetAvailableMapping.Execute(Item->GetPathName(), ListOfMappingVars)
34   Перебор — for (auto& MappingVar : ListOfMappingVars)
36     Вызывает VariableOptionList.Add(MakeShareable(new FString(MappingVar.ToString())))
40 Вызывает STableRow<TSharedPtr<FRigVMVariableMappingInfoPtr>>::Construct( STableRow<TSharedPtr<FRigVMVariableMappingInfoPtr>>::FArguments() .Padding(FMargin(3.0f, 2.0f)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(0.0f, 4.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(Item->GetDisplayName())) //.TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("BoldText")) .HighlightText(this, &SRigVMVariableMappingTreeRow::GetFilterText) //.IsReadOnly(true) //.IsSelected(this, &SMultiColumnTableRow< FRigVMVariableMappingInfoPtr >::IsSelectedExclusively) ] // + SHorizontalBox::Slot() // .Padding(2.0f, 4.0f) // .HAlign(HAlign_Right) // [ // SNew(SHorizontalBox) // // + SHorizontalBox::Slot() // // .FillWidth(0.5f) // // [ // // SNew(STextBlock) // // .Text(LOCTEXT("EmptyString", "")) // // ] + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ExposeAsPinPropertyValue", "Use Pin ")) ] + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SRigVMVariableMappingTreeRow::IsPinChecked) .OnCheckStateChanged(this, &SRigVMVariableMappingTreeRow::OnPinCheckStatusChanged) .IsEnabled(this, &SRigVMVariableMappingTreeRow::IsPinEnabled) ] + SHorizontalBox::Slot() .Padding(0.0f, 4.0f) .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Optional", " OR Use Curve ")) ] + SHorizontalBox::Slot() .FillWidth(0.5f) [ SAssignNew(VarOptionComboBox, SSearchableComboBox) .OptionsSource(&VariableOptionList) .OnGenerateWidget(this, &SRigVMVariableMappingTreeRow::MakeVarOptionComboWidget) .OnSelectionChanged(this, &SRigVMVariableMappingTreeRow::OnVarOptionSourceChanged) .OnComboBoxOpening(this, &SRigVMVariableMappingTreeRow::OnVarOptionComboOpening) .IsEnabled(this, &SRigVMVariableMappingTreeRow::IsVarOptionEnabled) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &SRigVMVariableMappingTreeRow::GetVarOptionComboBoxContent) //.Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(this, &SRigVMVariableMappingTreeRow::GetVarOptionComboBoxToolTip) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(this, &SRigVMVariableMappingTreeRow::OnClearButtonClicked)) .Text(FText::FromString(TEXT("x"))) ] //] ], InOwnerTableView)
```

<a id="sym-741782"></a>

## SRigVMVariableMappingTreeRow::IsVarOptionEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 126 · function

```
bool SRigVMVariableMappingTreeRow::IsVarOptionEnabled() const
```

AST · строки 126–136

```
129 Если (IsPinChecked()==ECheckBoxState::Unchecked && OnVariableOptionAvailable.IsBound())
132   Возвращает OnVariableOptionAvailable.Execute(Item->GetPathName())
135 Возвращает false
```

<a id="sym-741783"></a>

## SRigVMVariableMappingTreeRow::IsPinChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 138 · function

```
ECheckBoxState SRigVMVariableMappingTreeRow::IsPinChecked() const
```

AST · строки 138–146

```
140 Если (OnPinGetCheckState.IsBound())
142   Возвращает OnPinGetCheckState.Execute(Item->GetPathName())
145 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-741784"></a>

## SRigVMVariableMappingTreeRow::OnPinCheckStatusChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 148 · function

```
void SRigVMVariableMappingTreeRow::OnPinCheckStatusChanged(ECheckBoxState NewState)
```

AST · строки 148–154

```
150 Если (OnPinCheckStateChanged.IsBound())
152   Вызывает OnPinCheckStateChanged.Execute(NewState, Item->GetPathName())
```

<a id="sym-741785"></a>

## SRigVMVariableMappingTreeRow::IsPinEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 156 · function

```
bool SRigVMVariableMappingTreeRow::IsPinEnabled() const
```

AST · строки 156–164

```
158 Если (OnPinIsEnabledCheckState.IsBound())
160   Возвращает OnPinIsEnabledCheckState.Execute(Item->GetPathName())
163 Возвращает false
```

<a id="sym-741786"></a>

## SRigVMVariableMappingTreeRow::OnClearButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 167 · function

```
FReply SRigVMVariableMappingTreeRow::OnClearButtonClicked()
```

AST · строки 167–175

```
169 Если (OnVariableMappingChanged.IsBound())
171   Вызывает OnVariableMappingChanged.Execute(Item->GetPathName(), NAME_None)
174 Возвращает FReply::Handled()
```

<a id="sym-741787"></a>

## SRigVMVariableMappingTreeRow::GetFilterText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 177 · function

```
FText SRigVMVariableMappingTreeRow::GetFilterText() const
```

AST · строки 177–185

```
179 Если (OnGetFilteredText.IsBound())
181   Возвращает OnGetFilteredText.Execute()
184 Возвращает FText::GetEmpty()
```

<a id="sym-741788"></a>

## SRigVMVariableMappingTreeRow::OnVarOptionComboOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 187 · function

```
void SRigVMVariableMappingTreeRow::OnVarOptionComboOpening()
```

AST · строки 187–209

```
189 Вызывает VariableOptionList.Reset()
190 Если (OnGetAvailableMapping.IsBound())
192   Объявляет — TArray<FName> ListOfMappingVars;
194   Вызывает OnGetAvailableMapping.Execute(Item->GetPathName(), ListOfMappingVars)
195   Перебор — for (auto& MappingVar : ListOfMappingVars)
197     Вызывает VariableOptionList.Add(MakeShareable(new FString(MappingVar.ToString())))
201 Если (OnGetVariableMapping.IsBound())
203   Объявляет — FName MappedVar = OnGetVariableMapping.Execute(Item->GetPathName());
204   Если (MappedVar.IsNone())
206     Вызывает VarOptionComboBox->ClearSelection()
```

<a id="sym-741789"></a>

## SRigVMVariableMappingTreeRow::OnVarOptionSourceChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 211 · function

```
void SRigVMVariableMappingTreeRow::OnVarOptionSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 211–221

```
214 Если (SelectInfo != ESelectInfo::Direct)
216   Объявляет — FString NewValue = *NewSelection.Get();
217   Объявляет — FName NewName = FName(*NewValue);
219   Вызывает OnVariableMappingChanged.ExecuteIfBound(Item->GetPathName(), NewName)
```

<a id="sym-741790"></a>

## SRigVMVariableMappingTreeRow::GetVarOptionComboBoxContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 223 · function

```
FText SRigVMVariableMappingTreeRow::GetVarOptionComboBoxContent() const
```

AST · строки 223–231

```
225 Если (OnGetVariableMapping.IsBound())
227   Возвращает FText::FromName(OnGetVariableMapping.Execute(Item->GetPathName()))
230 Возвращает FText::FromString(TEXT("Invalid"))
```

<a id="sym-741791"></a>

## SRigVMVariableMappingTreeRow::GetVarOptionComboBoxToolTip

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 233 · function

```
FText SRigVMVariableMappingTreeRow::GetVarOptionComboBoxToolTip() const
```

Возвращает результат LOCTEXT с аргументами "VarOptionComboToolTip", "Map input/output variable to available options.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает LOCTEXT("VarOptionComboToolTip", "Map input/output variable to available options.")
```

<a id="sym-741792"></a>

## SRigVMVariableMappingTreeRow::MakeVarOptionComboWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 238 · function

```
TSharedRef<SWidget> SRigVMVariableMappingTreeRow::MakeVarOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 238–241

```
240 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-741793"></a>

## SRigVMVariableMappingWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 245 · function

```
void SRigVMVariableMappingWidget::Construct(const FArguments & InArgs)
```

AST · строки 245–290

```
247 Записывает в OnGetAvailableMappingDelegate значение InArgs._OnGetAvailableMapping
248 Записывает в OnGetVariableMappingDelegate значение InArgs._OnGetVariableMapping
249 Записывает в OnVariableMappingChangedDelegate значение InArgs._OnVariableMappingChanged
250 Записывает в OnCreateVariableMappingDelegate значение InArgs._OnCreateVariableMapping
251 Записывает в OnVariableOptionAvailableDelegate значение InArgs._OnVariableOptionAvailable
252 Записывает в OnPinCheckStateChangedDelegate значение InArgs._OnPinCheckStateChanged
253 Записывает в OnPinGetCheckStateDelegate значение InArgs._OnPinGetCheckState
254 Записывает в OnPinIsEnabledCheckStateDelegate значение InArgs._OnPinIsEnabledCheckState
258 Операция — ChildSlot [ SNew(SVerticalBox) // now show bone mapping + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) // Filter entry + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(NameFilterBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SRigVMVariableMappingWidget::OnFilterTextChanged) .OnTextCommitted(this, &SRigVMVariableMappingWidget::OnFilterTextCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) // This is required to make the scrollbar work, as content overflows Slate containers by default [ SAssignNew(VariableMappingTreeView, SRigVMVariableMappingTreeView) .TreeItemsSource(&VariableMappingList) .OnGenerateRow(this, &SRigVMVariableMappingWidget::MakeTreeRowWidget) .OnGetChildren(this, &SRigVMVariableMappingWidget::GetChildrenForInfo) ] ]
289 Вызывает RefreshVariableMappingList()
```

<a id="sym-741794"></a>

## SRigVMVariableMappingWidget::MakeTreeRowWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 292 · function

```
TSharedRef<ITableRow> SRigVMVariableMappingWidget::MakeTreeRowWidget(TSharedPtr<FRigVMVariableMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 292–304

```
294 Возвращает SNew(SRigVMVariableMappingTreeRow, OwnerTable) .Item(InInfo) .OnVariableMappingChanged(OnVariableMappingChangedDelegate) .OnGetVariableMapping(OnGetVariableMappingDelegate) .OnGetAvailableMapping(OnGetAvailableMappingDelegate) .OnGetFilteredText(this, &SRigVMVariableMappingWidget::GetFilterText) .OnVariableOptionAvailable(OnVariableOptionAvailableDelegate) .OnPinCheckStateChanged(OnPinCheckStateChangedDelegate) .OnPinGetCheckState(OnPinGetCheckStateDelegate) .OnPinIsEnabledCheckState(OnPinIsEnabledCheckStateDelegate)
```

<a id="sym-741795"></a>

## SRigVMVariableMappingWidget::GetChildrenForInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 306 · function

```
void SRigVMVariableMappingWidget::GetChildrenForInfo(TSharedPtr<FRigVMVariableMappingInfo> InInfo,TArray<TSharedPtr<FRigVMVariableMappingInfo>> & OutChildren)
```

Выполняет присваивание OutChildren из InInfo->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в OutChildren значение InInfo->Children
```

<a id="sym-741796"></a>

## SRigVMVariableMappingWidget::OnFilterTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 311 · function

```
void SRigVMVariableMappingWidget::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 311–321

```
316 Если (FilterText.CompareToCaseIgnored(SearchText) != 0)
318   Записывает в FilterText значение SearchText
319   Вызывает RefreshVariableMappingList()
```

<a id="sym-741797"></a>

## SRigVMVariableMappingWidget::OnFilterTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 323 · function

```
void SRigVMVariableMappingWidget::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами SearchText. Сам вызов записан как отдельная инструкция.

AST · строки 323–327

```
326 Вызывает OnFilterTextChanged(SearchText)
```

<a id="sym-741798"></a>

## SRigVMVariableMappingWidget::GenerateVariableMappingRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 329 · function

```
TSharedRef<ITableRow> SRigVMVariableMappingWidget::GenerateVariableMappingRow(TSharedPtr<FRigVMVariableMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 329–340

```
331 Вызывает check(InInfo.IsValid())
333 Возвращает SNew(SRigVMVariableMappingTreeRow, OwnerTable) .Item(InInfo) .OnVariableMappingChanged(OnVariableMappingChangedDelegate) .OnGetVariableMapping(OnGetVariableMappingDelegate) .OnGetAvailableMapping(OnGetAvailableMappingDelegate) .OnGetFilteredText(this, &SRigVMVariableMappingWidget::GetFilterText)
```

<a id="sym-741799"></a>

## SRigVMVariableMappingWidget::RefreshVariableMappingList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariableMappingWidget.cpp, строка 342 · function

```
void SRigVMVariableMappingWidget::RefreshVariableMappingList()
```

AST · строки 342–347

```
344 Вызывает OnCreateVariableMappingDelegate.ExecuteIfBound(FilterText.ToString(), VariableMappingList)
346 Вызывает VariableMappingTreeView->RequestListRefresh()
```

<a id="sym-741800"></a>

## SRigVMVariantCapsule::SRigVMVariantCapsule

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 13 · function

```
SRigVMVariantCapsule::SRigVMVariantCapsule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-741801"></a>

## SRigVMVariantCapsule::~SRigVMVariantCapsule

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 17 · function

```
SRigVMVariantCapsule::~SRigVMVariantCapsule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-741802"></a>

## SRigVMVariantCapsule::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 21 · function

```
void SRigVMVariantCapsule::Construct(const FArguments & InArgs)
```

AST · строки 21–78

```
24 Записывает в NameAttribute значение InArgs._Name
25 Записывает в ColorAttribute значение InArgs._Color
26 Записывает в OnRemoveTag значение InArgs._OnRemoveTag
27 Записывает в EnableContextMenu значение InArgs._EnableContextMenu
29 Объявляет — TAttribute<float> MinDesiredWithAttribute;
30 Если (InArgs._MinDesiredLabelWidth > SMALL_NUMBER)
32   Записывает в MinDesiredWithAttribute значение InArgs._MinDesiredLabelWidth
35 Объявляет — SButton::FArguments ButtonArgs;
36 Операция — ButtonArgs .ButtonStyle( &FRigVMEditorStyle::Get().GetWidgetStyle< FButtonStyle >( "TagButton" ) ) .ContentPadding(0.f) .HAlign(HAlign_Fill) .OnClicked(InArgs._OnClicked) .Content() [ SNew(SBorder) .Padding(0.0f) .HAlign(HAlign_Fill) .BorderImage(InArgs._CapsuleTagBorder) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ToolTipText(InArgs._ToolTipText) .ColorAndOpacity(this, &SRigVMVariantCapsule::GetColor) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4,1,4,1)) .AutoWidth() [ SNew(STextBlock) .MinDesiredWidth(MinDesiredWithAttribute) .Text(InArgs._Label) .ToolTipText(InArgs._ToolTipText) .ColorAndOpacity(this, &SRigVMVariantCapsule::GetLabelColor) ] ] ]
75 Вызывает SButton::Construct(ButtonArgs)
77 Вызывает SetPadding(InArgs._Padding)
```

<a id="sym-741803"></a>

## SRigVMVariantCapsule::GetColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 80 · function

```
FSlateColor SRigVMVariantCapsule::GetColor() const
```

AST · строки 80–87

```
82 Если (IsEnabled())
84   Возвращает ColorAttribute.Get()
86 Возвращает FLinearColor::Black
```

<a id="sym-741804"></a>

## SRigVMVariantCapsule::GetLabelColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 89 · function

```
FSlateColor SRigVMVariantCapsule::GetLabelColor() const
```

AST · строки 89–96

```
91 Если (IsEnabled())
93   Возвращает FSlateColor::UseForeground()
95 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-741805"></a>

## SRigVMVariantCapsule::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 98 · function

```
FReply SRigVMVariantCapsule::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 98–113

```
100 Если (EnableContextMenu.Get() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
102   Объявляет — FMenuBuilder MenuBuilder( true, NULL );
103   Если (OnRemoveTag.IsBound())
105     Объявляет — FUIAction RemoveTagAction( FExecuteAction::CreateSP( this, &SRigVMVariantCapsule::HandleRemoveTag) );
106     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveTag", "RemoveTag"), FText::GetEmpty(), FSlateIcon(), RemoveTagAction, NAME_None, EUserInterfaceActionType::Button)
108   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
109   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
110   Возвращает FReply::Handled()
112 Возвращает SButton::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-741806"></a>

## SRigVMVariantCapsule::HandleRemoveTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 115 · function

```
void SRigVMVariantCapsule::HandleRemoveTag()
```

AST · строки 115–121

```
117 Если (OnRemoveTag.IsBound() && (NameAttribute.IsBound() || NameAttribute.IsSet()))
119   Операция — (void)OnRemoveTag.Execute(NameAttribute.Get())
```

<a id="sym-741807"></a>

## SRigVMVariantTagWidget::SRigVMVariantTagWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 123 · function

```
SRigVMVariantTagWidget::SRigVMVariantTagWidget()
```

AST · строки 123–126

```
124 Инициализирует — : LastTagHash(0)
125 Пустое тело функции.
```

<a id="sym-741808"></a>

## SRigVMVariantTagWidget::~SRigVMVariantTagWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 128 · function

```
SRigVMVariantTagWidget::~SRigVMVariantTagWidget()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-741809"></a>

## SRigVMVariantTagWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 132 · function

```
void SRigVMVariantTagWidget::Construct(const FArguments & InArgs)
```

AST · строки 132–235

```
135 Записывает в OnGetTags значение InArgs._OnGetTags
136 Записывает в OnAddTag значение InArgs._OnAddTag
137 Записывает в OnRemoveTag значение InArgs._OnRemoveTag
138 Записывает в CanAddTags значение InArgs._CanAddTags
139 Записывает в EnableContextMenu значение InArgs._EnableContextMenu
140 Записывает в LastTagHash значение 0
141 Записывает в MinDesiredLabelWidth значение InArgs._MinDesiredLabelWidth
142 Записывает в CapsuleTagBorder значение InArgs._CapsuleTagBorder
144 Объявляет — const TAttribute<EVisibility> BoxVisibilityAttribute = TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { if(!OnGetTags.IsBound()) { return EVisibility::Collapsed; } return OnGetTags.Execute().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; });
153 Если (InArgs._Orientation == EOrientation::Orient_Vertical)
155   Вызывает SAssignNew(VerticalCapsuleBox, SVerticalBox) .Visibility(BoxVisibilityAttribute)
158 Иначе
160   Вызывает SAssignNew(HorizontalCapsuleBox, SHorizontalBox) .Visibility(BoxVisibilityAttribute)
164 Объявляет — const TSharedRef<SWidget> CapsuleBox = HorizontalCapsuleBox.IsValid() ? StaticCastSharedRef<SWidget>(HorizontalCapsuleBox.ToSharedRef()) : StaticCastSharedRef<SWidget>(VerticalCapsuleBox.ToSharedRef());
169 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() .Padding( 0,0,0,0 ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ CapsuleBox ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(STextBlock) .MinDesiredWidth(50) .Text(LOCTEXT("NoTags", "No tags")) .ToolTipText(LOCTEXT("NoTagsToolTip", "There are no tags currently applied. Press the plus button to add a tag.")) .Visibility_Lambda([this]() -> EVisibility { if(!OnGetTags.IsBound()) { return EVisibility::Collapsed; } return OnGetTags.Execute().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding( 7,5,0,0 ) [ SNew(SComboButton) .Visibility_Lambda([this]() -> EVisibility { if(!CanAddTags.IsBound() && !CanAddTags.IsSet()) { return EVisibility::Collapsed; } return CanAddTags.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .Method(EPopupMethod::UseCurrentWindow) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ] .OnGetMenuContent(this, &SRigVMVariantTagWidget::OnBuildAddTagMenuContent) ] ] ]
233 Вызывает UpdateCapsules()
234 Вызывает SetCanTick(InArgs._EnableTick)
```

<a id="sym-741810"></a>

## SRigVMVariantTagWidget::Construct::__anon28e2bdc60102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 145 · function

```
EVisibility SRigVMVariantTagWidget::Construct::__anon28e2bdc60102()
```

Лямбда AST · строки 145–151

```
144 Захват лямбды — [this]
146 Если (!OnGetTags.IsBound())
148   Возвращает EVisibility::Collapsed
150 Возвращает OnGetTags.Execute().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-741811"></a>

## SRigVMVariantTagWidget::Construct::__anon28e2bdc60202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 197 · function

```
EVisibility SRigVMVariantTagWidget::Construct::__anon28e2bdc60202()
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — [this]
198 Если (!OnGetTags.IsBound())
200   Возвращает EVisibility::Collapsed
202 Возвращает OnGetTags.Execute().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741812"></a>

## SRigVMVariantTagWidget::Construct::__anon28e2bdc60302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 213 · function

```
EVisibility SRigVMVariantTagWidget::Construct::__anon28e2bdc60302()
```

Лямбда AST · строки 213–219

```
212 Захват лямбды — [this]
214 Если (!CanAddTags.IsBound() && !CanAddTags.IsSet())
216   Возвращает EVisibility::Collapsed
218 Возвращает CanAddTags.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-741813"></a>

## SRigVMVariantTagWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 237 · function

```
void SRigVMVariantTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 237–241

```
239 Вызывает SBox::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
240 Вызывает UpdateCapsules()
```

<a id="sym-741814"></a>

## SRigVMVariantTagWidget::UpdateCapsules

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 243 · function

```
void SRigVMVariantTagWidget::UpdateCapsules()
```

AST · строки 243–312

```
245 Если (!OnGetTags.IsBound())
247   Завершает вызов без значения
250 Объявляет — TArray<FRigVMTag> AssignedTags = OnGetTags.Execute();
251 Вызывает AssignedTags.Sort([](const FRigVMTag& A, const FRigVMTag& B) -> bool { return FCString::Strcmp(*A.GetLabel(), *B.GetLabel()) < 0; })
256 Объявляет — uint32 Hash = 0;
257 Перебор — for(const FRigVMTag& AssignedTag : AssignedTags)
259   Записывает в Hash значение HashCombine(Hash, GetTypeHash(AssignedTag))
262 Если (Hash == LastTagHash)
264   Завершает вызов без значения
266 Записывает в LastTagHash значение Hash
268 Если (HorizontalCapsuleBox)
270   Вызывает HorizontalCapsuleBox->ClearChildren()
272 Иначе
274   Вызывает VerticalCapsuleBox->ClearChildren()
277 Перебор — for(const FRigVMTag& AssignedTag : AssignedTags)
279   Если (!AssignedTag.bShowInUserInterface)
281     Переходит к следующей итерации — continue;
284   Объявляет — TSharedRef<SRigVMVariantCapsule> Capsule = SNew(SRigVMVariantCapsule) .Name(AssignedTag.Name) .Color(AssignedTag.Color) .Label(FText::FromString(AssignedTag.GetLabel())) .ToolTipText(AssignedTag.ToolTip) .EnableContextMenu(EnableContextMenu) .MinDesiredLabelWidth(MinDesiredLabelWidth) .OnRemoveTag(OnRemoveTag) .CapsuleTagBorder(CapsuleTagBorder);
294   Если (HorizontalCapsuleBox)
296     Операция — HorizontalCapsuleBox->AddSlot() .Padding(0, 0, 3, 0) .AutoWidth() [ Capsule ]
303   Иначе
305     Операция — VerticalCapsuleBox->AddSlot() .Padding(0, 3, 0, 0) [ Capsule ]
```

<a id="sym-741815"></a>

## SRigVMVariantTagWidget::UpdateCapsules::__anon28e2bdc60402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 252 · function

```
bool SRigVMVariantTagWidget::UpdateCapsules::__anon28e2bdc60402(const FRigVMTag& A, const FRigVMTag& B)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Возвращает FCString::Strcmp(*A.GetLabel(), *B.GetLabel()) < 0
```

<a id="sym-741816"></a>

## SRigVMVariantTagWidget::OnAddTagClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 314 · function

```
FReply SRigVMVariantTagWidget::OnAddTagClicked(const FName & InTagName) const
```

AST · строки 314–322

```
316 Если (OnAddTag.IsBound())
318   Операция — (void)OnAddTag.Execute(InTagName)
319   Возвращает FReply::Handled()
321 Возвращает FReply::Unhandled()
```

<a id="sym-741817"></a>

## SRigVMVariantTagWidget::OnBuildAddTagMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 324 · function

```
TSharedRef<SWidget> SRigVMVariantTagWidget::OnBuildAddTagMenuContent() const
```

AST · строки 324–388

```
326 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
328 Вызывает MenuBuilder.BeginSection(FName("AddTag"), LOCTEXT("AddTag", "Add Tag"))
330 Объявляет — const URigVMProjectSettings* Settings = GetDefault<URigVMProjectSettings>(URigVMProjectSettings::StaticClass());
331 Объявляет — TArray<FRigVMTag> AvailableTags = Settings->VariantTags;
332 Вызывает AvailableTags.Sort([](const FRigVMTag& A, const FRigVMTag& B) -> bool { return FCString::Strcmp(*A.GetLabel(), *B.GetLabel()) < 0; })
337 Объявляет — TArray<FRigVMTag> AssignedTags;
338 Если (OnGetTags.IsBound())
340   Записывает в AssignedTags значение OnGetTags.Execute()
343 Перебор — for(const FRigVMTag& AvailableTag : AvailableTags)
346   Если (!AvailableTag.IsValid())
348     Переходит к следующей итерации — continue;
350   Если (!AvailableTag.bShowInUserInterface)
352     Переходит к следующей итерации — continue;
355   Объявляет — const bool bAlreadyHasTag = AssignedTags.ContainsByPredicate([AvailableTag](const FRigVMTag& ExistingTag) -> bool { return AvailableTag.Name == ExistingTag.Name; });
360   Объявляет — const FName TagName = AvailableTag.Name;
361   Вызывает MenuBuilder.AddWidget( SNew(SRigVMVariantCapsule) .IsEnabled(!bAlreadyHasTag) .Name(AvailableTag.Name) .Color(AvailableTag.Color) .Label(FText::FromString(AvailableTag.GetLabel())) .ToolTipText(AvailableTag.ToolTip) .EnableContextMenu(false) .MinDesiredLabelWidth(MinDesiredLabelWidth) .OnClicked_Lambda([this, TagName]() { const FReply Reply = OnAddTagClicked(TagName); if(WeakAddTagMenuWidget.IsValid()) { FSlateApplication::Get().DismissMenuByWidget(WeakAddTagMenuWidget.Pin().ToSharedRef()); } return Reply; }) , FText(), false, true, AvailableTag.ToolTip)
382 Вызывает MenuBuilder.EndSection()
384 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
385 Записывает в WeakAddTagMenuWidget значение MenuWidget.ToWeakPtr()
387 Возвращает MenuWidget
```

<a id="sym-741818"></a>

## SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 333 · function

```
bool SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60502(const FRigVMTag& A, const FRigVMTag& B)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — []
334 Возвращает FCString::Strcmp(*A.GetLabel(), *B.GetLabel()) < 0
```

<a id="sym-741819"></a>

## SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 356 · function

```
bool SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60602(const FRigVMTag& ExistingTag)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [AvailableTag]
357 Возвращает AvailableTag.Name == ExistingTag.Name
```

<a id="sym-741820"></a>

## SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantTagWidget.cpp, строка 371 · function

```
SRigVMVariantTagWidget::OnBuildAddTagMenuContent::__anon28e2bdc60702()
```

Лямбда AST · строки 371–378

```
370 Захват лямбды — [this, TagName]
372 Объявляет — const FReply Reply = OnAddTagClicked(TagName);
373 Если (WeakAddTagMenuWidget.IsValid())
375   Вызывает FSlateApplication::Get().DismissMenuByWidget(WeakAddTagMenuWidget.Pin().ToSharedRef())
377 Возвращает Reply
```

<a id="sym-741821"></a>

## SRigVMVariantToolTipWithTags::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 19 · function

```
void SRigVMVariantToolTipWithTags::Construct(const FArguments & InArgs)
```

AST · строки 19–29

```
21 Записывает в GetTagsDelegate значение InArgs._OnGetTags
23 Записывает в SuperClassArgs._Text значение InArgs._ToolTipText
24 Вызывает SToolTip::Construct( SuperClassArgs .TextMargin(11.0f) .BorderImage( FCoreStyle::Get().GetBrush("ToolTip.BrightBackground") ) )
```

<a id="sym-741822"></a>

## SRigVMVariantToolTipWithTags::IsEmpty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 31 · function

```
bool SRigVMVariantToolTipWithTags::IsEmpty() const
```

AST · строки 31–42

```
33 Если (!GetTextTooltip().IsEmpty())
35   Возвращает false
37 Если (GetTagsDelegate.IsBound())
39   Возвращает GetTagsDelegate.Execute().IsEmpty()
41 Возвращает true
```

<a id="sym-741823"></a>

## SRigVMVariantToolTipWithTags::OnOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 44 · function

```
void SRigVMVariantToolTipWithTags::OnOpening()
```

AST · строки 44–79

```
46 Объявляет — const TSharedPtr<SVerticalBox> ContentsWidget = SNew(SVerticalBox);
48 Операция — ContentsWidget->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.f, 0.f, 0.f, 0.f) [ SNew( STextBlock ) .Text( SuperClassArgs._Text ) .Font( SuperClassArgs._Font ) .ColorAndOpacity( FLinearColor::Black ) .WrapTextAt_Static( &SToolTip::GetToolTipWrapWidth ) ]
60 Если (GetTagsDelegate.IsBound())
62   Операция — ContentsWidget->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SRigVMVariantTagWidget) .Visibility_Lambda([this]() -> EVisibility { return GetTagsDelegate.Execute().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .OnGetTags(GetTagsDelegate) .Orientation(EOrientation::Orient_Horizontal) .CanAddTags(false) .EnableContextMenu(false) ]
78 Вызывает SetContentWidget(ContentsWidget->AsShared())
```

<a id="sym-741824"></a>

## SRigVMVariantToolTipWithTags::OnOpening::__anon97f7ccaa0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 69 · function

```
EVisibility SRigVMVariantToolTipWithTags::OnOpening::__anon97f7ccaa0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает GetTagsDelegate.Execute().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-741825"></a>

## SRigVMVariantToolTipWithTags::OnClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 81 · function

```
void SRigVMVariantToolTipWithTags::OnClosed()
```

AST · строки 81–85

```
83 Вызывает SToolTip::OnClosed()
84 Вызывает ResetContentWidget()
```

<a id="sym-741826"></a>

## SRigVMVariantGuidWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 87 · function

```
void SRigVMVariantGuidWidget::Construct(const FArguments & InArgs)
```

AST · строки 87–108

```
89 Записывает в OnContextMenu значение InArgs._OnContextMenu
91 Объявляет — SBox::FArguments SuperArguments;
92 Вызывает SuperArguments.Padding(0)
93 Вызывает SuperArguments.HAlign(HAlign_Left)
94 Вызывает SuperArguments.VAlign(VAlign_Center)
96 Объявляет — TAttribute<FGuid> Guid = InArgs._Guid;
97 Операция — SuperArguments.Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, Guid]() { return FText::FromString(Guid.Get().ToString(EGuidFormats::DigitsWithHyphensLower)); }) ]
107 Вызывает SBox::Construct(SuperArguments)
```

<a id="sym-741827"></a>

## SRigVMVariantGuidWidget::Construct::__anon97f7ccaa0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 102 · function

```
SRigVMVariantGuidWidget::Construct::__anon97f7ccaa0202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this, Guid]
103 Возвращает FText::FromString(Guid.Get().ToString(EGuidFormats::DigitsWithHyphensLower))
```

<a id="sym-741828"></a>

## SRigVMVariantGuidWidget::OnMouseButtonDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 110 · function

```
FReply SRigVMVariantGuidWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 110–127

```
112 Если (OnContextMenu.IsBound() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
114   Если (const TSharedPtr<SWidget> ContextMenuWidget = OnContextMenu.Execute())
116     Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), ContextMenuWidget.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
123     Возвращает FReply::Handled()
126 Возвращает SBox::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-741829"></a>

## SRigVMVariantWidget::SRigVMVariantWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 129 · function

```
SRigVMVariantWidget::SRigVMVariantWidget()
```

AST · строки 129–132

```
130 Инициализирует — : VariantRefHash(UINT32_MAX)
131 Пустое тело функции.
```

<a id="sym-741830"></a>

## SRigVMVariantWidget::~SRigVMVariantWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 134 · function

```
SRigVMVariantWidget::~SRigVMVariantWidget()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-741831"></a>

## SRigVMVariantWidget::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 138 · function

```
void SRigVMVariantWidget::Construct(const FArguments & InArgs)
```

AST · строки 138–255

```
141 Записывает в VariantAttribute значение InArgs._Variant
142 Записывает в SubjectVariantRefAttribute значение InArgs._SubjectVariantRef
144 Записывает в OnVariantChanged значение InArgs._OnVariantChanged
146 Записывает в VariantRefsAttribute значение InArgs._VariantRefs
147 Записывает в OnCreateVariantRefRow значение InArgs._OnCreateVariantRefRow
148 Записывает в OnBrowseVariantRef значение InArgs._OnBrowseVariantRef
149 Записывает в OnVariantRefContextMenu значение InArgs._OnVariantRefContextMenu
151 Если (!OnCreateVariantRefRow.IsBound())
153   Вызывает OnCreateVariantRefRow.BindSP(this, &SRigVMVariantWidget::CreateDefaultVariantRefRow)
156 Если (!OnVariantRefContextMenu.IsBound())
158   Вызывает OnVariantRefContextMenu.BindSP(this, &SRigVMVariantWidget::CreateDefaultVariantRefContextMenu)
161 Записывает в ContextAttribute значение InArgs._Context
162 Если (!ContextAttribute.IsSet() && !ContextAttribute.IsBound())
164   Записывает в ContextAttribute значение FRigVMVariantWidgetContext()
167 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 8, 0, 0) .HAlign(HAlign_Left) [ SNew(SRigVMVariantGuidWidget) .Guid_Lambda([this]() { return VariantAttribute.Get().Guid; }) .OnContextMenu_Lambda([this]() -> TSharedPtr<SWidget> { const FRigVMVariantRef SubjectVariantRef = SubjectVariantRefAttribute.Get(); if(SubjectVariantRef.IsValid()) { return OnVariantRefContextMenu.Execute(SubjectVariantRef); } return SNullWidget::NullWidget; }) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0, 8, 0, 0) [ SAssignNew(TagWidget, SRigVMVariantTagWidget) .OnGetTags(InArgs._OnGetTags) .OnAddTag(InArgs._OnAddTag) .OnRemoveTag(InArgs._OnRemoveTag) .CanAddTags(InArgs._CanAddTags) .EnableContextMenu(InArgs._EnableTagContextMenu) .MinDesiredLabelWidth(50.f) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0, 8, 0, 0) [ SNew(SScrollBox) .Visibility(this, &SRigVMVariantWidget::GetVariantRefListVisibility) + SScrollBox::Slot() .MaxSize(InArgs._MaxVariantRefListHeight) [ SAssignNew(VariantRefListBox, SVerticalBox) ] ] ]
218 Операция — VariantRefListBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0, 4, 0, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { return VariantTreeRowInfos.IsEmpty() ? LOCTEXT("NoOtherVariants", "No other variants found.") : LOCTEXT("MatchingVariants", "Matching Variants:"); }) ]
233 Операция — VariantRefListBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0, 0, 0, 0) [ SAssignNew(VariantRefTreeView, STreeView<TSharedPtr<FVariantTreeRowInfo>>) .SelectionMode(ESelectionMode::None) .OnMouseButtonDoubleClick_Lambda([this](TSharedPtr<FVariantTreeRowInfo> InRowInfo) { (void)OnBrowseVariantRef.ExecuteIfBound(InRowInfo->VariantRef); }) .Visibility_Lambda([this]() { return VariantTreeRowInfos.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .TreeItemsSource(&VariantTreeRowInfos) .OnGenerateRow(this, &SRigVMVariantWidget::GenerateVariantTreeRow) .OnGetChildren(this, &SRigVMVariantWidget::GetChildrenForVariantInfo) .OnContextMenuOpening(this, &SRigVMVariantWidget::OnVariantRefTreeContextMenu) ]
254 Вызывает SetCanTick(true)
```

<a id="sym-741832"></a>

## SRigVMVariantWidget::Construct::__anon97f7ccaa0302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 177 · function

```
SRigVMVariantWidget::Construct::__anon97f7ccaa0302()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [this]
178 Возвращает VariantAttribute.Get().Guid
```

<a id="sym-741833"></a>

## SRigVMVariantWidget::Construct::__anon97f7ccaa0402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 181 · function

```
TSharedPtr<SWidget> SRigVMVariantWidget::Construct::__anon97f7ccaa0402()
```

Лямбда AST · строки 181–188

```
180 Захват лямбды — [this]
182 Объявляет — const FRigVMVariantRef SubjectVariantRef = SubjectVariantRefAttribute.Get();
183 Если (SubjectVariantRef.IsValid())
185   Возвращает OnVariantRefContextMenu.Execute(SubjectVariantRef)
187 Возвращает SNullWidget::NullWidget
```

<a id="sym-741834"></a>

## SRigVMVariantWidget::Construct::__anon97f7ccaa0502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 226 · function

```
SRigVMVariantWidget::Construct::__anon97f7ccaa0502()
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — [this]
227 Возвращает VariantTreeRowInfos.IsEmpty() ? LOCTEXT("NoOtherVariants", "No other variants found.") : LOCTEXT("MatchingVariants", "Matching Variants:")
```

<a id="sym-741835"></a>

## SRigVMVariantWidget::Construct::__anon97f7ccaa0602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 241 · function

```
SRigVMVariantWidget::Construct::__anon97f7ccaa0602(TSharedPtr<FVariantTreeRowInfo> InRowInfo)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Операция — (void)OnBrowseVariantRef.ExecuteIfBound(InRowInfo->VariantRef)
```

<a id="sym-741836"></a>

## SRigVMVariantWidget::Construct::__anon97f7ccaa0702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 245 · function

```
SRigVMVariantWidget::Construct::__anon97f7ccaa0702()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Возвращает VariantTreeRowInfos.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-741837"></a>

## SRigVMVariantWidget::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 257 · function

```
void SRigVMVariantWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 257–293

```
259 Вызывает SBox::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
261 Объявляет — uint32 NewHash = 0;
262 Объявляет — const TArray<FRigVMVariantRef> NewVariantRefs = VariantRefsAttribute.Get();
263 Перебор — for(const FRigVMVariantRef& NewVariantRef : NewVariantRefs)
265   Записывает в NewHash значение HashCombine(NewHash, GetTypeHash(NewVariantRef))
268 Если (NewHash != VariantRefHash)
270   Записывает в VariantRefHash значение NewHash
271   Записывает в VariantRefs значение NewVariantRefs
275   Объявляет — const FString ParentPath = GetVariantContext().ParentPath;
276   Вызывает VariantRefs.Sort([ParentPath](const FRigVMVariantRef& A, const FRigVMVariantRef& B) { FString PathA = A.ObjectPath.ToString(); FString PathB = B.ObjectPath.ToString(); if(PathA.StartsWith(ParentPath, ESearchCase::CaseSensitive)) { PathA = PathA.Mid(ParentPath.Len()); } if(PathB.StartsWith(ParentPath, ESearchCase::CaseSensitive)) { PathB = PathB.Mid(ParentPath.Len()); } return PathA.Compare(PathB) < 0; })
291   Вызывает RebuildVariantRefList()
```

<a id="sym-741838"></a>

## SRigVMVariantWidget::Tick::__anon97f7ccaa0802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 277 · function

```
SRigVMVariantWidget::Tick::__anon97f7ccaa0802(const FRigVMVariantRef& A, const FRigVMVariantRef& B)
```

Лямбда AST · строки 277–289

```
276 Захват лямбды — [ParentPath]
278 Объявляет — FString PathA = A.ObjectPath.ToString();
279 Объявляет — FString PathB = B.ObjectPath.ToString();
280 Если (PathA.StartsWith(ParentPath, ESearchCase::CaseSensitive))
282   Записывает в PathA значение PathA.Mid(ParentPath.Len())
284 Если (PathB.StartsWith(ParentPath, ESearchCase::CaseSensitive))
286   Записывает в PathB значение PathB.Mid(ParentPath.Len())
288 Возвращает PathA.Compare(PathB) < 0
```

<a id="sym-741839"></a>

## SRigVMVariantWidget::SRigVMVariantRefTreeRow::~SRigVMVariantRefTreeRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 295 · function

```
SRigVMVariantWidget::SRigVMVariantRefTreeRow::~SRigVMVariantRefTreeRow()
```

Границы Ctags · строки 295–297

```
296 Пустое тело функции.
```

<a id="sym-741840"></a>

## SRigVMVariantWidget::SRigVMVariantRefTreeRow::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 299 · function

```
void SRigVMVariantWidget::SRigVMVariantRefTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

Границы Ctags · строки 299–309

```
301 Объявляет — STableRow<TSharedPtr<FVariantTreeRowInfo>>::FArguments SuperArguments;
302 Операция — SuperArguments.Content() [ InArgs._Content.ToSharedRef() ]
306 Вызывает SuperArguments.Padding(0.f)
308 Вызывает STableRow< TSharedPtr<FVariantTreeRowInfo> >::Construct(SuperArguments, OwnerTableView)
```

<a id="sym-741841"></a>

## SRigVMVariantWidget::GetVariantContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 311 · function

```
const FRigVMVariantWidgetContext & SRigVMVariantWidget::GetVariantContext() const
```

Возвращает результат ContextAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 311–314

```
313 Возвращает ContextAttribute.Get()
```

<a id="sym-741842"></a>

## SRigVMVariantWidget::GetVariantRefListVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 316 · function

```
EVisibility SRigVMVariantWidget::GetVariantRefListVisibility() const
```

AST · строки 316–319

```
318 Возвращает VariantRefs.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-741843"></a>

## SRigVMVariantWidget::GenerateVariantTreeRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 321 · function

```
TSharedRef<ITableRow> SRigVMVariantWidget::GenerateVariantTreeRow(TSharedPtr<FVariantTreeRowInfo> InRowInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 321–331

```
323 Объявляет — TSharedRef<ITableRow> RowWidget = SNew(SRigVMVariantRefTreeRow, OwnerTable) .Content(OnCreateVariantRefRow.Execute(InRowInfo->VariantRef));
326 Если (InRowInfo)
328   Записывает в InRowInfo->RowWidget значение RowWidget.ToWeakPtr()
330 Возвращает RowWidget
```

<a id="sym-741844"></a>

## SRigVMVariantWidget::GetChildrenForVariantInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 333 · function

```
void SRigVMVariantWidget::GetChildrenForVariantInfo(TSharedPtr<FVariantTreeRowInfo> InInfo,TArray<TSharedPtr<FVariantTreeRowInfo>> & OutChildren)
```

Выполняет присваивание OutChildren из InInfo->NestedInfos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в OutChildren значение InInfo->NestedInfos
```

<a id="sym-741845"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 338 · function

```
TSharedPtr<SWidget> SRigVMVariantWidget::CreateDefaultVariantRefRow(const FRigVMVariantRef & InVariantRef) const
```

AST · строки 338–491

```
340 Объявляет — const FRigVMVariantRef LocalVariantRef = InVariantRef;
342 Объявляет — TSharedPtr<SToolTip> TooltipWithTags = SNew(SRigVMVariantToolTipWithTags) .ToolTipText(FText::FromString(InVariantRef.ObjectPath.ToString())) .OnGetTags_Lambda([LocalVariantRef]() { return LocalVariantRef.Variant.Tags; });
349 Если (!InVariantRef.ObjectPath.IsSubobject())
351   Объявляет — const FAssetData AssetData = UE::RigVM::Editor::Tools::FindAssetFromAnyPath(InVariantRef.ObjectPath.ToString(), true);
352   Объявляет — const TSharedPtr<FAssetThumbnail> AssetThumbnail = MakeShareable(new FAssetThumbnail(AssetData, 32, 32, TSharedPtr<FAssetThumbnailPool>() ));
353   Объявляет — const FAssetThumbnailConfig ThumbnailConfig;
355   Объявляет — TSharedRef<SBorder> ThumbnailBorder = SNew(SBorder);
356   Вызывает ThumbnailBorder->SetVisibility(EVisibility::SelfHitTestInvisible)
357   Вызывает ThumbnailBorder->SetPadding(FMargin(0.0f, 0.0f, 4.0f, 4.0f))
358   Вызывает ThumbnailBorder->SetBorderImage(FAppStyle::Get().GetBrush("PropertyEditor.AssetTileItem.DropShadow"))
359   Вызывает ThumbnailBorder->SetContent( SNew(SOverlay) +SOverlay::Slot() .Padding(1.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FStyleDefaults::GetNoBrush()) .OnMouseDoubleClick_Lambda( [this, LocalVariantRef]( const FGeometry&, const FPointerEvent&) -> FReply { (void)OnBrowseVariantRef.ExecuteIfBound(LocalVariantRef); return FReply::Handled(); }) [ SNew(SBox) .ToolTip(TooltipWithTags) .WidthOverride(32.f) .HeightOverride(32.f) [ AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Image(this, &SRigVMVariantWidget::GetThumbnailBorder, ThumbnailBorder) .Visibility(EVisibility::SelfHitTestInvisible) ] )
393   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f,3.0f,5.0f,0.0f) .AutoWidth() .VAlign(VAlign_Center) [ ThumbnailBorder ] + SHorizontalBox::Slot() .Padding(0.0f) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SNew(SComboButton) .ToolTip(TooltipWithTags) .IsEnabled(false) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font( FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") ) ) .Text(FText::FromString(InVariantRef.ObjectPath.GetAssetName())) ] ] ] ]
433 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
435 Объявляет — const FSlateBrush* Icon = nullptr;
437 Объявляет — static const FString RigVMFunctionLibraryToken = TEXT("RigVMFunctionLibrary");
438 Если (InVariantRef.ObjectPath.ToString().Contains(RigVMFunctionLibraryToken, ESearchCase::CaseSensitive))
440   Объявляет — static FSlateIcon FunctionIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
441   Записывает в Icon значение FunctionIcon.GetIcon()
444 Если (Icon)
446   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(16, 16)) ]
458 Объявляет — FString DisplayLabel;
459 Если (InVariantRef.ObjectPath.IsSubobject())
461   Записывает в DisplayLabel значение InVariantRef.ObjectPath.GetSubPathString()
462   Операция — (void)DisplayLabel.Split(TEXT("."), nullptr, &DisplayLabel, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
464 Иначе
466   Записывает в DisplayLabel значение InVariantRef.ObjectPath.GetAssetName()
469 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(DisplayLabel)) ]
479 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, LocalVariantRef]() -> FReply { (void)OnBrowseVariantRef.ExecuteIfBound(LocalVariantRef); return FReply::Handled(); }) .ContentPadding(FMargin(1, 0)) .ToolTip(TooltipWithTags) [ HorizontalBox ]
```

<a id="sym-741846"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 345 · function

```
SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0902()
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [LocalVariantRef]
346 Возвращает LocalVariantRef.Variant.Tags
```

<a id="sym-741847"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 371 · function

```
FReply SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0a02( const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 371–374

```
368 Захват лямбды — [this, LocalVariantRef]
372 Операция — (void)OnBrowseVariantRef.ExecuteIfBound(LocalVariantRef)
373 Возвращает FReply::Handled()
```

<a id="sym-741848"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 482 · function

```
FReply SRigVMVariantWidget::CreateDefaultVariantRefRow::__anon97f7ccaa0b02()
```

Лямбда AST · строки 482–485

```
481 Захват лямбды — [this, LocalVariantRef]
483 Операция — (void)OnBrowseVariantRef.ExecuteIfBound(LocalVariantRef)
484 Возвращает FReply::Handled()
```

<a id="sym-741849"></a>

## SRigVMVariantWidget::RebuildVariantRefList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 493 · function

```
void SRigVMVariantWidget::RebuildVariantRefList()
```

AST · строки 493–546

```
495 Вызывает VariantTreeRowInfos.Reset()
496 Объявляет — TMap<FString, TSharedPtr<FVariantTreeRowInfo>> PathToRowInfo;
498 Объявляет — const TArray<FRigVMVariantRef> AllAssetVariantRefs = URigVMBuildData::Get()->GatherAllAssetVariantRefs();
499 Объявляет — TMap<FString, FRigVMVariantRef> AssetPathToVariantRef;
500 Перебор — for(const FRigVMVariantRef& AssetVariantRef : AllAssetVariantRefs)
502   Записывает в AssetPathToVariantRef.FindOrAdd(AssetVariantRef.ObjectPath.ToString()) значение AssetVariantRef
505 Объявляет — const FSoftObjectPath ContextAssetObjectPath = FSoftObjectPath(GetVariantContext().ParentPath).GetWithoutSubPath();
506 Объявляет — const FString ContextAssetPath = ContextAssetObjectPath.ToString();
508 Перебор — for(FRigVMVariantRef VariantRef : VariantRefs)
510   Объявляет — TSharedPtr<FVariantTreeRowInfo> ParentRowInfo;
511   Если (VariantRef.ObjectPath.IsSubobject())
513     Объявляет — const FString AssetPath = VariantRef.ObjectPath.GetWithoutSubPath().ToString();
514     Если (AssetPath != ContextAssetPath)
516       Если (const FRigVMVariantRef* AssetVariantRef = AssetPathToVariantRef.Find(AssetPath))
518         Если (!PathToRowInfo.Contains(AssetPath))
520           Записывает в ParentRowInfo значение MakeShareable(new FVariantTreeRowInfo)
521           Записывает в ParentRowInfo->VariantRef значение *AssetVariantRef
522           Вызывает PathToRowInfo.Add(AssetPath, ParentRowInfo)
523           Вызывает VariantTreeRowInfos.Add(ParentRowInfo)
525         Иначе
527           Записывает в ParentRowInfo значение PathToRowInfo.FindChecked(AssetPath)
533   Объявляет — TSharedPtr<FVariantTreeRowInfo> RowInfo = MakeShareable(new FVariantTreeRowInfo);
534   Записывает в RowInfo->VariantRef значение VariantRef
535   Если (ParentRowInfo)
537     Вызывает ParentRowInfo->NestedInfos.Add(RowInfo)
539   Иначе
541     Вызывает VariantTreeRowInfos.Add(RowInfo)
545 Вызывает VariantRefTreeView->RequestTreeRefresh()
```

<a id="sym-741850"></a>

## SRigVMVariantWidget::GetThumbnailBorder

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 548 · function

```
const FSlateBrush * SRigVMVariantWidget::GetThumbnailBorder(TSharedRef<SBorder> InThumbnailBorder) const
```

AST · строки 548–553

```
550 Объявляет — static const FName HoveredBorderName("PropertyEditor.AssetThumbnailBorderHovered");
551 Объявляет — static const FName RegularBorderName("PropertyEditor.AssetThumbnailBorder");
552 Возвращает InThumbnailBorder->IsHovered() ? FAppStyle::Get().GetBrush(HoveredBorderName) : FAppStyle::Get().GetBrush(RegularBorderName)
```

<a id="sym-741851"></a>

## SRigVMVariantWidget::OnVariantRefTreeContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 555 · function

```
TSharedPtr<SWidget> SRigVMVariantWidget::OnVariantRefTreeContextMenu()
```

AST · строки 555–574

```
557 Объявляет — const FVector2f MousePosition = FSlateApplication::Get().GetCursorPos();
559 Перебор — for(const TSharedPtr<FVariantTreeRowInfo>& VariantTreeRowInfo : VariantTreeRowInfos)
561   Если (VariantTreeRowInfo->RowWidget.IsValid())
563     Если (const TSharedPtr<SWidget> Content = VariantTreeRowInfo->RowWidget.Pin()->GetContent())
565       Объявляет — const FGeometry TickSpaceGeometry = Content->GetTickSpaceGeometry();
566       Если (TickSpaceGeometry.IsUnderLocation(MousePosition))
568         Возвращает OnVariantRefContextMenu.Execute(VariantTreeRowInfo->VariantRef)
573 Возвращает SNullWidget::NullWidget
```

<a id="sym-741852"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 576 · function

```
TSharedPtr<SWidget> SRigVMVariantWidget::CreateDefaultVariantRefContextMenu(const FRigVMVariantRef & InVariantRef)
```

AST · строки 576–647

```
578 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
580 Если (InVariantRef.IsValid())
582   Объявляет — URigVMBuildData* BuildData = URigVMBuildData::Get();
583   Объявляет — TArray<FRigVMVariantRef> MatchingVariants = BuildData->FindAssetVariantRefs(InVariantRef.Variant.Guid);
584   Если (MatchingVariants.IsEmpty())
586     Записывает в MatchingVariants значение BuildData->FindFunctionVariantRefs(InVariantRef.Variant.Guid)
589   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyGuidToClipboardLabel", "Copy Variant Guid"), LOCTEXT("CopyGuidToClipboardTooltip", "Copies the variant guid to the clipboard"), FSlateIcon{}, FUIAction(FExecuteAction::CreateLambda([this, InVariantRef]() { FPlatformApplicationMisc::ClipboardCopy(*InVariantRef.Variant.Guid.ToString(EGuidFormats::DigitsWithHyphensLower)); }), FCanExecuteAction()) )
600   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SplitVariantRefLabel", "Split Variant from Set"), LOCTEXT("SplitVariantRefTooltip", "Removes this variant from the set and applies a unique GUID to it"), FSlateIcon{}, FUIAction(FExecuteAction::CreateLambda([this, InVariantRef, BuildData]() { BuildData->SplitVariantFromSet(InVariantRef); RebuildVariantRefList(); }), FCanExecuteAction::CreateLambda([MatchingVariants]() -> bool { return MatchingVariants.Num() > 1; })) )
616   Объявляет — const FRigVMVariantRef SubjectVariantRef = SubjectVariantRefAttribute.Get();
617   Если (SubjectVariantRef == InVariantRef)
619     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("JoinVariantRefLabel", "Join Variant Set (from Clipboard)"), LOCTEXT("JoinVariantRefTooltip", "Joins the Variant Set given the GUID on the clipboard"), FSlateIcon{}, FUIAction(FExecuteAction::CreateLambda([this, InVariantRef, BuildData]() { FString TextToImport; FPlatformApplicationMisc::ClipboardPaste(TextToImport); const FGuid GuidToCheck(TextToImport); BuildData->JoinVariantSet(InVariantRef, GuidToCheck); RebuildVariantRefList(); }), FCanExecuteAction::CreateLambda([InVariantRef]() -> bool { FString TextToImport; FPlatformApplicationMisc::ClipboardPaste(TextToImport); if(!TextToImport.IsEmpty()) { const FGuid GuidToCheck(TextToImport); return GuidToCheck.IsValid() && GuidToCheck != InVariantRef.Variant.Guid; } return false; })) )
646 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-741853"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 594 · function

```
SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0c02()
```

Лямбда AST · строки 594–596

```
593 Захват лямбды — [this, InVariantRef]
595 Вызывает FPlatformApplicationMisc::ClipboardCopy(*InVariantRef.Variant.Guid.ToString(EGuidFormats::DigitsWithHyphensLower))
```

<a id="sym-741854"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 605 · function

```
SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0d02()
```

Лямбда AST · строки 605–608

```
604 Захват лямбды — [this, InVariantRef, BuildData]
606 Вызывает BuildData->SplitVariantFromSet(InVariantRef)
607 Вызывает RebuildVariantRefList()
```

<a id="sym-741855"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 610 · function

```
bool SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0e02()
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — [MatchingVariants]
611 Возвращает MatchingVariants.Num() > 1
```

<a id="sym-741856"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0f02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 624 · function

```
SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa0f02()
```

Лямбда AST · строки 624–630

```
623 Захват лямбды — [this, InVariantRef, BuildData]
625 Объявляет — FString TextToImport;
626 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
627 Объявляет — const FGuid GuidToCheck(TextToImport);
628 Вызывает BuildData->JoinVariantSet(InVariantRef, GuidToCheck)
629 Вызывает RebuildVariantRefList()
```

<a id="sym-741857"></a>

## SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa1002

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Widgets/SRigVMVariantWidget.cpp, строка 632 · function

```
bool SRigVMVariantWidget::CreateDefaultVariantRefContextMenu::__anon97f7ccaa1002()
```

Лямбда AST · строки 632–641

```
631 Захват лямбды — [InVariantRef]
633 Объявляет — FString TextToImport;
634 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
635 Если (!TextToImport.IsEmpty())
637   Объявляет — const FGuid GuidToCheck(TextToImport);
638   Возвращает GuidToCheck.IsValid() && GuidToCheck != InVariantRef.Variant.Guid
640 Возвращает false
```

<a id="sym-741858"></a>

## URigVMEdGraphEnumNodeSpawner::~URigVMEdGraphEnumNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.h, строка 16 · function

```
URigVMEdGraphEnumNodeSpawner::~URigVMEdGraphEnumNodeSpawner()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-741859"></a>

## URigVMEdGraphEnumNodeSpawner::URigVMEdGraphEnumNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.h, строка 23 · prototype

```
UE_API URigVMEdGraphEnumNodeSpawner::URigVMEdGraphEnumNodeSpawner(UEnum * InEnum,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738952)

Комментарий исходника

```
Creates a new URigVMEdGraphEnumNodeSpawner

@return A newly allocated instance of this class.
```

<a id="sym-741860"></a>

## URigVMEdGraphEnumNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.h, строка 26 · prototype

```
UE_API FString URigVMEdGraphEnumNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738953)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741861"></a>

## URigVMEdGraphEnumNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphEnumNodeSpawner.h, строка 27 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphEnumNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738954)

<a id="sym-741862"></a>

## URigVMEdGraphFunctionRefNodeSpawner::~URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 27 · function

```
URigVMEdGraphFunctionRefNodeSpawner::~URigVMEdGraphFunctionRefNodeSpawner()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-741863"></a>

## URigVMEdGraphFunctionRefNodeSpawner::CreateFromFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 35 · function

```
URigVMEdGraphFunctionRefNodeSpawner * URigVMEdGraphFunctionRefNodeSpawner::CreateFromFunction(URigVMLibraryNode * InFunction)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-741864"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 36 · prototype

```
UE_API URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(URigVMLibraryNode * InFunction)
```

[Разбор связанной реализации](symbols-0739.md#sym-738955)

<a id="sym-741865"></a>

## URigVMEdGraphFunctionRefNodeSpawner::CreateFromAssetData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 44 · function

```
URigVMEdGraphFunctionRefNodeSpawner * URigVMEdGraphFunctionRefNodeSpawner::CreateFromAssetData(const FAssetData & InAssetData,const FRigVMGraphFunctionHeader & InPublicFunction)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-741866"></a>

## URigVMEdGraphFunctionRefNodeSpawner::CreateFromAssetData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 46 · function

```
URigVMEdGraphFunctionRefNodeSpawner * URigVMEdGraphFunctionRefNodeSpawner::CreateFromAssetData(const FAssetData & InAssetData,const FRigVMOldPublicFunctionData & InPublicFunction)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-741867"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 47 · prototype

```
UE_API URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(const FAssetData & InAssetData,const FRigVMGraphFunctionHeader & InPublicFunction)
```

[Разбор связанной реализации](symbols-0739.md#sym-738956)

<a id="sym-741868"></a>

## URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 48 · prototype

```
UE_API URigVMEdGraphFunctionRefNodeSpawner::URigVMEdGraphFunctionRefNodeSpawner(const FAssetData & InAssetData,const FRigVMOldPublicFunctionData & InPublicFunction)
```

[Разбор связанной реализации](symbols-0739.md#sym-738957)

<a id="sym-741869"></a>

## URigVMEdGraphFunctionRefNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 51 · prototype

```
UE_API FString URigVMEdGraphFunctionRefNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738958)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741870"></a>

## URigVMEdGraphFunctionRefNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 52 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphFunctionRefNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738959)

<a id="sym-741871"></a>

## URigVMEdGraphFunctionRefNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 53 · prototype

```
UE_API bool URigVMEdGraphFunctionRefNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738961)

<a id="sym-741872"></a>

## URigVMEdGraphFunctionRefNodeSpawner::GetResolvedAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 60 · prototype

```
FSoftObjectPath URigVMEdGraphFunctionRefNodeSpawner::GetResolvedAssetPath() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738962)

Комментарий исходника

```
Returns a resolved asset path. This is directly from the asset data if CreateFromAssetData was used to create the spawner, or if
 CreateFromFunction, the resolved function path.
```

<a id="sym-741873"></a>

## URigVMEdGraphFunctionRefNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphFunctionRefNodeSpawner.h, строка 71 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphFunctionRefNodeSpawner::SpawnNode(UEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr Blueprint,FRigVMGraphFunctionHeader & InFunction,FVector2D const Location)
```

[Разбор связанной реализации](symbols-0739.md#sym-738960)

<a id="sym-741874"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::~URigVMEdGraphInvokeEntryNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 16 · function

```
URigVMEdGraphInvokeEntryNodeSpawner::~URigVMEdGraphInvokeEntryNodeSpawner()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-741875"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::CreateForEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 19 · function

```
URigVMEdGraphInvokeEntryNodeSpawner * URigVMEdGraphInvokeEntryNodeSpawner::CreateForEntry(URigVMBlueprint * InBlueprint,const FName & InEntryName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–19

```
19 Возвращает nullptr
```

<a id="sym-741876"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::URigVMEdGraphInvokeEntryNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 20 · prototype

```
UE_API URigVMEdGraphInvokeEntryNodeSpawner::URigVMEdGraphInvokeEntryNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,const FName & InEntryName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738963)

<a id="sym-741877"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 23 · prototype

```
UE_API FString URigVMEdGraphInvokeEntryNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738964)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741878"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 24 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphInvokeEntryNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738965)

<a id="sym-741879"></a>

## URigVMEdGraphInvokeEntryNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphInvokeEntryNodeSpawner.h, строка 25 · prototype

```
UE_API bool URigVMEdGraphInvokeEntryNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738966)

<a id="sym-741880"></a>

## URigVMEdGraphNodeSpawner::~URigVMEdGraphNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 19 · function

```
URigVMEdGraphNodeSpawner::~URigVMEdGraphNodeSpawner()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-741881"></a>

## URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 22 · function

```
void URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass(TSubclassOf<URigVMBlueprint> InClass)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-741882"></a>

## URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 23 · prototype

```
UE_API void URigVMEdGraphNodeSpawner::SetRelatedBlueprintClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0739.md#sym-738968)

<a id="sym-741883"></a>

## URigVMEdGraphNodeSpawner::FPinInfo::FPinInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 32 · function

```
URigVMEdGraphNodeSpawner::FPinInfo::FPinInfo()
```

AST · строки 32–37

```
33 Инициализирует — : Name(NAME_None) , Direction(ERigVMPinDirection::Invalid) , CPPType(NAME_None) , CPPTypeObject(nullptr)
37 Пустое тело функции.
```

<a id="sym-741884"></a>

## URigVMEdGraphNodeSpawner::FPinInfo::FPinInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 39 · function

```
URigVMEdGraphNodeSpawner::FPinInfo::FPinInfo(const FName & InName,ERigVMPinDirection InDirection,const FName & InCPPType,UObject * InCPPTypeObject)
```

AST · строки 39–44

```
40 Инициализирует — : Name(InName) , Direction(InDirection) , CPPType(InCPPType) , CPPTypeObject(InCPPTypeObject)
44 Пустое тело функции.
```

<a id="sym-741885"></a>

## URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 47 · prototype

```
UE_API bool URigVMEdGraphNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738967)

<a id="sym-741886"></a>

## URigVMEdGraphNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 48 · function

```
FString URigVMEdGraphNodeSpawner::GetSpawnerSignature() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FString()
```

<a id="sym-741887"></a>

## URigVMEdGraphNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 49 · function

```
URigVMEdGraphNode * URigVMEdGraphNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-741888"></a>

## URigVMEdGraphNodeSpawner::SpawnTemplateNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 50 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphNodeSpawner::SpawnTemplateNode(URigVMEdGraph * InParentGraph,const TArray<FPinInfo> & InPins,const FName & InNodeName=NAME_None)
```

[Разбор связанной реализации](symbols-0739.md#sym-738969)

<a id="sym-741889"></a>

## URigVMEdGraphNodeSpawner::GetMenuName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 52 · function

```
FText URigVMEdGraphNodeSpawner::GetMenuName() const
```

AST · строки 52–52

```
52 Возвращает MenuName
```

<a id="sym-741890"></a>

## URigVMEdGraphNodeSpawner::GetMenuTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 53 · function

```
FText URigVMEdGraphNodeSpawner::GetMenuTooltip() const
```

AST · строки 53–53

```
53 Возвращает MenuTooltip
```

<a id="sym-741891"></a>

## URigVMEdGraphNodeSpawner::GetMenuCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 54 · function

```
FText URigVMEdGraphNodeSpawner::GetMenuCategory() const
```

AST · строки 54–54

```
54 Возвращает MenuCategory
```

<a id="sym-741892"></a>

## URigVMEdGraphNodeSpawner::GetMenuKeywords

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 55 · function

```
FText URigVMEdGraphNodeSpawner::GetMenuKeywords() const
```

AST · строки 55–55

```
55 Возвращает MenuKeywords
```

<a id="sym-741893"></a>

## URigVMEdGraphNodeSpawner::GetMenuIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 56 · function

```
FSlateIcon URigVMEdGraphNodeSpawner::GetMenuIcon() const
```

AST · строки 56–56

```
56 Возвращает MenuIcon
```

<a id="sym-741894"></a>

## URigVMEdGraphNodeSpawner::GetMenuColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 57 · function

```
FLinearColor URigVMEdGraphNodeSpawner::GetMenuColor() const
```

AST · строки 57–57

```
57 Возвращает MenuIconTint
```

<a id="sym-741895"></a>

## URigVMEdGraphNodeBlueprintSpawner::CreateFromRigVMSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 82 · function

```
URigVMEdGraphNodeBlueprintSpawner * URigVMEdGraphNodeBlueprintSpawner::CreateFromRigVMSpawner(TSharedPtr<URigVMEdGraphNodeSpawner> InNodeSpawner)
```

AST · строки 82–94

```
84 Объявляет — URigVMEdGraphNodeBlueprintSpawner* NewSpawner = NewObject<URigVMEdGraphNodeBlueprintSpawner>(GetTransientPackage());
85 Записывает в NewSpawner->RigVMSpawner значение InNodeSpawner
86 Записывает в NewSpawner->NodeClass значение InNodeSpawner->NodeClass
87 Записывает в NewSpawner->DefaultMenuSignature.MenuName значение InNodeSpawner->MenuName
88 Записывает в NewSpawner->DefaultMenuSignature.Tooltip значение InNodeSpawner->MenuTooltip
89 Записывает в NewSpawner->DefaultMenuSignature.Category значение InNodeSpawner->MenuCategory
90 Записывает в NewSpawner->DefaultMenuSignature.Keywords значение InNodeSpawner->MenuKeywords
91 Записывает в NewSpawner->DefaultMenuSignature.Icon значение InNodeSpawner->MenuIcon
92 Записывает в NewSpawner->DefaultMenuSignature.IconTint значение InNodeSpawner->MenuIconTint
93 Возвращает NewSpawner
```

<a id="sym-741896"></a>

## URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 97 · prototype

```
UE_API bool URigVMEdGraphNodeBlueprintSpawner::IsTemplateNodeFilteredOut(FBlueprintActionFilter const & Filter) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738973)

Комментарий исходника

```
UBlueprintNodeSpawner interface
```

<a id="sym-741897"></a>

## URigVMEdGraphNodeBlueprintSpawner::Prime

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 98 · prototype

```
UE_API void URigVMEdGraphNodeBlueprintSpawner::Prime()
```

[Разбор связанной реализации](symbols-0739.md#sym-738975)

<a id="sym-741898"></a>

## URigVMEdGraphNodeBlueprintSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 99 · prototype

```
UE_API FBlueprintNodeSignature URigVMEdGraphNodeBlueprintSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738970)

<a id="sym-741899"></a>

## URigVMEdGraphNodeBlueprintSpawner::GetUiSpec

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 100 · prototype

```
UE_API FBlueprintActionUiSpec URigVMEdGraphNodeBlueprintSpawner::GetUiSpec(FBlueprintActionContext const & Context,FBindingSet const & Bindings) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738971)

<a id="sym-741900"></a>

## URigVMEdGraphNodeBlueprintSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphNodeSpawner.h, строка 101 · prototype

```
UE_API UEdGraphNode * URigVMEdGraphNodeBlueprintSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738972)

<a id="sym-741901"></a>

## URigVMEdGraphTemplateNodeSpawner::~URigVMEdGraphTemplateNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 25 · function

```
URigVMEdGraphTemplateNodeSpawner::~URigVMEdGraphTemplateNodeSpawner()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-741902"></a>

## URigVMEdGraphTemplateNodeSpawner::CreateFromNotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 33 · function

```
URigVMEdGraphTemplateNodeSpawner * URigVMEdGraphTemplateNodeSpawner::CreateFromNotation(const FName & InNotation,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-741903"></a>

## URigVMEdGraphTemplateNodeSpawner::URigVMEdGraphTemplateNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 34 · prototype

```
UE_API URigVMEdGraphTemplateNodeSpawner::URigVMEdGraphTemplateNodeSpawner(const FName & InNotation,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738976)

<a id="sym-741904"></a>

## URigVMEdGraphTemplateNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 37 · prototype

```
UE_API FString URigVMEdGraphTemplateNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738977)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741905"></a>

## URigVMEdGraphTemplateNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 38 · prototype

```
UE_API bool URigVMEdGraphTemplateNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738978)

<a id="sym-741906"></a>

## URigVMEdGraphTemplateNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 39 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphTemplateNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738979)

<a id="sym-741907"></a>

## URigVMEdGraphTemplateNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphTemplateNodeSpawner.h, строка 49 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphTemplateNodeSpawner::SpawnNode(URigVMEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr Blueprint,const FRigVMTemplate * Template,FVector2D const Location)
```

[Разбор связанной реализации](symbols-0739.md#sym-738980)

<a id="sym-741908"></a>

## URigVMEdGraphUnitNodeSpawner::~URigVMEdGraphUnitNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 26 · function

```
URigVMEdGraphUnitNodeSpawner::~URigVMEdGraphUnitNodeSpawner()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-741909"></a>

## URigVMEdGraphUnitNodeSpawner::CreateFromStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 35 · function

```
URigVMEdGraphUnitNodeSpawner * URigVMEdGraphUnitNodeSpawner::CreateFromStruct(UScriptStruct * InStruct,const FName & InMethodName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-741910"></a>

## URigVMEdGraphUnitNodeSpawner::URigVMEdGraphUnitNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 36 · prototype

```
UE_API URigVMEdGraphUnitNodeSpawner::URigVMEdGraphUnitNodeSpawner(UScriptStruct * InStruct,const FName & InMethodName,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738981)

<a id="sym-741911"></a>

## URigVMEdGraphUnitNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 39 · prototype

```
UE_API FString URigVMEdGraphUnitNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738982)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741912"></a>

## URigVMEdGraphUnitNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 40 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphUnitNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738983)

<a id="sym-741913"></a>

## URigVMEdGraphUnitNodeSpawner::HookupMutableNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 43 · prototype

```
UE_API void URigVMEdGraphUnitNodeSpawner::HookupMutableNode(URigVMNode * InModelNode,FRigVMEditorAssetInterfacePtr InRigBlueprint)
```

[Разбор связанной реализации](symbols-0739.md#sym-738986)

<a id="sym-741914"></a>

## URigVMEdGraphUnitNodeSpawner::SpawnNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphUnitNodeSpawner.h, строка 51 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphUnitNodeSpawner::SpawnNode(URigVMEdGraph * ParentGraph,FRigVMEditorAssetInterfacePtr Blueprint,UScriptStruct * StructTemplate,const FName & InMethodName,FVector2D Location)
```

Реализация для этой записи пока не установлена.

<a id="sym-741915"></a>

## URigVMEdGraphVariableNodeSpawner::~URigVMEdGraphVariableNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 25 · function

```
URigVMEdGraphVariableNodeSpawner::~URigVMEdGraphVariableNodeSpawner()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-741916"></a>

## URigVMEdGraphVariableNodeSpawner::CreateFromExternalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 34 · function

```
URigVMEdGraphVariableNodeSpawner * URigVMEdGraphVariableNodeSpawner::CreateFromExternalVariable(URigVMBlueprint * InBlueprint,const FRigVMExternalVariable & InExternalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–34

```
34 Возвращает nullptr
```

<a id="sym-741917"></a>

## URigVMEdGraphVariableNodeSpawner::CreateFromLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 36 · function

```
URigVMEdGraphVariableNodeSpawner * URigVMEdGraphVariableNodeSpawner::CreateFromLocalVariable(URigVMBlueprint * InBlueprint,URigVMGraph * InGraphOwner,const FRigVMGraphVariableDescription & InLocalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-741918"></a>

## URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 38 · prototype

```
UE_API URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,const FRigVMExternalVariable & InExternalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738987)

<a id="sym-741919"></a>

## URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 39 · prototype

```
UE_API URigVMEdGraphVariableNodeSpawner::URigVMEdGraphVariableNodeSpawner(FRigVMEditorAssetInterfacePtr InBlueprint,URigVMGraph * InGraphOwner,const FRigVMGraphVariableDescription & InLocalVariable,bool bInIsGetter,const FText & InMenuDesc,const FText & InCategory,const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0739.md#sym-738988)

<a id="sym-741920"></a>

## URigVMEdGraphVariableNodeSpawner::GetSpawnerSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 42 · prototype

```
UE_API FString URigVMEdGraphVariableNodeSpawner::GetSpawnerSignature() const
```

[Разбор связанной реализации](symbols-0739.md#sym-738990)

Комментарий исходника

```
URigVMEdGraphNodeSpawner interface
```

<a id="sym-741921"></a>

## URigVMEdGraphVariableNodeSpawner::Invoke

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 43 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphVariableNodeSpawner::Invoke(URigVMEdGraph * ParentGraph,FVector2D Location) const
```

Реализация для этой записи пока не установлена.

<a id="sym-741922"></a>

## URigVMEdGraphVariableNodeSpawner::IsTemplateNodeFilteredOut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/NodeSpawners/RigVMEdGraphVariableNodeSpawner.h, строка 44 · prototype

```
UE_API bool URigVMEdGraphVariableNodeSpawner::IsTemplateNodeFilteredOut(TArray<UObject * > & InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins) const
```

[Разбор связанной реализации](symbols-0739.md#sym-738989)

<a id="sym-741923"></a>

## FRigVMEdGraphConnectionDrawingPolicy::FRigVMEdGraphConnectionDrawingPolicy

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 14 · function

```
FRigVMEdGraphConnectionDrawingPolicy::FRigVMEdGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 14–22

```
15 Инициализирует — : FKismetConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
17 Записывает в CastImage значение FAppStyle::GetBrush( TEXT("GraphEditor.Cast_16x") )
18 Записывает в ArrowImage значение nullptr
19 Записывает в ArrowRadius значение CastImage->ImageSize * InZoomFactor * 0.5f
20 Записывает в MidpointImage значение nullptr
21 Записывает в MidpointRadius значение CastImage->ImageSize * InZoomFactor * 0.5f
```

<a id="sym-741924"></a>

## FRigVMEdGraphConnectionDrawingPolicy::SetIncompatiblePinDrawState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 24 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-0739.md#sym-738992)

<a id="sym-741925"></a>

## FRigVMEdGraphConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 25 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-0739.md#sym-738993)

<a id="sym-741926"></a>

## FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 26 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

[Разбор связанной реализации](symbols-0739.md#sym-738994)

<a id="sym-741927"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 27 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-0739.md#sym-738996)

<a id="sym-741928"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 28 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

[Разбор связанной реализации](symbols-0739.md#sym-738999)

<a id="sym-741929"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 35 · prototype

```
UE_API void FRigVMEdGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0740.md#sym-739002)

<a id="sym-741930"></a>

## FRigVMEdGraphConnectionDrawingPolicy::UseDrawStateCaching

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 36 · function

```
bool FRigVMEdGraphConnectionDrawingPolicy::UseDrawStateCaching() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-741931"></a>

## FRigVMEdGraphConnectionDrawingPolicy::UseLowDetailConnections

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 42 · function

```
bool FRigVMEdGraphConnectionDrawingPolicy::UseLowDetailConnections() const
```

Результат определяет оператор <= для левого операнда ZoomFactor и правого операнда 0.175f.

AST · строки 42–42

```
42 Возвращает ZoomFactor <= 0.175f
```

<a id="sym-741932"></a>

## FRigVMEdGraphConnectionDrawingPolicy::ShouldChangeTangentForReouteControlPoint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 44 · prototype

```
UE_API bool FRigVMEdGraphConnectionDrawingPolicy::ShouldChangeTangentForReouteControlPoint(URigVMEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0739.md#sym-739000)

<a id="sym-741933"></a>

## FRigVMEdGraphConnectionDrawingPolicy::GetAverageConnectedPositionForPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphConnectionDrawingPolicy.h, строка 46 · prototype

```
UE_API bool FRigVMEdGraphConnectionDrawingPolicy::GetAverageConnectedPositionForPin(UEdGraphPin * InPin,FVector2f & OutPos) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739001)

Комментарий исходника

```
Average of the positions of all pins connected to InPin
```

<a id="sym-741934"></a>

## FRigVMEdGraphPanelNodeFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphPanelNodeFactory.h, строка 12 · prototype

```
UE_API FName FRigVMEdGraphPanelNodeFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739003)

<a id="sym-741935"></a>

## FRigVMEdGraphPanelNodeFactory::CreateNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphPanelNodeFactory.h, строка 14 · prototype

```
UE_API TSharedPtr<class SGraphNode> FRigVMEdGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739004)

<a id="sym-741936"></a>

## FRigVMEdGraphPanelPinFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphPanelPinFactory.h, строка 13 · prototype

```
UE_API FName FRigVMEdGraphPanelPinFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739005)

<a id="sym-741937"></a>

## FRigVMEdGraphPanelPinFactory::CreatePin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphPanelPinFactory.h, строка 16 · prototype

```
UE_API TSharedPtr<class SGraphPin> FRigVMEdGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739006)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-741938"></a>

## FRigVMEdGraphPanelPinFactory::CreatePin_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/EdGraph/RigVMEdGraphPanelPinFactory.h, строка 19 · prototype

```
UE_API TSharedPtr<class SGraphPin> FRigVMEdGraphPanelPinFactory::CreatePin_Internal(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739007)

<a id="sym-741939"></a>

## FRigVMActionMenuBuilder::FRigVMActionMenuBuilder

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 56 · prototype

```
UE_API FRigVMActionMenuBuilder::FRigVMActionMenuBuilder(EConfigFlags Flags=EConfigFlags::DefaultConfig)
```

[Разбор связанной реализации](symbols-0740.md#sym-739896)

Комментарий исходника

```
Default constructor.

@param Flags	- Optional configuration flags.
```

<a id="sym-741940"></a>

## FRigVMActionMenuBuilder::Empty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 59 · prototype

```
UE_API void FRigVMActionMenuBuilder::Empty()
```

[Разбор связанной реализации](symbols-0740.md#sym-739897)

Комментарий исходника

```
FGraphActionListBuilderBase interface
```

<a id="sym-741941"></a>

## FRigVMActionMenuBuilder::AddMenuSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 74 · prototype

```
UE_API void FRigVMActionMenuBuilder::AddMenuSection(FBlueprintActionFilter const & Filter,FText const & Heading=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0740.md#sym-739898)

Комментарий исходника

```
Some action menus require multiple sections. One option is to create 
multiple FRigVMActionMenuBuilders and append them together, but that
can be unperformant (each builder will run through the entire database
separately)... This method provides an alternative, where you can specify
a separate filter/heading/ordering for a sub-section of the menu.

@param  Filter	 The filter you want applied to this section of the menu.
@param  Heading	 The root category for this section of the menu (can be left blank).
@param  MenuOrder The sort order to assign this section of the menu (higher numbers come first).
@param  Flags	 Set of ESectionFlags to customize this menu section.
```

<a id="sym-741942"></a>

## FRigVMActionMenuBuilder::RebuildActionList

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 81 · prototype

```
UE_API void FRigVMActionMenuBuilder::RebuildActionList()
```

[Разбор связанной реализации](symbols-0740.md#sym-739899)

Комментарий исходника

```
Regenerates the entire menu list from the cached menu sections. Filters 
and adds action items from the blueprint action database (as defined by 
the MenuSections list).
```

<a id="sym-741943"></a>

## FRigVMActionMenuBuilder::GetNumPendingActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 84 · prototype

```
UE_API int32 FRigVMActionMenuBuilder::GetNumPendingActions() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739901)

Комментарий исходника

```
Returns the current number of actions that are still pending
```

<a id="sym-741944"></a>

## FRigVMActionMenuBuilder::ProcessPendingActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 87 · prototype

```
UE_API bool FRigVMActionMenuBuilder::ProcessPendingActions()
```

[Разбор связанной реализации](symbols-0740.md#sym-739903)

Комментарий исходника

```
Processes any actions that may be added asynchronously or across multiple frames. Returns true if one or more actions were added into the list.
```

<a id="sym-741945"></a>

## FRigVMActionMenuBuilder::GetPendingActionsProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 90 · prototype

```
UE_API float FRigVMActionMenuBuilder::GetPendingActionsProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739902)

Комментарий исходника

```
Returns the normalized completion state when processing pending actions (e.g. for a status indicator)
```

<a id="sym-741946"></a>

## FRigVMActionMenuBuilder::MakeMenuItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 94 · prototype

```
UE_API void FRigVMActionMenuBuilder::MakeMenuItems(FBlueprintActionInfo & InAction)
```

[Разбор связанной реализации](symbols-0740.md#sym-739900)

Комментарий исходника

```
Adds menu items for the given database action.
```

<a id="sym-741947"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuBuilder.h, строка 115 · prototype

```
ENUM_CLASS_FLAGS(FRigVMActionMenuBuilder::EConfigFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-741948"></a>

## FRigVMActionMenuItem::GENERATED_USTRUCT_BODY

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 41 · prototype

```
FRigVMActionMenuItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-741949"></a>

## FRigVMActionMenuItem::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 42 · function

```
FName FRigVMActionMenuItem::StaticGetTypeId()
```

AST · строки 42–42

```
42 Объявляет — static FName const TypeId("FRigVMActionMenuItem");
42 Возвращает TypeId
```

<a id="sym-741950"></a>

## FRigVMActionMenuItem::FRigVMActionMenuItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 46 · function

```
FRigVMActionMenuItem::FRigVMActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner=nullptr)
```

AST · строки 46–46

```
46 Инициализирует — : Action(NodeSpawner), IconTint(FLinearColor::White), IconBrush(nullptr)
46 Пустое тело функции.
```

<a id="sym-741951"></a>

## FRigVMActionMenuItem::FRigVMActionMenuItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 47 · prototype

```
UE_API FRigVMActionMenuItem::FRigVMActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner,FBlueprintActionUiSpec const & UiDef,IBlueprintNodeBinder::FBindingSet const & Bindings=IBlueprintNodeBinder::FBindingSet (),FText InNodeCategory=FText (),int32 InGrouping=0)
```

[Разбор связанной реализации](symbols-0740.md#sym-739913)

<a id="sym-741952"></a>

## FRigVMActionMenuItem::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 50 · function

```
FName FRigVMActionMenuItem::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает StaticGetTypeId()
```

<a id="sym-741953"></a>

## FRigVMActionMenuItem::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 51 · prototype

```
UE_API UEdGraphNode * FRigVMActionMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0740.md#sym-739914)

<a id="sym-741954"></a>

## FRigVMActionMenuItem::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 52 · prototype

```
UE_API UEdGraphNode * FRigVMActionMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0740.md#sym-739915)

<a id="sym-741955"></a>

## FRigVMActionMenuItem::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 53 · prototype

```
UE_API void FRigVMActionMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0740.md#sym-739916)

<a id="sym-741956"></a>

## FRigVMActionMenuItem::GetRawAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 57 · prototype

```
UE_API UBlueprintNodeSpawner const * FRigVMActionMenuItem::GetRawAction() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739917)

Комментарий исходника

```
@return
```

<a id="sym-741957"></a>

## FRigVMActionMenuItem::GetMenuIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuItem.h, строка 66 · prototype

```
UE_API FSlateBrush const * FRigVMActionMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

[Разбор связанной реализации](symbols-0740.md#sym-739918)

Комментарий исходника

```
Retrieves the icon brush for this menu entry (to be displayed alongside
in the menu).

@param  ColorOut	An output parameter that's filled in with the color to tint the brush with.
@return An slate brush to be used for this menu item in the action menu.
```

<a id="sym-741958"></a>

## FRigVMActionMenuUtils::MakeContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuUtils.h, строка 32 · prototype

```
void FRigVMActionMenuUtils::MakeContextMenu(FBlueprintActionContext const & Context,bool bIsContextSensitive,uint32 ClassTargetMask,FRigVMActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-0740.md#sym-739919)

Комментарий исходника

```
A centralized utility function for constructing blueprint context menus.
Rolls the supplied Context and SelectedProperties into a series of 
filters that're used to construct the menu.

@param  Context				Contains the blueprint/graph/pin that the menu is for.
@param  bIsContextSensitive	
@param  ClassTargetMask		
@param  MenuOut				The structure that will be populated with context menu items.
```

<a id="sym-741959"></a>

## FRigVMActionMenuUtils::ExtractNodeTemplateFromAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuUtils.h, строка 42 · prototype

```
const UK2Node * FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(const FEdGraphSchemaAction & PaletteAction)
```

[Разбор связанной реализации](symbols-0740.md#sym-739921)

Комментарий исходника

```
A number of different palette actions hold onto node-templates in different 
ways. This handles most of those cases and looks to extract said node- 
template from the specified action.

@param  PaletteAction	The action you want a node-template for.
@return A pointer to the extracted node (NULL if the action doesn't have one, or we don't support the specific action type yet)
```

<a id="sym-741960"></a>

## FRigVMActionMenuUtils::ExtractNodeTemplateFromAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMActionMenuUtils.h, строка 43 · prototype

```
const UK2Node * FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(const TSharedPtr<FEdGraphSchemaAction> & PaletteAction)
```

[Разбор связанной реализации](symbols-0740.md#sym-739920)

<a id="sym-741961"></a>

## FRigVMClassSettingsDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 18 · prototype

```
UE_API TSharedRef<IDetailCustomization> FRigVMClassSettingsDetailCustomization::MakeInstance(TSharedPtr<IRigVMEditor> InEditor)
```

[Разбор связанной реализации](symbols-0740.md#sym-739922)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-741962"></a>

## FRigVMClassSettingsDetailCustomization::FRigVMClassSettingsDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 19 · prototype

```
UE_API FRigVMClassSettingsDetailCustomization::FRigVMClassSettingsDetailCustomization(TSharedPtr<IRigVMEditor> InEditor,FRigVMEditorAssetInterfacePtr Asset)
```

[Разбор связанной реализации](symbols-0740.md#sym-739923)

<a id="sym-741963"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 23 · prototype

```
void FRigVMClassSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0740.md#sym-739924)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-741964"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeSettings

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 25 · prototype

```
void FRigVMClassSettingsDetailCustomization::CustomizeSettings(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IRigVMEditor> Editor,FRigVMEditorAssetInterfacePtr Asset)
```

[Разбор связанной реализации](symbols-0740.md#sym-739925)

<a id="sym-741965"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 26 · prototype

```
void FRigVMClassSettingsDetailCustomization::CustomizeDefaults(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IRigVMEditor> Editor,FRigVMEditorAssetInterfacePtr Asset)
```

[Разбор связанной реализации](symbols-0740.md#sym-739926)

<a id="sym-741966"></a>

## FRigVMClassSettingsDetailCustomization::OnFinishedChangingSettings

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMClassSettingsDetailCustomization.h, строка 29 · prototype

```
UE_API void FRigVMClassSettingsDetailCustomization::OnFinishedChangingSettings(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0740.md#sym-739927)

<a id="sym-741967"></a>

## FRigVMCommentNodeDetailCustomization::FRigVMCommentNodeDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 20 · function

```
FRigVMCommentNodeDetailCustomization::FRigVMCommentNodeDetailCustomization()
```

AST · строки 20–22

```
21 Инициализирует — : BlueprintBeingCustomized(nullptr)
22 Пустое тело функции.
```

<a id="sym-741968"></a>

## FRigVMCommentNodeDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 28 · function

```
TSharedRef<IDetailCustomization> FRigVMCommentNodeDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRigVMCommentNodeDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeShareable(new FRigVMCommentNodeDetailCustomization)
```

<a id="sym-741969"></a>

## FRigVMCommentNodeDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 34 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0740.md#sym-739928)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-741970"></a>

## FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 41 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739929)

<a id="sym-741971"></a>

## FRigVMCommentNodeDetailCustomization::GetValuesFromNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 43 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::GetValuesFromNode(TWeakObjectPtr<URigVMCommentNode> Node)
```

[Разбор связанной реализации](symbols-0740.md#sym-739931)

<a id="sym-741972"></a>

## FRigVMCommentNodeDetailCustomization::SetValues

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 44 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::SetValues(TWeakObjectPtr<URigVMCommentNode> Node)
```

[Разбор связанной реализации](symbols-0740.md#sym-739932)

<a id="sym-741973"></a>

## FRigVMCommentNodeDetailCustomization::GetText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 46 · prototype

```
UE_API FText FRigVMCommentNodeDetailCustomization::GetText() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739933)

<a id="sym-741974"></a>

## FRigVMCommentNodeDetailCustomization::SetText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 47 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::SetText(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739934)

<a id="sym-741975"></a>

## FRigVMCommentNodeDetailCustomization::GetColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 49 · prototype

```
UE_API FLinearColor FRigVMCommentNodeDetailCustomization::GetColor() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739935)

<a id="sym-741976"></a>

## FRigVMCommentNodeDetailCustomization::OnChooseColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 50 · prototype

```
UE_API FReply FRigVMCommentNodeDetailCustomization::OnChooseColor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0740.md#sym-739936)

<a id="sym-741977"></a>

## FRigVMCommentNodeDetailCustomization::OnColorPicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 51 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::OnColorPicked(FLinearColor LinearColor)
```

[Разбор связанной реализации](symbols-0740.md#sym-739937)

<a id="sym-741978"></a>

## FRigVMCommentNodeDetailCustomization::IsShowingBubbleEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 53 · prototype

```
UE_API ECheckBoxState FRigVMCommentNodeDetailCustomization::IsShowingBubbleEnabled() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739938)

<a id="sym-741979"></a>

## FRigVMCommentNodeDetailCustomization::OnShowingBubbleStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 54 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::OnShowingBubbleStateChanged(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739939)

<a id="sym-741980"></a>

## FRigVMCommentNodeDetailCustomization::IsColorBubbleEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 56 · prototype

```
UE_API ECheckBoxState FRigVMCommentNodeDetailCustomization::IsColorBubbleEnabled() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739940)

<a id="sym-741981"></a>

## FRigVMCommentNodeDetailCustomization::OnColorBubbleStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 57 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::OnColorBubbleStateChanged(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739941)

<a id="sym-741982"></a>

## FRigVMCommentNodeDetailCustomization::GetFontSize

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 59 · prototype

```
UE_API TOptional<int> FRigVMCommentNodeDetailCustomization::GetFontSize() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739942)

<a id="sym-741983"></a>

## FRigVMCommentNodeDetailCustomization::OnFontSizeChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCommentNodeDetailCustomization.h, строка 60 · prototype

```
UE_API void FRigVMCommentNodeDetailCustomization::OnFontSizeChanged(int32 InValue,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0740.md#sym-739943)

<a id="sym-741984"></a>

## FRigVMCompilerResultsTabSummoner::TabID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCompilerResultsTabSummoner.h, строка 22 · function

```
const FName FRigVMCompilerResultsTabSummoner::TabID()
```

AST · строки 22–22

```
22 Объявляет — static FName ID = TEXT("RigVM Compiler Results");
22 Возвращает ID
```

<a id="sym-741985"></a>

## FRigVMCompilerResultsTabSummoner::FRigVMCompilerResultsTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCompilerResultsTabSummoner.h, строка 24 · prototype

```
UE_API FRigVMCompilerResultsTabSummoner::FRigVMCompilerResultsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-0740.md#sym-739944)

<a id="sym-741986"></a>

## FRigVMCompilerResultsTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCompilerResultsTabSummoner.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> FRigVMCompilerResultsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739945)

<a id="sym-741987"></a>

## FRigVMCompilerResultsTabSummoner::GetTabToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMCompilerResultsTabSummoner.h, строка 28 · function

```
FText FRigVMCompilerResultsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "CompilerResultsTooltip", "The compiler results tab shows any errors or warnings generated when compiling this Blueprint.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("CompilerResultsTooltip", "The compiler results tab shows any errors or warnings generated when compiling this Blueprint.")
```

<a id="sym-741988"></a>

## FRigVMDetailsInspectorTabSummoner::TabID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsInspectorTabSummoner.h, строка 16 · function

```
const FName FRigVMDetailsInspectorTabSummoner::TabID()
```

AST · строки 16–16

```
16 Объявляет — static FName ID = TEXT("RigVM Details");
16 Возвращает ID
```

<a id="sym-741989"></a>

## FRigVMDetailsInspectorTabSummoner::FRigVMDetailsInspectorTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsInspectorTabSummoner.h, строка 19 · prototype

```
UE_API FRigVMDetailsInspectorTabSummoner::FRigVMDetailsInspectorTabSummoner(const TSharedRef<FRigVMNewEditor> & InRigVMEditor)
```

[Разбор связанной реализации](symbols-0740.md#sym-739946)

<a id="sym-741990"></a>

## FRigVMDetailsInspectorTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsInspectorTabSummoner.h, строка 21 · prototype

```
UE_API TSharedRef<SWidget> FRigVMDetailsInspectorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739947)

<a id="sym-741991"></a>

## FRigVMDetailsInspectorTabSummoner::SpawnTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsInspectorTabSummoner.h, строка 22 · prototype

```
UE_API TSharedRef<SDockTab> FRigVMDetailsInspectorTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739948)

<a id="sym-741992"></a>

## DECLARE_EVENT_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 14 · prototype

```
DECLARE_EVENT_ThreeParams(URigVMDetailsViewWrapperObject,FWrappedPropertyChangedChainEvent,URigVMDetailsViewWrapperObject *,const FString &,FPropertyChangedChainEvent &)
```

Явное объявление · строки 14–14

```
Объявляет событие. Аргументы объявления — (URigVMDetailsViewWrapperObject,FWrappedPropertyChangedChainEvent,URigVMDetailsViewWrapperObject *,const FString &,FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-741993"></a>

## URigVMDetailsViewWrapperObject::URigVMDetailsViewWrapperObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 22 · prototype

```
UE_API URigVMDetailsViewWrapperObject::URigVMDetailsViewWrapperObject()
```

[Разбор связанной реализации](symbols-0740.md#sym-739949)

<a id="sym-741994"></a>

## URigVMDetailsViewWrapperObject::GetClassForStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 25 · prototype

```
UE_API UClass * URigVMDetailsViewWrapperObject::GetClassForStruct(UScriptStruct * InStruct,bool bCreateIfNeeded=true) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739950)

Комментарий исходника

```
Creating wrappers from a given struct
```

<a id="sym-741995"></a>

## URigVMDetailsViewWrapperObject::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 26 · prototype

```
UE_API URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::MakeInstance(UClass * InWrapperObjectClass,UObject * InOuter,UScriptStruct * InStruct,uint8 * InStructMemory,UObject * InSubject=nullptr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739952)

<a id="sym-741996"></a>

## URigVMDetailsViewWrapperObject::GetWrappedStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 27 · prototype

```
UE_API UScriptStruct * URigVMDetailsViewWrapperObject::GetWrappedStruct() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739953)

<a id="sym-741997"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 30 · prototype

```
UE_API UClass * URigVMDetailsViewWrapperObject::GetClassForNodes(TArray<URigVMNode * > InNodes,bool bCreateIfNeeded=true) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739954)

Комментарий исходника

```
Creating wrappers from a RigVMNode
```

<a id="sym-741998"></a>

## URigVMDetailsViewWrapperObject::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 31 · prototype

```
UE_API URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::MakeInstance(UClass * InWrapperObjectClass,UObject * InOuter,TArray<URigVMNode * > InNodes,URigVMNode * InSubject)
```

[Разбор связанной реализации](symbols-0740.md#sym-739959)

<a id="sym-741999"></a>

## URigVMDetailsViewWrapperObject::MarkOutdatedClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 33 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::MarkOutdatedClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0740.md#sym-739960)

<a id="sym-742000"></a>

## URigVMDetailsViewWrapperObject::IsValidClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 34 · prototype

```
UE_API bool URigVMDetailsViewWrapperObject::IsValidClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0740.md#sym-739961)


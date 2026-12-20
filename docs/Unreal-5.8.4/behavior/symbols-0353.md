# Записи 352001–353000

[По модулям](README.md) · [Предыдущий том](symbols-0352.md) · [Следующий том](symbols-0354.md)

<a id="sym-352001"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetSupportedClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.cpp, строка 23 · function

```
UClass * FAssetTypeActions_UTBEditorBlueprint::GetSupportedClass() const
```

Возвращает результат UUTBEditorBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UUTBEditorBlueprint::StaticClass()
```

<a id="sym-352002"></a>

## FAssetTypeActions_UTBEditorBlueprint::HasActions

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.cpp, строка 28 · function

```
bool FAssetTypeActions_UTBEditorBlueprint::HasActions(const TArray<UObject * > & InObjects) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-352003"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetCategories

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.cpp, строка 32 · function

```
uint32 FAssetTypeActions_UTBEditorBlueprint::GetCategories()
```

AST · строки 32–35

```
34 Возвращает UUserToolboxSubsystem::AssetCategory
```

<a id="sym-352004"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 13 · prototype

```
FText FAssetTypeActions_UTBEditorBlueprint::GetName() const
```

[Разбор связанной реализации](symbols-0352.md#sym-351999)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-352005"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetTypeColor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 14 · prototype

```
FColor FAssetTypeActions_UTBEditorBlueprint::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0352.md#sym-352000)

<a id="sym-352006"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetSupportedClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 15 · prototype

```
UClass * FAssetTypeActions_UTBEditorBlueprint::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352001)

<a id="sym-352007"></a>

## FAssetTypeActions_UTBEditorBlueprint::HasActions

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 16 · prototype

```
bool FAssetTypeActions_UTBEditorBlueprint::HasActions(const TArray<UObject * > & InObjects) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352002)

<a id="sym-352008"></a>

## FAssetTypeActions_UTBEditorBlueprint::GetCategories

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 17 · prototype

```
uint32 FAssetTypeActions_UTBEditorBlueprint::GetCategories()
```

[Разбор связанной реализации](symbols-0353.md#sym-352003)

<a id="sym-352009"></a>

## FAssetTypeActions_UTBEditorBlueprint::CanLocalize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/AssetTypeActions_UTBEditorUtilityBlueprint.h, строка 18 · function

```
bool FAssetTypeActions_UTBEditorBlueprint::CanLocalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-352010"></a>

## FBaseCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.cpp, строка 15 · function

```
void FBaseCommandCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–77

```
17 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle= DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUTBBaseCommand,IconPath));
18 Объявляет — TArray<UObject*> Outers;
19 Вызывает PropertyHandle->GetOuterObjects(Outers)
20 Объявляет — IDetailPropertyRow* PropertyRow=DetailBuilder.EditDefaultProperty(PropertyHandle);
21 Если (PropertyRow==nullptr)
23   Завершает вызов без значения
26 Операция — DetailBuilder.EditDefaultProperty(PropertyHandle)->CustomWidget() .ValueWidget [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ PropertyHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>( "Button" )) .ContentPadding(1.0f) .OnClicked_Lambda([Outers]() { if (FString IconValue=""; GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->PickAnIcon(IconValue)) { for (UObject* Object:Outers) { if (UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(Object);IsValid(Command)) { Command->IconPath=IconValue; Command->PostEditChange(); } } } return FReply::Handled(); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("ShowFlagsMenu.SubMenu.Sprites")) ] ] ] .NameWidget [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-352011"></a>

## FBaseCommandCustomization::CustomizeDetails::__anon56973b850102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.cpp, строка 45 · function

```
FBaseCommandCustomization::CustomizeDetails::__anon56973b850102()
```

Лямбда AST · строки 45–62

```
44 Захват лямбды — [Outers]
47 Если (FString IconValue=""; GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->PickAnIcon(IconValue))
49   Перебор — for (UObject* Object:Outers)
52     Если (UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(Object);IsValid(Command))
54       Записывает в Command->IconPath значение IconValue
55       Вызывает Command->PostEditChange()
61 Возвращает FReply::Handled()
```

<a id="sym-352012"></a>

## FBaseCommandCustomization::~FBaseCommandCustomization

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.cpp, строка 78 · function

```
FBaseCommandCustomization::~FBaseCommandCustomization()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-352013"></a>

## FBaseCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.cpp, строка 81 · function

```
void FBaseCommandCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-352014"></a>

## FBaseCommandCustomization::MakeInstance

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FBaseCommandCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FBaseCommandCustomization())
```

<a id="sym-352015"></a>

## FBaseCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.h, строка 24 · prototype

```
void FBaseCommandCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0353.md#sym-352010)

<a id="sym-352016"></a>

## FBaseCommandCustomization::CustomizeDetails

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Customization/BaseCommandCustomization.h, строка 25 · prototype

```
void FBaseCommandCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0353.md#sym-352013)

<a id="sym-352017"></a>

## SCommandPickMenuWidget::SCommandPickMenuWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 19 · function

```
SCommandPickMenuWidget::SCommandPickMenuWidget()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-352018"></a>

## SCommandPickMenuWidget::~SCommandPickMenuWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 23 · function

```
SCommandPickMenuWidget::~SCommandPickMenuWidget()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-352019"></a>

## SCommandPickMenuWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 27 · function

```
void SCommandPickMenuWidget::Construct(const FArguments & InArgs)
```

AST · строки 27–150

```
29 Записывает в OnCommandSelectionChanged значение InArgs._OnCommandSelectionChanged
30 Вызывает ReconstructCommandTree()
33 Вызывает SAssignNew(TreeViewPtr,STreeView<TSharedPtr<FCommandTreeNode>>) .AllowOverscroll(EAllowOverscroll::Yes) .TreeItemsSource(&CommandTree) .OnSelectionChanged_Lambda([this](TSharedPtr<FCommandTreeNode> Node, ESelectInfo::Type) { if (!Node.IsValid()) { Selection=nullptr; OnCommandSelectionChanged.ExecuteIfBound(nullptr); return; } if (!Node->bIsCategory) { Selection=Node->Class; OnCommandSelectionChanged.ExecuteIfBound(Node->Class); } else { Selection=nullptr; OnCommandSelectionChanged.ExecuteIfBound(nullptr); } }) .OnContextMenuOpening(FOnContextMenuOpening::CreateLambda([this]() { if (Selection!=nullptr) { return SNew(STextBlock).Text(FText::FromString(Selection->GetFullName())); } return SNew(STextBlock).Text(FText::FromString("Nullptr")); })) .OnSetExpansionRecursive(this, &SCommandPickMenuWidget::OnSetExpansionRecursive) .OnGenerateRow(STreeView<TSharedPtr<FCommandTreeNode>>::FOnGenerateRow::CreateLambda([](TSharedPtr<FCommandTreeNode> Node,const TSharedRef<STableViewBase>& OwnerTable) { TSharedPtr<STextBlock> TextBlock; if (Node.IsValid()) { if (Node->bIsCategory) { SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name)) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 9) ); } else { SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ToolTipText_Lambda([Node]() { UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject()); if (IsValid(Command)) { return FText::FromString(Command->Tooltip); }else { return FText::FromString("Tooltip not available"); } }) ; } } else { SAssignNew(TextBlock,STextBlock).Text(FText::FromString("Invalid node")); } return SNew(STableRow<TSharedPtr<FCommandTreeNode>>,OwnerTable).OnDragDetected(FOnDragDetected::CreateLambda([Node](const FGeometry& InGeometry, const FPointerEvent& InPointerEvent ) { if (Node->bIsCategory) { return FReply::Unhandled(); } return FReply::Handled().BeginDragDrop(FCommandDragDropOperation::New(Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject()))); })) [ TextBlock.ToSharedRef() ]; })) .OnGetChildren(STreeView<TSharedPtr<FCommandTreeNode>>::FOnGetChildren::CreateLambda([this](TSharedPtr<FCommandTreeNode> ParentNode,TArray<TSharedPtr<FCommandTreeNode>>& Children) { Children=ParentNode->FilteredChildren; }))
129 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SSearchBox) .OnTextChanged(FOnTextChanged::CreateLambda([this](const FText& Text) { this->UpdateFilteredTreeNodes(Text.ToString()); })) ] +SVerticalBox::Slot() [ TreeViewPtr.ToSharedRef() ] ]
149 Вызывает UpdateFilteredTreeNodes("")
```

<a id="sym-352020"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 37 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0102(TSharedPtr<FCommandTreeNode> Node, ESelectInfo::Type)
```

Лямбда AST · строки 37–57

```
36 Захват лямбды — [this]
38 Если (!Node.IsValid())
40   Записывает в Selection значение nullptr
41   Вызывает OnCommandSelectionChanged.ExecuteIfBound(nullptr)
42   Завершает вызов без значения
44 Если (!Node->bIsCategory)
46   Записывает в Selection значение Node->Class
48   Вызывает OnCommandSelectionChanged.ExecuteIfBound(Node->Class)
52 Иначе
54   Записывает в Selection значение nullptr
55   Вызывает OnCommandSelectionChanged.ExecuteIfBound(nullptr)
```

<a id="sym-352021"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 59 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0202()
```

Лямбда AST · строки 59–66

```
58 Захват лямбды — [this]
60 Если (Selection!=nullptr)
62   Возвращает SNew(STextBlock).Text(FText::FromString(Selection->GetFullName()))
64 Возвращает SNew(STextBlock).Text(FText::FromString("Nullptr"))
```

<a id="sym-352022"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 69 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302(TSharedPtr<FCommandTreeNode> Node,const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 69–119

```
68 Захват лямбды — []
70 Объявляет — TSharedPtr<STextBlock> TextBlock;
71 Если (Node.IsValid())
73   Если (Node->bIsCategory)
75     Вызывает SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name)) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 9) )
78   Иначе
80     Вызывает SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ToolTipText_Lambda([Node]() { UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject()); if (IsValid(Command)) { return FText::FromString(Command->Tooltip); }else { return FText::FromString("Tooltip not available"); } })
102 Иначе
104   Вызывает SAssignNew(TextBlock,STextBlock).Text(FText::FromString("Invalid node"))
108 Возвращает SNew(STableRow<TSharedPtr<FCommandTreeNode>>,OwnerTable).OnDragDetected(FOnDragDetected::CreateLambda([Node](const FGeometry& InGeometry, const FPointerEvent& InPointerEvent ) { if (Node->bIsCategory) { return FReply::Unhandled(); } return FReply::Handled().BeginDragDrop(FCommandDragDropOperation::New(Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject()))); })) [ TextBlock.ToSharedRef() ]
```

<a id="sym-352023"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302::__anonbdbaf6ce0402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 83 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302::__anonbdbaf6ce0402()
```

Лямбда AST · строки 83–93

```
82 Захват лямбды — [Node]
84 Объявляет — UUTBBaseCommand* Command=Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject());
85 Если (IsValid(Command))
87   Возвращает FText::FromString(Command->Tooltip)
88 Иначе
90   Возвращает FText::FromString("Tooltip not available")
```

<a id="sym-352024"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302::__anonbdbaf6ce0502

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 109 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0302::__anonbdbaf6ce0502(const FGeometry& InGeometry, const FPointerEvent& InPointerEvent )
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — [Node]
110 Если (Node->bIsCategory)
112   Возвращает FReply::Unhandled()
114 Возвращает FReply::Handled().BeginDragDrop(FCommandDragDropOperation::New(Cast<UUTBBaseCommand>(Node->Class->GetDefaultObject())))
```

<a id="sym-352025"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0602

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 121 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0602(TSharedPtr<FCommandTreeNode> ParentNode,TArray<TSharedPtr<FCommandTreeNode>>& Children)
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [this]
124 Записывает в Children значение ParentNode->FilteredChildren
```

<a id="sym-352026"></a>

## SCommandPickMenuWidget::Construct::__anonbdbaf6ce0702

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 139 · function

```
SCommandPickMenuWidget::Construct::__anonbdbaf6ce0702(const FText& Text)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [this]
140 Вызывает this->UpdateFilteredTreeNodes(Text.ToString())
```

<a id="sym-352027"></a>

## SCommandPickMenuWidget::ReconstructCommandTree

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 152 · function

```
void SCommandPickMenuWidget::ReconstructCommandTree()
```

AST · строки 152–242

```
154 Вызывает CommandTree.Empty()
155 Вызывает CommandTreeAllNodes.Empty()
156 Вызывает LeafsWithParentHierarchy.Empty()
162 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
163 Объявляет — FARFilter Filter;
164 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
165 Записывает в Filter.bRecursivePaths значение true
166 Записывает в Filter.bRecursiveClasses значение true
167 Записывает в Filter.ClassPaths значение {UUTBEditorBlueprint::StaticClass()->GetClassPathName()}
168 Объявляет — TArray<FAssetData> CommandBlueprintAssetDatas;
169 Вызывает AssetRegistry.GetAssets(Filter,CommandBlueprintAssetDatas)
170 Перебор — for (FAssetData AssetData:CommandBlueprintAssetDatas)
172   Вызывает AssetData.GetAsset()
174 Объявляет — TArray<UClass*> Classes;
175 Цикл — for( TObjectIterator<UClass> It ; It ; ++It )
177   Объявляет — UClass* CurrentClass=*It;
178   Если (CurrentClass->IsChildOf(UUTBBaseCommand::StaticClass()))
180     Если (CurrentClass->GetName().StartsWith(TEXT("SKEL_")) || CurrentClass->GetName().StartsWith(TEXT("REINST_")))
182       Переходит к следующей итерации — continue;
184     Если ( (CurrentClass)!= UUTBBaseCommand::StaticClass() && (CurrentClass)!=UUTBEditorBlueprint::StaticClass() && (CurrentClass)!=UUserToolBoxBaseBlueprint::StaticClass() && !CurrentClass->HasAnyClassFlags(EClassFlags::CLASS_Abstract))
186       Вызывает Classes.Add(*It)
192 Объявляет — TMap<FString,TArray<UClass*>> UClassSortedByCategory;
194 Перебор — for(UClass* Class:Classes)
196   Вызывает UClassSortedByCategory.FindOrAdd(Cast<UUTBBaseCommand>(Class->GetDefaultObject())->Category).Add(Class)
200 Перебор — for (TTuple<FString,TArray<UClass*>> Category:UClassSortedByCategory)
202   Объявляет — FString CategoryFullName=Category.Key;
203   Если (CategoryFullName.IsEmpty())
205     Записывает в CategoryFullName значение "Uncategorized"
207   Объявляет — TArray<FString> CategoriesSplit;
208   Вызывает CategoryFullName.ParseIntoArray(CategoriesSplit,TEXT("|"),1)
209   Объявляет — TArray<TSharedPtr<FCommandTreeNode>>* CurrentArray=&CommandTree;
210   Объявляет — TArray<TSharedPtr<FCommandTreeNode>> HierarchyHistory;
211   Цикл с условием — while (!CategoriesSplit.IsEmpty())
213     Объявляет — TSharedPtr<FCommandTreeNode>* CurrentNode= CurrentArray->FindByPredicate([&CategoriesSplit](TSharedPtr<FCommandTreeNode> Node) { return CategoriesSplit[0].Compare(Node->Name)==0; });
217     Если (CurrentNode==nullptr)
219       Объявляет — TSharedPtr<FCommandTreeNode> NewNode=CurrentArray->Add_GetRef(MakeShared<FCommandTreeNode>());
220       Записывает в NewNode->bIsCategory значение true
221       Записывает в NewNode->Name значение CategoriesSplit[0]
222       Записывает в CurrentNode значение &NewNode
223       Вызывает HierarchyHistory.Add(NewNode)
224       Вызывает CommandTreeAllNodes.Add(NewNode)
226     Вызывает HierarchyHistory.Add(*CurrentNode)
227     Записывает в CurrentArray значение &(*CurrentNode)->Children
228     Вызывает CategoriesSplit.RemoveAt(0)
230   Перебор — for (UClass* Class:Category.Value)
232     Объявляет — TSharedPtr<FCommandTreeNode> NewNode=CurrentArray->Add_GetRef(MakeShared<FCommandTreeNode>());
233     Записывает в NewNode->Name значение Class->GetDisplayNameText().ToString()
234     Записывает в NewNode->bIsCategory значение false
235     Записывает в NewNode->Class значение Class
236     Вызывает LeafsWithParentHierarchy.Add(NewNode,HierarchyHistory)
237     Вызывает CommandTreeAllNodes.Add(NewNode)
```

<a id="sym-352028"></a>

## SCommandPickMenuWidget::ReconstructCommandTree::__anonbdbaf6ce0802

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 214 · function

```
SCommandPickMenuWidget::ReconstructCommandTree::__anonbdbaf6ce0802(TSharedPtr<FCommandTreeNode> Node)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&CategoriesSplit]
215 Возвращает CategoriesSplit[0].Compare(Node->Name)==0
```

<a id="sym-352029"></a>

## SCommandPickMenuWidget::UpdateFilteredTreeNodes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 244 · function

```
void SCommandPickMenuWidget::UpdateFilteredTreeNodes(FString Text)
```

AST · строки 244–277

```
248 Объявляет — TArray<TSharedPtr<FCommandTreeNode>> Leafs;
249 Вызывает LeafsWithParentHierarchy.GetKeys(Leafs)
250 Объявляет — TArray<TSharedPtr<FCommandTreeNode>> FilteredLeafs;
251 Записывает в FilteredLeafs значение Leafs.FilterByPredicate([Text](const TSharedPtr<FCommandTreeNode>& Object) { return Cast<UUTBBaseCommand>(Object->Class->GetDefaultObject())->Name.Contains(Text) || Text.IsEmpty(); })
256 Объявляет — TSet<TSharedPtr<FCommandTreeNode>> FilteredNodes;
257 Перебор — for (TSharedPtr<FCommandTreeNode> FilteredLeaf:FilteredLeafs)
259   Вызывает FilteredNodes.Append(LeafsWithParentHierarchy.FindChecked(FilteredLeaf))
262 Перебор — for (TSharedPtr<FCommandTreeNode> FilteredNode:CommandTreeAllNodes)
264   Вызывает FilteredNode->FilteredChildren.Empty()
265   Перебор — for (TSharedPtr<FCommandTreeNode> Child:FilteredNode->Children)
267     Если (FilteredNodes.Contains(Child) || FilteredLeafs.Contains(Child))
269       Вызывает FilteredNode->FilteredChildren.Add(Child)
272   Вызывает TreeViewPtr->SetItemExpansion(FilteredNode,FilteredNode->FilteredChildren.Num()>0)
276 Вызывает TreeViewPtr->RequestTreeRefresh()
```

<a id="sym-352030"></a>

## SCommandPickMenuWidget::UpdateFilteredTreeNodes::__anonbdbaf6ce0902

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 252 · function

```
SCommandPickMenuWidget::UpdateFilteredTreeNodes::__anonbdbaf6ce0902(const TSharedPtr<FCommandTreeNode>& Object)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [Text]
253 Возвращает Cast<UUTBBaseCommand>(Object->Class->GetDefaultObject())->Name.Contains(Text) || Text.IsEmpty()
```

<a id="sym-352031"></a>

## SCommandPickMenuWidget::OnSetExpansionRecursive

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandPickMenu.cpp, строка 278 · function

```
void SCommandPickMenuWidget::OnSetExpansionRecursive(TSharedPtr<FCommandTreeNode> InTreeNode,bool bInIsItemExpanded)
```

AST · строки 278–289

```
280 Если (InTreeNode.IsValid() && InTreeNode->Children.Num())
282   Вызывает TreeViewPtr->SetItemExpansion(InTreeNode, bInIsItemExpanded)
284   Перебор — for (TSharedPtr<FCommandTreeNode> Child : InTreeNode->Children)
286     Вызывает OnSetExpansionRecursive(Child, bInIsItemExpanded)
```

<a id="sym-352032"></a>

## SCommandDetailsView::SCommandDetailsView

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsDetailsView.cpp, строка 12 · function

```
SCommandDetailsView::SCommandDetailsView()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-352033"></a>

## SCommandDetailsView::~SCommandDetailsView

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsDetailsView.cpp, строка 16 · function

```
SCommandDetailsView::~SCommandDetailsView()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-352034"></a>

## SCommandDetailsView::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsDetailsView.cpp, строка 20 · function

```
void SCommandDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 20–53

```
22 Записывает в Command значение InArgs._Command.Get()
23 Записывает в OnObjectPropertyModified значение InArgs._OnObjectPropertyModified
24 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Объявляет — FDetailsViewArgs Args;
26 Записывает в Args.bAllowSearch значение true
27 Записывает в Args.bShowOptions значение true
28 Записывает в Args.bHideSelectionTip значение true
29 Записывает в Args.bShowKeyablePropertiesOption значение false
30 Записывает в Args.bShowObjectLabel значение false
31 Записывает в Args.bUpdatesFromSelection значение false
33 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
34 Записывает в CommandDetailsView значение PropertyEditorModule.CreateDetailView(Args)
35 Вызывает CommandDetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& PropertyAndParent) { TArray<FName> PropertyNameToHide; PropertyNameToHide.Add(GET_MEMBER_NAME_CHECKED(UUTBBaseCommand,Category)); return !PropertyNameToHide.Contains(PropertyAndParent.Property.GetFName()); }))
41 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CommandDetailsView.ToSharedRef() ] ]
```

<a id="sym-352035"></a>

## SCommandDetailsView::Construct::__anon2bc5d83b0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsDetailsView.cpp, строка 36 · function

```
SCommandDetailsView::Construct::__anon2bc5d83b0102(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 36–40

```
35 Захват лямбды — []
37 Объявляет — TArray<FName> PropertyNameToHide;
38 Вызывает PropertyNameToHide.Add(GET_MEMBER_NAME_CHECKED(UUTBBaseCommand,Category))
39 Возвращает !PropertyNameToHide.Contains(PropertyAndParent.Property.GetFName())
```

<a id="sym-352036"></a>

## SCommandDetailsView::SetObject

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsDetailsView.cpp, строка 55 · function

```
void SCommandDetailsView::SetObject(UUTBBaseCommand * InCommand)
```

AST · строки 55–60

```
58 Вызывает CommandDetailsView->SetObject(InCommand)
59 Записывает в Command значение InCommand
```

<a id="sym-352037"></a>

## SButtonCommandWidget::SButtonCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 21 · function

```
SButtonCommandWidget::SButtonCommandWidget()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-352038"></a>

## SButtonCommandWidget::~SButtonCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 25 · function

```
SButtonCommandWidget::~SButtonCommandWidget()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-352039"></a>

## SButtonCommandWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 29 · function

```
void SButtonCommandWidget::Construct(const FArguments & InArgs)
```

AST · строки 29–37

```
31 Записывает в Command значение InArgs._Command.Get()
32 Объявляет — SButton::FArguments ButtonArgs;
33 Записывает в ButtonArgs._OnClicked значение InArgs._OnClicked
34 Записывает в ButtonArgs._Content значение InArgs._Content
35 Вызывает SButton::Construct(ButtonArgs)
```

<a id="sym-352040"></a>

## SButtonCommandWidget::OnDragDetected

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 39 · function

```
FReply SButtonCommandWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 39–43

```
42 Возвращает FReply::Handled().BeginDragDrop(FCommandDragDropOperation::New(Command.Get()))
```

<a id="sym-352041"></a>

## SButtonCommandWidget::OnMouseButtonDown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 45 · function

```
FReply SButtonCommandWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 45–53

```
47 Если (MouseEvent.GetPressedButtons().Contains(EKeys::RightMouseButton))
49   Вызывает UE_LOGF(LogTemp, Display, "test")
50   Возвращает FReply::Handled()
52 Возвращает SButton::OnMouseButtonDown(MyGeometry, MouseEvent).DetectDrag(SharedThis(this),EKeys::LeftMouseButton)
```

<a id="sym-352042"></a>

## SCommandWidget::SCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 56 · function

```
SCommandWidget::SCommandWidget()
```

AST · строки 56–58

```
56 Инициализирует — :IndexInSection(-1)
57 Пустое тело функции.
```

<a id="sym-352043"></a>

## SCommandWidget::~SCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 60 · function

```
SCommandWidget::~SCommandWidget()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-352044"></a>

## SCommandWidget::OnDragDetected

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 65 · function

```
FReply SCommandWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 65–68

```
67 Возвращает FReply::Handled().BeginDragDrop(FCommandDragDropOperation::New(Command.Get()))
```

<a id="sym-352045"></a>

## SCommandWidget::OnMouseButtonDown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 70 · function

```
FReply SCommandWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 70–77

```
72 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
74   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
76 Возвращает FReply::Unhandled()
```

<a id="sym-352046"></a>

## SCommandWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 79 · function

```
void SCommandWidget::Construct(const FArguments & InArgs)
```

AST · строки 79–100

```
81 Записывает в Command значение InArgs._Command.Get()
82 Записывает в OnTabChanged значение InArgs._OnTabChanged
83 Записывает в OnCommandChanged значение InArgs._OnCommandChanged
84 Записывает в OnCommandSelected значение InArgs._OnCommandSelected
85 Записывает в OnCommandDeleted значение InArgs._OnCommandDeleted
86 Записывает в OnDropCommand значение InArgs._OnDropCommand
87 Записывает в IndexInSection значение InArgs._IndexInSection.Get()
88 Записывает в SectionName значение InArgs._SectionName.Get()
89 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
90 Записывает в Editor значение InArgs._Editor.Get()
92 Вызывает OnContextMenuOpening.BindRaw(this,&SCommandWidget::CreateContextMenu)
94 Если (IsValid(Command.Get()) && Command->GetClass()->ClassGeneratedBy!=nullptr)
96   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &SCommandWidget::OnObjectsReplacedCallback)
99 Вызывает RebuildWidget()
```

<a id="sym-352047"></a>

## SCommandWidget::OnObjectsReplacedCallback

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 102 · function

```
void SCommandWidget::OnObjectsReplacedCallback(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 102–116

```
104 Объявляет — UUTBBaseCommand* CommandPtr=Command.Get(true);
105 Объявляет — UObject*const * ReplacementPtrPtr=ReplacementMap.Find(CommandPtr);
107 Если (ReplacementPtrPtr!=nullptr)
109   Объявляет — UUTBBaseCommand* ReplacementPtr=Cast<UUTBBaseCommand>(*ReplacementPtrPtr);
110   Если (IsValid(ReplacementPtr))
112     Записывает в Command значение ReplacementPtr
```

<a id="sym-352048"></a>

## SCommandWidget::RebuildWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 118 · function

```
void SCommandWidget::RebuildWidget()
```

AST · строки 118–235

```
120 Если (!Command.IsValid())
122   Завершает вызов без значения
124 Объявляет — TSharedPtr<SWidget> IconWidget;
125 Если (Command->IconPath.IsEmpty())
127   Записывает в IconWidget значение SNew(SVerticalBox)
129 Иначе
131   Записывает в IconWidget значение SNew(SImage) .Image(FUserToolBoxStyle::Get().GetBrush(FName(Command->IconPath)))
136 Операция — this->ChildSlot [ SNew(SBox) .HeightOverride(125) .WidthOverride(250) .Padding(10) [ SNew(SDropTarget) .OnAllowDrop(SDropTarget::FVerifyDrag::CreateLambda([](TSharedPtr<FDragDropOperation> Operation) { return Operation->IsOfType<FCommandDragDropOperation>(); })) .OnDropped(FOnDrop::CreateLambda([this](const FGeometry& Geometry,const FDragDropEvent& Event) { if ( Event.GetOperation() && Event.GetOperation()->IsOfType<FCommandDragDropOperation>()) { OnDropCommand.ExecuteIfBound(Event.GetOperationAs<FCommandDragDropOperation>()->Command.Get(),SectionName,IndexInSection); } return FReply::Handled().EndDragDrop(); })) [ SNew(SButtonCommandWidget) .Command(Command.Get()) .OnClicked_Lambda([this]() { OnCommandSelected.ExecuteIfBound(this->Command.Get()); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNullWidget::NullWidget ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ IconWidget.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TAttribute<FText>::Create([this]() { return FText::FromString(Command->Name); })) ] +SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNullWidget::NullWidget ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SButton) .OnClicked_Lambda([this]() { bool ret=this->OnCommandDeleted.ExecuteIfBound(this->Command.Get()); return FReply::Handled(); }) [ SNew(SImage) .Image( FAppStyle::GetBrush("Icons.Delete") ) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SNullWidget::NullWidget ] ] ] ] ] ]
```

<a id="sym-352049"></a>

## SCommandWidget::RebuildWidget::__anon852b627e0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 146 · function

```
SCommandWidget::RebuildWidget::__anon852b627e0102(TSharedPtr<FDragDropOperation> Operation)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — []
148 Возвращает Operation->IsOfType<FCommandDragDropOperation>()
```

<a id="sym-352050"></a>

## SCommandWidget::RebuildWidget::__anon852b627e0202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 151 · function

```
SCommandWidget::RebuildWidget::__anon852b627e0202(const FGeometry& Geometry,const FDragDropEvent& Event)
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [this]
152 Если ( Event.GetOperation() && Event.GetOperation()->IsOfType<FCommandDragDropOperation>())
154   Вызывает OnDropCommand.ExecuteIfBound(Event.GetOperationAs<FCommandDragDropOperation>()->Command.Get(),SectionName,IndexInSection)
156 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-352051"></a>

## SCommandWidget::RebuildWidget::__anon852b627e0302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 163 · function

```
SCommandWidget::RebuildWidget::__anon852b627e0302()
```

Лямбда AST · строки 163–167

```
162 Захват лямбды — [this]
165 Вызывает OnCommandSelected.ExecuteIfBound(this->Command.Get())
166 Возвращает FReply::Handled()
```

<a id="sym-352052"></a>

## SCommandWidget::RebuildWidget::__anon852b627e0402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 193 · function

```
SCommandWidget::RebuildWidget::__anon852b627e0402()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Возвращает FText::FromString(Command->Name)
```

<a id="sym-352053"></a>

## SCommandWidget::RebuildWidget::__anon852b627e0502

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 216 · function

```
SCommandWidget::RebuildWidget::__anon852b627e0502()
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this]
217 Объявляет — bool ret=this->OnCommandDeleted.ExecuteIfBound(this->Command.Get());
218 Возвращает FReply::Handled()
```

<a id="sym-352054"></a>

## SCommandWidget::RegisterContextMenu

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 238 · function

```
void SCommandWidget::RegisterContextMenu()
```

AST · строки 238–317

```
240 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
242 Если (!ToolMenus->IsMenuRegistered(DefaultContextBaseMenuName))
244   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(DefaultContextBaseMenuName);
246   Объявляет — TWeakPtr<FUTBTabEditor> EditorPtr=Editor;
247   Вызывает Menu->AddDynamicSection("Copy/Move Section", FNewToolMenuDelegate::CreateLambda([EditorPtr](UToolMenu* InMenu) { UUTBBaseCommand* CurrentCommand=InMenu->Context.FindContext<UUTBBaseCommand>(); if (!IsValid(CurrentCommand)) { return; } IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get(); FARFilter Filter; Filter.bIncludeOnlyOnDiskAssets = false; Filter.ClassPaths = {UUserToolBoxBaseTab::StaticClass()->GetClassPathName()}; Filter.bRecursivePaths = true; Filter.bRecursiveClasses = true; TArray<FAssetData> AssetDatas; AssetRegistry.GetAssets(Filter,AssetDatas); FToolMenuSection& Section = InMenu->AddSection("Copy/Move Section2", NSLOCTEXT("UserToolbox","CommandContextMenu", "Copy/Move")); Section.AddMenuEntry("Duplicate", NSLOCTEXT("UserToolbox","Duplicate Command", "Duplicate"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand]() { CurrentCommand->CopyCommand(CurrentCommand->GetOuter()); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(Cast<UUserToolBoxBaseTab>(CurrentCommand->GetOuter()->GetOuter())); TabEditor->UpdateCurrentSection(); } }))); Section.AddSubMenu( "Copy", NSLOCTEXT("UserToolbox","Copy","Copy To ..."), NSLOCTEXT("UserToolbox","CopyTooltip","Copy a command in another user toolbox tab"), FNewMenuDelegate::CreateLambda([EditorPtr,CurrentCommand, AssetDatas](FMenuBuilder& MenuBuilder) { for (FAssetData AssetData:AssetDatas) { MenuBuilder.AddSubMenu(FText::FromName(AssetData.AssetName),FText(), FNewMenuDelegate::CreateLambda([EditorPtr,CurrentCommand,AssetData](FMenuBuilder& MenuBuilder) { UUserToolBoxBaseTab* CurrentTab=Cast<UUserToolBoxBaseTab>(AssetData.GetAsset()); if (IsValid(CurrentTab)) { TArray<UUTBTabSection*> Sections=CurrentTab->GetSections(); Sections.Add(CurrentTab->GetPlaceHolderSection()); for (UUTBTabSection* TabSection:Sections) { MenuBuilder.AddMenuEntry(FText::FromString(TabSection->SectionName), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand,TabSection,CurrentTab]() { CurrentCommand->CopyCommand(TabSection); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(CurrentTab); TabEditor->UpdateCurrentSection(); } }))); } } }) ); } })); }))
```

<a id="sym-352055"></a>

## SCommandWidget::RegisterContextMenu::__anon852b627e0602

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 248 · function

```
SCommandWidget::RegisterContextMenu::__anon852b627e0602(UToolMenu* InMenu)
```

Лямбда AST · строки 248–315

```
247 Захват лямбды — [EditorPtr]
249 Объявляет — UUTBBaseCommand* CurrentCommand=InMenu->Context.FindContext<UUTBBaseCommand>();
250 Если (!IsValid(CurrentCommand))
252   Завершает вызов без значения
254 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
255 Объявляет — FARFilter Filter;
256 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
257 Записывает в Filter.ClassPaths значение {UUserToolBoxBaseTab::StaticClass()->GetClassPathName()}
258 Записывает в Filter.bRecursivePaths значение true
259 Записывает в Filter.bRecursiveClasses значение true
260 Объявляет — TArray<FAssetData> AssetDatas;
261 Вызывает AssetRegistry.GetAssets(Filter,AssetDatas)
262 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Copy/Move Section2", NSLOCTEXT("UserToolbox","CommandContextMenu", "Copy/Move"));
263 Вызывает Section.AddMenuEntry("Duplicate", NSLOCTEXT("UserToolbox","Duplicate Command", "Duplicate"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand]() { CurrentCommand->CopyCommand(CurrentCommand->GetOuter()); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(Cast<UUserToolBoxBaseTab>(CurrentCommand->GetOuter()->GetOuter())); TabEditor->UpdateCurrentSection(); } })))
276 Вызывает Section.AddSubMenu( "Copy", NSLOCTEXT("UserToolbox","Copy","Copy To ..."), NSLOCTEXT("UserToolbox","CopyTooltip","Copy a command in another user toolbox tab"), FNewMenuDelegate::CreateLambda([EditorPtr,CurrentCommand, AssetDatas](FMenuBuilder& MenuBuilder) { for (FAssetData AssetData:AssetDatas) { MenuBuilder.AddSubMenu(FText::FromName(AssetData.AssetName),FText(), FNewMenuDelegate::CreateLambda([EditorPtr,CurrentCommand,AssetData](FMenuBuilder& MenuBuilder) { UUserToolBoxBaseTab* CurrentTab=Cast<UUserToolBoxBaseTab>(AssetData.GetAsset()); if (IsValid(CurrentTab)) { TArray<UUTBTabSection*> Sections=CurrentTab->GetSections(); Sections.Add(CurrentTab->GetPlaceHolderSection()); for (UUTBTabSection* TabSection:Sections) { MenuBuilder.AddMenuEntry(FText::FromString(TabSection->SectionName), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand,TabSection,CurrentTab]() { CurrentCommand->CopyCommand(TabSection); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(CurrentTab); TabEditor->UpdateCurrentSection(); } }))); } } }) ); } }))
```

<a id="sym-352056"></a>

## SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0702

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 265 · function

```
SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0702()
```

Лямбда AST · строки 265–274

```
264 Захват лямбды — [EditorPtr,CurrentCommand]
266 Вызывает CurrentCommand->CopyCommand(CurrentCommand->GetOuter())
267 Если (EditorPtr.IsValid())
269   Объявляет — TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin();
270   Вызывает TabEditor->NotifyTabHasChanged(Cast<UUserToolBoxBaseTab>(CurrentCommand->GetOuter()->GetOuter()))
271   Вызывает TabEditor->UpdateCurrentSection()
```

<a id="sym-352057"></a>

## SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 281 · function

```
SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 281–314

```
280 Захват лямбды — [EditorPtr,CurrentCommand, AssetDatas]
282 Перебор — for (FAssetData AssetData:AssetDatas)
285   Вызывает MenuBuilder.AddSubMenu(FText::FromName(AssetData.AssetName),FText(), FNewMenuDelegate::CreateLambda([EditorPtr,CurrentCommand,AssetData](FMenuBuilder& MenuBuilder) { UUserToolBoxBaseTab* CurrentTab=Cast<UUserToolBoxBaseTab>(AssetData.GetAsset()); if (IsValid(CurrentTab)) { TArray<UUTBTabSection*> Sections=CurrentTab->GetSections(); Sections.Add(CurrentTab->GetPlaceHolderSection()); for (UUTBTabSection* TabSection:Sections) { MenuBuilder.AddMenuEntry(FText::FromString(TabSection->SectionName), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand,TabSection,CurrentTab]() { CurrentCommand->CopyCommand(TabSection); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(CurrentTab); TabEditor->UpdateCurrentSection(); } }))); } } }) )
```

<a id="sym-352058"></a>

## SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802::__anon852b627e0902

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 287 · function

```
SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802::__anon852b627e0902(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 287–310

```
286 Захват лямбды — [EditorPtr,CurrentCommand,AssetData]
288 Объявляет — UUserToolBoxBaseTab* CurrentTab=Cast<UUserToolBoxBaseTab>(AssetData.GetAsset());
289 Если (IsValid(CurrentTab))
291   Объявляет — TArray<UUTBTabSection*> Sections=CurrentTab->GetSections();
292   Вызывает Sections.Add(CurrentTab->GetPlaceHolderSection())
293   Перебор — for (UUTBTabSection* TabSection:Sections)
295     Вызывает MenuBuilder.AddMenuEntry(FText::FromString(TabSection->SectionName), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorPtr,CurrentCommand,TabSection,CurrentTab]() { CurrentCommand->CopyCommand(TabSection); if (EditorPtr.IsValid()) { TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin(); TabEditor->NotifyTabHasChanged(CurrentTab); TabEditor->UpdateCurrentSection(); } })))
```

<a id="sym-352059"></a>

## SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802::__anon852b627e0902::__anon852b627e0a02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 297 · function

```
SCommandWidget::RegisterContextMenu::__anon852b627e0602::__anon852b627e0802::__anon852b627e0902::__anon852b627e0a02()
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [EditorPtr,CurrentCommand,TabSection,CurrentTab]
298 Вызывает CurrentCommand->CopyCommand(TabSection)
299 Если (EditorPtr.IsValid())
301   Объявляет — TSharedPtr<FUTBTabEditor> TabEditor=EditorPtr.Pin();
302   Вызывает TabEditor->NotifyTabHasChanged(CurrentTab)
303   Вызывает TabEditor->UpdateCurrentSection()
```

<a id="sym-352060"></a>

## SCommandWidget::CreateContextMenu

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 318 · function

```
TSharedPtr<SWidget> SCommandWidget::CreateContextMenu()
```

AST · строки 318–333

```
320 Вызывает RegisterContextMenu()
321 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
322 Объявляет — FToolMenuContext NewContext(Command.Get());
323 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(DefaultContextBaseMenuName,NewContext);
324 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
326   Если (Section.Blocks.Num() > 0)
328     Возвращает ToolMenus->GenerateWidget(Menu)
332 Возвращает nullptr
```

<a id="sym-352061"></a>

## SCommandWidget::OnMouseButtonUp

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/SCommandWithOptionsWidget.cpp, строка 334 · function

```
FReply SCommandWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 334–355

```
336 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnContextMenuOpening.IsBound() )
338   Вызывает UE_LOGF(LogTemp,Display,"MouseUp")
339   Объявляет — TSharedPtr<SWidget> ContextMenu = OnContextMenuOpening.Execute();
340   Если ( ContextMenu )
342     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() ? *MouseEvent.GetEventPath() : FWidgetPath();
343     Вызывает UE_LOGF(LogTemp,Display,"Pushing Menu")
344     Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, ContextMenu.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
351     Возвращает FReply::Handled()
354 Возвращает FReply::Unhandled()
```

<a id="sym-352062"></a>

## FUTBEditorCommands::FUTBEditorCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.cpp, строка 7 · function

```
FUTBEditorCommands::FUTBEditorCommands()
```

AST · строки 7–17

```
8 Инициализирует — : TCommands<FUTBEditorCommands> ( TEXT("UsertoolboxEditor"), LOCTEXT("RemoteControl", "Remote Control API"), NAME_None, FAppStyle::GetAppStyleSetName() )
16 Пустое тело функции.
```

<a id="sym-352063"></a>

## FUTBEditorCommands::~FUTBEditorCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.cpp, строка 19 · function

```
FUTBEditorCommands::~FUTBEditorCommands()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-352064"></a>

## FUTBEditorCommands::RegisterCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.cpp, строка 23 · function

```
void FUTBEditorCommands::RegisterCommands()
```

AST · строки 23–29

```
26 Вызывает UI_COMMAND(RenameSection, "Rename", "Rename the selected  section.", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
```

<a id="sym-352065"></a>

## FUTBEditorCommands::FUTBEditorCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.h, строка 13 · prototype

```
FUTBEditorCommands::FUTBEditorCommands()
```

[Разбор связанной реализации](symbols-0353.md#sym-352062)

<a id="sym-352066"></a>

## FUTBEditorCommands::~FUTBEditorCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.h, строка 14 · prototype

```
FUTBEditorCommands::~FUTBEditorCommands()
```

[Разбор связанной реализации](symbols-0353.md#sym-352063)

<a id="sym-352067"></a>

## FUTBEditorCommands::RegisterCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBEditorCommands.h, строка 18 · prototype

```
void FUTBEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0353.md#sym-352064)

<a id="sym-352068"></a>

## FSectionDragDrop::FSectionDragDrop

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 44 · function

```
FSectionDragDrop::FSectionDragDrop(TSharedPtr<SWidget> InWidget,const FString & SectionName)
```

AST · строки 44–48

```
45 Инициализирует — : SectionName(SectionName)
46 Пустое тело функции.
```

<a id="sym-352069"></a>

## FSectionDragDrop::GetSectionName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 51 · function

```
FString FSectionDragDrop::GetSectionName() const
```

AST · строки 51–54

```
53 Возвращает SectionName
```

<a id="sym-352070"></a>

## FSectionDragDrop::OnDrop

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 56 · function

```
void FSectionDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

Передаёт управление FDecoratedDragDropOp::OnDrop с аргументами bDropWasHandled, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-352071"></a>

## SSectionDragHandle::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 72 · function

```
SSectionDragHandle::SLATE_BEGIN_ARGS(SSectionDragHandle)
```

AST · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-352072"></a>

## SSectionDragHandle::SLATE_ARGUMENT

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 74 · function

```
SSectionDragHandle::SLATE_ARGUMENT(TSharedPtr<SWidget>,Widget)
```

Границы Ctags · строки 74–98

```
79 Записывает в Widget значение InArgs._Widget
80 Записывает в SectionName значение _SectionName
81 Операция — ChildSlot [ SNew(SBox) .WidthOverride(25.0f) .Visibility(SectionName!=UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()?EVisibility::Visible:EVisibility::Collapsed) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] ]
```

<a id="sym-352073"></a>

## SSectionDragHandle::OnMouseButtonDown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 100 · function

```
FReply SSectionDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 100–103

```
102 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-352074"></a>

## SSectionDragHandle::OnDragDetected

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 105 · function

```
FReply SSectionDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 105–117

```
107 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
109   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = CreateDragDropOperation();
110   Если (DragDropOp.IsValid())
112     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
116 Возвращает FReply::Unhandled()
```

<a id="sym-352075"></a>

## SSectionDragHandle::CreateDragDropOperation

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 119 · function

```
TSharedPtr<FDragDropOperation> SSectionDragHandle::CreateDragDropOperation()
```

AST · строки 119–125

```
121 Объявляет — TSharedPtr<FSectionDragDrop> DragDropOperation = MakeShared<FSectionDragDrop>(Widget.Pin(), SectionName);
122 Вызывает DragDropOperation->Construct()
123 Возвращает DragDropOperation
```

<a id="sym-352076"></a>

## SSectionRowWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 137 · function

```
SSectionRowWidget::SLATE_BEGIN_ARGS(SSectionRowWidget)
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-352077"></a>

## SSectionRowWidget::SLATE_ARGUMENT

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 139 · function

```
SSectionRowWidget::SLATE_ARGUMENT(FString,SectionName)
```

Границы Ctags · строки 139–155

```
149 Если (InKeyEvent.GetKey()==EKeys::F2)
151   Вызывает EnableRenaming()
152   Возвращает FReply::Handled()
154 Возвращает FReply::Unhandled()
```

<a id="sym-352078"></a>

## SSectionRowWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 157 · function

```
void SSectionRowWidget::Construct(const FArguments & InArgs,FString _SectionName,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 157–203

```
159 Записывает в SectionName значение _SectionName
160 Вызывает STableRow<TSharedPtr<FString>>::Construct(STableRow<TSharedPtr<FString>>::FArguments().Content() [ SNew(SBorder) .Padding(0.f) .VAlign(VAlign_Fill) [ SNew(SBox) .HeightOverride(32.f) [ SNew(SDropTarget) .OnDropped(InArgs._OnDropped) .OnAllowDrop(InArgs._OnAllowDrop) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .Padding(0.f, 4.f) .AutoWidth() [ SNew(SSectionDragHandle,*SectionName) .Widget(SharedThis(this)) ] + SHorizontalBox::Slot() // Group name .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(6.f, 4.f) .AutoWidth() [ SAssignNew(EditableTextBlock,SInlineEditableTextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.BoldFont")) .Text(FText::FromString(*SectionName)) .OnTextCommitted(InArgs._OnTextCommitted) .IsReadOnly(false) ] ] ] ] ],InOwnerTableView)
```

<a id="sym-352079"></a>

## SSectionRowWidget::EnableRenaming

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 205 · function

```
void SSectionRowWidget::EnableRenaming()
```

AST · строки 205–212

```
207 Если (EditableTextBlock.IsValid())
209   Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-352080"></a>

## FCommandDragDropOperation::FCommandDragDropOperation

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 220 · function

```
FCommandDragDropOperation::FCommandDragDropOperation()
```

AST · строки 220–222

```
220 Инициализирует — :Command()
221 Пустое тело функции.
```

<a id="sym-352081"></a>

## FCommandDragDropOperation::~FCommandDragDropOperation

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 224 · function

```
FCommandDragDropOperation::~FCommandDragDropOperation()
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-352082"></a>

## FCommandDragDropOperation::New

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 228 · function

```
TSharedRef<FCommandDragDropOperation> FCommandDragDropOperation::New(UUTBBaseCommand * Command)
```

AST · строки 228–233

```
230 Объявляет — TSharedRef<FCommandDragDropOperation> NewOp=MakeShareable(new FCommandDragDropOperation());
231 Записывает в NewOp->Command значение Command
232 Возвращает NewOp
```

<a id="sym-352083"></a>

## FUTBTabEditor::FUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 235 · function

```
FUTBTabEditor::FUTBTabEditor()
```

AST · строки 235–238

```
236 Пустое тело функции.
```

<a id="sym-352084"></a>

## FUTBTabEditor::~FUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 240 · function

```
FUTBTabEditor::~FUTBTabEditor()
```

AST · строки 240–242

```
241 Пустое тело функции.
```

<a id="sym-352085"></a>

## FUTBTabEditor::GetWorldCentricTabColorScale

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 244 · function

```
FLinearColor FUTBTabEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-352086"></a>

## FUTBTabEditor::RegisterTabSpawners

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 249 · function

```
void FUTBTabEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 249–338

```
251 Вызывает IUTBTabEditor::RegisterTabSpawners(InTabManager)
252 Вызывает CreateOrRebuildUTBTabTabWidget()
253 Вызывает CreateOrRebuildUTBTabSectionTabWidget()
254 Записывает в UUTBTabDetailsTabWidget значение CreateUTBTabDetailsTabWidget()
255 Записывает в UUTBCommandTabWidget значение CreateUTBCommandTabWidget()
256 Записывает в UUTBCommandDetailsTabWidget значение CreateUTBCommandDetailsTabWidget()
258 Вызывает InTabManager->RegisterTabSpawner(UTBTabTabId,FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTab", "User Toolbox Tab") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabTabWidget.ToSharedRef() ] ]; })) .SetDisplayName(LOCTEXT("UserToolBoxTab","User Toolbox Tab"))
274 Вызывает InTabManager->RegisterTabSpawner(UTBTabSectionTabId,FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabSection", "Tab Section") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabSectionTabWidget.ToSharedRef() ] ]; })) .SetDisplayName(LOCTEXT("UserToolBoxTabSection","Tab Section"))
290 Вызывает InTabManager->RegisterTabSpawner(UTBTabDetailsTabId,FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabDetails", "Tab Details") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabDetailsTabWidget.ToSharedRef() ] ]; })) .SetDisplayName(LOCTEXT("UserToolBoxTabDetails","Tab Details"))
306 Вызывает InTabManager->RegisterTabSpawner(UTBCommandTabId,FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabCommandList", "Command List") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBCommandTabWidget.ToSharedRef() ] ]; })) .SetDisplayName(LOCTEXT("UserToolBoxTabCommandList","Command List"))
322 Вызывает InTabManager->RegisterTabSpawner(UTBCommandDetailsTabId,FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { return SNew(SDockTab) .Label( LOCTEXT("UserToolBoxCommandDetails", "Command Details") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBCommandDetailsTabWidget.ToSharedRef() ] ]; })) .SetDisplayName(LOCTEXT("UserToolBoxCommandDetails","Command Details"))
```

<a id="sym-352087"></a>

## FUTBTabEditor::RegisterTabSpawners::__anon345371490102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 259 · function

```
FUTBTabEditor::RegisterTabSpawners::__anon345371490102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 259–271

```
258 Захват лямбды — [this]
260 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTab", "User Toolbox Tab") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabTabWidget.ToSharedRef() ] ]
```

<a id="sym-352088"></a>

## FUTBTabEditor::RegisterTabSpawners::__anon345371490202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 275 · function

```
FUTBTabEditor::RegisterTabSpawners::__anon345371490202(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 275–287

```
274 Захват лямбды — [this]
276 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabSection", "Tab Section") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabSectionTabWidget.ToSharedRef() ] ]
```

<a id="sym-352089"></a>

## FUTBTabEditor::RegisterTabSpawners::__anon345371490302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 291 · function

```
FUTBTabEditor::RegisterTabSpawners::__anon345371490302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 291–303

```
290 Захват лямбды — [this]
292 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabDetails", "Tab Details") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBTabDetailsTabWidget.ToSharedRef() ] ]
```

<a id="sym-352090"></a>

## FUTBTabEditor::RegisterTabSpawners::__anon345371490402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 307 · function

```
FUTBTabEditor::RegisterTabSpawners::__anon345371490402(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 307–319

```
306 Захват лямбды — [this]
308 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserToolBoxTabCommandList", "Command List") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBCommandTabWidget.ToSharedRef() ] ]
```

<a id="sym-352091"></a>

## FUTBTabEditor::RegisterTabSpawners::__anon345371490502

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 323 · function

```
FUTBTabEditor::RegisterTabSpawners::__anon345371490502(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 323–335

```
322 Захват лямбды — [this]
324 Возвращает SNew(SDockTab) .Label( LOCTEXT("UserToolBoxCommandDetails", "Command Details") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ UUTBCommandDetailsTabWidget.ToSharedRef() ] ]
```

<a id="sym-352092"></a>

## FUTBTabEditor::UnregisterTabSpawners

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 340 · function

```
void FUTBTabEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 340–348

```
342 Вызывает IUTBTabEditor::UnregisterTabSpawners(InTabManager)
343 Вызывает InTabManager->UnregisterTabSpawner(UTBTabTabId)
344 Вызывает InTabManager->UnregisterTabSpawner(UTBTabSectionTabId)
345 Вызывает InTabManager->UnregisterTabSpawner(UTBTabDetailsTabId)
346 Вызывает InTabManager->UnregisterTabSpawner(UTBCommandTabId)
347 Вызывает InTabManager->UnregisterTabSpawner(UTBCommandDetailsTabId)
```

<a id="sym-352093"></a>

## FUTBTabEditor::GetToolkitFName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 350 · function

```
FName FUTBTabEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "UsertoolboxTabEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FName("UsertoolboxTabEditor")
```

<a id="sym-352094"></a>

## FUTBTabEditor::GetBaseToolkitName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 355 · function

```
FText FUTBTabEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "User Toolbox Tab Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает LOCTEXT( "AppLabel", "User Toolbox Tab Editor" )
```

<a id="sym-352095"></a>

## FUTBTabEditor::GetWorldCentricTabPrefix

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 360 · function

```
FString FUTBTabEditor::GetWorldCentricTabPrefix() const
```

AST · строки 360–363

```
362 Возвращает "UserToolboxTab"
```

<a id="sym-352096"></a>

## FUTBTabEditor::PostUndo

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 365 · function

```
void FUTBTabEditor::PostUndo(bool bSuccess)
```

Передаёт управление FEditorUndoClient::PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает FEditorUndoClient::PostUndo(bSuccess)
```

<a id="sym-352097"></a>

## FUTBTabEditor::PostRedo

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 370 · function

```
void FUTBTabEditor::PostRedo(bool bSuccess)
```

Передаёт управление FEditorUndoClient::PostRedo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает FEditorUndoClient::PostRedo(bSuccess)
```

<a id="sym-352098"></a>

## FUTBTabEditor::InitUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 375 · function

```
void FUTBTabEditor::InitUTBTabEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserToolBoxBaseTab * Tab)
```

AST · строки 375–421

```
377 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_UserToolBoxEditor_v1" ) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(UTBTabSectionTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->AddTab(UTBTabTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.66f) ->AddTab(UTBTabDetailsTabId, ETabState::OpenedTab) ->AddTab(UTBCommandTabId, ETabState::OpenedTab) ->SetForegroundTab(UTBCommandTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.33f) ->AddTab(UTBCommandDetailsTabId, ETabState::OpenedTab) ) );
412 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
413 Объявляет — const bool bCreateDefaultToolbar = true;
414 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, UTBTabEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Tab )
416 Вызывает RegenerateMenusAndToolbars()
419 Вызывает GEditor->RegisterForUndo(this)
420 Вызывает BindCommands()
```

<a id="sym-352099"></a>

## FUTBTabEditor::GetCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 423 · function

```
FString FUTBTabEditor::GetCurrentSection()
```

AST · строки 423–426

```
425 Возвращает CurrentSection
```

<a id="sym-352100"></a>

## FUTBTabEditor::AddCommandToCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 428 · function

```
void FUTBTabEditor::AddCommandToCurrentSection(UUTBBaseCommand * Command)
```

AST · строки 428–441

```
430 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
431 Если (!IsValid(Tab))
433   Завершает вызов без значения
436 Если (!IsValid(Command))
438   Завершает вызов без значения
440 Вызывает AddCommandAt(Command,CurrentSection,-1)
```

<a id="sym-352101"></a>

## FUTBTabEditor::RemoveCommandFromCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 443 · function

```
void FUTBTabEditor::RemoveCommandFromCurrentSection(UUTBBaseCommand * InCommand,bool ShouldRebuild)
```

AST · строки 443–456

```
445 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
446 Если (!IsValid(Tab) || !IsValid(InCommand))
447   Завершает вызов без значения
448 Вызывает Tab->RemoveCommandFromSection(InCommand,CurrentSection)
450 Объявляет — bool ret=Tab->MarkPackageDirty();
451 Если (ShouldRebuild)
453   Вызывает CreateOrRebuildUTBTabTabWidget()
455 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
```

<a id="sym-352102"></a>

## FUTBTabEditor::AddCommandAt

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 458 · function

```
void FUTBTabEditor::AddCommandAt(UUTBBaseCommand * InCommand,FString Section,int Index)
```

AST · строки 458–468

```
460 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
461 Если (!IsValid(Tab) || !IsValid(InCommand))
462   Завершает вызов без значения
463 Вызывает Tab->InsertCommand(InCommand,Section,Index)
464 Объявляет — bool ret=Tab->MarkPackageDirty();
465 Вызывает CreateOrRebuildUTBTabTabWidget()
467 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
```

<a id="sym-352103"></a>

## FUTBTabEditor::SetCurrentCommandSelection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 472 · function

```
void FUTBTabEditor::SetCurrentCommandSelection(UUTBBaseCommand * Command)
```

Передаёт управление CommandDetailsView->SetObject с аргументами Command. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает CommandDetailsView->SetObject(Command)
```

<a id="sym-352104"></a>

## FUTBTabEditor::NotifyTabHasChanged

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 477 · function

```
void FUTBTabEditor::NotifyTabHasChanged(UUserToolBoxBaseTab * Tab)
```

AST · строки 477–488

```
479 Если (!IsValid(Tab))
481   Завершает вызов без значения
483 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Cast<UUserToolBoxBaseTab>(Tab))
484 Если (Tab==GetEditingObject())
486   Вызывает CreateOrRebuildUTBTabTabWidget()
```

<a id="sym-352105"></a>

## FUTBTabEditor::UpdateCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 490 · function

```
void FUTBTabEditor::UpdateCommand(UUTBBaseCommand * Command)
```

AST · строки 490–495

```
491 Пустое тело функции.
```

<a id="sym-352106"></a>

## FUTBTabEditor::UpdateCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 497 · function

```
void FUTBTabEditor::UpdateCurrentSection()
```

Передаёт управление CreateOrRebuildUTBTabTabWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает CreateOrRebuildUTBTabTabWidget()
```

<a id="sym-352107"></a>

## FUTBTabEditor::CreateNewSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 502 · function

```
void FUTBTabEditor::CreateNewSection()
```

AST · строки 502–521

```
504 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
505 Если (!IsValid(Tab))
507   Завершает вызов без значения
509 Объявляет — int Index=0;
510 Объявляет — FString Name="New Section";
511 Объявляет — FString TmpName="New Section";
513 Цикл с условием — while (Tab->GetSection(TmpName))
515   Записывает в TmpName значение Name+"_"+FString::FromInt(Index)
516   Операция — Index++
518 Вызывает Tab->GetOrCreateSection(TmpName)
519 Вызывает RefreshSectionNames()
520 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
```

<a id="sym-352108"></a>

## FUTBTabEditor::MoveSectionAfterExistingSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 523 · function

```
void FUTBTabEditor::MoveSectionAfterExistingSection(FString SectionToMoveName,FString SectionToTargetName)
```

AST · строки 523–533

```
525 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
526 Если (!IsValid(Tab))
528   Завершает вызов без значения
530 Вызывает Tab->MoveSectionAfterExistingSection(SectionToMoveName,SectionToTargetName)
531 Вызывает RefreshSectionNames()
532 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
```

<a id="sym-352109"></a>

## FUTBTabEditor::RefreshSectionNames

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 535 · function

```
void FUTBTabEditor::RefreshSectionNames()
```

AST · строки 535–556

```
537 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
538 Если (!IsValid(Tab))
540   Завершает вызов без значения
542 Вызывает SectionNames.Empty()
543 Перебор — for (UUTBTabSection* Section:Tab->GetSections())
545   Если (!IsValid(Section))
547     Переходит к следующей итерации — continue;
549   Вызывает SectionNames.Add(MakeShared<FString>(Section->SectionName))
551 Вызывает SectionNames.Add(MakeShared<FString>(UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()))
552 Если (SectionListView.IsValid())
554   Вызывает SectionListView->RequestListRefresh()
```

<a id="sym-352110"></a>

## FUTBTabEditor::RemoveCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 558 · function

```
void FUTBTabEditor::RemoveCurrentSection()
```

AST · строки 558–573

```
560 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
561 Если (!IsValid(Tab))
563   Завершает вызов без значения
565 Объявляет — FString CurrentSectionName=GetCurrentSection();
566 Если (CurrentSectionName.IsEmpty())
568   Завершает вызов без значения
570 Вызывает Tab->RemoveSection(CurrentSectionName)
571 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
572 Вызывает RefreshSectionNames()
```

<a id="sym-352111"></a>

## FUTBTabEditor::EditActiveSectionName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 575 · function

```
void FUTBTabEditor::EditActiveSectionName()
```

AST · строки 575–596

```
577 Если (SectionListView.IsValid())
579   Перебор — for (TSharedPtr<FString> CurrentSectionName:SectionNames)
581     Если (*CurrentSectionName==GetCurrentSection())
583       Объявляет — TSharedPtr<ITableRow> TableRow= SectionListView->WidgetFromItem(CurrentSectionName);
584       Если (TableRow.IsValid())
586         Объявляет — TSharedPtr<SSectionRowWidget> AsSectionRow=StaticCastSharedPtr<SSectionRowWidget>(TableRow);
587         Если (AsSectionRow.IsValid())
589           Вызывает AsSectionRow->EnableRenaming()
```

<a id="sym-352112"></a>

## FUTBTabEditor::RenameActiveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 598 · function

```
void FUTBTabEditor::RenameActiveSection(FString NewName)
```

AST · строки 598–616

```
600 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
601 Если (!IsValid(Tab) || CurrentSection.IsEmpty() || CurrentSection==NewName || CurrentSection==UUserToolBoxBaseTab::PlaceHolderSectionName.ToString())
603   Завершает вызов без значения
606 Объявляет — UUTBTabSection* SectionPtr=Tab->GetSection(CurrentSection);
607 Если (!IsValid(SectionPtr))
609   Завершает вызов без значения
611 Записывает в SectionPtr->SectionName значение NewName
612 Вызывает Tab->MarkPackageDirty()
613 Записывает в CurrentSection значение NewName
614 Вызывает RefreshSectionNames()
615 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->OnTabChanged.Broadcast(Tab)
```

<a id="sym-352113"></a>

## FUTBTabEditor::BindCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 618 · function

```
void FUTBTabEditor::BindCommands()
```

AST · строки 618–634

```
620 Объявляет — const FUTBEditorCommands& Commands = FUTBEditorCommands::Get();
622 Объявляет — IMainFrameModule& MainFrame = FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame");
624 Объявляет — FUICommandList& ActionList = *MainFrame.GetMainFrameCommandBindings();
626 Вызывает ActionList.MapAction( Commands.RenameSection, FExecuteAction::CreateSP(this, &FUTBTabEditor::EditActiveSectionName), FCanExecuteAction::CreateLambda([this]() { return CurrentSection!=UUserToolBoxBaseTab::PlaceHolderSectionName.ToString(); }))
```

<a id="sym-352114"></a>

## FUTBTabEditor::BindCommands::__anon345371490602

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 630 · function

```
FUTBTabEditor::BindCommands::__anon345371490602()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Возвращает CurrentSection!=UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()
```

<a id="sym-352115"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 636 · function

```
void FUTBTabEditor::CreateOrRebuildUTBTabTabWidget()
```

AST · строки 636–735

```
638 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
639 Если (!IsValid(Tab))
641   Завершает вызов без значения
643 Если (UUTBTabTabWidget.IsValid())
645   Вызывает UUTBTabTabWidget->ClearChildren()
647 Иначе
649   Вызывает SAssignNew(UUTBTabTabWidget,SVerticalBox)
651 Если (Tab->GetSection(CurrentSection)==nullptr)
653   Операция — UUTBTabTabWidget->AddSlot() [ SNew(STextBlock) .Text(FText::FromString("Select a valid section")) ]
659 Иначе
661   Операция — UUTBTabTabWidget->AddSlot() .VAlign(VAlign_Top) .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(FText::FromString(CurrentSection)) ] ]
677   Объявляет — TSharedPtr<SWrapBox> PanelWidget= SNew(SWrapBox) .UseAllottedSize(true);
679   Объявляет — TArray<TObjectPtr<UUTBBaseCommand>>& CurrentSectionArray=Tab->GetOrCreateSection(CurrentSection)->Commands;
680   Объявляет — int Index=0;
681   Перебор — for (UUTBBaseCommand* Data:CurrentSectionArray)
683     Операция — PanelWidget->AddSlot() .Padding(10) [ SNew(SCommandWidget) .Command(Data) .SectionName(CurrentSection) .IndexInSection(Index) .Editor(SharedThis(this)) .OnTabChanged_Raw(this, &FUTBTabEditor::NotifyTabHasChanged) .OnCommandSelected_Raw(this,&FUTBTabEditor::SetCurrentCommandSelection) .OnCommandDeleted_Lambda([this,Tab](UUTBBaseCommand* Command) { if (IsValid(Tab)) { Tab->RemoveCommand(Command); NotifyTabHasChanged(Tab); CreateOrRebuildUTBTabTabWidget(); } }) ]
703     Операция — Index++
705   Операция — UUTBTabTabWidget->AddSlot() .VAlign(VAlign_Fill) [ SNew(SDropTarget) .OnAllowDrop(SDropTarget::FVerifyDrag::CreateLambda([](TSharedPtr<FDragDropOperation> Operation) { return Operation->IsOfType<FCommandDragDropOperation>(); })) .OnDropped(FOnDrop::CreateLambda([this](const FGeometry& Geometry,const FDragDropEvent& Event) { if ( Event.GetOperation() && Event.GetOperation()->IsOfType<FCommandDragDropOperation>()) { if (!Event.GetOperationAs<FCommandDragDropOperation>()->Command.IsValid()) { return FReply::Handled().EndDragDrop(); } UUTBBaseCommand* Command=Event.GetOperationAs<FCommandDragDropOperation>()->Command.Get(); RemoveCommandFromCurrentSection(Command); this->AddCommandToCurrentSection(Command); } return FReply::Handled().EndDragDrop(); })) [ PanelWidget.ToSharedRef() ] ]
```

<a id="sym-352116"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490702

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 694 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490702(UUTBBaseCommand* Command)
```

Лямбда AST · строки 694–701

```
693 Захват лямбды — [this,Tab]
695 Если (IsValid(Tab))
697   Вызывает Tab->RemoveCommand(Command)
698   Вызывает NotifyTabHasChanged(Tab)
699   Вызывает CreateOrRebuildUTBTabTabWidget()
```

<a id="sym-352117"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490802

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 710 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490802(TSharedPtr<FDragDropOperation> Operation)
```

Лямбда AST · строки 710–713

```
709 Захват лямбды — []
712 Возвращает Operation->IsOfType<FCommandDragDropOperation>()
```

<a id="sym-352118"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490902

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 715 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabTabWidget::__anon345371490902(const FGeometry& Geometry,const FDragDropEvent& Event)
```

Лямбда AST · строки 715–728

```
714 Захват лямбды — [this]
716 Если ( Event.GetOperation() && Event.GetOperation()->IsOfType<FCommandDragDropOperation>())
718   Если (!Event.GetOperationAs<FCommandDragDropOperation>()->Command.IsValid())
720     Возвращает FReply::Handled().EndDragDrop()
722   Объявляет — UUTBBaseCommand* Command=Event.GetOperationAs<FCommandDragDropOperation>()->Command.Get();
723   Вызывает RemoveCommandFromCurrentSection(Command)
724   Вызывает this->AddCommandToCurrentSection(Command)
727 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-352119"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 736 · function

```
void FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget()
```

AST · строки 736–880

```
738 Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(GetEditingObject());
739 Если (!IsValid(Tab))
741   Завершает вызов без значения
743 Если (UUTBTabSectionTabWidget.IsValid())
745   Вызывает UUTBTabSectionTabWidget->ClearChildren()
747 Иначе
749   Вызывает SAssignNew(UUTBTabSectionTabWidget,SVerticalBox)
751 Операция — UUTBTabSectionTabWidget->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(5.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Add Section"))) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("NewGroupToolTip", "Create new group.")) .OnClicked_Lambda([this]() { CreateNewSection(); return FReply::Handled(); }) [ SNew(SBox) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(2.f, 4.f) [ SNew(STextBlock) .Text(FText::FromString("Sections")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 4.f, 4.f, 4.f) .VAlign(VAlign_Center) [ SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Delete Selected Section"))) .IsEnabled_Lambda([this]() { return !this->CurrentSection.IsEmpty() && CurrentSection!=UUserToolBoxBaseTab::PlaceHolderSectionName.ToString();}) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("DeletedSelectedSection", "Delete selected section.")) .OnClicked_Lambda([this]() { RemoveCurrentSection(); return FReply::Handled(); }) [ SNew(SBox) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] ]
822 Вызывает RefreshSectionNames()
823 Операция — UUTBTabSectionTabWidget->AddSlot() .AutoHeight() [ // Groups List SAssignNew( SectionListView,SListView<TSharedPtr<FString>>) .OnGenerateRow_Lambda( [this] (const TSharedPtr<FString> SectionName, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SSectionRowWidget,*SectionName,OwnerTable) .OnDropped_Lambda([this,SectionName,OwnerTable](const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent) { if (const TSharedPtr<FSectionDragDrop> DragDropOp = InDragDropEvent.GetOperationAs<FSectionDragDrop>()) { FString DroppedSectionName=DragDropOp->GetSectionName(); this->MoveSectionAfterExistingSection(DroppedSectionName,*SectionName); OwnerTable->RequestListRefresh(); return FReply::Handled(); } return FReply::Unhandled(); }) .OnAllowDrop_Lambda([SectionName](TSharedPtr<FDragDropOperation> DragDropOperation) { return DragDropOperation->IsOfType<FSectionDragDrop>() && !SectionName->Equals(UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()); }) .OnTextCommitted_Lambda([this]( const FText& Text, ETextCommit::Type) { RenameActiveSection(Text.ToString()); }) ; } ) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> SectionName, ESelectInfo::Type Type) { if (SectionName.IsValid()) { SetCurrentSection(*SectionName); } else { SetCurrentSection(""); } }) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&SectionNames) .OnContextMenuOpening_Lambda([this]() { IMainFrameModule& MainFrame = FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame"); FMenuBuilder MenuBuilder(true, MainFrame.GetMainFrameCommandBindings()); MenuBuilder.BeginSection("Common"); MenuBuilder.AddMenuEntry(FUTBEditorCommands::Get().RenameSection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Rename"))); MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ClearSelectionOnClick(true) ]
```

<a id="sym-352120"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490a02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 770 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490a02()
```

Лямбда AST · строки 770–773

```
769 Захват лямбды — [this]
771 Вызывает CreateNewSection()
772 Возвращает FReply::Handled()
```

<a id="sym-352121"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490b02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 800 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490b02()
```

Лямбда AST · строки 800–800

```
800 Захват лямбды — [this]
800 Возвращает !this->CurrentSection.IsEmpty() && CurrentSection!=UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()
```

<a id="sym-352122"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490c02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 806 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490c02()
```

Лямбда AST · строки 806–810

```
805 Захват лямбды — [this]
808 Вызывает RemoveCurrentSection()
809 Возвращает FReply::Handled()
```

<a id="sym-352123"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 830 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02(const TSharedPtr<FString> SectionName, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 830–853

```
829 Захват лямбды — [this]
831 Возвращает SNew(SSectionRowWidget,*SectionName,OwnerTable) .OnDropped_Lambda([this,SectionName,OwnerTable](const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent) { if (const TSharedPtr<FSectionDragDrop> DragDropOp = InDragDropEvent.GetOperationAs<FSectionDragDrop>()) { FString DroppedSectionName=DragDropOp->GetSectionName(); this->MoveSectionAfterExistingSection(DroppedSectionName,*SectionName); OwnerTable->RequestListRefresh(); return FReply::Handled(); } return FReply::Unhandled(); }) .OnAllowDrop_Lambda([SectionName](TSharedPtr<FDragDropOperation> DragDropOperation) { return DragDropOperation->IsOfType<FSectionDragDrop>() && !SectionName->Equals(UUserToolBoxBaseTab::PlaceHolderSectionName.ToString()); }) .OnTextCommitted_Lambda([this]( const FText& Text, ETextCommit::Type) { RenameActiveSection(Text.ToString()); })
```

<a id="sym-352124"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371490e02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 833 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371490e02(const FGeometry& InGeometry, const FDragDropEvent& InDragDropEvent)
```

Лямбда AST · строки 833–842

```
832 Захват лямбды — [this,SectionName,OwnerTable]
834 Если (const TSharedPtr<FSectionDragDrop> DragDropOp = InDragDropEvent.GetOperationAs<FSectionDragDrop>())
836   Объявляет — FString DroppedSectionName=DragDropOp->GetSectionName();
837   Вызывает this->MoveSectionAfterExistingSection(DroppedSectionName,*SectionName)
838   Вызывает OwnerTable->RequestListRefresh()
839   Возвращает FReply::Handled()
841 Возвращает FReply::Unhandled()
```

<a id="sym-352125"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371490f02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 844 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371490f02(TSharedPtr<FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 844–846

```
843 Захват лямбды — [SectionName]
845 Возвращает DragDropOperation->IsOfType<FSectionDragDrop>() && !SectionName->Equals(UUserToolBoxBaseTab::PlaceHolderSectionName.ToString())
```

<a id="sym-352126"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371491002

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 848 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371490d02::__anon345371491002( const FText& Text, ETextCommit::Type)
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [this]
849 Вызывает RenameActiveSection(Text.ToString())
```

<a id="sym-352127"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371491102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 857 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371491102(TSharedPtr<FString> SectionName, ESelectInfo::Type Type)
```

Лямбда AST · строки 857–866

```
856 Захват лямбды — [this]
858 Если (SectionName.IsValid())
860   Вызывает SetCurrentSection(*SectionName)
862 Иначе
864   Вызывает SetCurrentSection("")
```

<a id="sym-352128"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371491202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 870 · function

```
FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget::__anon345371491202()
```

Лямбда AST · строки 870–877

```
869 Захват лямбды — [this]
871 Объявляет — IMainFrameModule& MainFrame = FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame");
872 Объявляет — FMenuBuilder MenuBuilder(true, MainFrame.GetMainFrameCommandBindings());
873 Вызывает MenuBuilder.BeginSection("Common")
874 Вызывает MenuBuilder.AddMenuEntry(FUTBEditorCommands::Get().RenameSection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("GenericCommands.Rename")))
875 Вызывает MenuBuilder.EndSection()
876 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-352129"></a>

## FUTBTabEditor::CreateUTBTabDetailsTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 881 · function

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBTabDetailsTabWidget()
```

AST · строки 881–896

```
883 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
884 Объявляет — FDetailsViewArgs Args;
885 Записывает в Args.bAllowSearch значение true
886 Записывает в Args.bShowOptions значение true
887 Записывает в Args.bHideSelectionTip значение true
888 Записывает в Args.bShowKeyablePropertiesOption значение false
889 Записывает в Args.bShowObjectLabel значение false
891 Записывает в Args.bUpdatesFromSelection значение false
892 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
893 Объявляет — TSharedRef<IDetailsView> DetailView=PropertyEditorModule.CreateDetailView(Args);
894 Вызывает DetailView->SetObject(Cast<UUserToolBoxBaseTab>(GetEditingObject()))
895 Возвращает DetailView
```

<a id="sym-352130"></a>

## FUTBTabEditor::CreateUTBCommandTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 898 · function

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBCommandTabWidget()
```

Возвращает результат SNew с аргументами SCommandPickMenuWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает SNew(SCommandPickMenuWidget)
```

<a id="sym-352131"></a>

## FUTBTabEditor::CreateUTBCommandDetailsTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 903 · function

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBCommandDetailsTabWidget()
```

AST · строки 903–907

```
905 Возвращает SAssignNew(CommandDetailsView,SCommandDetailsView) .OnObjectPropertyModified_Raw(this,&FUTBTabEditor::UpdateCommand)
```

<a id="sym-352132"></a>

## FUTBTabEditor::SetCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/Editor/UTBTabEditor.cpp, строка 909 · function

```
void FUTBTabEditor::SetCurrentSection(FString SectionName)
```

AST · строки 909–914

```
911 Записывает в CurrentSection значение SectionName
912 Вызывает CreateOrRebuildUTBTabTabWidget()
913 Вызывает OnCurrentSectionChange.Broadcast(CurrentSection)
```

<a id="sym-352133"></a>

## SVerticalTextBlock::SVerticalTextBlock

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/SVerticalTextBlock.cpp, строка 6 · function

```
SVerticalTextBlock::SVerticalTextBlock()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-352134"></a>

## SVerticalTextBlock::~SVerticalTextBlock

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/SVerticalTextBlock.cpp, строка 10 · function

```
SVerticalTextBlock::~SVerticalTextBlock()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-352135"></a>

## SVerticalTextBlock::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/SVerticalTextBlock.cpp, строка 14 · function

```
void SVerticalTextBlock::Construct(const FArguments & InArgs)
```

AST · строки 14–46

```
16 Вызывает STextBlock::Construct(STextBlock::FArguments() .Font(InArgs._Font) .Justification(InArgs._Justification) .Margin(InArgs._Margin) .Text(InArgs._Text) .HighlightColor(InArgs._HighlightColor) .HighlightShape(InArgs._HighlightShape) .HighlightText(InArgs._HighlightText) .OverflowPolicy(InArgs._OverflowPolicy) .ShadowOffset(InArgs._ShadowOffset) .StrikeBrush(InArgs._StrikeBrush) .TextStyle(InArgs._TextStyle) .TransformPolicy(InArgs._TransformPolicy) .WrappingPolicy(InArgs._WrappingPolicy) .AutoWrapText(InArgs._AutoWrapText) .ColorAndOpacity(InArgs._ColorAndOpacity) .WrapTextAt(InArgs._WrapTextAt) .LineBreakPolicy(InArgs._LineBreakPolicy) .LineHeightPercentage(InArgs._LineHeightPercentage) .Justification(InArgs._Justification) .MinDesiredWidth(InArgs._MinDesiredWidth) .TextShapingMethod(InArgs._TextShapingMethod) .TextFlowDirection(InArgs._TextFlowDirection) .SimpleTextMode(InArgs._SimpleTextMode) )
42 Вызывает SetRenderTransformPivot(FVector2d(0,0))
43 Объявляет — const FSlateRenderTransform Rotate90(FQuat2D(FMath::DegreesToRadians(90.f)));
44 Вызывает SetRenderTransform(Rotate90)
```

<a id="sym-352136"></a>

## SVerticalTextBlock::ComputeDesiredSize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/SVerticalTextBlock.cpp, строка 48 · function

```
FVector2D SVerticalTextBlock::ComputeDesiredSize(const float X) const
```

AST · строки 48–55

```
50 Объявляет — FVector2D WantedSize=STextBlock::ComputeDesiredSize(X);
51 Объявляет — double Tmp=WantedSize.X;
52 Записывает в WantedSize.X значение WantedSize.Y
53 Записывает в WantedSize.Y значение Tmp
54 Возвращает WantedSize
```

<a id="sym-352137"></a>

## UUTBBaseCommand::Execute

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 14 · function

```
void UUTBBaseCommand::Execute()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-352138"></a>

## UUTBBaseCommand::ExecuteCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 18 · function

```
void UUTBBaseCommand::ExecuteCommand()
```

AST · строки 18–39

```
21 Если (bShowParameters)
23   Если (!DisplayParameters())
25     Завершает вызов без значения
29 Если (bIsTransaction)
31   Объявляет — const FScopedTransaction Transaction =FScopedTransaction(nullptr,FText::FromString(Name),nullptr);
32   Вызывает Execute()
34 Иначе
36   Вызывает Execute()
```

<a id="sym-352139"></a>

## UUTBBaseCommand::DisplayParameters

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 41 · function

```
bool UUTBBaseCommand::DisplayParameters()
```

AST · строки 41–85

```
43 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
44 Объявляет — FDetailsViewArgs Args;
45 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
46 Записывает в Args.bHideSelectionTip значение true
47 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
48 Записывает в Args.bAllowSearch значение false
51 Объявляет — TSharedRef<IDetailsView> DetailsView=PropertyEditorModule.CreateDetailView(Args);
53 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& PropertyAndParent) { FProperty * Property=const_cast<FProperty*>(&PropertyAndParent.Property); return !StaticClass()->HasProperty(Property); }))
59 Вызывает DetailsView->SetObject(this)
60 Объявляет — TSharedRef<SCustomDialog> OptionsWindow = SNew(SCustomDialog) .Title(FText::FromString(Name+" properties")) .Content() [ SNew(SBox) .MinDesiredWidth(400) [ DetailsView ] ] .ContentAreaPadding(FMargin(0.f, 0.f, 0.f, 0.f)) .HAlignContent(EHorizontalAlignment::HAlign_Left) .VAlignContent(EVerticalAlignment::VAlign_Top) .Buttons ( { SCustomDialog::FButton(FText::FromString("Ok")), SCustomDialog::FButton(FText::FromString("Cancel")), } );
83 Возвращает OptionsWindow->ShowModal()==0
```

<a id="sym-352140"></a>

## UUTBBaseCommand::DisplayParameters::__anon8187e28f0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 54 · function

```
UUTBBaseCommand::DisplayParameters::__anon8187e28f0102(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — []
55 Объявляет — FProperty * Property=const_cast<FProperty*>(&PropertyAndParent.Property);
56 Возвращает !StaticClass()->HasProperty(Property)
```

<a id="sym-352141"></a>

## UUTBBaseCommand::CopyCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 87 · function

```
UUTBBaseCommand * UUTBBaseCommand::CopyCommand(UObject * Owner) const
```

AST · строки 87–97

```
89 Объявляет — UUTBTabSection* NewSection=Cast<UUTBTabSection>(Owner);
90 Если (IsValid(NewSection))
92   Объявляет — UUTBBaseCommand* NewCommand=DuplicateObject(this,Owner);
93   Вызывает NewSection->Commands.Add(NewCommand)
94   Возвращает NewCommand
96 Возвращает nullptr
```

<a id="sym-352142"></a>

## UUTBBaseCommand::AddObjectToTransaction

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 99 · function

```
void UUTBBaseCommand::AddObjectToTransaction(UObject * Object)
```

AST · строки 99–106

```
101 Если (IsValid(Object))
103   Вызывает Object->Modify()
```

<a id="sym-352143"></a>

## UUTBBaseCommand::AddObjectsToTransaction

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseCommand.cpp, строка 108 · function

```
void UUTBBaseCommand::AddObjectsToTransaction(TArray<UObject * > Objects)
```

AST · строки 108–117

```
110 Перебор — for (UObject* Object:Objects)
112   Если (IsValid(Object))
114     Вызывает Object->Modify()
```

<a id="sym-352144"></a>

## UUserToolBoxBaseTab::GenerateUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 18 · function

```
TSharedPtr<SWidget> UUserToolBoxBaseTab::GenerateUI()
```

AST · строки 18–21

```
20 Возвращает GenerateUI(nullptr,FUITemplateParameters())
```

<a id="sym-352145"></a>

## UUserToolBoxBaseTab::GenerateUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 22 · function

```
TSharedPtr<SWidget> UUserToolBoxBaseTab::GenerateUI(const TSubclassOf<UUTBDefaultUITemplate> TabUiClass,const FUITemplateParameters & Params)
```

AST · строки 22–42

```
24 Вызывает RemoveInvalidCommand()
25 Объявляет — TSubclassOf<UUTBDefaultUITemplate> RealTabUiClass=TabUiClass;
26 Если (RealTabUiClass==nullptr)
28   Записывает в RealTabUiClass значение this->TabUI
30 Если (RealTabUiClass==nullptr)
32   Записывает в RealTabUiClass значение UUTBDefaultUITemplate::StaticClass()
34 Если (IsValid(RealTabUiClass))
36   Объявляет — UUTBDefaultUITemplate* CurTabUI;
37   Записывает в CurTabUI значение NewObject<UUTBDefaultUITemplate>(GetTransientPackage(),RealTabUiClass)
38   Объявляет — TSharedPtr<SWidget> Widget=CurTabUI->BuildTabUI(this,Params);
39   Возвращает Widget
41 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-352146"></a>

## UUserToolBoxBaseTab::PostLoad

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 43 · function

```
void UUserToolBoxBaseTab::PostLoad()
```

AST · строки 43–47

```
45 Вызывает Super::PostLoad()
46 Записывает в OnObjectReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this,&UUserToolBoxBaseTab::ReplaceCommands)
```

<a id="sym-352147"></a>

## UUserToolBoxBaseTab::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 49 · function

```
void UUserToolBoxBaseTab::BeginDestroy()
```

AST · строки 49–57

```
51 Вызывает UnregisterCommand()
52 Если (OnObjectReplacedHandle.IsValid())
54   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectReplacedHandle)
56 Вызывает Super::BeginDestroy()
```

<a id="sym-352148"></a>

## UUserToolBoxBaseTab::InsertCommandFromClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 59 · function

```
void UUserToolBoxBaseTab::InsertCommandFromClass(const TSubclassOf<UUTBBaseCommand> InClass,const FString Section,const int Index)
```

AST · строки 59–66

```
61 Если (InClass==nullptr)
63   Завершает вызов без значения
65 Вызывает InsertCommand(Cast<UUTBBaseCommand>(InClass->GetDefaultObject()),Section,Index)
```

<a id="sym-352149"></a>

## UUserToolBoxBaseTab::InsertCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 68 · function

```
void UUserToolBoxBaseTab::InsertCommand(const UUTBBaseCommand * InCommand,const FString SectionName,const int Index)
```

AST · строки 68–80

```
70 Объявляет — UUTBTabSection* CurrentSection=GetOrCreateSection(SectionName);
71 Объявляет — UUTBBaseCommand* NewCommand=DuplicateObject(InCommand,CurrentSection);
72 Если (Index<0 || Index>=CurrentSection->Commands.Num())
74   Вызывает CurrentSection->Commands.Add(NewCommand)
76 Иначе
78   Вызывает CurrentSection->Commands.Insert(NewCommand,Index)
```

<a id="sym-352150"></a>

## UUserToolBoxBaseTab::RemoveCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 83 · function

```
void UUserToolBoxBaseTab::RemoveCommand(const FString SectionName,const int Index)
```

AST · строки 83–90

```
85 Объявляет — UUTBTabSection* CurrentSection=GetSection(SectionName);
86 Если (CurrentSection!=nullptr)
88   Вызывает CurrentSection->Commands.RemoveAt(Index)
```

<a id="sym-352151"></a>

## UUserToolBoxBaseTab::GetSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 94 · function

```
UUTBTabSection * UUserToolBoxBaseTab::GetSection(const FString SectionName)
```

AST · строки 94–109

```
96 Вызывает Sections.Remove(nullptr)
97 Если (SectionName==PlaceHolderSectionName.ToString())
99   Возвращает PlaceholderSection
101 Перебор — for (UUTBTabSection* Section:Sections)
103   Если (Section->SectionName==SectionName)
105     Возвращает Section
108 Возвращает nullptr
```

<a id="sym-352152"></a>

## UUserToolBoxBaseTab::GetOrCreateSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 111 · function

```
UUTBTabSection * UUserToolBoxBaseTab::GetOrCreateSection(const FString SectionName)
```

AST · строки 111–126

```
113 Если (SectionName==PlaceHolderSectionName.ToString())
115   Возвращает GetPlaceHolderSection()
117 Объявляет — UUTBTabSection* CurrentSection=GetSection(SectionName);
118 Если (IsValid(CurrentSection))
120   Возвращает CurrentSection
122 Записывает в CurrentSection значение NewObject<UUTBTabSection>(this)
123 Записывает в CurrentSection->SectionName значение SectionName
124 Вызывает Sections.Add(CurrentSection)
125 Возвращает CurrentSection
```

<a id="sym-352153"></a>

## UUserToolBoxBaseTab::RemoveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 128 · function

```
void UUserToolBoxBaseTab::RemoveSection(UUTBTabSection * Section)
```

AST · строки 128–135

```
130 Если (Section==PlaceholderSection)
132   Завершает вызов без значения
134 Вызывает Sections.Remove(Section)
```

<a id="sym-352154"></a>

## UUserToolBoxBaseTab::RemoveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 137 · function

```
void UUserToolBoxBaseTab::RemoveSection(const FString SectionName)
```

AST · строки 137–144

```
139 Объявляет — UUTBTabSection* Section=GetSection(SectionName);
140 Если (IsValid(Section))
142   Вызывает RemoveSection(Section)
```

<a id="sym-352155"></a>

## UUserToolBoxBaseTab::RemoveCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 146 · function

```
void UUserToolBoxBaseTab::RemoveCommand(UUTBBaseCommand * Command)
```

AST · строки 146–156

```
148 Перебор — for (UUTBTabSection* Section:Sections)
150   Вызывает Section->Commands.Remove(Command)
152 Если (IsValid(PlaceholderSection))
154   Вызывает PlaceholderSection->Commands.Remove(Command)
```

<a id="sym-352156"></a>

## UUserToolBoxBaseTab::RemoveCommandFromSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 158 · function

```
void UUserToolBoxBaseTab::RemoveCommandFromSection(UUTBBaseCommand * Command,const FString SectionName)
```

AST · строки 158–165

```
160 Объявляет — UUTBTabSection* Section=GetSection(SectionName);
161 Если (IsValid(Section))
163   Вызывает Section->Commands.Remove(Command)
```

<a id="sym-352157"></a>

## UUserToolBoxBaseTab::ReplaceCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 167 · function

```
void UUserToolBoxBaseTab::ReplaceCommands(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 167–192

```
169 Вызывает Sections.Remove(nullptr)
170 Перебор — for (UUTBTabSection* Section:Sections)
172   Перебор — for (UUTBBaseCommand* Command:Section->Commands)
174     Объявляет — UObject*const* Result=ReplacementMap.Find(Command);
175     Если (Result!=nullptr)
177       Записывает в Section->Commands[Section->Commands.Find(Command)] значение Cast<UUTBBaseCommand>(*Result)
181 Если (IsValid(PlaceholderSection))
183   Перебор — for (UUTBBaseCommand* Command:PlaceholderSection->Commands)
185     Объявляет — UObject*const* Result=ReplacementMap.Find(Command);
186     Если (Result!=nullptr)
188       Записывает в PlaceholderSection->Commands[PlaceholderSection->Commands.Find(Command)] значение Cast<UUTBBaseCommand>(*Result)
```

<a id="sym-352158"></a>

## UUserToolBoxBaseTab::GetSections

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 194 · function

```
TArray<UUTBTabSection * > UUserToolBoxBaseTab::GetSections()
```

AST · строки 194–197

```
196 Возвращает Sections
```

<a id="sym-352159"></a>

## UUserToolBoxBaseTab::MoveSectionAfterExistingSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 199 · function

```
void UUserToolBoxBaseTab::MoveSectionAfterExistingSection(const FString SectionToMoveName,const FString SectionToTargetName)
```

AST · строки 199–211

```
202 Объявляет — UUTBTabSection* SectionToMove=GetSection(SectionToMoveName);
203 Объявляет — UUTBTabSection* SectionToTarget=GetSection(SectionToTargetName);
204 Если (!(IsValid(SectionToMove)&&IsValid(SectionToTarget))&&SectionToMove==SectionToTarget)
206   Завершает вызов без значения
208 Объявляет — int32 Index=Sections.Find(SectionToTarget);
209 Вызывает Sections.Remove(SectionToMove)
210 Вызывает Sections.Insert(SectionToMove,Index)
```

<a id="sym-352160"></a>

## UUserToolBoxBaseTab::GetPlaceHolderSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 213 · function

```
UUTBTabSection * UUserToolBoxBaseTab::GetPlaceHolderSection()
```

AST · строки 213–221

```
215 Если (!IsValid(PlaceholderSection))
217   Записывает в PlaceholderSection значение NewObject<UUTBTabSection>(this)
218   Записывает в PlaceholderSection->SectionName значение PlaceHolderSectionName.ToString()
220 Возвращает PlaceholderSection
```

<a id="sym-352161"></a>

## UUserToolBoxBaseTab::ContainsCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 223 · function

```
bool UUserToolBoxBaseTab::ContainsCommand(const UUTBBaseCommand * Command) const
```

AST с фрагментами · строки 223–239

```
225 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
231 Перебор — for (UUTBTabSection* Section:Sections)
233   Если (Section->Commands.Contains(Command))
235     Возвращает true
238 Возвращает false
```

<a id="sym-352162"></a>

## UUserToolBoxBaseTab::RegisterCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 241 · function

```
void UUserToolBoxBaseTab::RegisterCommand()
```

AST · строки 241–282

```
243 Вызывает UnregisterCommand()
244 Объявляет — UUICommandsScriptingSubsystem* UICommandsScriptingSubsystem = GEngine->GetEngineSubsystem<UUICommandsScriptingSubsystem>();
245 Если (!IsValid(UICommandsScriptingSubsystem))
247   Завершает вызов без значения
249 Перебор — for (UUTBTabSection* Section:Sections)
251   Объявляет — FString SectionName=Section->SectionName;
252   Объявляет — FName NewSetName=FName(this->GetName());
253   Если (!UICommandsScriptingSubsystem->IsCommandSetRegistered(NewSetName))
255     Вызывает UICommandsScriptingSubsystem->RegisterCommandSet(NewSetName)
259   Перебор — for (UUTBBaseCommand* Command:Section->Commands)
261     Если (!IsValid(Command))
263       Переходит к следующей итерации — continue;
265     Если (Command->KeyboardShortcut.IsValidChord())
267       Объявляет — FScriptingCommandInfo ScriptingCommandInfo;
268       Записывает в ScriptingCommandInfo.InputChord значение Command->KeyboardShortcut
269       Записывает в ScriptingCommandInfo.Description значение FText::FromString(Command->Tooltip)
270       Записывает в ScriptingCommandInfo.Label значение FText::FromString(Section->SectionName+Command->Name)
271       Записывает в ScriptingCommandInfo.Set значение NewSetName
272       Записывает в ScriptingCommandInfo.ContextName значение "LevelViewport"
273       Записывает в ScriptingCommandInfo.Name значение FName(Command->Name)
274       Объявляет — FExecuteCommand ExecuteCommand;
275       Вызывает ExecuteCommand.BindUFunction(Command,FName("ExecuteCommand"))
276       Вызывает UICommandsScriptingSubsystem->RegisterCommand(ScriptingCommandInfo,ExecuteCommand,true)
277       Записывает в ScriptingCommandInfo.ContextName значение "ContentBrowser"
278       Вызывает UICommandsScriptingSubsystem->RegisterCommand(ScriptingCommandInfo,ExecuteCommand,true)
```

<a id="sym-352163"></a>

## UUserToolBoxBaseTab::UnregisterCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 284 · function

```
void UUserToolBoxBaseTab::UnregisterCommand()
```

AST · строки 284–295

```
286 Объявляет — UUICommandsScriptingSubsystem* UICommandsScriptingSubsystem = GEngine->GetEngineSubsystem<UUICommandsScriptingSubsystem>();
287 Если (!IsValid(UICommandsScriptingSubsystem))
289   Завершает вызов без значения
291 Если (UICommandsScriptingSubsystem->IsCommandSetRegistered(FName(GetName())))
293   Вызывает UICommandsScriptingSubsystem->UnregisterCommandSet(FName(GetName()))
```

<a id="sym-352164"></a>

## UUserToolBoxBaseTab::RemoveInvalidCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 297 · function

```
void UUserToolBoxBaseTab::RemoveInvalidCommand()
```

AST · строки 297–310

```
300 Перебор — for (UUTBTabSection* Section:Sections)
302   Если (IsValid(Section))
304     Вызывает Section->Commands.RemoveAll([](UUTBBaseCommand* Command) { return !IsValid(Command); })
```

<a id="sym-352165"></a>

## UUserToolBoxBaseTab::RemoveInvalidCommand::__anon4abf55870102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 305 · function

```
UUserToolBoxBaseTab::RemoveInvalidCommand::__anon4abf55870102(UUTBBaseCommand* Command)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — []
306 Возвращает !IsValid(Command)
```

<a id="sym-352166"></a>

## SUserToolBoxTabWidget::~SUserToolBoxTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 313 · function

```
SUserToolBoxTabWidget::~SUserToolBoxTabWidget()
```

AST · строки 313–330

```
315 Если (OnTabChangedDelegate.IsValid())
317   Объявляет — UUserToolboxSubsystem* UTBSubsystem=GEditor->GetEditorSubsystem<UUserToolboxSubsystem>();
318   Если (IsValid(UTBSubsystem))
320     Вызывает UTBSubsystem->OnTabChanged.Remove(OnTabChangedDelegate)
321     Вызывает OnTabChangedDelegate.Reset()
324   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedDelegate)
326 Если (IsValid(Tab))
328   Вызывает Tab->UnregisterCommand()
```

<a id="sym-352167"></a>

## SUserToolBoxTabWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 332 · function

```
void SUserToolBoxTabWidget::Construct(const FArguments & InArgs)
```

AST · строки 332–345

```
334 Записывает в Tab значение InArgs._Tab.Get()
335 Записывает в UIOverride значение InArgs._UIOverride.Get()
336 Записывает в Parameters значение InArgs._UIParameters.Get()
337 Вызывает UpdateTab(Tab)
338 Если (!OnTabChangedDelegate.IsValid())
340   Объявляет — UUserToolboxSubsystem* UTBSubsystem=GEditor->GetEditorSubsystem<UUserToolboxSubsystem>();
341   Записывает в OnTabChangedDelegate значение UTBSubsystem->OnTabChanged.AddSP(this,&SUserToolBoxTabWidget::UpdateTab)
342   Записывает в OnObjectPropertyChangedDelegate значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this,&SUserToolBoxTabWidget::OnObjectModified)
344 Вызывает Tab->RegisterCommand()
```

<a id="sym-352168"></a>

## SUserToolBoxTabWidget::UpdateTab

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 347 · function

```
void SUserToolBoxTabWidget::UpdateTab(UUserToolBoxBaseTab * InTab)
```

AST · строки 347–364

```
349 Если (!IsValid(Tab) || Tab!=InTab )
350   Завершает вызов без значения
351 Если (!IsValid(Tab))
353   Операция — ChildSlot [ SNullWidget::NullWidget ]
357   Завершает вызов без значения
359 Операция — ChildSlot [ Tab->GenerateUI(IsValid(UIOverride)?UIOverride:nullptr,Parameters).ToSharedRef() ]
363 Вызывает Tab->RegisterCommand()
```

<a id="sym-352169"></a>

## SUserToolBoxTabWidget::OnObjectModified

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseTab.cpp, строка 366 · function

```
void SUserToolBoxTabWidget::OnObjectModified(UObject * Object,FPropertyChangedEvent & PropertyChangedEventEvent)
```

AST · строки 366–396

```
371 Если (Object->IsA<UUTBBaseCommand>())
373   Если (!IsValid(Tab))
375     Завершает вызов без значения
377   Если (Tab->ContainsCommand(Cast<UUTBBaseCommand>(Object)))
379     Вызывает UpdateTab(Tab)
382 Если (Object->IsA<UUserToolBoxBaseTab>())
384   Если (!IsValid(Tab))
386     Завершает вызов без значения
388   Если (Tab==Object)
390     Если (PropertyChangedEventEvent.Property->GetName()=="TabUI")
392       Вызывает UpdateTab(Tab)
```

<a id="sym-352170"></a>

## UBaseCommandNativeUI::IsSupportingCommandClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 15 · function

```
bool UBaseCommandNativeUI::IsSupportingCommandClass(TSubclassOf<UUTBBaseCommand> CommandClass)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–19

```
18 Возвращает true
```

<a id="sym-352171"></a>

## UBaseCommandNativeUI::SetCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 21 · function

```
void UBaseCommandNativeUI::SetCommand(UUTBBaseCommand * Command)
```

AST · строки 21–29

```
23 Записывает в MyCommand значение Command
24 Если (MyCommand->GetClass()->ClassGeneratedBy!=nullptr)
26   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this,&UBaseCommandNativeUI::ReplaceCommand)
```

<a id="sym-352172"></a>

## UBaseCommandNativeUI::GetUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 31 · function

```
TSharedRef<SWidget> UBaseCommandNativeUI::GetUI()
```

AST с фрагментами · строки 31–90

```
34 Объявляет — TSharedPtr<SWidget> Widget;
35 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
37 Операция — SAssignNew(Widget,SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SButton) .ButtonColorAndOpacity(FLinearColor::Gray) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .OnClicked_Lambda([this] () { check(MyCommand) MyCommand->ExecuteCommand(); return FReply::Handled(); }) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .AutoWrapText(true) .ColorAndOpacity(FLinearColor::White) .Text(FText::FromString(MyCommand->Name)) ] ] ]
76 Если (!MyCommand->IconPath.IsEmpty())
78   Операция — VerticalBox->InsertSlot(0) .AutoHeight() .HAlign(HAlign_Center) .Padding(1) [ SNew(SImage) .Image(FUserToolBoxStyle::Get().GetBrush(FName(MyCommand->IconPath))) ]
87 Возвращает Widget.ToSharedRef()
```

<a id="sym-352173"></a>

## UBaseCommandNativeUI::GetUI::__anonb2559ecd0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 50 · function

```
UBaseCommandNativeUI::GetUI::__anonb2559ecd0102()
```

Лямбда AST с фрагментами · строки 50–55

```
48 Захват лямбды — [this]
51 Вызывает check(MyCommand) MyCommand->ExecuteCommand()
54 Возвращает FReply::Handled()
```

<a id="sym-352174"></a>

## UBaseCommandNativeUI::ReplaceCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 92 · function

```
void UBaseCommandNativeUI::ReplaceCommand(const TMap<UObject *,UObject * > & Map)
```

AST · строки 92–99

```
94 Если (Map.Find(MyCommand)!=nullptr)
96   Записывает в MyCommand значение Cast<UUTBBaseCommand>(*Map.Find(MyCommand))
```

<a id="sym-352175"></a>

## UBaseCommandNativeUI::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 103 · function

```
void UBaseCommandNativeUI::BeginDestroy()
```

AST · строки 103–107

```
105 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
106 Вызывает UObject::BeginDestroy()
```

<a id="sym-352176"></a>

## UBaseCommandNativeUI::ExecuteCurrentCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 110 · function

```
void UBaseCommandNativeUI::ExecuteCurrentCommand()
```

AST · строки 110–116

```
112 Если (MyCommand!=nullptr)
114   Вызывает MyCommand->ExecuteCommand()
```

<a id="sym-352177"></a>

## UUTBCommandUMGUI::ExecuteCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 123 · function

```
void UUTBCommandUMGUI::ExecuteCommand()
```

Передаёт управление ExecuteCurrentCommand без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ExecuteCurrentCommand()
```

<a id="sym-352178"></a>

## UUTBCommandUMGUI::IsSupportingCommandClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 128 · function

```
bool UUTBCommandUMGUI::IsSupportingCommandClass(TSubclassOf<UUTBBaseCommand> CommandClass)
```

Возвращает результат DoesSupportClass с аргументами CommandClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает DoesSupportClass(CommandClass)
```

<a id="sym-352179"></a>

## UUTBCommandUMGUI::SetCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 133 · function

```
void UUTBCommandUMGUI::SetCommand(UUTBBaseCommand * _Command)
```

AST · строки 133–140

```
135 Записывает в Command значение _Command
136 Если (Command->GetClass()->ClassGeneratedBy!=nullptr)
138   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this,&UUTBCommandUMGUI::ReplaceCommand)
```

<a id="sym-352180"></a>

## UUTBCommandUMGUI::ExecuteCurrentCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 142 · function

```
void UUTBCommandUMGUI::ExecuteCurrentCommand()
```

AST · строки 142–148

```
144 Если (Command!=nullptr)
146   Вызывает Command->ExecuteCommand()
```

<a id="sym-352181"></a>

## UUTBCommandUMGUI::GetUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 150 · function

```
TSharedRef<SWidget> UUTBCommandUMGUI::GetUI()
```

Возвращает результат TakeWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает TakeWidget()
```

<a id="sym-352182"></a>

## UUTBCommandUMGUI::ReplaceCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 155 · function

```
void UUTBCommandUMGUI::ReplaceCommand(const TMap<UObject *,UObject * > & Map)
```

AST · строки 155–162

```
157 Если (Map.Find(Command)!=nullptr)
159   Записывает в Command значение Cast<UUTBBaseCommand>(*Map.Find(Command))
```

<a id="sym-352183"></a>

## UUTBCommandUMGUI::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUICommand.cpp, строка 164 · function

```
void UUTBCommandUMGUI::BeginDestroy()
```

AST · строки 164–169

```
166 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
168 Вызывает Super::BeginDestroy()
```

<a id="sym-352184"></a>

## UUTBDefaultUITemplate::BuildTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 19 · function

```
TSharedPtr<SWidget> UUTBDefaultUITemplate::BuildTabUI(UUserToolBoxBaseTab * Tab,const FUITemplateParameters & Params)
```

AST · строки 19–137

```
21 Если (Tab==nullptr)
23   Возвращает TSharedPtr<SWidget>()
25 Объявляет — TSharedPtr<SScrollBox> ScrollBox;
26 Вызывает SAssignNew(ScrollBox,SScrollBox) .Orientation(Orient_Vertical)
28 Если (!Params.bForceHideSettingsButton)
30   Операция — ScrollBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .Visibility_Lambda([Tab]() { return Tab->IsSettingShouldBeVisible?EVisibility::Visible:EVisibility::Collapsed; }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Adjust")) ] .OnClicked_Lambda([Tab]() { UAssetEditorSubsystem* AssetEditorSubsystem=GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); if (IsValid(AssetEditorSubsystem) ) { AssetEditorSubsystem->OpenEditorForAsset(Tab); } return FReply::Handled(); }) ]
60 Перебор — for (UUTBTabSection* Section:Tab->GetSections())
62   Если (!IsValid(Section))
64     Переходит к следующей итерации — continue;
66   Объявляет — TSharedPtr<SWrapBox> WrapBox;
67   Объявляет — FString SectionName=Section->SectionName;
68   Если (Params.bPostfixSectionWithTabName)
70     Обновляет SectionName операцией += с " - "+Tab->Name
72   Если (Params.bPrefixSectionWithTabName)
74     Записывает в SectionName значение Tab->Name+" - "+SectionName
77   Операция — ScrollBox->AddSlot() [ SNew(SExpandableArea) .AreaTitle(FText::FromString(SectionName)) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .BodyBorderBackgroundColor(FLinearColor::Transparent) .BodyContent() [ SAssignNew(WrapBox,SWrapBox) .UseAllottedSize(true) ] ]
90   Объявляет — TMap<int,TSet<int>> SlotToSkip;
91   Перебор — for (UUTBBaseCommand* Command:Section->Commands)
93     Если (!IsValid(Command))
95       Переходит к следующей итерации — continue;
97     Объявляет — UClass * UIToUse=UBaseCommandNativeUI::StaticClass();
100     Если (Tab->DefaultCommandUIOverride!=nullptr)
102       Объявляет — IUTBUICommand* UIInterface=Cast<IUTBUICommand>(Tab->DefaultCommandUIOverride->GetDefaultObject());
103       Если (UIInterface!=nullptr)
105         Если (UIInterface->IsSupportingCommandClass(Command->GetClass()))
107           Записывает в UIToUse значение Tab->DefaultCommandUIOverride
111     Если (Command->UIOverride!=nullptr)
113       Объявляет — IUTBUICommand* UIInterface=Cast<IUTBUICommand>(Command->UIOverride->GetDefaultObject());
114       Если (UIInterface!=nullptr)
116         Если (UIInterface->IsSupportingCommandClass(Command->GetClass()))
118           Записывает в UIToUse значение Command->UIOverride
122     Записывает в Command->UI значение NewObject<UObject>(GetTransientPackage(),UIToUse)
123     Вызывает Cast<IUTBUICommand>(Command->UI)->SetCommand(Command)
124     Операция — WrapBox->AddSlot() .FillEmptySpace(false) [ SNew(SBox) .WidthOverride(120) .HeightOverride(70) [ Cast<IUTBUICommand>(Command->UI)->GetUI() ] ]
136 Возвращает ScrollBox
```

<a id="sym-352185"></a>

## UUTBDefaultUITemplate::BuildTabUI::__anon874ca2c50102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 37 · function

```
UUTBDefaultUITemplate::BuildTabUI::__anon874ca2c50102()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [Tab]
38 Возвращает Tab->IsSettingShouldBeVisible?EVisibility::Visible:EVisibility::Collapsed
```

<a id="sym-352186"></a>

## UUTBDefaultUITemplate::BuildTabUI::__anon874ca2c50202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 46 · function

```
UUTBDefaultUITemplate::BuildTabUI::__anon874ca2c50202()
```

Лямбда AST · строки 46–55

```
45 Захват лямбды — [Tab]
48 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem=GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
49 Если (IsValid(AssetEditorSubsystem) )
51   Вызывает AssetEditorSubsystem->OpenEditorForAsset(Tab)
54 Возвращает FReply::Handled()
```

<a id="sym-352187"></a>

## UUTBToolBarTabUI::BuildTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 140 · function

```
TSharedPtr<SWidget> UUTBToolBarTabUI::BuildTabUI(UUserToolBoxBaseTab * Tab,const FUITemplateParameters & Params)
```

AST · строки 140–277

```
142 Объявляет — TSharedRef<SVerticalBox> ToolBoxVBox = SNew(SVerticalBox);
143 Если (!Params.bForceHideSettingsButton)
145   Операция — ToolBoxVBox->AddSlot() .VAlign(EVerticalAlignment::VAlign_Top) .HAlign(EHorizontalAlignment::HAlign_Right) .AutoHeight() .Padding(0) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .Visibility_Lambda([Tab]() { return Tab->IsSettingShouldBeVisible?EVisibility::Visible:EVisibility::Collapsed; }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Adjust")) ] .OnClicked_Lambda([Tab]() { UAssetEditorSubsystem* AssetEditorSubsystem=GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); if (IsValid(AssetEditorSubsystem) ) { AssetEditorSubsystem->OpenEditorForAsset(Tab); } return FReply::Handled(); }) ]
174 Объявляет — TArray<UUTBTabSection*> Sections=Tab->GetSections();
175 Объявляет — TMap<FString,TArray<TSharedPtr<FUICommandInfo>>> UICommandInfosPerSection;
176 Объявляет — TSharedPtr<class FUICommandList> TabCommands = MakeShareable(new FUICommandList);
177 Перебор — for (UUTBTabSection* Section:Sections)
179   Объявляет — TSharedPtr<FBindingContext> BindingContext= MakeShared<FBindingContext>(FName(FString("UTB.")+Tab->GetName()+"."+Section->GetName()),FText::FromString(FString("UTB.")+Tab->GetName()+"."+Section->GetName()),NAME_None,FAppStyle::Get().GetStyleSetName());
180   Объявляет — TSharedPtr<FToolBarBuilder> ToolbarBuilder=GetBuilder(TabCommands, FMultiBoxCustomization(FName(Tab->Name)));
181   Вызывает ToolbarBuilder->SetStyle(&FAppStyle::Get(), "PaletteToolBar")
182   Объявляет — FSlateIcon EmptyIcon(FAppStyle::Get().GetStyleSetName(),"TableView.Header.Column");
183   Объявляет — int CommandCounter=0;
184   Перебор — for (UUTBBaseCommand* Command:Section->Commands)
186     Объявляет — FString CommandName=Command->Name+"_"+FString::FromInt(CommandCounter);
187     Объявляет — TSharedPtr<FUICommandInfo> CommandInfo=FInputBindingManager::Get().FindCommandInContext(BindingContext->GetContextName(),FName(CommandName));
188     Если (CommandInfo.IsValid())
190       Вызывает FInputBindingManager::Get().RemoveInputCommand(BindingContext.ToSharedRef(),CommandInfo.ToSharedRef())
192     Вызывает FUICommandInfo::MakeCommandInfo( BindingContext.ToSharedRef(), CommandInfo,FName(CommandName), FText::FromString(Command->Name), FText::FromString(Command->Tooltip), Command->IconPath.IsEmpty()?EmptyIcon: FSlateIcon(FUserToolBoxStyle::GetStyleSetName(), FName(Command->IconPath)), EUserInterfaceActionType::Button,FInputChord(),FInputChord(),NAME_None )
201     Вызывает TabCommands->MapAction(CommandInfo,FExecuteAction::CreateUObject(Command,&UUTBBaseCommand::ExecuteCommand))
202     Объявляет — UClass * UIToUse=UBaseCommandNativeUI::StaticClass();
203     Если (Tab->DefaultCommandUIOverride!=nullptr)
205       Объявляет — IUTBUICommand* UIInterface=Cast<IUTBUICommand>(Tab->DefaultCommandUIOverride->GetDefaultObject());
206       Если (UIInterface!=nullptr)
208         Если (UIInterface->IsSupportingCommandClass(Command->GetClass()))
210           Записывает в UIToUse значение Tab->DefaultCommandUIOverride
214     Если (Command->UIOverride!=nullptr)
216       Объявляет — IUTBUICommand* UIInterface=Cast<IUTBUICommand>(Command->UIOverride->GetDefaultObject());
217       Если (UIInterface!=nullptr)
219         Если (UIInterface->IsSupportingCommandClass(Command->GetClass()))
221           Записывает в UIToUse значение Command->UIOverride
225     Записывает в Command->UI значение NewObject<UObject>(GetTransientPackage(),UIToUse)
226     Вызывает Cast<IUTBUICommand>(Command->UI)->SetCommand(Command)
227     Если (UIToUse!=UBaseCommandNativeUI::StaticClass())
229       Вызывает ToolbarBuilder->AddToolBarWidget(Cast<IUTBUICommand>(Command->UI)->GetUI())
231     Иначе
233       Вызывает ToolbarBuilder->AddToolBarButton(CommandInfo)
235     Вызывает ToolbarBuilder->AddSeparator()
236     Операция — CommandCounter++
238   Объявляет — FString SectionName=Section->SectionName;
239   Если (Params.bPostfixSectionWithTabName)
241     Обновляет SectionName операцией += с " - "+Tab->Name
243   Если (Params.bPrefixSectionWithTabName)
245     Записывает в SectionName значение Tab->Name+" - "+SectionName
248   Операция — ToolBoxVBox->AddSlot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Top) .Padding(FMargin(0.0, 0.0)) [ SNew(SExpandableArea) .AreaTitle(FText::FromString(SectionName)) .AreaTitleFont(FAppStyle::Get().GetFontStyle("NormalFont")) .BorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaHeader")) .BodyBorderImage(FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaBody")) .HeaderPadding(FMargin(4.f)) .InitiallyCollapsed(true) .Padding(FMargin(4.0, 0.0)) .BodyContent() [ SNew(SBox) [ ToolbarBuilder->MakeWidget() ] ] ]
270 Операция — ToolBoxVBox->AddSlot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) ]
276 Возвращает ToolBoxVBox
```

<a id="sym-352188"></a>

## UUTBToolBarTabUI::BuildTabUI::__anon874ca2c50302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 154 · function

```
UUTBToolBarTabUI::BuildTabUI::__anon874ca2c50302()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [Tab]
155 Возвращает Tab->IsSettingShouldBeVisible?EVisibility::Visible:EVisibility::Collapsed
```

<a id="sym-352189"></a>

## UUTBToolBarTabUI::BuildTabUI::__anon874ca2c50402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 163 · function

```
UUTBToolBarTabUI::BuildTabUI::__anon874ca2c50402()
```

Лямбда AST · строки 163–170

```
162 Захват лямбды — [Tab]
164 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem=GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
165 Если (IsValid(AssetEditorSubsystem) )
167   Вызывает AssetEditorSubsystem->OpenEditorForAsset(Tab)
169 Возвращает FReply::Handled()
```

<a id="sym-352190"></a>

## UUTBToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 280 · function

```
TSharedPtr<FToolBarBuilder> UUTBToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,const bool InForceSmallIcons)
```

AST · строки 280–284

```
283 Возвращает MakeShareable(new FToolBarBuilder(InCommandList,InCustomization,InExtender,InForceSmallIcons))
```

<a id="sym-352191"></a>

## UUTBPaletteTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 286 · function

```
TSharedPtr<FToolBarBuilder> UUTBPaletteTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,const bool InForceSmallIcons)
```

AST · строки 286–290

```
289 Возвращает MakeShareable(new FUniformToolBarBuilder(InCommandList,InCustomization,InExtender,InForceSmallIcons))
```

<a id="sym-352192"></a>

## UUTBVerticalToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 292 · function

```
TSharedPtr<FToolBarBuilder> UUTBVerticalToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,const bool InForceSmallIcons)
```

AST · строки 292–296

```
295 Возвращает MakeShareable(new FVerticalToolBarBuilder(InCommandList,InCustomization,InExtender,InForceSmallIcons))
```

<a id="sym-352193"></a>

## UUTBSlimHorizontalToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBBaseUITab.cpp, строка 298 · function

```
TSharedPtr<FToolBarBuilder> UUTBSlimHorizontalToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,const bool InForceSmallIcons)
```

AST · строки 298–302

```
301 Возвращает MakeShareable(new FSlimHorizontalToolBarBuilder(InCommandList,InCustomization,InExtender,InForceSmallIcons))
```

<a id="sym-352194"></a>

## UUTBEditorUtilityBlueprintFactory::UUTBEditorUtilityBlueprintFactory

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 19 · function

```
UUTBEditorUtilityBlueprintFactory::UUTBEditorUtilityBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
24 Записывает в SupportedClass значение UUTBEditorBlueprint::StaticClass()
```

<a id="sym-352195"></a>

## UUTBEditorUtilityBlueprintFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 26 · function

```
UObject * UUTBEditorUtilityBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 26–34

```
29 Вызывает check(InClass->IsChildOf(UBlueprint::StaticClass()))
32 Возвращает FKismetEditorUtilities::CreateBlueprint(UUserToolBoxBaseBlueprint::StaticClass(), InParent, InName, BPTYPE_Normal, UUTBEditorBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-352196"></a>

## UUTBEditorUtilityBlueprintFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 36 · function

```
bool UUTBEditorUtilityBlueprintFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-352197"></a>

## FUTBCommandFactoryFilter::IsClassAllowed

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 50 · function

```
bool FUTBCommandFactoryFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 50–62

```
52 Если (DisallowedChildOfClasses.Num() == 0 && AllowedChildOfClasses.Num() == 0)
54   Возвращает true
58 Объявляет — bool IsOk=InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfClasses, InClass) != EFilterReturn::Failed;
59 Записывает в IsOk значение IsOk && InFilterFuncs->IfInChildOfClassesSet(DisallowedChildOfClasses, InClass) == EFilterReturn::Failed
60 Возвращает IsOk
```

<a id="sym-352198"></a>

## FUTBCommandFactoryFilter::IsUnloadedClassAllowed

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 64 · function

```
bool FUTBCommandFactoryFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 64–73

```
66 Если (DisallowedChildOfClasses.Num() == 0 && AllowedChildOfClasses.Num() == 0)
68   Возвращает true
71 Возвращает InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfClasses, InUnloadedClassData) != EFilterReturn::Failed && (InFilterFuncs->IfInChildOfClassesSet(DisallowedChildOfClasses, InUnloadedClassData) == EFilterReturn::Failed)
72 Операция — ;
```

<a id="sym-352199"></a>

## UUTBCommandFactory::UUTBCommandFactory

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 78 · function

```
UUTBCommandFactory::UUTBCommandFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 78–85

```
79 Инициализирует — : Super(ObjectInitializer)
81 Записывает в bCreateNew значение true
82 Записывает в bEditAfterNew значение true
83 Записывает в SupportedClass значение UUTBBaseCommand::StaticClass()
84 Записывает в ParentClass значение nullptr
```

<a id="sym-352200"></a>

## UUTBCommandFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 86 · function

```
UObject * UUTBCommandFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 86–91

```
89 Объявляет — UUTBBaseCommand* Command = NewObject<UUTBBaseCommand>(InParent, ParentClass, InName, Flags);
90 Возвращает Command
```

<a id="sym-352201"></a>

## UUTBCommandFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 93 · function

```
bool UUTBCommandFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-352202"></a>

## UUTBCommandFactory::ConfigureProperties

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 98 · function

```
bool UUTBCommandFactory::ConfigureProperties()
```

AST · строки 98–221

```
100 Объявляет — TArray<UClass*> ValidClasses;
101 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
104   Если (ClassIterator->GetName().StartsWith(TEXT("SKEL_")) || ClassIterator->GetName().StartsWith(TEXT("REINST_")))
106     Переходит к следующей итерации — continue;
108   Если (ClassIterator->IsChildOf(UUTBBaseCommand::StaticClass()) && *ClassIterator != UUTBBaseCommand::StaticClass() && *ClassIterator != UUserToolBoxBaseBlueprint::StaticClass())
110     Вызывает ValidClasses.Add(*ClassIterator)
113 Объявляет — TMap<FString,TArray<UClass*>> CDOPerCategory;
114 Перебор — for (UClass* ValidClass:ValidClasses)
116   Объявляет — UUTBBaseCommand* CDO =Cast<UUTBBaseCommand>(ValidClass->GetDefaultObject());
117   Если (IsValid(CDO))
119     Вызывает CDOPerCategory.FindOrAdd(CDO->Category).Add(ValidClass)
122 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(FText::FromString("Pick a parent command")) .ClientSize(FVector2D(200.f, 300.0f)) .IsTopmostWindow(true);
129 Операция — struct TreeNode { bool bIsCategory= false; UClass* CommandClass; FString Name; TArray<TSharedPtr<TreeNode>> Children; }
136 Объявляет — TArray<TSharedPtr<TreeNode>> Tree;
137 Перебор — for (TTuple<FString,TArray<UClass*>> Category:CDOPerCategory)
139   Объявляет — FString CategoryFullName=Category.Key;
140   Если (CategoryFullName.IsEmpty())
142     Записывает в CategoryFullName значение "Uncategorized"
145   Объявляет — TArray<FString> CategoriesSplit;
146   Вызывает CategoryFullName.ParseIntoArray(CategoriesSplit,TEXT("|"),1)
147   Объявляет — TArray<TSharedPtr<TreeNode>>* CurrentArray=&Tree;
148   Цикл с условием — while (!CategoriesSplit.IsEmpty())
150     Объявляет — TSharedPtr<TreeNode>* CurrentNode= CurrentArray->FindByPredicate([&CategoriesSplit](TSharedPtr<TreeNode> Node) { return CategoriesSplit[0].Compare(Node->Name)==0; });
154     Если (CurrentNode==nullptr)
156       Объявляет — TSharedPtr<TreeNode> NewNode=CurrentArray->Add_GetRef(MakeShared<TreeNode>());
157       Записывает в NewNode->bIsCategory значение true
158       Записывает в NewNode->Name значение CategoriesSplit[0]
159       Записывает в CurrentNode значение &NewNode
162     Записывает в CurrentArray значение &(*CurrentNode)->Children
163     Вызывает CategoriesSplit.RemoveAt(0)
165   Перебор — for (UClass* ValidClass:Category.Value)
167     Объявляет — TSharedPtr<TreeNode> NewNode=CurrentArray->Add_GetRef(MakeShared<TreeNode>());
168     Записывает в NewNode->Name значение ValidClass->GetName()
169     Записывает в NewNode->bIsCategory значение false
170     Записывает в NewNode->CommandClass значение ValidClass
173 Объявляет — UClass* SelectedValue;
174 Вызывает Window->SetContent( SNew(SScrollBox) +SScrollBox::Slot() [ SNew(STreeView<TSharedPtr<TreeNode>>) .TreeItemsSource(&Tree) .OnGenerateRow(STreeView<TSharedPtr<TreeNode>>::FOnGenerateRow::CreateLambda([](TSharedPtr<TreeNode> Node,const TSharedRef<STableViewBase>& OwnerTable) { TSharedPtr<STextBlock> TextBlock; if (Node.IsValid()) { SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name)); } else { SAssignNew(TextBlock,STextBlock).Text(FText::FromString("Invalid node")); } return SNew(STableRow<TSharedPtr<TreeNode>>,OwnerTable) [ TextBlock.ToSharedRef() ]; })) .OnGetChildren(STreeView<TSharedPtr<TreeNode>>::FOnGetChildren::CreateLambda([](TSharedPtr<TreeNode> ParentNode,TArray<TSharedPtr<TreeNode>>& Children) { Children=ParentNode->Children; })) .OnMouseButtonClick(STreeView<TSharedPtr<TreeNode>>::FOnMouseButtonClick::CreateLambda([&SelectedValue,&Window](TSharedPtr<TreeNode> Node) { if (!Node->bIsCategory) { SelectedValue=Node->CommandClass; Window->RequestDestroyWindow(); } })) ] )
211 Вызывает GEditor->EditorAddModalWindow(Window)
212 Если (IsValid(SelectedValue))
214   Записывает в ParentClass значение SelectedValue
216 Иначе
218   Записывает в ParentClass значение nullptr
220 Возвращает ParentClass!=nullptr
```

<a id="sym-352203"></a>

## UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 151 · function

```
UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0102(TSharedPtr<TreeNode> Node)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [&CategoriesSplit]
152 Возвращает CategoriesSplit[0].Compare(Node->Name)==0
```

<a id="sym-352204"></a>

## UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 181 · function

```
UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0202(TSharedPtr<TreeNode> Node,const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 181–195

```
180 Захват лямбды — []
182 Объявляет — TSharedPtr<STextBlock> TextBlock;
183 Если (Node.IsValid())
185   Вызывает SAssignNew(TextBlock,STextBlock).Text(FText::FromString(Node->Name))
187 Иначе
189   Вызывает SAssignNew(TextBlock,STextBlock).Text(FText::FromString("Invalid node"))
191 Возвращает SNew(STableRow<TSharedPtr<TreeNode>>,OwnerTable) [ TextBlock.ToSharedRef() ]
```

<a id="sym-352205"></a>

## UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 197 · function

```
UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0302(TSharedPtr<TreeNode> ParentNode,TArray<TSharedPtr<TreeNode>>& Children)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Записывает в Children значение ParentNode->Children
```

<a id="sym-352206"></a>

## UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 201 · function

```
UUTBCommandFactory::ConfigureProperties::__anon37f2e24d0402(TSharedPtr<TreeNode> Node)
```

Лямбда AST · строки 201–207

```
200 Захват лямбды — [&SelectedValue,&Window]
202 Если (!Node->bIsCategory)
204   Записывает в SelectedValue значение Node->CommandClass
205   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-352207"></a>

## UUTBCommandTabFactory::UUTBCommandTabFactory

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 224 · function

```
UUTBCommandTabFactory::UUTBCommandTabFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 224–230

```
225 Инициализирует — : Super(ObjectInitializer)
227 Записывает в bCreateNew значение true
228 Записывает в bEditAfterNew значение true
229 Записывает в SupportedClass значение UUserToolBoxBaseTab::StaticClass()
```

<a id="sym-352208"></a>

## UUTBCommandTabFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 231 · function

```
UObject * UUTBCommandTabFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 231–236

```
234 Объявляет — UUserToolBoxBaseTab* Tab = NewObject<UUserToolBoxBaseTab>(InParent, UUserToolBoxBaseTab::StaticClass(), InName, Flags);
235 Возвращает Tab
```

<a id="sym-352209"></a>

## UUTBCommandTabFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 238 · function

```
bool UUTBCommandTabFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-352210"></a>

## UIconTrackerFactory::UIconTrackerFactory

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 243 · function

```
UIconTrackerFactory::UIconTrackerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 243–249

```
244 Инициализирует — : Super(ObjectInitializer)
246 Записывает в bCreateNew значение true
247 Записывает в bEditAfterNew значение true
248 Записывает в SupportedClass значение UIconsTracker::StaticClass()
```

<a id="sym-352211"></a>

## UIconTrackerFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 250 · function

```
UObject * UIconTrackerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 250–254

```
253 Возвращает NewObject<UIconsTracker>(InParent, UIconsTracker::StaticClass(), InName, Flags)
```

<a id="sym-352212"></a>

## UIconTrackerFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UTBFactory.cpp, строка 256 · function

```
bool UIconTrackerFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 256–259

```
258 Возвращает true
```

<a id="sym-352213"></a>

## UUserToolBoxBaseBlueprint::Execute

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxBaseBlueprint.cpp, строка 6 · function

```
void UUserToolBoxBaseBlueprint::Execute()
```

Передаёт управление Command без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает Command()
```

<a id="sym-352214"></a>

## FUserToolBoxCoreModule::StartupModule

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxCore.cpp, строка 12 · function

```
void FUserToolBoxCoreModule::StartupModule()
```

AST · строки 12–18

```
15 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
16 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UUTBBaseCommand::StaticClass()->GetFName(),FOnGetDetailCustomizationInstance::CreateStatic(&FBaseCommandCustomization::MakeInstance))
```

<a id="sym-352215"></a>

## FUserToolBoxCoreModule::ShutdownModule

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxCore.cpp, строка 20 · function

```
void FUserToolBoxCoreModule::ShutdownModule()
```

AST · строки 20–24

```
21 Пустое тело функции.
```

<a id="sym-352216"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxCore.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogUserToolBoxCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-352217"></a>

## UUserToolBoxFunctionLibrary::GetBrushById

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.cpp, строка 9 · function

```
const FSlateBrush & UUserToolBoxFunctionLibrary::GetBrushById(FString Name)
```

Границы Ctags · строки 9–17

```
11 Объявляет — const FSlateBrush* Ret=FUserToolBoxStyle::Get().GetBrush(FName(Name));
12 Если (Ret==nullptr)
14   Возвращает DefaultBrush
16 Возвращает *Ret
```

<a id="sym-352218"></a>

## UUserToolBoxFunctionLibrary::GetAllSlateStyle

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.cpp, строка 19 · function

```
TArray<FName> UUserToolBoxFunctionLibrary::GetAllSlateStyle()
```

AST · строки 19–31

```
21 Объявляет — TArray<FName> Names;
23 Вызывает FSlateStyleRegistry::IterateAllStyles( [&](const ISlateStyle& Style) { Names.Add(Style.GetStyleSetName()); return true; } )
30 Возвращает Names
```

<a id="sym-352219"></a>

## UUserToolBoxFunctionLibrary::GetAllSlateStyle::__anon5b761feb0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.cpp, строка 25 · function

```
UUserToolBoxFunctionLibrary::GetAllSlateStyle::__anon5b761feb0102(const ISlateStyle& Style)
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [&]
26 Вызывает Names.Add(Style.GetStyleSetName())
27 Возвращает true
```

<a id="sym-352220"></a>

## UUserToolBoxFunctionLibrary::GetBrushByStyleAndId

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.cpp, строка 33 · function

```
const FSlateBrush & UUserToolBoxFunctionLibrary::GetBrushByStyleAndId(FName StyleName,FName Id)
```

Границы Ctags · строки 33–48

```
37 Объявляет — const ISlateStyle* Style= FSlateStyleRegistry::FindSlateStyle(StyleName);
38 Если (Style==nullptr)
40   Возвращает DefaultBrush
42 Объявляет — const FSlateBrush* Brush= Style->GetBrush(Id);
43 Если (Brush==nullptr)
45   Возвращает DefaultBrush
47 Возвращает *Brush
```

<a id="sym-352221"></a>

## UUserToolBoxFunctionLibrary::GetBrushById

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.h, строка 20 · prototype

```
const FSlateBrush & UUserToolBoxFunctionLibrary::GetBrushById(FString Name)
```

[Разбор связанной реализации](symbols-0353.md#sym-352217)

<a id="sym-352222"></a>

## UUserToolBoxFunctionLibrary::GetAllSlateStyle

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.h, строка 23 · prototype

```
TArray<FName> UUserToolBoxFunctionLibrary::GetAllSlateStyle()
```

[Разбор связанной реализации](symbols-0353.md#sym-352218)

<a id="sym-352223"></a>

## UUserToolBoxFunctionLibrary::GetBrushByStyleAndId

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxFunctionLibrary.h, строка 26 · prototype

```
const FSlateBrush & UUserToolBoxFunctionLibrary::GetBrushByStyleAndId(FName StyleName,FName Id)
```

[Разбор связанной реализации](symbols-0353.md#sym-352220)

<a id="sym-352224"></a>

## FUserToolBoxStyle::Initialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 18 · function

```
void FUserToolBoxStyle::Initialize()
```

AST · строки 18–25

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-352225"></a>

## FUserToolBoxStyle::Shutdown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 27 · function

```
void FUserToolBoxStyle::Shutdown()
```

AST · строки 27–32

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
30 Вызывает ensure(StyleInstance.IsUnique())
31 Вызывает StyleInstance.Reset()
```

<a id="sym-352226"></a>

## FUserToolBoxStyle::GetStyleSetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 34 · function

```
FName FUserToolBoxStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("UserToolBoxStyle"));
37 Возвращает StyleSetName
```

<a id="sym-352227"></a>

## FUserToolBoxStyle::Create

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 47 · function

```
TSharedRef<FSlateStyleSet> FUserToolBoxStyle::Create()
```

AST · строки 47–59

```
49 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("UserToolBoxStyle"));
50 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("UserToolBoxCore")->GetBaseDir() / TEXT("Resources"))
51 Вызывает Style->Set("Palette.FirstHeader",new FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(4.0, 4.0, 0.0, 0.0)))
52 Вызывает Style->Set("Palette.LastHeader",new FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(0.0, 0.0, 4.0, 4.0)))
53 Вызывает Style->Set("Palette.Header",new FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(0.0, 0.0, 0.0, 0.0)))
54 Вызывает Style->Set("Palette.UniqueHeader",new FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(4.0, 4.0, 4.0, 4.0)))
55 Вызывает Style->Set("Palette.Body",new FSlateRoundedBoxBrush(FStyleColors::Recessed, FVector4(0.0, 0.0, 0.0, 0.0)))
58 Возвращает Style
```

<a id="sym-352228"></a>

## FUserToolBoxStyle::AddExternalImageBrushes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 61 · function

```
void FUserToolBoxStyle::AddExternalImageBrushes(const TArray<FIconInfo> & IconInfos)
```

AST · строки 61–97

```
63 Если (StyleInstance==nullptr)
65   Завершает вызов без значения
68 Объявляет — bool bChanged = false;
70 Перебор — for (const FIconInfo& Info:IconInfos)
72   Объявляет — const FString Key = FString::Printf(TEXT("%s_%s"), *Info.Path, *Info.IconSize.ToString());
74   Объявляет — TUniquePtr<FSlateImageBrush>* FoundBrush = ExternalBrushes.Find(Key);
76   Если (!FoundBrush)
78     Объявляет — TUniquePtr<FSlateImageBrush> Brush = MakeUnique<FSlateImageBrush>(Info.Path, Info.IconSize);
79     Вызывает ExternalBrushes.Add(Key, MoveTemp(Brush))
80     Записывает в bChanged значение true
83   Записывает в FoundBrush значение ExternalBrushes.Find(Key)
85   Если (FoundBrush)
87     Вызывает StyleInstance->Set(*Info.Id, FoundBrush->Get())
89     Вызывает ExternalBrushIds.Add(Info.Id)
93 Если (bChanged)
95   Вызывает ReloadTextures()
```

<a id="sym-352229"></a>

## FUserToolBoxStyle::GetAvailableExternalImageBrushes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 99 · function

```
TArray<FString> FUserToolBoxStyle::GetAvailableExternalImageBrushes()
```

AST · строки 99–102

```
101 Возвращает ExternalBrushIds
```

<a id="sym-352230"></a>

## FUserToolBoxStyle::ReloadTextures

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 104 · function

```
void FUserToolBoxStyle::ReloadTextures()
```

AST · строки 104–113

```
106 Если (FSlateApplication::IsInitialized())
108   Если (auto Renderer = FSlateApplication::Get().GetRenderer())
110     Вызывает Renderer->ReloadTextureResources()
```

<a id="sym-352231"></a>

## FUserToolBoxStyle::Get

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxStyle.cpp, строка 115 · function

```
const ISlateStyle & FUserToolBoxStyle::Get()
```

Границы Ctags · строки 115–118

```
117 Возвращает *StyleInstance
```

<a id="sym-352232"></a>

## FAssetTypeActions_UTBBaseTab::GetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 45 · function

```
FText FAssetTypeActions_UTBBaseTab::GetName() const
```

Возвращает результат FText::FromString с аргументами "User ToolBox Tab". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FText::FromString("User ToolBox Tab")
```

<a id="sym-352233"></a>

## FAssetTypeActions_UTBBaseTab::GetTypeColor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 46 · function

```
FColor FAssetTypeActions_UTBBaseTab::GetTypeColor() const
```

Возвращает результат FColor с аргументами 169, 50, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FColor(169, 50, 0)
```

<a id="sym-352234"></a>

## FAssetTypeActions_UTBBaseTab::GetSupportedClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 47 · function

```
UClass * FAssetTypeActions_UTBBaseTab::GetSupportedClass() const
```

Возвращает результат UUserToolBoxBaseTab::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает UUserToolBoxBaseTab::StaticClass()
```

<a id="sym-352235"></a>

## FAssetTypeActions_UTBBaseTab::GetCategories

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 48 · function

```
uint32 FAssetTypeActions_UTBBaseTab::GetCategories()
```

AST · строки 48–48

```
48 Возвращает UUserToolboxSubsystem::AssetCategory
```

<a id="sym-352236"></a>

## FAssetTypeActions_UTBBaseTab::OpenAssetEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 49 · function

```
void FAssetTypeActions_UTBBaseTab::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 49–67

```
52 Объявляет — TArray<UUserToolBoxBaseTab*> Tabs;
53 Перебор — for (UObject* Object:InObjects)
55   Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(Object);
56   Если (IsValid(Tab))
58     Вызывает Tabs.Add(Tab)
62 Перебор — for (UUserToolBoxBaseTab* Tab:Tabs)
64   Объявляет — TSharedRef< FUTBTabEditor > NewDataTableEditor( new FUTBTabEditor() );
65   Вызывает NewDataTableEditor->InitUTBTabEditor( EToolkitMode::Standalone, EditWithinLevelEditor, Tab )
```

<a id="sym-352237"></a>

## FAssetTypeActions_UIconTracker::GetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 76 · function

```
FText FAssetTypeActions_UIconTracker::GetName() const
```

Возвращает результат FText::FromString с аргументами "Icon Tracker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает FText::FromString("Icon Tracker")
```

<a id="sym-352238"></a>

## FAssetTypeActions_UIconTracker::GetTypeColor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 77 · function

```
FColor FAssetTypeActions_UIconTracker::GetTypeColor() const
```

Возвращает результат FColor с аргументами 100, 100, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает FColor(100, 100, 0)
```

<a id="sym-352239"></a>

## FAssetTypeActions_UIconTracker::GetSupportedClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 78 · function

```
UClass * FAssetTypeActions_UIconTracker::GetSupportedClass() const
```

Возвращает результат UIconsTracker::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает UIconsTracker::StaticClass()
```

<a id="sym-352240"></a>

## FAssetTypeActions_UIconTracker::GetCategories

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 79 · function

```
uint32 FAssetTypeActions_UIconTracker::GetCategories()
```

AST · строки 79–79

```
79 Возвращает UUserToolboxSubsystem::AssetCategory
```

<a id="sym-352241"></a>

## __anonaa5f3f5f0102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 85 · function

```
__anonaa5f3f5f0102()
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — []
86 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->RefreshIcons()
```

<a id="sym-352242"></a>

## __anonaa5f3f5f0202

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 91 · function

```
__anonaa5f3f5f0202()
```

Лямбда AST · строки 91–93

```
91 Захват лямбды — []
92 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->UpdateLevelViewportWidget()
```

<a id="sym-352243"></a>

## __anonaa5f3f5f0302

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 97 · function

```
__anonaa5f3f5f0302()
```

Лямбда AST · строки 97–99

```
97 Захват лямбды — []
98 Вызывает GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->RegisterDrawer()
```

<a id="sym-352244"></a>

## UUserToolboxSubsystem::RegisterTabData

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 103 · function

```
void UUserToolboxSubsystem::RegisterTabData()
```

AST · строки 103–145

```
105 Вызывает RefreshIcons()
106 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
107 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("UserToolBox");
108 Вызывает Section.AddSubMenu("UserToolBox", FText::FromString("UserToolBox"), FText::FromString("Custom toolbox made by users"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { TArray<FAssetData> TabList=GetAvailableTabList(); for (const FAssetData& TabAssetData :TabList) { // need to handle collision bool IsActive=TabAssetData.GetTagValueRef<bool>("bIsVisibleInWindowsMenu"); if (!IsActive) { continue; } FString TabName=TabAssetData.GetTagValueRef<FString>("Name"); MenuBuilder.AddMenuEntry(FText::FromString(TabName),FText::FromString(TabName),FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this,TabAssetData,TabName]() { FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FName(TabName),FOnSpawnTab::CreateLambda([this,TabAssetData,TabName](const FSpawnTabArgs& arg) { return SNew(SDockTab) .TabRole(NomadTab) [ GenerateTabUI(TabAssetData).ToSharedRef() ]; })); FGlobalTabmanager::Get()->TryInvokeTab(FName(TabName)); }), FCanExecuteAction(), FIsActionChecked() ) ) ; } }))
144 Вызывает UpdateLevelViewportWidget()
```

<a id="sym-352245"></a>

## UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 110 · function

```
UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 110–143

```
109 Захват лямбды — [this]
111 Объявляет — TArray<FAssetData> TabList=GetAvailableTabList();
112 Перебор — for (const FAssetData& TabAssetData :TabList)
115   Объявляет — bool IsActive=TabAssetData.GetTagValueRef<bool>("bIsVisibleInWindowsMenu");
116   Если (!IsActive)
118     Переходит к следующей итерации — continue;
120   Объявляет — FString TabName=TabAssetData.GetTagValueRef<FString>("Name");
121   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(TabName),FText::FromString(TabName),FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this,TabAssetData,TabName]() { FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FName(TabName),FOnSpawnTab::CreateLambda([this,TabAssetData,TabName](const FSpawnTabArgs& arg) { return SNew(SDockTab) .TabRole(NomadTab) [ GenerateTabUI(TabAssetData).ToSharedRef() ]; })); FGlobalTabmanager::Get()->TryInvokeTab(FName(TabName)); }), FCanExecuteAction(), FIsActionChecked() ) )
```

<a id="sym-352246"></a>

## UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402::__anonaa5f3f5f0502

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 124 · function

```
UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402::__anonaa5f3f5f0502()
```

Лямбда AST · строки 124–136

```
123 Захват лямбды — [this,TabAssetData,TabName]
125 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FName(TabName),FOnSpawnTab::CreateLambda([this,TabAssetData,TabName](const FSpawnTabArgs& arg) { return SNew(SDockTab) .TabRole(NomadTab) [ GenerateTabUI(TabAssetData).ToSharedRef() ]; }))
135 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName(TabName))
```

<a id="sym-352247"></a>

## UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402::__anonaa5f3f5f0502::__anonaa5f3f5f0602

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 126 · function

```
UUserToolboxSubsystem::RegisterTabData::__anonaa5f3f5f0402::__anonaa5f3f5f0502::__anonaa5f3f5f0602(const FSpawnTabArgs& arg)
```

Лямбда AST · строки 126–134

```
125 Захват лямбды — [this,TabAssetData,TabName]
128 Возвращает SNew(SDockTab) .TabRole(NomadTab) [ GenerateTabUI(TabAssetData).ToSharedRef() ]
```

<a id="sym-352248"></a>

## UUserToolboxSubsystem::GetAvailableTabList

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 146 · function

```
TArray<FAssetData> UUserToolboxSubsystem::GetAvailableTabList()
```

AST с фрагментами · строки 146–168

```
148 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
149 Объявляет — FARFilter Filter;
150 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
151 Вызывает Filter.ClassPaths.Add(UUserToolBoxBaseTab::StaticClass()->GetClassPathName())
152 Записывает в Filter.bRecursivePaths значение true
153 Записывает в Filter.bRecursiveClasses значение true
154 Объявляет — TArray<FAssetData> AssetDatas;
155 Вызывает AssetRegistry.GetAssets(Filter,AssetDatas)
156 Объявляет — TArray<FAssetData> TabList;
157 Перебор — for (FAssetData AssetData:AssetDatas)
159   Объявляет — UUserToolBoxBaseTab* Tab=Cast<UUserToolBoxBaseTab>(AssetData.GetAsset());
160   Если (Tab==nullptr)
162     Вызывает UE_LOGF(LogTemp,Warning,"Unable to load %ls",*AssetData.PackageName.ToString())
165   Вызывает TabList.Add(AssetData)
167 Возвращает TabList
```

<a id="sym-352249"></a>

## UUserToolboxSubsystem::PickAnIcon

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 171 · function

```
bool UUserToolboxSubsystem::PickAnIcon(FString & OutValue)
```

AST · строки 171–248

```
173 Вызывает IconOptions.Empty()
174 Вызывает IconOptions.Add(MakeShareable(new FString("None")))
175 Объявляет — TArray<FString> BrushIds=FUserToolBoxStyle::GetAvailableExternalImageBrushes();
177 Объявляет — FString CurrentValue="";
178 Перебор — for (const FString& BrushId:BrushIds)
180   Вызывает IconOptions.Add(MakeShareable(new FString(BrushId)))
182 Вызывает IconOptions.Sort([](const TSharedPtr<FString>& A, const TSharedPtr<FString>& B) { return *A<*B; })
187 Объявляет — TSharedRef<SCustomDialog> OptionsWindow = SNew(SCustomDialog) .Title(FText::FromString("Icons")) .Buttons ( { SCustomDialog::FButton(FText::FromString("Ok")), SCustomDialog::FButton(FText::FromString("Cancel")), } ) .Content() [ SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&IconOptions) .OnSelectionChanged(SListView<TSharedPtr<FString>>::FOnSelectionChanged::CreateLambda([&CurrentValue](TSharedPtr<FString> Value, ESelectInfo::Type Type) { if (Value->Compare("None")==0) { CurrentValue=""; } else { CurrentValue=*Value; } })) .OnGenerateRow_Lambda([](TSharedPtr<FString> Node,const TSharedRef<STableViewBase>& OwnerTable) { TSharedPtr<SHorizontalBox> HBox= SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock).Text(FText::FromString(*Node)) ]; if ((*Node)!="None") { HBox->AddSlot() .HAlign(HAlign_Right) [ SNew(SImage) .Image(FUserToolBoxStyle::Get().GetBrush(FName(*Node))) ] ; } return SNew(STableRow<TSharedPtr<FString>>,OwnerTable) [ HBox.ToSharedRef() ]; }) ];
241 Объявляет — const int32 PressedButtonIdx = OptionsWindow->ShowModal();
242 Если (PressedButtonIdx != 0)
244   Возвращает false
246 Записывает в OutValue значение CurrentValue
247 Возвращает true
```

<a id="sym-352250"></a>

## UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0702

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 183 · function

```
UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0702(const TSharedPtr<FString>& A, const TSharedPtr<FString>& B)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает *A<*B
```

<a id="sym-352251"></a>

## UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0802

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 203 · function

```
UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0802(TSharedPtr<FString> Value, ESelectInfo::Type Type)
```

Лямбда AST · строки 203–212

```
202 Захват лямбды — [&CurrentValue]
204 Если (Value->Compare("None")==0)
206   Записывает в CurrentValue значение ""
208 Иначе
210   Записывает в CurrentValue значение *Value
```

<a id="sym-352252"></a>

## UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0902

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 214 · function

```
UUserToolboxSubsystem::PickAnIcon::__anonaa5f3f5f0902(TSharedPtr<FString> Node,const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 214–238

```
213 Захват лямбды — []
216 Объявляет — TSharedPtr<SHorizontalBox> HBox= SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock).Text(FText::FromString(*Node)) ];
225 Если ((*Node)!="None")
227   Операция — HBox->AddSlot() .HAlign(HAlign_Right) [ SNew(SImage) .Image(FUserToolBoxStyle::Get().GetBrush(FName(*Node))) ]
234 Возвращает SNew(STableRow<TSharedPtr<FString>>,OwnerTable) [ HBox.ToSharedRef() ]
```

<a id="sym-352253"></a>

## UUserToolboxSubsystem::RefreshIcons

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 250 · function

```
void UUserToolboxSubsystem::RefreshIcons()
```

AST · строки 250–330

```
252 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
253 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
254 Объявляет — FARFilter Filter;
255 Записывает в Filter.bRecursiveClasses значение true
256 Вызывает Filter.ClassPaths.Add(UIconsTracker::StaticClass()->GetClassPathName())
257 Объявляет — TArray<FAssetData> AssetDatas;
258 Вызывает AssetRegistry.GetAssets(Filter,AssetDatas)
259 Объявляет — TArray<FIconInfo> IconDatas;
260 Перебор — for (const FAssetData& AssetData:AssetDatas)
262   Объявляет — UIconsTracker* Asset=Cast<UIconsTracker>(AssetData.GetAsset());
263   Если (IsValid(Asset))
266     Объявляет — FString Root;
267     Если (AssetData.PackageName.ToString().StartsWith("/Game/"))
269       Записывает в Root значение FPaths::ProjectDir()
271     Иначе
271       Если ( AssetData.PackageName.ToString().StartsWith("/Engine/") )
273         Записывает в Root значение FPaths::EngineDir()
275       Иначе
277         Объявляет — FString Tmp=AssetData.PackageName.ToString().RightChop(1);
278         Объявляет — int Index=0;
279         Вызывает Tmp.FindChar('/',Index)
280         Объявляет — FString PluginName=Tmp.Left(Index);
281         Объявляет — TSharedPtr<IPlugin> Plugin=IPluginManager::Get().FindPlugin(PluginName);
282         Если (Plugin!=nullptr)
284           Записывает в Root значение Plugin->GetBaseDir()
288     Если (!Root.IsEmpty())
290       Перебор — for (const FIconFolderInfo& IconFolderInfo:Asset->IconFolderInfos)
293         Объявляет — TArray<FString> IconPaths;
294         Объявляет — FString DirPath;
295         Если (FPaths::IsRelative(IconFolderInfo.FolderPath.Path))
297           Записывает в DirPath значение Root / IconFolderInfo.FolderPath.Path
299         Иначе
301           Записывает в DirPath значение IconFolderInfo.FolderPath.Path
304         Если (!FPaths::DirectoryExists(DirPath))
306           Вызывает UE_LOGF(LogUserToolBoxCore,Error," directory doesn't exist: %ls",*DirPath)
307           Переходит к следующей итерации — continue;
310         Вызывает IFileManager::Get().FindFiles(IconPaths, *DirPath, TEXT(".png"))
312         Перебор — for (const FString& IconPath:IconPaths)
314           Если (FPaths::FileExists(DirPath / IconPath))
316             Объявляет — FIconInfo Info;
317             Записывает в Info.Id значение Asset->PrefixId+IconFolderInfo.PrefixId+FPaths::GetBaseFilename(IconPath)
318             Записывает в Info.Path значение DirPath / IconPath
319             Записывает в Info.IconSize значение IconFolderInfo.IconSize
320             Вызывает IconDatas.Add(Info)
329 Вызывает FUserToolBoxStyle::AddExternalImageBrushes(IconDatas)
```

<a id="sym-352254"></a>

## UUserToolboxSubsystem::GenerateTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 331 · function

```
TSharedPtr<SWidget> UUserToolboxSubsystem::GenerateTabUI(const FAssetData Data,TSubclassOf<UUTBDefaultUITemplate> Ui,const FUITemplateParameters & Parameters)
```

AST · строки 331–352

```
333 Если (!Data.IsValid())
335   Возвращает SNullWidget::NullWidget
337 Объявляет — UUserToolBoxBaseTab* Tab= Cast<UUserToolBoxBaseTab>(Data.GetAsset());
338 Если (Tab==nullptr)
340   Возвращает SNullWidget::NullWidget
342 Вызывает RefreshIcons()
343 Если (Data.IsValid())
345   Возвращает SNew(SUserToolBoxTabWidget) .Tab(Data.GetAsset()) .UIOverride(Ui) .UIParameters(Parameters)
350 Возвращает SNew(SDockTab)
```

<a id="sym-352255"></a>

## UUserToolboxSubsystem::Initialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 353 · function

```
void UUserToolboxSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 353–375

```
355 Вызывает Super::Initialize(Collection)
356 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
357 Записывает в AssetCategory значение AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("UserToolBox")), FText::FromString("User Tool Box"))
358 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_UTBEditorBlueprint>())
359 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_UTBBaseTab>())
360 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_UIconTracker>())
362 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
363 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
364 Записывает в OnFileLoadHandle значение AssetRegistry.OnFilesLoaded().AddLambda([this](){RegisterTabData();})
366 Вызывает AssetRegistry.OnAssetAdded().AddUObject(this, &UUserToolboxSubsystem::OnAssetChanged)
367 Вызывает AssetRegistry.OnAssetRemoved().AddUObject(this, &UUserToolboxSubsystem::OnAssetChanged)
368 Вызывает AssetRegistry.OnAssetUpdatedOnDisk().AddUObject(this, &UUserToolboxSubsystem::OnAssetChanged)
370 Вызывает FUserToolBoxStyle::Initialize()
371 Вызывает FUTBEditorCommands::Register()
373 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
374 Вызывает LevelEditorModule.OnTabManagerChanged().AddUObject(this, &UUserToolboxSubsystem::ReinitializeUIs)
```

<a id="sym-352256"></a>

## UUserToolboxSubsystem::Initialize::__anonaa5f3f5f0a02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 364 · function

```
UUserToolboxSubsystem::Initialize::__anonaa5f3f5f0a02()
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [this]
364 Вызывает RegisterTabData()
```

<a id="sym-352257"></a>

## UUserToolboxSubsystem::CreateTab

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 377 · function

```
TSharedRef<SDockTab> UUserToolboxSubsystem::CreateTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 377–390

```
379 Объявляет — const FAssetData* TabAssetData = AvailableTabList.FindByPredicate([SpawnTabArgs](const FAssetData& Tab) { return Tab.GetTagValueRef<FString>("Name") == SpawnTabArgs.GetTabId().ToString(); });
385 Возвращает SNew(SDockTab) .TabRole(NomadTab) [ GEditor->GetEditorSubsystem<UUserToolboxSubsystem>()->GenerateTabUI(*TabAssetData).ToSharedRef() ]
```

<a id="sym-352258"></a>

## UUserToolboxSubsystem::CreateTab::__anonaa5f3f5f0b02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 381 · function

```
UUserToolboxSubsystem::CreateTab::__anonaa5f3f5f0b02(const FAssetData& Tab)
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [SpawnTabArgs]
382 Возвращает Tab.GetTagValueRef<FString>("Name") == SpawnTabArgs.GetTabId().ToString()
```

<a id="sym-352259"></a>

## UUserToolboxSubsystem::ReinitializeUIs

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 392 · function

```
void UUserToolboxSubsystem::ReinitializeUIs()
```

AST · строки 392–412

```
394 Записывает в AvailableTabList значение GetAvailableTabList()
395 Перебор — for (const FAssetData& TabAssetData : AvailableTabList)
397   Объявляет — FString TabName=TabAssetData.GetTagValueRef<FString>("Name");
398   Если (RegisteredDrawer.Contains(FName(TabName)))
400     Переходит к следующей итерации — continue;
403   Если (TabAssetData.GetTagValueRef<bool>("bIsVisibleInDrawer"))
405     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
406     Если (const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
408       Вызывает LevelEditorTabManager->RegisterTabSpawner(FName(TabName), FOnSpawnTab::CreateUObject(this, &UUserToolboxSubsystem::CreateTab))
```

<a id="sym-352260"></a>

## UUserToolboxSubsystem::Deinitialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 414 · function

```
void UUserToolboxSubsystem::Deinitialize()
```

AST · строки 414–456

```
416 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
417 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
419 Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
420 Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
421 Вызывает AssetRegistry.OnAssetUpdatedOnDisk().RemoveAll(this)
423 Если (OnFileLoadHandle.IsValid())
426   Вызывает AssetRegistry.OnFilesLoaded().Remove(OnFileLoadHandle)
428 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
429 Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
430 Если (ActiveLevelViewport.IsValid())
432   Если (LevelViewportOverlayWdget.IsValid())
434     Вызывает ActiveLevelViewport->RemoveOverlayWidget(LevelViewportOverlayWdget.ToSharedRef())
435     Вызывает LevelViewportOverlayWdget.Reset()
438 Если (LevelViewportOverlayWdget.IsValid())
440   Вызывает LevelViewportOverlayWdget.Reset()
442 Вызывает Super::Deinitialize()
443 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
445   Объявляет — const FUTBEditorCommands& Commands = FUTBEditorCommands::Get();
447   Объявляет — IMainFrameModule& MainFrame = FModuleManager::Get().LoadModuleChecked<IMainFrameModule>("MainFrame");
449   Объявляет — FUICommandList& ActionList = *MainFrame.GetMainFrameCommandBindings();
451   Вызывает ActionList.UnmapAction(Commands.RenameSection)
455 Вызывает FUTBEditorCommands::Unregister()
```

<a id="sym-352261"></a>

## UUserToolboxSubsystem::RegisterDrawer

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 458 · function

```
void UUserToolboxSubsystem::RegisterDrawer()
```

AST с фрагментами · строки 458–503

```
460 Объявляет — UStatusBarSubsystem* StatusBarSubsystem=GEditor->GetEditorSubsystem<UStatusBarSubsystem>();
461 Перебор — for (FName TabToUnregister:RegisteredDrawer)
465 Если (IsValid(StatusBarSubsystem))
467   Объявляет — TArray<FAssetData> TabList=GetAvailableTabList();
468   Перебор — for (const FAssetData& TabAssetData :TabList)
470     Объявляет — FString TabName=TabAssetData.GetTagValueRef<FString>("Name");
471     Если (RegisteredDrawer.Contains(FName(TabName)))
473       Переходит к следующей итерации — continue;
475     Объявляет — bool IsVisible=TabAssetData.GetTagValueRef<bool>("bIsVisibleInDrawer");
476     Если (IsVisible)
478       Объявляет — FName TabNameAsFName(TabName);
479       Объявляет — FWidgetDrawerConfig WidgetDrawerConfig(TabNameAsFName);
480       Записывает в WidgetDrawerConfig.ButtonText значение FText::FromString(TabName)
481       Записывает в WidgetDrawerConfig.ToolTipText значение FText::FromString(TabName)
482       Записывает в WidgetDrawerConfig.GetDrawerContentDelegate значение FOnGetContent::CreateLambda([this,TabAssetData]() { return GenerateTabUI(TabAssetData, nullptr).ToSharedRef(); })
487       Записывает в WidgetDrawerConfig.OnDrawerDismissedDelegate значение FOnStatusBarDrawerDismissed::CreateLambda([]( const TSharedPtr<SWidget>& widget) { UE_LOGF(LogTemp, Warning, "Dismissed") })
491       Записывает в WidgetDrawerConfig.OnDrawerOpenedDelegate значение FOnStatusBarDrawerOpened::CreateLambda([](FName StatusBarName) { UE_LOGF(LogTemp, Warning, "openned %ls",*StatusBarName.ToString()); })
495       Вызывает RegisteredDrawer.Add(FName(TabName))
496       Вызывает StatusBarSubsystem->RegisterDrawer("LevelEditor.StatusBar",MoveTemp(WidgetDrawerConfig))
```

<a id="sym-352262"></a>

## UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0c02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 483 · function

```
UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0c02()
```

Лямбда AST · строки 483–486

```
482 Захват лямбды — [this,TabAssetData]
484 Возвращает GenerateTabUI(TabAssetData, nullptr).ToSharedRef()
```

<a id="sym-352263"></a>

## UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0d02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 488 · function

```
UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0d02( const TSharedPtr<SWidget>& widget)
```

Лямбда AST с фрагментами · строки 488–490

```
487 Захват лямбды — []
489 Вызывает UE_LOGF(LogTemp, Warning, "Dismissed")
```

<a id="sym-352264"></a>

## UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0e02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 492 · function

```
UUserToolboxSubsystem::RegisterDrawer::__anonaa5f3f5f0e02(FName StatusBarName)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — []
493 Вызывает UE_LOGF(LogTemp, Warning, "openned %ls",*StatusBarName.ToString())
```

<a id="sym-352265"></a>

## UUserToolboxSubsystem::UpdateLevelViewportWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 505 · function

```
void UUserToolboxSubsystem::UpdateLevelViewportWidget()
```

AST · строки 505–648

```
507 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
508 Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveLevelViewport();
509 Вызывает RegisterDrawer()
510 Объявляет — TArray<FAssetData> TabToAdd;
511 Если (ActiveLevelViewport.IsValid())
513   Если (LevelViewportOverlayWdget.IsValid())
515     Вызывает ActiveLevelViewport->RemoveOverlayWidget(LevelViewportOverlayWdget.ToSharedRef())
516     Вызывает LevelViewportOverlayWdget.Reset()
518   Объявляет — TArray<FAssetData> TabList=GetAvailableTabList();
519   Перебор — for (const FAssetData& TabAssetData :TabList)
522     Объявляет — bool IsVisible=TabAssetData.GetTagValueRef<bool>("bIsVisibleInViewportOverlay");
523     Если (IsVisible)
525       Вызывает TabToAdd.Add(TabAssetData)
528   Если (!TabToAdd.IsEmpty())
530     Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
531     Записывает в LevelViewportOverlayWdget значение SNew(SConstraintCanvas) +SConstraintCanvas::Slot() .Anchors(FAnchors(0.0f,.0f)) .Alignment(FVector2d(0.0,0.0f)) .Offset(FMargin(0.0f,138.0f,0.0,0.0f)) .AutoSize(true) [ SNew(SBox) .MaxDesiredWidth(250) [ SAssignNew(VerticalBox,SVerticalBox) ] ]
545     Объявляет — int Index=0;
546     Перебор — for (FAssetData& TabAssetData:TabToAdd)
548       Объявляет — FName HeaderStyle="Palette.Header";
549       Если (TabToAdd.Num()==1)
551         Записывает в HeaderStyle значение "Palette.UniqueHeader"
553       Иначе
555         Если (Index==0)
557           Записывает в HeaderStyle значение "Palette.FirstHeader"
559         Если (Index==TabToAdd.Num()-1)
561           Записывает в HeaderStyle значение "Palette.LastHeader"
564       Объявляет — FString TabName=TabAssetData.GetTagValueRef<FString>("Name");
565       Объявляет — FUITemplateParameters Params;
566       Записывает в Params.bForceHideSettingsButton значение true
567       Записывает в Params.bPrefixSectionWithTabName значение false
568       Объявляет — TSharedPtr<FCurveSequence> CurveSequence= MakeShared<FCurveSequence>(0,.3,ECurveEaseFunction::CubicIn);
569       Объявляет — const FSlateRenderTransform Rotate90(FQuat2D(FMath::DegreesToRadians(90.f)));
570       Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBox) .MinDesiredHeight(100) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .WidthOverride(20) .Clipping(EWidgetClipping::Inherit) [ SNew(SButton) .ContentPadding(FMargin(5,10,0,10)) .Clipping(EWidgetClipping::Inherit) .OnClicked_Lambda([CurveSequence,this]() { if (CurveSequence->GetSequenceTime()<0.1) { CurveSequence->Play(LevelViewportOverlayWdget->AsShared()); } if (CurveSequence->GetSequenceTime()>0.9) { CurveSequence->PlayReverse(LevelViewportOverlayWdget->AsShared()); } return FReply::Handled(); }) [ SNew(SVerticalTextBlock) .Clipping(EWidgetClipping::Inherit) .Text(FText::FromString(TabName)) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SBorder) .Padding(0) .DesiredSizeScale_Lambda([CurveSequence]() { return FVector2d(CurveSequence->GetLerp(),1); }) .Visibility_Lambda([CurveSequence]() { return CurveSequence->GetLerp()<0.1?EVisibility::Collapsed:EVisibility::Visible; }) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Recessed")) [ GenerateTabUI(TabAssetData, UUTBVerticalToolBarTabUI::StaticClass(),Params).ToSharedRef() ] ] ] ]
635       Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SSpacer).Size(FVector(20.0,20.0,20.0)) ]
640       Операция — Index++
642     Если (LevelViewportOverlayWdget.IsValid())
644       Вызывает ActiveLevelViewport->AddOverlayWidget(LevelViewportOverlayWdget.ToSharedRef())
```

<a id="sym-352266"></a>

## UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f0f02

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 592 · function

```
UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f0f02()
```

Лямбда AST · строки 592–602

```
591 Захват лямбды — [CurveSequence,this]
593 Если (CurveSequence->GetSequenceTime()<0.1)
595   Вызывает CurveSequence->Play(LevelViewportOverlayWdget->AsShared())
597 Если (CurveSequence->GetSequenceTime()>0.9)
599   Вызывает CurveSequence->PlayReverse(LevelViewportOverlayWdget->AsShared())
601 Возвращает FReply::Handled()
```

<a id="sym-352267"></a>

## UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f1002

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 619 · function

```
UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f1002()
```

Лямбда AST · строки 619–621

```
618 Захват лямбды — [CurveSequence]
620 Возвращает FVector2d(CurveSequence->GetLerp(),1)
```

<a id="sym-352268"></a>

## UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f1102

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 623 · function

```
UUserToolboxSubsystem::UpdateLevelViewportWidget::__anonaa5f3f5f1102()
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — [CurveSequence]
624 Возвращает CurveSequence->GetLerp()<0.1?EVisibility::Collapsed:EVisibility::Visible
```

<a id="sym-352269"></a>

## UUserToolboxSubsystem::OnAssetChanged

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Private/UserToolBoxSubsystem.cpp, строка 650 · function

```
void UUserToolboxSubsystem::OnAssetChanged(const FAssetData & InAssetData)
```

AST · строки 650–662

```
652 Если (InAssetData.AssetClassPath != UIconsTracker::StaticClass()->GetClassPathName())
654   Завершает вызов без значения
657 Объявляет — UIconsTracker* Asset = Cast<UIconsTracker>(InAssetData.GetAsset());
658 Если (IsValid(Asset))
660   Вызывает RefreshIcons()
```

<a id="sym-352270"></a>

## SCommandPickMenuWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 25 · function

```
SCommandPickMenuWidget::SLATE_BEGIN_ARGS(SCommandPickMenuWidget)
```

AST · строки 25–30

```
27 Инициализирует — :_OnCommandSelectionChanged()
28 Пустое тело функции.
```

<a id="sym-352271"></a>

## SCommandPickMenuWidget::SLATE_EVENT

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 31 · prototype

```
SCommandPickMenuWidget::SLATE_EVENT(FOnCommandSelectedChanged,OnCommandSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-352272"></a>

## SCommandPickMenuWidget::~SCommandPickMenuWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 39 · prototype

```
SCommandPickMenuWidget::~SCommandPickMenuWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352018)

<a id="sym-352273"></a>

## SCommandPickMenuWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 41 · prototype

```
void SCommandPickMenuWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352019)

<a id="sym-352274"></a>

## SCommandPickMenuWidget::ReconstructCommandTree

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 45 · prototype

```
void SCommandPickMenuWidget::ReconstructCommandTree()
```

[Разбор связанной реализации](symbols-0353.md#sym-352027)

<a id="sym-352275"></a>

## SCommandPickMenuWidget::UpdateFilteredTreeNodes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 47 · prototype

```
void SCommandPickMenuWidget::UpdateFilteredTreeNodes(FString Text)
```

[Разбор связанной реализации](symbols-0353.md#sym-352029)

<a id="sym-352276"></a>

## SCommandPickMenuWidget::OnSetExpansionRecursive

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandPickMenu.h, строка 48 · prototype

```
void SCommandPickMenuWidget::OnSetExpansionRecursive(TSharedPtr<FCommandTreeNode> InTreeNode,bool bInIsItemExpanded)
```

[Разбор связанной реализации](symbols-0353.md#sym-352031)

<a id="sym-352277"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectPropertyModified,UUTBBaseCommand *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectPropertyModified,UUTBBaseCommand *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-352278"></a>

## SCommandDetailsView::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 15 · function

```
SCommandDetailsView::SLATE_BEGIN_ARGS(SCommandDetailsView)
```

AST · строки 15–19

```
16 Инициализирует — : _Command()
17 Пустое тело функции.
```

<a id="sym-352279"></a>

## SCommandDetailsView::SLATE_ATTRIBUTE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 22 · prototype

```
SCommandDetailsView::SLATE_ATTRIBUTE(UUTBBaseCommand *,Command)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets the text content for this editable text widget
```

<a id="sym-352280"></a>

## SCommandDetailsView::~SCommandDetailsView

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 29 · prototype

```
SCommandDetailsView::~SCommandDetailsView()
```

[Разбор связанной реализации](symbols-0353.md#sym-352033)

<a id="sym-352281"></a>

## SCommandDetailsView::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 31 · prototype

```
void SCommandDetailsView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352034)

<a id="sym-352282"></a>

## SCommandDetailsView::SetObject

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsDetailsView.h, строка 32 · prototype

```
void SCommandDetailsView::SetObject(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352036)

<a id="sym-352283"></a>

## SButtonCommandWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 18 · function

```
SButtonCommandWidget::SLATE_BEGIN_ARGS(SButtonCommandWidget)
```

AST · строки 18–23

```
19 Инициализирует — :_Content()
20 Пустое тело функции.
```

<a id="sym-352284"></a>

## SButtonCommandWidget::SLATE_DEFAULT_SLOT

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 25 · prototype

```
SButtonCommandWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-352285"></a>

## SButtonCommandWidget::~SButtonCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 32 · prototype

```
SButtonCommandWidget::~SButtonCommandWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352038)

<a id="sym-352286"></a>

## SButtonCommandWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 34 · prototype

```
void SButtonCommandWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352039)

<a id="sym-352287"></a>

## SButtonCommandWidget::OnDragDetected

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 35 · prototype

```
FReply SButtonCommandWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352040)

<a id="sym-352288"></a>

## SButtonCommandWidget::OnMouseButtonDown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 36 · prototype

```
FReply SButtonCommandWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352041)

<a id="sym-352289"></a>

## SCommandWidget::DECLARE_DELEGATE_OneParam

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 48 · function

```
SCommandWidget::DECLARE_DELEGATE_OneParam(FOnTabChangedNotify,UUserToolBoxBaseTab *)
```

Границы Ctags · строки 48–60

```
58 Пустое тело функции.
```

<a id="sym-352290"></a>

## SCommandWidget::SLATE_ATTRIBUTE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 63 · prototype

```
SCommandWidget::SLATE_ATTRIBUTE(UUTBBaseCommand *,Command)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets the text content for this editable text widget
```

<a id="sym-352291"></a>

## SCommandWidget::~SCommandWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 76 · prototype

```
SCommandWidget::~SCommandWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352043)

<a id="sym-352292"></a>

## SCommandWidget::OnDragDetected

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 77 · prototype

```
FReply SCommandWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352044)

<a id="sym-352293"></a>

## SCommandWidget::OnMouseButtonDown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 78 · prototype

```
FReply SCommandWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352045)

<a id="sym-352294"></a>

## SCommandWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 79 · prototype

```
void SCommandWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352046)

<a id="sym-352295"></a>

## SCommandWidget::OnObjectsReplacedCallback

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 81 · prototype

```
void SCommandWidget::OnObjectsReplacedCallback(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0353.md#sym-352047)

<a id="sym-352296"></a>

## SCommandWidget::OnMouseButtonUp

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 82 · prototype

```
FReply SCommandWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352061)

<a id="sym-352297"></a>

## SCommandWidget::CreateContextMenu

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 83 · prototype

```
TSharedPtr<SWidget> SCommandWidget::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0353.md#sym-352060)

<a id="sym-352298"></a>

## SCommandWidget::RegisterContextMenu

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 85 · prototype

```
void SCommandWidget::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-0353.md#sym-352054)

<a id="sym-352299"></a>

## SCommandWidget::RebuildWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/SCommandWithOptionsWidget.h, строка 86 · prototype

```
void SCommandWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352048)

<a id="sym-352300"></a>

## FCommandDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 18 · prototype

```
FCommandDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FCommandDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-352301"></a>

## FCommandDragDropOperation::FCommandDragDropOperation

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 20 · prototype

```
FCommandDragDropOperation::FCommandDragDropOperation()
```

[Разбор связанной реализации](symbols-0353.md#sym-352080)

<a id="sym-352302"></a>

## FCommandDragDropOperation::~FCommandDragDropOperation

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 21 · prototype

```
FCommandDragDropOperation::~FCommandDragDropOperation()
```

[Разбор связанной реализации](symbols-0353.md#sym-352081)

<a id="sym-352303"></a>

## FCommandDragDropOperation::New

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 23 · prototype

```
TSharedRef<FCommandDragDropOperation> FCommandDragDropOperation::New(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352082)

<a id="sym-352304"></a>

## FUTBTabEditor::FUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 35 · prototype

```
FUTBTabEditor::FUTBTabEditor()
```

[Разбор связанной реализации](symbols-0353.md#sym-352083)

<a id="sym-352305"></a>

## FUTBTabEditor::~FUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 36 · prototype

```
FUTBTabEditor::~FUTBTabEditor()
```

[Разбор связанной реализации](symbols-0353.md#sym-352084)

<a id="sym-352306"></a>

## FUTBTabEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 38 · prototype

```
FUTBTabEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCurrentSectionChange,FString)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurrentSectionChange,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-352307"></a>

## FUTBTabEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 39 · prototype

```
FUTBTabEditor::DECLARE_MULTICAST_DELEGATE(FOnSectionListChange)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSectionListChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-352308"></a>

## FUTBTabEditor::GetWorldCentricTabColorScale

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 41 · prototype

```
FLinearColor FUTBTabEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352085)

<a id="sym-352309"></a>

## FUTBTabEditor::RegisterTabSpawners

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 42 · prototype

```
void FUTBTabEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0353.md#sym-352086)

<a id="sym-352310"></a>

## FUTBTabEditor::UnregisterTabSpawners

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 43 · prototype

```
void FUTBTabEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0353.md#sym-352092)

<a id="sym-352311"></a>

## FUTBTabEditor::GetToolkitFName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 44 · prototype

```
FName FUTBTabEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352093)

<a id="sym-352312"></a>

## FUTBTabEditor::GetBaseToolkitName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 45 · prototype

```
FText FUTBTabEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352094)

<a id="sym-352313"></a>

## FUTBTabEditor::GetWorldCentricTabPrefix

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 46 · prototype

```
FString FUTBTabEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352095)

<a id="sym-352314"></a>

## FUTBTabEditor::PostUndo

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 47 · prototype

```
void FUTBTabEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0353.md#sym-352096)

<a id="sym-352315"></a>

## FUTBTabEditor::PostRedo

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 48 · prototype

```
void FUTBTabEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0353.md#sym-352097)

<a id="sym-352316"></a>

## FUTBTabEditor::InitUTBTabEditor

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 50 · prototype

```
void FUTBTabEditor::InitUTBTabEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UUserToolBoxBaseTab * Tab)
```

[Разбор связанной реализации](symbols-0353.md#sym-352098)

<a id="sym-352317"></a>

## FUTBTabEditor::GetCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 51 · prototype

```
FString FUTBTabEditor::GetCurrentSection()
```

[Разбор связанной реализации](symbols-0353.md#sym-352099)

<a id="sym-352318"></a>

## FUTBTabEditor::AddCommandToCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 56 · prototype

```
void FUTBTabEditor::AddCommandToCurrentSection(UUTBBaseCommand * InCommand)
```

[Разбор связанной реализации](symbols-0353.md#sym-352100)

<a id="sym-352319"></a>

## FUTBTabEditor::RemoveCommandFromCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 57 · prototype

```
void FUTBTabEditor::RemoveCommandFromCurrentSection(UUTBBaseCommand * InCommand,bool ShouldRebuild=false)
```

[Разбор связанной реализации](symbols-0353.md#sym-352101)

<a id="sym-352320"></a>

## FUTBTabEditor::AddCommandAt

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 59 · prototype

```
void FUTBTabEditor::AddCommandAt(UUTBBaseCommand * InCommand,FString Section,int Index)
```

[Разбор связанной реализации](symbols-0353.md#sym-352102)

<a id="sym-352321"></a>

## FUTBTabEditor::SetCurrentCommandSelection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 60 · prototype

```
void FUTBTabEditor::SetCurrentCommandSelection(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352103)

<a id="sym-352322"></a>

## FUTBTabEditor::NotifyTabHasChanged

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 61 · prototype

```
void FUTBTabEditor::NotifyTabHasChanged(UUserToolBoxBaseTab * Tab)
```

[Разбор связанной реализации](symbols-0353.md#sym-352104)

<a id="sym-352323"></a>

## FUTBTabEditor::UpdateCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 62 · prototype

```
void FUTBTabEditor::UpdateCommand(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352105)

<a id="sym-352324"></a>

## FUTBTabEditor::UpdateCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 63 · prototype

```
void FUTBTabEditor::UpdateCurrentSection()
```

[Разбор связанной реализации](symbols-0353.md#sym-352106)

<a id="sym-352325"></a>

## FUTBTabEditor::CreateNewSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 64 · prototype

```
void FUTBTabEditor::CreateNewSection()
```

[Разбор связанной реализации](symbols-0353.md#sym-352107)

<a id="sym-352326"></a>

## FUTBTabEditor::MoveSectionAfterExistingSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 65 · prototype

```
void FUTBTabEditor::MoveSectionAfterExistingSection(FString SectionToMove,FString SectionToTarget)
```

[Разбор связанной реализации](symbols-0353.md#sym-352108)

<a id="sym-352327"></a>

## FUTBTabEditor::RefreshSectionNames

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 66 · prototype

```
void FUTBTabEditor::RefreshSectionNames()
```

[Разбор связанной реализации](symbols-0353.md#sym-352109)

<a id="sym-352328"></a>

## FUTBTabEditor::RemoveCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 67 · prototype

```
void FUTBTabEditor::RemoveCurrentSection()
```

[Разбор связанной реализации](symbols-0353.md#sym-352110)

<a id="sym-352329"></a>

## FUTBTabEditor::EditActiveSectionName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 68 · prototype

```
void FUTBTabEditor::EditActiveSectionName()
```

[Разбор связанной реализации](symbols-0353.md#sym-352111)

<a id="sym-352330"></a>

## FUTBTabEditor::RenameActiveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 69 · prototype

```
void FUTBTabEditor::RenameActiveSection(FString NewName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352112)

<a id="sym-352331"></a>

## FUTBTabEditor::BindCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 70 · prototype

```
void FUTBTabEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0353.md#sym-352113)

<a id="sym-352332"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 73 · prototype

```
void FUTBTabEditor::CreateOrRebuildUTBTabTabWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352115)

<a id="sym-352333"></a>

## FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 74 · prototype

```
void FUTBTabEditor::CreateOrRebuildUTBTabSectionTabWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352119)

<a id="sym-352334"></a>

## FUTBTabEditor::CreateUTBTabDetailsTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 75 · prototype

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBTabDetailsTabWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352129)

<a id="sym-352335"></a>

## FUTBTabEditor::CreateUTBCommandTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 76 · prototype

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBCommandTabWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352130)

<a id="sym-352336"></a>

## FUTBTabEditor::CreateUTBCommandDetailsTabWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 77 · prototype

```
TSharedPtr<SWidget> FUTBTabEditor::CreateUTBCommandDetailsTabWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352131)

<a id="sym-352337"></a>

## FUTBTabEditor::SetCurrentSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/Editor/UTBTabEditor.h, строка 79 · prototype

```
void FUTBTabEditor::SetCurrentSection(FString SectionName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352132)

<a id="sym-352338"></a>

## SVerticalTextBlock::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/SVerticalTextBlock.h, строка 11 · function

```
SVerticalTextBlock::SLATE_BEGIN_ARGS(SVerticalTextBlock)
```

AST · строки 11–37

```
12 Инициализирует — : _Text() , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) ) , _Font() , _StrikeBrush() , _ColorAndOpacity() , _ShadowOffset() , _ShadowColorAndOpacity() , _HighlightColor() , _HighlightShape() , _HighlightText() , _WrapTextAt(0.0f) , _AutoWrapText(false) , _WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) , _TransformPolicy() , _Margin() , _LineHeightPercentage(1.0f) , _Justification(ETextJustify::Left) , _MinDesiredWidth(0.0f) , _TextShapingMethod() , _TextFlowDirection() , _LineBreakPolicy() , _OverflowPolicy() , _SimpleTextMode(false)
36 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-352339"></a>

## SVerticalTextBlock::SLATE_ATTRIBUTE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/SVerticalTextBlock.h, строка 40 · prototype

```
SVerticalTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in this text block
```

<a id="sym-352340"></a>

## SVerticalTextBlock::~SVerticalTextBlock

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/SVerticalTextBlock.h, строка 123 · prototype

```
SVerticalTextBlock::~SVerticalTextBlock()
```

[Разбор связанной реализации](symbols-0353.md#sym-352134)

Комментарий исходника

```
Destructor
```

<a id="sym-352341"></a>

## SVerticalTextBlock::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/SVerticalTextBlock.h, строка 130 · prototype

```
void SVerticalTextBlock::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352135)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-352342"></a>

## SVerticalTextBlock::ComputeDesiredSize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/SVerticalTextBlock.h, строка 132 · prototype

```
FVector2D SVerticalTextBlock::ComputeDesiredSize(const float) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352136)

<a id="sym-352343"></a>

## UUTBBaseCommand::Execute

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 42 · prototype

```
void UUTBBaseCommand::Execute()
```

[Разбор связанной реализации](symbols-0353.md#sym-352137)

<a id="sym-352344"></a>

## UUTBBaseCommand::ExecuteCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 44 · prototype

```
void UUTBBaseCommand::ExecuteCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352138)

<a id="sym-352345"></a>

## UUTBBaseCommand::DisplayParameters

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 45 · prototype

```
bool UUTBBaseCommand::DisplayParameters()
```

[Разбор связанной реализации](symbols-0353.md#sym-352139)

<a id="sym-352346"></a>

## UUTBBaseCommand::CopyCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 46 · prototype

```
UUTBBaseCommand * UUTBBaseCommand::CopyCommand(UObject * Owner) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352141)

<a id="sym-352347"></a>

## UUTBBaseCommand::AddObjectToTransaction

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 49 · prototype

```
void UUTBBaseCommand::AddObjectToTransaction(UObject * Object)
```

[Разбор связанной реализации](symbols-0353.md#sym-352142)

<a id="sym-352348"></a>

## UUTBBaseCommand::AddObjectsToTransaction

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseCommand.h, строка 51 · prototype

```
void UUTBBaseCommand::AddObjectsToTransaction(TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0353.md#sym-352143)

<a id="sym-352349"></a>

## UUserToolBoxBaseTab::GenerateUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 75 · prototype

```
TSharedPtr<SWidget> UUserToolBoxBaseTab::GenerateUI()
```

[Разбор связанной реализации](symbols-0353.md#sym-352144)

Комментарий исходника

```
Function to generate the raw widget of the tab. you may consider using the SUserToolBoxTabWidget instead if you want to register your different commands to the input manager etc..
```

<a id="sym-352350"></a>

## UUserToolBoxBaseTab::GenerateUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 76 · prototype

```
TSharedPtr<SWidget> UUserToolBoxBaseTab::GenerateUI(const TSubclassOf<UUTBDefaultUITemplate> TabUiClass,const FUITemplateParameters & Params)
```

[Разбор связанной реализации](symbols-0353.md#sym-352145)

<a id="sym-352351"></a>

## UUserToolBoxBaseTab::PostLoad

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 77 · prototype

```
void UUserToolBoxBaseTab::PostLoad()
```

[Разбор связанной реализации](symbols-0353.md#sym-352146)

<a id="sym-352352"></a>

## UUserToolBoxBaseTab::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 78 · prototype

```
void UUserToolBoxBaseTab::BeginDestroy()
```

[Разбор связанной реализации](symbols-0353.md#sym-352147)

<a id="sym-352353"></a>

## UUserToolBoxBaseTab::InsertCommandFromClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 84 · prototype

```
void UUserToolBoxBaseTab::InsertCommandFromClass(const TSubclassOf<UUTBBaseCommand> InClass,const FString Section,const int Index=-1)
```

[Разбор связанной реализации](symbols-0353.md#sym-352148)

Комментарий исходника

```
Insert a default command from the class at a specific location in a specific section
@param InClass the class we want to instanciate
@param Section the section name
@param Index  the position in the section of the new command
```

<a id="sym-352354"></a>

## UUserToolBoxBaseTab::InsertCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 90 · prototype

```
void UUserToolBoxBaseTab::InsertCommand(const UUTBBaseCommand * InCommand,const FString SectionName,const int Index=-1)
```

[Разбор связанной реализации](symbols-0353.md#sym-352149)

Комментарий исходника

```
Insert a command at a specific location in a specific section
@param InCommand the command we want to add to the tab
@param Section the section name
@param Index the position in the section of the new command
```

<a id="sym-352355"></a>

## UUserToolBoxBaseTab::RemoveCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 95 · prototype

```
void UUserToolBoxBaseTab::RemoveCommand(const FString SectionName,const int Index=0)
```

[Разбор связанной реализации](symbols-0353.md#sym-352150)

Комментарий исходника

```
remove a command at a specific location in a specific section
@param Section the section name
@param Index the position in the section of the command to remove
```

<a id="sym-352356"></a>

## UUserToolBoxBaseTab::GetSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 99 · prototype

```
UUTBTabSection * UUserToolBoxBaseTab::GetSection(const FString SectionName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352151)

Комментарий исходника

```
return the section with the specified name
@param SectionName the section name
```

<a id="sym-352357"></a>

## UUserToolBoxBaseTab::GetOrCreateSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 103 · prototype

```
UUTBTabSection * UUserToolBoxBaseTab::GetOrCreateSection(const FString SectionName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352152)

Комментарий исходника

```
return the section with the specified name or create it if it does not exist
@param SectionName the section name
```

<a id="sym-352358"></a>

## UUserToolBoxBaseTab::RemoveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 107 · prototype

```
void UUserToolBoxBaseTab::RemoveSection(UUTBTabSection * Section)
```

[Разбор связанной реализации](symbols-0353.md#sym-352153)

Комментарий исходника

```
remove a section
@param Section The section to remove
```

<a id="sym-352359"></a>

## UUserToolBoxBaseTab::RemoveSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 111 · prototype

```
void UUserToolBoxBaseTab::RemoveSection(const FString SectionName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352154)

Комментарий исходника

```
remove a section with a specific name
@param SectionName The name of the section to remove
```

<a id="sym-352360"></a>

## UUserToolBoxBaseTab::RemoveCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 115 · prototype

```
void UUserToolBoxBaseTab::RemoveCommand(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352155)

Комментарий исходника

```
remove a command
@param Command The command to remove
```

<a id="sym-352361"></a>

## UUserToolBoxBaseTab::RemoveCommandFromSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 120 · prototype

```
void UUserToolBoxBaseTab::RemoveCommandFromSection(UUTBBaseCommand * Command,const FString SectionName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352156)

Комментарий исходника

```
remove a command contained in a specific section
@param Command The name of the section to remove
@param SectionName The name of the section to remove
```

<a id="sym-352362"></a>

## UUserToolBoxBaseTab::ReplaceCommands

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 124 · prototype

```
void UUserToolBoxBaseTab::ReplaceCommands(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0353.md#sym-352157)

Комментарий исходника

```
replace a batch of command
@param ReplacementMap Map that contains the command to replace
```

<a id="sym-352363"></a>

## UUserToolBoxBaseTab::GetSections

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 128 · prototype

```
TArray<UUTBTabSection * > UUserToolBoxBaseTab::GetSections()
```

[Разбор связанной реализации](symbols-0353.md#sym-352158)

Комментарий исходника

```
get all the section of that tab
@return an array of section
```

<a id="sym-352364"></a>

## UUserToolBoxBaseTab::MoveSectionAfterExistingSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 130 · prototype

```
void UUserToolBoxBaseTab::MoveSectionAfterExistingSection(const FString SectionToMoveName,const FString SectionToTargetName)
```

[Разбор связанной реализации](symbols-0353.md#sym-352159)

<a id="sym-352365"></a>

## UUserToolBoxBaseTab::GetPlaceHolderSection

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 134 · prototype

```
UUTBTabSection * UUserToolBoxBaseTab::GetPlaceHolderSection()
```

[Разбор связанной реализации](symbols-0353.md#sym-352160)

Комментарий исходника

```
return the placeholder section
@return the placeholder section
```

<a id="sym-352366"></a>

## UUserToolBoxBaseTab::ContainsCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 138 · prototype

```
bool UUserToolBoxBaseTab::ContainsCommand(const UUTBBaseCommand * Command) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352161)

Комментарий исходника

```
return the presence of the command in the tab
@return is the command inside that tab
```

<a id="sym-352367"></a>

## UUserToolBoxBaseTab::RegisterCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 142 · prototype

```
void UUserToolBoxBaseTab::RegisterCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352162)

Комментарий исходника

```
registering the command list
```

<a id="sym-352368"></a>

## UUserToolBoxBaseTab::UnregisterCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 145 · prototype

```
void UUserToolBoxBaseTab::UnregisterCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352163)

Комментарий исходника

```
unregistering the command list
```

<a id="sym-352369"></a>

## UUserToolBoxBaseTab::RemoveInvalidCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 147 · prototype

```
void UUserToolBoxBaseTab::RemoveInvalidCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352164)

<a id="sym-352370"></a>

## SUserToolBoxTabWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 166 · function

```
SUserToolBoxTabWidget::SLATE_BEGIN_ARGS(SUserToolBoxTabWidget)
```

AST · строки 166–172

```
167 Инициализирует — : _Tab(nullptr), _UIOverride(nullptr)
170 Пустое тело функции.
```

<a id="sym-352371"></a>

## SUserToolBoxTabWidget::SLATE_ATTRIBUTE

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 174 · prototype

```
SUserToolBoxTabWidget::SLATE_ATTRIBUTE(UUserToolBoxBaseTab *,Tab)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Sets the text content for this editable text widget
```

<a id="sym-352372"></a>

## SUserToolBoxTabWidget::Construct

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 181 · prototype

```
void SUserToolBoxTabWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352167)

<a id="sym-352373"></a>

## SUserToolBoxTabWidget::UpdateTab

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 186 · prototype

```
void SUserToolBoxTabWidget::UpdateTab(UUserToolBoxBaseTab * InTab)
```

[Разбор связанной реализации](symbols-0353.md#sym-352168)

Комментарий исходника

```
Function to request a tab UI update
@param Tab Tab to update
```

<a id="sym-352374"></a>

## SUserToolBoxTabWidget::OnObjectModified

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseTab.h, строка 188 · prototype

```
void SUserToolBoxTabWidget::OnObjectModified(UObject * Object,struct FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0353.md#sym-352169)

<a id="sym-352375"></a>

## UBaseCommandNativeUI::IsSupportingCommandClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 19 · prototype

```
bool UBaseCommandNativeUI::IsSupportingCommandClass(TSubclassOf<UUTBBaseCommand> CommandClass)
```

[Разбор связанной реализации](symbols-0353.md#sym-352170)

<a id="sym-352376"></a>

## UBaseCommandNativeUI::SetCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 20 · prototype

```
void UBaseCommandNativeUI::SetCommand(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352171)

<a id="sym-352377"></a>

## UBaseCommandNativeUI::ExecuteCurrentCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 21 · prototype

```
void UBaseCommandNativeUI::ExecuteCurrentCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352176)

<a id="sym-352378"></a>

## UBaseCommandNativeUI::GetUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 22 · prototype

```
TSharedRef<SWidget> UBaseCommandNativeUI::GetUI()
```

[Разбор связанной реализации](symbols-0353.md#sym-352172)

<a id="sym-352379"></a>

## UBaseCommandNativeUI::ReplaceCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 30 · prototype

```
void UBaseCommandNativeUI::ReplaceCommand(const TMap<UObject *,UObject * > & Map)
```

[Разбор связанной реализации](symbols-0353.md#sym-352174)

<a id="sym-352380"></a>

## UBaseCommandNativeUI::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 31 · prototype

```
void UBaseCommandNativeUI::BeginDestroy()
```

[Разбор связанной реализации](symbols-0353.md#sym-352175)

<a id="sym-352381"></a>

## UUTBCommandUMGUI::DoesSupportClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 41 · prototype

```
bool UUTBCommandUMGUI::DoesSupportClass(TSubclassOf<UUTBBaseCommand> ObjectClass)
```

Явное объявление · строки 41–41

```
41 Объявляет событие UUTBCommandUMGUI::DoesSupportClass для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-352382"></a>

## UUTBCommandUMGUI::ExecuteCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 44 · prototype

```
void UUTBCommandUMGUI::ExecuteCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352177)

<a id="sym-352383"></a>

## UUTBCommandUMGUI::IsSupportingCommandClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 51 · prototype

```
bool UUTBCommandUMGUI::IsSupportingCommandClass(TSubclassOf<UUTBBaseCommand> CommandClass)
```

[Разбор связанной реализации](symbols-0353.md#sym-352178)

<a id="sym-352384"></a>

## UUTBCommandUMGUI::SetCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 52 · prototype

```
void UUTBCommandUMGUI::SetCommand(UUTBBaseCommand * Command)
```

[Разбор связанной реализации](symbols-0353.md#sym-352179)

<a id="sym-352385"></a>

## UUTBCommandUMGUI::ExecuteCurrentCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 53 · prototype

```
void UUTBCommandUMGUI::ExecuteCurrentCommand()
```

[Разбор связанной реализации](symbols-0353.md#sym-352180)

<a id="sym-352386"></a>

## UUTBCommandUMGUI::GetUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 54 · prototype

```
TSharedRef<SWidget> UUTBCommandUMGUI::GetUI()
```

[Разбор связанной реализации](symbols-0353.md#sym-352181)

<a id="sym-352387"></a>

## UUTBCommandUMGUI::ReplaceCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 56 · prototype

```
void UUTBCommandUMGUI::ReplaceCommand(const TMap<UObject *,UObject * > & Map)
```

[Разбор связанной реализации](symbols-0353.md#sym-352182)

<a id="sym-352388"></a>

## UUTBCommandUMGUI::BeginDestroy

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommand.h, строка 57 · prototype

```
void UUTBCommandUMGUI::BeginDestroy()
```

[Разбор связанной реализации](symbols-0353.md#sym-352183)

<a id="sym-352389"></a>

## IUTBUICommand::IsSupportingCommandClass

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommandInterface.h, строка 24 · prototype

```
bool IUTBUICommand::IsSupportingCommandClass(TSubclassOf<UUTBBaseCommand> CommandClass)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-352390"></a>

## IUTBUICommand::SetCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommandInterface.h, строка 25 · prototype

```
void IUTBUICommand::SetCommand(UUTBBaseCommand * Command)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-352391"></a>

## IUTBUICommand::ExecuteCurrentCommand

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommandInterface.h, строка 26 · prototype

```
void IUTBUICommand::ExecuteCurrentCommand()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-352392"></a>

## IUTBUICommand::GetUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUICommandInterface.h, строка 27 · prototype

```
TSharedRef<SWidget> IUTBUICommand::GetUI()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-352393"></a>

## UUTBDefaultUITemplate::BuildTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 26 · prototype

```
TSharedPtr<SWidget> UUTBDefaultUITemplate::BuildTabUI(UUserToolBoxBaseTab * Tab,const FUITemplateParameters & Params)
```

[Разбор связанной реализации](symbols-0353.md#sym-352184)

<a id="sym-352394"></a>

## UUTBToolBarTabUI::BuildTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 36 · prototype

```
TSharedPtr<SWidget> UUTBToolBarTabUI::BuildTabUI(UUserToolBoxBaseTab * Tab,const FUITemplateParameters & Params)
```

[Разбор связанной реализации](symbols-0353.md#sym-352187)

<a id="sym-352395"></a>

## UUTBToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 39 · prototype

```
TSharedPtr<FToolBarBuilder> UUTBToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

[Разбор связанной реализации](symbols-0353.md#sym-352190)

<a id="sym-352396"></a>

## UUTBPaletteTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 47 · prototype

```
TSharedPtr<FToolBarBuilder> UUTBPaletteTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

[Разбор связанной реализации](symbols-0353.md#sym-352191)

<a id="sym-352397"></a>

## UUTBVerticalToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 55 · prototype

```
TSharedPtr<FToolBarBuilder> UUTBVerticalToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

[Разбор связанной реализации](symbols-0353.md#sym-352192)

<a id="sym-352398"></a>

## UUTBSlimHorizontalToolBarTabUI::GetBuilder

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBBaseUITab.h, строка 63 · prototype

```
TSharedPtr<FToolBarBuilder> UUTBSlimHorizontalToolBarTabUI::GetBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender=nullptr,const bool InForceSmallIcons=false)
```

[Разбор связанной реализации](symbols-0353.md#sym-352193)

<a id="sym-352399"></a>

## UUTBEditorUtilityBlueprintFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 16 · prototype

```
UObject * UUTBEditorUtilityBlueprintFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0353.md#sym-352195)

<a id="sym-352400"></a>

## UUTBEditorUtilityBlueprintFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 17 · prototype

```
bool UUTBEditorUtilityBlueprintFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352196)

<a id="sym-352401"></a>

## UUTBCommandFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 24 · prototype

```
UObject * UUTBCommandFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0353.md#sym-352200)

<a id="sym-352402"></a>

## UUTBCommandFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 25 · prototype

```
bool UUTBCommandFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352201)

<a id="sym-352403"></a>

## UUTBCommandFactory::ConfigureProperties

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 26 · prototype

```
bool UUTBCommandFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0353.md#sym-352202)

<a id="sym-352404"></a>

## UUTBCommandTabFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 35 · prototype

```
UObject * UUTBCommandTabFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0353.md#sym-352208)

<a id="sym-352405"></a>

## UUTBCommandTabFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 36 · prototype

```
bool UUTBCommandTabFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352209)

<a id="sym-352406"></a>

## UIconTrackerFactory::FactoryCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 43 · prototype

```
UObject * UIconTrackerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0353.md#sym-352211)

<a id="sym-352407"></a>

## UIconTrackerFactory::CanCreateNew

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UTBFactory.h, строка 44 · prototype

```
bool UIconTrackerFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352212)

<a id="sym-352408"></a>

## UUserToolBoxBaseBlueprint::Command

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxBaseBlueprint.h, строка 23 · prototype

```
void UUserToolBoxBaseBlueprint::Command()
```

Явное объявление · строки 23–23

```
23 Объявляет событие UUserToolBoxBaseBlueprint::Command для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-352409"></a>

## UUserToolBoxBaseBlueprint::Execute

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxBaseBlueprint.h, строка 25 · prototype

```
void UUserToolBoxBaseBlueprint::Execute()
```

[Разбор связанной реализации](symbols-0353.md#sym-352213)

<a id="sym-352410"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxCore.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUserToolBoxCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-352411"></a>

## FUserToolBoxCoreModule::StartupModule

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxCore.h, строка 14 · prototype

```
void FUserToolBoxCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0353.md#sym-352214)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-352412"></a>

## FUserToolBoxCoreModule::ShutdownModule

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxCore.h, строка 15 · prototype

```
void FUserToolBoxCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0353.md#sym-352215)

<a id="sym-352413"></a>

## FUserToolBoxStyle::Initialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 17 · prototype

```
void FUserToolBoxStyle::Initialize()
```

[Разбор связанной реализации](symbols-0353.md#sym-352224)

<a id="sym-352414"></a>

## FUserToolBoxStyle::Shutdown

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 19 · prototype

```
void FUserToolBoxStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0353.md#sym-352225)

<a id="sym-352415"></a>

## FUserToolBoxStyle::ReloadTextures

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 22 · prototype

```
void FUserToolBoxStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0353.md#sym-352230)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-352416"></a>

## FUserToolBoxStyle::Get

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 25 · prototype

```
const ISlateStyle & FUserToolBoxStyle::Get()
```

[Разбор связанной реализации](symbols-0353.md#sym-352231)

Комментарий исходника

```
@return The Slate style set for the Shooter game
```

<a id="sym-352417"></a>

## FUserToolBoxStyle::GetStyleSetName

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 27 · prototype

```
FName FUserToolBoxStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0353.md#sym-352226)

<a id="sym-352418"></a>

## FUserToolBoxStyle::AddExternalImageBrushes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 28 · prototype

```
void FUserToolBoxStyle::AddExternalImageBrushes(const TArray<FIconInfo> & IconInfos)
```

[Разбор связанной реализации](symbols-0353.md#sym-352228)

<a id="sym-352419"></a>

## FUserToolBoxStyle::GetAvailableExternalImageBrushes

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 29 · prototype

```
TArray<FString> FUserToolBoxStyle::GetAvailableExternalImageBrushes()
```

[Разбор связанной реализации](symbols-0353.md#sym-352229)

<a id="sym-352420"></a>

## FUserToolBoxStyle::Create

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxStyle.h, строка 32 · prototype

```
TSharedRef<class FSlateStyleSet> FUserToolBoxStyle::Create()
```

[Разбор связанной реализации](symbols-0353.md#sym-352227)

<a id="sym-352421"></a>

## UUserToolboxSubsystem::RegisterTabData

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 25 · prototype

```
void UUserToolboxSubsystem::RegisterTabData()
```

[Разбор связанной реализации](symbols-0353.md#sym-352244)

<a id="sym-352422"></a>

## UUserToolboxSubsystem::GetAvailableTabList

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 30 · prototype

```
TArray<FAssetData> UUserToolboxSubsystem::GetAvailableTabList()
```

[Разбор связанной реализации](symbols-0353.md#sym-352248)

<a id="sym-352423"></a>

## UUserToolboxSubsystem::PickAnIcon

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 34 · prototype

```
bool UUserToolboxSubsystem::PickAnIcon(FString & OutValue)
```

[Разбор связанной реализации](symbols-0353.md#sym-352249)

<a id="sym-352424"></a>

## UUserToolboxSubsystem::RefreshIcons

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 43 · prototype

```
void UUserToolboxSubsystem::RefreshIcons()
```

[Разбор связанной реализации](symbols-0353.md#sym-352253)

<a id="sym-352425"></a>

## UUserToolboxSubsystem::GenerateTabUI

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 47 · prototype

```
TSharedPtr<SWidget> UUserToolboxSubsystem::GenerateTabUI(const FAssetData Data,TSubclassOf<UUTBDefaultUITemplate> Ui=nullptr,const FUITemplateParameters & Parameters=FUITemplateParameters ())
```

[Разбор связанной реализации](symbols-0353.md#sym-352254)

<a id="sym-352426"></a>

## UUserToolboxSubsystem::Initialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 51 · prototype

```
void UUserToolboxSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0353.md#sym-352255)

Комментарий исходника

```
Implement this for initialization of instances of the system
```

<a id="sym-352427"></a>

## UUserToolboxSubsystem::Deinitialize

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 53 · prototype

```
void UUserToolboxSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0353.md#sym-352260)

Комментарий исходника

```
Implement this for deinitialization of instances of the system
```

<a id="sym-352428"></a>

## UUserToolboxSubsystem::CreateTab

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 55 · prototype

```
TSharedRef<SDockTab> UUserToolboxSubsystem::CreateTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0353.md#sym-352257)

<a id="sym-352429"></a>

## UUserToolboxSubsystem::ReinitializeUIs

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 56 · prototype

```
void UUserToolboxSubsystem::ReinitializeUIs()
```

[Разбор связанной реализации](symbols-0353.md#sym-352259)

<a id="sym-352430"></a>

## UUserToolboxSubsystem::RegisterDrawer

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 66 · prototype

```
void UUserToolboxSubsystem::RegisterDrawer()
```

[Разбор связанной реализации](symbols-0353.md#sym-352261)

<a id="sym-352431"></a>

## UUserToolboxSubsystem::UpdateLevelViewportWidget

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 67 · prototype

```
void UUserToolboxSubsystem::UpdateLevelViewportWidget()
```

[Разбор связанной реализации](symbols-0353.md#sym-352265)

<a id="sym-352432"></a>

## UUserToolboxSubsystem::OnAssetChanged

Plugins/Experimental/UserToolBoxCore/Source/UserToolBoxCore/Public/UserToolBoxSubsystem.h, строка 70 · prototype

```
void UUserToolboxSubsystem::OnAssetChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0353.md#sym-352269)

<a id="sym-352433"></a>

## RegionIntersection

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 53 · function

```
bool RegionIntersection(const FUVRegion & A,const FUVRegion & B,float Eps)
```

AST · строки 53–62

```
55 Если (A.UVMin.x() + Eps > B.UVMax.x() || A.UVMax.x() < B.UVMin.x() + Eps || A.UVMin.y() + Eps > B.UVMax.y() || A.UVMax.y() < B.UVMin.y() + Eps)
58   Возвращает false
61 Возвращает true
```

<a id="sym-352434"></a>

## GetRegion

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 64 · function

```
FUVRegion GetRegion(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Solve,const VEUV::FVoxelData & Voxel,const VEUV::FUVNormalization & Norm)
```

AST · строки 64–81

```
70 Объявляет — FUVRegion Region;
73 Перебор — for (const VEUV::FSampleData& Sample : Voxel.Samples)
75   Объявляет — Eigen::Vector2f UV = Norm.Transform(Grid.SampleUV(Solve.SolvedUV, &Voxel - Grid.Voxels.GetData(), Sample.Position));
76   Записывает в Region.UVMin значение Region.UVMin.cwiseMin(UV)
77   Записывает в Region.UVMax значение Region.UVMax.cwiseMax(UV)
80 Возвращает Region
```

<a id="sym-352435"></a>

## RasterizeSamples

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 83 · function

```
void RasterizeSamples(const FRasterizedChartTraversalContext & Context,const VEUV::FVoxelData & Voxel,const TArray<Eigen::Vector3i> & Faces,FRasterizedUV & RUV)
```

AST · строки 83–172

```
89 Если (Voxel.Samples.IsEmpty())
91   Завершает вызов без значения
95 Объявляет — int32 BinsX = RUV.Width / FRasterizedUV::BinPixelSize;
96 Объявляет — int32 BinsY = RUV.Height / FRasterizedUV::BinPixelSize;
99 Объявляет — Eigen::Vector2f RUVExtent = Context.RUVMax - Context.RUVMin;
101 Перебор — for (int32 FaceIdx : Voxel.Faces)
103   Объявляет — const Eigen::Vector3i& Face = Faces[FaceIdx];
106   Объявляет — Eigen::Vector2f UV0 = Context.CachedVertexUVs[Face.x()];
107   Объявляет — Eigen::Vector2f UV1 = Context.CachedVertexUVs[Face.y()];
108   Объявляет — Eigen::Vector2f UV2 = Context.CachedVertexUVs[Face.z()];
111   Записывает в UV0 значение (UV0 - Context.RUVMin).cwiseQuotient(RUVExtent)
112   Записывает в UV1 значение (UV1 - Context.RUVMin).cwiseQuotient(RUVExtent)
113   Записывает в UV2 значение (UV2 - Context.RUVMin).cwiseQuotient(RUVExtent)
116   Объявляет — Eigen::Vector2f MinTri = UV0.cwiseMin(UV1).cwiseMin(UV2);
117   Объявляет — Eigen::Vector2f MaxTri = UV0.cwiseMax(UV1).cwiseMax(UV2);
120   Объявляет — Eigen::Vector2f MinTriBin = MinTri.cwiseProduct(Eigen::Vector2f(BinsX, BinsY));
121   Объявляет — Eigen::Vector2f MaxTriBin = MaxTri.cwiseProduct(Eigen::Vector2f(BinsX, BinsY));
124   Цикл — for (int32 BinY = FMath::Max(0, (int32)std::floor(MinTriBin.y())); BinY <= FMath::Min((int32)std::ceil(MaxTriBin.y()), BinsY - 1); BinY++)
126     Цикл — for (int32 BinX = FMath::Max(0, (int32)std::floor(MinTriBin.x())); BinX <= FMath::Min((int32)std::ceil(MaxTriBin.x()), BinsX - 1); BinX++)
128       Объявляет — FRasterizedUV::FRasterizedTriangle Tri;
129       Записывает в Tri.FaceIndex значение FaceIdx
130       Записывает в Tri.UV0 значение UV0
130       Записывает в Tri.UV1 значение UV1
130       Записывает в Tri.UV2 значение UV2
131       Вызывает RUV.Bins[BinY * BinsX + BinX].Triangles.Add(Tri)
136   Объявляет — Eigen::Vector2f MinTriPx = MinTri.cwiseProduct(Eigen::Vector2f(RUV.Width, RUV.Height));
137   Объявляет — Eigen::Vector2f MaxTriPx = MaxTri.cwiseProduct(Eigen::Vector2f(RUV.Width, RUV.Height));
140   Объявляет — Eigen::Vector2f EAB = UV1 - UV0;
141   Объявляет — Eigen::Vector2f EAC = UV2 - UV0;
142   Объявляет — float D = EAC.squaredNorm() * EAB.squaredNorm() - EAB.dot(EAC) * EAB.dot(EAC);
144   Цикл — for (int32 Y = (int32)std::floor(MinTriPx.y()); Y < (int32)std::ceil(MaxTriPx.y()); Y++)
146     Цикл — for (int32 X = (int32)std::floor(MinTriPx.x()); X < (int32)std::ceil(MaxTriPx.x()); X++)
148       Если (X < 0 || X >= RUV.Width || Y < 0 || Y >= RUV.Height)
150         Переходит к следующей итерации — continue;
154       Объявляет — Eigen::Vector2f Pos((X + 0.5f) / RUV.Width, (Y + 0.5f) / RUV.Height);
155       Объявляет — Eigen::Vector2f P = Pos - UV0;
158       Объявляет — float U = (EAB.squaredNorm() * P.dot(EAC) - EAB.dot(EAC) * P.dot(EAB)) / D;
159       Объявляет — float V = (EAC.squaredNorm() * P.dot(EAB) - EAB.dot(EAC) * P.dot(EAC)) / D;
162       Если (U >= 0 && V >= 0 && U + V <= 1)
164         Объявляет — int32 BinIdx = (Y / FRasterizedUV::BinPixelSize) * BinsX + (X / FRasterizedUV::BinPixelSize);
165         Объявляет — int32 LocalX = X % FRasterizedUV::BinPixelSize;
166         Объявляет — int32 LocalY = Y % FRasterizedUV::BinPixelSize;
167         Обновляет RUV.BinOccupancy[BinIdx] операцией |= с (1ULL << (LocalY * FRasterizedUV::BinPixelSize + LocalX))
```

<a id="sym-352436"></a>

## RasterizationCheckWithBinTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 174 · function

```
bool RasterizationCheckWithBinTest(const FRasterizedUV & A,const FRasterizedUV & B)
```

AST · строки 174–221

```
176 Объявляет — int32 BinsX = A.Width / FRasterizedUV::BinPixelSize;
177 Объявляет — int32 BinsY = A.Height / FRasterizedUV::BinPixelSize;
180 Цикл — for (int32 BinY = 0; BinY < BinsY; BinY++)
182   Цикл — for (int32 BinX = 0; BinX < BinsX; BinX++)
184     Объявляет — int32 BinIdx = BinY * BinsX + BinX;
187     Если (!(A.BinOccupancy[BinIdx] & B.BinOccupancy[BinIdx]))
189       Переходит к следующей итерации — continue;
192     Объявляет — const FRasterizedUV::FBin& BinA = A.Bins[BinIdx];
193     Объявляет — const FRasterizedUV::FBin& BinB = B.Bins[BinIdx];
196     Если (BinA.Triangles.IsEmpty() || BinB.Triangles.IsEmpty())
198       Переходит к следующей итерации — continue;
202     Перебор — for (const auto& TriA : BinA.Triangles)
204       Перебор — for (const auto& TriB : BinB.Triangles)
206         Если (TriA.FaceIndex == TriB.FaceIndex)
208           Переходит к следующей итерации — continue;
211         Если (VEUV::Geometry::TriTriTest(TriA.UV0, TriA.UV1, TriA.UV2, TriB.UV0, TriB.UV1, TriB.UV2, 0))
213           Возвращает true
220 Возвращает false
```

<a id="sym-352437"></a>

## CombineRUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 223 · function

```
void CombineRUV(FRasterizedUV & A,const FRasterizedUV & B)
```

AST · строки 223–236

```
226 Цикл — for (int32 i = 0; i < A.BinOccupancy.Num(); i++)
228   Обновляет A.BinOccupancy[i] операцией |= с B.BinOccupancy[i]
232 Цикл — for (int32 i = 0; i < A.Bins.Num(); i++)
234   Вызывает A.Bins[i].Triangles.Append(B.Bins[i].Triangles)
```

<a id="sym-352438"></a>

## CreateRUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 238 · function

```
FRasterizedUV CreateRUV(int32 Width)
```

AST · строки 238–250

```
240 Вызывает check(Width % FRasterizedUV::BinPixelSize == 0)
241 Объявляет — int32 BinWidth = Width / FRasterizedUV::BinPixelSize;
244 Объявляет — FRasterizedUV RUV;
245 Записывает в RUV.Width значение Width
246 Записывает в RUV.Height значение Width
247 Вызывает RUV.Bins.SetNum(BinWidth * BinWidth)
248 Вызывает RUV.BinOccupancy.SetNumZeroed(BinWidth * BinWidth)
249 Возвращает RUV
```

<a id="sym-352439"></a>

## VEUV::FCharting::TraverseLowestCut

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 252 · function

```
VEUV::FTraversalInfo VEUV::FCharting::TraverseLowestCut(const FVoxelGrid & Grid,FChartTraversalContext & Charting)
```

Границы Ctags · строки 252–325

```
254 Операция — struct FCandidate { FTraversalInfo Info; float CutValue = 0.0f; }
260 Объявляет — TArray<FCandidate> Candidates;
263 Перебор — for (int32 VisitedIdx : Charting.Visited)
265   Объявляет — const VEUV::FVoxelData& FromVoxel = Grid.Voxels[VisitedIdx];
268   Перебор — for (const Eigen::Vector3i& Dir : GChartDirections)
270     Объявляет — Eigen::Vector3i Pos = FromVoxel.ID + Dir;
273     Если ((Pos.array() < 0).any() || Pos.x() >= Grid.VoxelCount.X || Pos.y() >= Grid.VoxelCount.Y || Pos.z() >= Grid.VoxelCount.Z)
278       Переходит к следующей итерации — continue;
282     Объявляет — const int32* PosIdx = Grid.VoxelIndexMap.Find(FIntVector(Pos.x(), Pos.y(), Pos.z()));
283     Если (!PosIdx || Charting.Visited.Contains(*PosIdx))
285       Переходит к следующей итерации — continue;
289     Если (Charting.Skipped.Contains(*PosIdx) || Grid.Voxels[*PosIdx].Samples.IsEmpty())
291       Вызывает Charting.Skipped.Add(*PosIdx)
292       Переходит к следующей итерации — continue;
295     Объявляет — const VEUV::FVoxelData& ToVoxel = Grid.Voxels[*PosIdx];
298     Объявляет — Eigen::Vector3f AvgVoxelEdgeNormal = (FromVoxel.SampleAverageNormal + ToVoxel.SampleAverageNormal).normalized();
302     Объявляет — float CutValue = std::abs(AvgVoxelEdgeNormal.dot(Dir.cast<float>())) - FromVoxel.SampleAverageNormal.dot(ToVoxel.SampleAverageNormal);
305     Объявляет — FCandidate& Candidate = Candidates.AddDefaulted_GetRef();
306     Записывает в Candidate.Info.From значение VisitedIdx
307     Записывает в Candidate.Info.To значение *PosIdx
308     Записывает в Candidate.CutValue значение CutValue
313 Если (Candidates.IsEmpty())
315   Возвращает {}
319 Вызывает Candidates.Sort([](const FCandidate& A, const FCandidate& B) { return A.CutValue < B.CutValue; })
324 Возвращает Candidates[0].Info
```

<a id="sym-352440"></a>

## VEUV::FCharting::TraverseLowestCut::__anona0a8ae170102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 320 · function

```
VEUV::FCharting::TraverseLowestCut::__anona0a8ae170102(const FCandidate& A, const FCandidate& B)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает A.CutValue < B.CutValue
```

<a id="sym-352441"></a>

## VEUV::FCharting::FirstUnvisited

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 327 · function

```
int32 VEUV::FCharting::FirstUnvisited(const FVoxelGrid & Grid,FChartTraversalContext & Charting)
```

Границы Ctags · строки 327–348

```
329 Цикл — for (int32 i = 0; i < Grid.Voxels.Num(); i++)
332   Если (Grid.Voxels[i].Samples.IsEmpty())
334     Переходит к следующей итерации — continue;
338   Если (Charting.Visited.Contains(i) || Charting.Skipped.Contains(i))
340     Переходит к следующей итерации — continue;
344   Возвращает i
347 Возвращает INDEX_NONE
```

<a id="sym-352442"></a>

## FloodFillSingleChart

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 350 · function

```
void FloodFillSingleChart(VEUV::FVoxelGrid & Grid,FRasterizedChartTraversalContext & Charting,VEUV::FGlobalSolveContext & Solve,const VEUV::FUVNormalization & Norm,bool bShouldRasterize)
```

AST · строки 350–471

```
358 Объявляет — FRasterizedUV ChartRUV;
359 Если (bShouldRasterize)
361   Записывает в ChartRUV значение CreateRUV(Grid.Config.Charting.RasterizationWidth)
365 Объявляет — int32 SeedIndex = INDEX_NONE;
366 Цикл — for (int32 I = 0; I < Grid.Voxels.Num(); I++)
368   Если (!Charting.Skipped.Contains(I) && !Charting.Visited.Contains(I))
370     Записывает в SeedIndex значение I
371     Выходит из ближайшего цикла или switch — break;
374 Вызывает check(SeedIndex != INDEX_NONE)
377 Объявляет — VEUV::FChartContext& Chart = Solve.Charts.AddDefaulted_GetRef();
378 Записывает в Chart.SolvedUV значение Solve.SolvedUV
379 Вызывает Chart.VoxelIndices.Add(SeedIndex)
380 Записывает в Solve.VoxelChartIndices[SeedIndex] значение Solve.Charts.Num() - 1
381 Вызывает Charting.Visited.Add(SeedIndex)
382 Записывает в Grid.Voxels[SeedIndex].bVisited значение true
385 Объявляет — TArray<FUVRegion> Regions;
386 Вызывает Regions.Add(GetRegion(Grid, Solve, Grid.Voxels[SeedIndex], Norm))
389 Если (bShouldRasterize)
391   Вызывает CombineRUV(ChartRUV, Charting.VoxelRUVs[SeedIndex])
395 Объявляет — TSet<int32> SkippedSnaoshot = Charting.Skipped;
398 Цикл — for (;;)
401   Объявляет — VEUV::FTraversalInfo Info = VEUV::FCharting::TraverseLowestCut(Grid, Charting);
402   Если (Info.From == INDEX_NONE)
404     Выходит из ближайшего цикла или switch — break;
407   Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[Info.To];
410   Объявляет — FUVRegion Region = GetRegion(Grid, Solve, Voxel, Norm);
412   Объявляет — bool bAnyOverlap = false;
414   Если (Grid.Config.Charting.bEnableOverlapChecks)
417     Перебор — for (const FUVRegion& Other : Regions)
419       Если (RegionIntersection(Region, Other, Grid.Config.Charting.UVRectOverlapEpsilon))
421         Записывает в bAnyOverlap значение true
422         Выходит из ближайшего цикла или switch — break;
427     Если (bAnyOverlap && Grid.Config.Charting.bEnableRasterization)
429       Записывает в bAnyOverlap значение RasterizationCheckWithBinTest(ChartRUV, Charting.VoxelRUVs[Info.To])
434   Если (bAnyOverlap)
436     Записывает в Voxel.bVisited значение false
437     Вызывает Charting.Skipped.Add(Info.To)
438     Переходит к следующей итерации — continue;
442   Если (bShouldRasterize)
444     Вызывает CombineRUV(ChartRUV, Charting.VoxelRUVs[Info.To])
448   Вызывает Regions.Add(Region)
451   Вызывает Chart.VoxelIndices.Add(Info.To)
452   Записывает в Voxel.bVisited значение true
455   Записывает в Solve.VoxelChartIndices[Info.To] значение Solve.Charts.Num() - 1
458   Вызывает Charting.Visited.Add(Info.To)
462 Записывает в Charting.Skipped значение SkippedSnaoshot
465 Перебор — for (int32 V : Charting.Visited)
467   Вызывает Charting.Skipped.Add(V)
470 Вызывает Charting.Visited.Reset()
```

<a id="sym-352443"></a>

## SummarizeRUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 473 · function

```
void SummarizeRUV(const VEUV::FVoxelGrid & Grid,const FRasterizedChartTraversalContext & Context,const TArray<Eigen::Vector3i> & Faces,Eigen::Vector2f & OutMin,Eigen::Vector2f & OutMax)
```

AST · строки 473–499

```
480 Записывает в OutMin значение Eigen::Vector2f::Constant(FLT_MAX)
481 Записывает в OutMax значение Eigen::Vector2f::Constant(-FLT_MAX)
483 Цикл — for (int32 VoxelIndex = 0; VoxelIndex < Grid.Voxels.Num(); VoxelIndex++)
485   Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
487   Перебор — for (int32 FaceIndex : Voxel.Faces)
489     Объявляет — const Eigen::Vector3i& Face = Faces[FaceIndex];
491     Объявляет — Eigen::Vector2f UV0 = Context.CachedVertexUVs[Face.x()];
492     Объявляет — Eigen::Vector2f UV1 = Context.CachedVertexUVs[Face.y()];
493     Объявляет — Eigen::Vector2f UV2 = Context.CachedVertexUVs[Face.z()];
495     Записывает в OutMin значение OutMin.cwiseMin(UV0).cwiseMin(UV1).cwiseMin(UV2)
496     Записывает в OutMax значение OutMax.cwiseMax(UV0).cwiseMax(UV1).cwiseMax(UV2)
```

<a id="sym-352444"></a>

## VEUV::FCharting::FillCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 501 · function

```
void VEUV::FCharting::FillCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,const TArray<int32> & VertexVoxelIndices)
```

Границы Ctags · строки 501–580

```
508 Объявляет — const bool bShouldRasterize = Grid.Config.Charting.bEnableOverlapChecks && Grid.Config.Charting.bEnableRasterization;
511 Объявляет — FUVNormalization Norm = FSolver::GetNormalization(Grid, SolveContext);
513 Объявляет — FRasterizedChartTraversalContext Context;
514 Вызывает Context.VoxelRUVs.SetNum(Grid.Voxels.Num())
517 Вызывает Context.CachedVertexUVs.SetNumUninitialized(Vertices.Num())
518 Вызывает ParallelFor(Vertices.Num(), [&](int32 VertexIndex) { if (int32 VoxelIdx = VertexVoxelIndices[VertexIndex]; VoxelIdx != INDEX_NONE) { Context.CachedVertexUVs[VertexIndex] = Norm.Transform(Grid.SampleUV(SolveContext.SolvedUV, VoxelIdx, Vertices[VertexIndex])); } else { Context.CachedVertexUVs[VertexIndex] = Eigen::Vector2f::Zero(); } })
531 Перебор — for (FVoxelData& Voxel : Grid.Voxels)
533   Записывает в Voxel.bVisited значение false
537 Вызывает SolveContext.VoxelChartIndices.SetNumUninitialized(Grid.Voxels.Num())
538 Перебор — for (int32& ChartIndex : SolveContext.VoxelChartIndices)
540   Записывает в ChartIndex значение INDEX_NONE
544 Если (bShouldRasterize)
546   Вызывает SummarizeRUV(Grid, Context, Faces, Context.RUVMin, Context.RUVMax)
550 Цикл — for (int32 i = 0; i < Grid.Voxels.Num(); i++)
552   Объявляет — const FVoxelData& Voxel = Grid.Voxels[i];
555   Если (Voxel.Samples.IsEmpty())
557     Вызывает Context.Skipped.Add(i)
562 Если (bShouldRasterize)
564   Вызывает ParallelFor(Grid.Voxels.Num(), [&](int32 VoxelIndex) { const FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; if (!Voxel.Samples.IsEmpty()) { Context.VoxelRUVs[VoxelIndex] = CreateRUV(Grid.Config.Charting.RasterizationWidth); RasterizeSamples(Context, Voxel, Faces, Context.VoxelRUVs[VoxelIndex]); } })
576 Цикл с условием — while (Context.Visited.Num() + Context.Skipped.Num() < Grid.Voxels.Num())
578   Вызывает FloodFillSingleChart(Grid, Context, SolveContext, Norm, bShouldRasterize)
```

<a id="sym-352445"></a>

## VEUV::FCharting::FillCharts::__anona0a8ae170202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 519 · function

```
VEUV::FCharting::FillCharts::__anona0a8ae170202(int32 VertexIndex)
```

Лямбда AST · строки 519–528

```
518 Захват лямбды — [&]
520 Если (int32 VoxelIdx = VertexVoxelIndices[VertexIndex]; VoxelIdx != INDEX_NONE)
522   Записывает в Context.CachedVertexUVs[VertexIndex] значение Norm.Transform(Grid.SampleUV(SolveContext.SolvedUV, VoxelIdx, Vertices[VertexIndex]))
524 Иначе
526   Записывает в Context.CachedVertexUVs[VertexIndex] значение Eigen::Vector2f::Zero()
```

<a id="sym-352446"></a>

## VEUV::FCharting::FillCharts::__anona0a8ae170302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.cpp, строка 565 · function

```
VEUV::FCharting::FillCharts::__anona0a8ae170302(int32 VoxelIndex)
```

Лямбда AST · строки 565–572

```
564 Захват лямбды — [&]
566 Объявляет — const FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
567 Если (!Voxel.Samples.IsEmpty())
569   Записывает в Context.VoxelRUVs[VoxelIndex] значение CreateRUV(Grid.Config.Charting.RasterizationWidth)
570   Вызывает RasterizeSamples(Context, Voxel, Faces, Context.VoxelRUVs[VoxelIndex])
```

<a id="sym-352447"></a>

## VEUV::FCharting::FillCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.h, строка 69 · prototype

```
void VEUV::FCharting::FillCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,const TArray<int32> & VertexVoxelIndices)
```

[Разбор связанной реализации](symbols-0353.md#sym-352444)

Комментарий исходника

```
Creates separate charts for folded/overlapping UVs
@param Grid Parent grid
@param SolveContext Solution to chart for
@param Vertices Mesh vertices, must be cut to the voxel grid
@param Faces Mesh faces, must be cut to the voxel grid
@param VertexVoxelIndices All vertex voxel associations
```

<a id="sym-352448"></a>

## VEUV::FCharting::TraverseLowestCut

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.h, строка 83 · prototype

```
FTraversalInfo VEUV::FCharting::TraverseLowestCut(const FVoxelGrid & Grid,FChartTraversalContext & Charting)
```

[Разбор связанной реализации](symbols-0353.md#sym-352439)

Комментарий исходника

```
Get the first voxel that has the lowest cut to the current visitation context
@param Grid Parent grid
@param Charting Current context
@return {, INDEX_NONE} if none available
```

<a id="sym-352449"></a>

## VEUV::FCharting::FirstUnvisited

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVCharting.h, строка 94 · prototype

```
int32 VEUV::FCharting::FirstUnvisited(const FVoxelGrid & Grid,FChartTraversalContext & Charting)
```

[Разбор связанной реализации](symbols-0353.md#sym-352441)

Комментарий исходника

```
Get the first unvisited voxel
@param Grid Parent grid
@param Charting Current context
@return INDEX_NONE if none available
```

<a id="sym-352450"></a>

## VEUV::FDebugHistory::Get

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVDebugCapture.cpp, строка 5 · function

```
VEUV::FDebugHistory & VEUV::FDebugHistory::Get()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FDebugHistory Instance;
8 Возвращает Instance
```

<a id="sym-352451"></a>

## VEUV::Geometry::Square

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 19 · function

```
float VEUV::Geometry::Square(float X)
```

AST · строки 19–22

```
21 Возвращает X * X
```

<a id="sym-352452"></a>

## VEUV::Geometry::WEdge

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 24 · function

```
float VEUV::Geometry::WEdge(const Eigen::Vector2f & A,const Eigen::Vector2f & B)
```

AST · строки 24–27

```
26 Возвращает A.x() * B.y() - A.y() * B.x()
```

<a id="sym-352453"></a>

## VEUV::Geometry::AABBTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 29 · function

```
bool VEUV::Geometry::AABBTest(const Eigen::Vector3f & MinA,const Eigen::Vector3f & MaxA,const Eigen::Vector3f & MinB,const Eigen::Vector3f & MaxB)
```

AST · строки 29–35

```
31 Возвращает (MinA.x() <= MaxB.x() && MaxA.x() >= MinB.x()) && (MinA.y() <= MaxB.y() && MaxA.y() >= MinB.y()) && (MinA.z() <= MaxB.z() && MaxA.z() >= MinB.z())
```

<a id="sym-352454"></a>

## VEUV::Geometry::AABBPlaneTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 37 · function

```
bool VEUV::Geometry::AABBPlaneTest(const Eigen::Vector3f & Min,const Eigen::Vector3f & Max,const Eigen::Vector3f & Normal,float D)
```

AST · строки 37–54

```
39 Объявляет — Eigen::Vector3f VMin, VMax;
40 Цикл — for (int32 I = 0; I < 3; I++)
42   Если (Normal[I] > 0)
44     Записывает в VMin[I] значение Min[I]
45     Записывает в VMax[I] значение Max[I]
47   Иначе
49     Записывает в VMin[I] значение Max[I]
50     Записывает в VMax[I] значение Min[I]
53 Возвращает (VMin.dot(Normal) - D <= 0) && (VMax.dot(Normal) - D >= 0)
```

<a id="sym-352455"></a>

## VEUV::Geometry::TriBoxTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 56 · function

```
bool VEUV::Geometry::TriBoxTest(const Eigen::Vector3f & BoxMin,const Eigen::Vector3f & BoxMax,const Eigen::Vector3f & P0,const Eigen::Vector3f & P1,const Eigen::Vector3f & P2,float PlaneEpsilon=0.0f)
```

AST · строки 56–123

```
63 Объявляет — Eigen::Vector3f MinTri = P0.cwiseMin(P1).cwiseMin(P2);
64 Объявляет — Eigen::Vector3f MaxTri = P0.cwiseMax(P1).cwiseMax(P2);
66 Объявляет — Eigen::Vector3f Min = BoxMin - Eigen::Vector3f::Constant(PlaneEpsilon);
67 Объявляет — Eigen::Vector3f Max = BoxMax + Eigen::Vector3f::Constant(PlaneEpsilon);
69 Если (!AABBTest(Min, Max, MinTri, MaxTri))
71   Возвращает false
74 Объявляет — Eigen::Vector3f Edges[] = { P1 - P0, P2 - P0, P0 - P2 };
80 Объявляет — Eigen::Vector3f N = Edges[0].cross(Edges[1]);
81 Объявляет — float D = N.dot(P0);
83 Если (!AABBPlaneTest(Min, Max, N, D))
85   Возвращает false
88 Объявляет — Eigen::Vector3f C = (Max + Min) * 0.5f;
89 Объявляет — Eigen::Vector3f H = (Max - Min) * 0.5f;
91 Объявляет — Eigen::Vector3f V0 = P0 - C;
92 Объявляет — Eigen::Vector3f V1 = P1 - C;
93 Объявляет — Eigen::Vector3f V2 = P2 - C;
95 Объявляет — Eigen::Vector3f E[] = { Eigen::Vector3f(1,0,0), Eigen::Vector3f(0,1,0), Eigen::Vector3f(0,0,1) };
101 Объявляет — Eigen::Vector3f F[] = { V1 - V0, V2 - V1, V0 - V2 };
107 Цикл — for (int32 I = 0; I < 3; I++)
109   Цикл — for (int32 J = 0; J < 3; J++)
111     Объявляет — Eigen::Vector3f A = E[I].cross(F[J]);
112     Объявляет — float PA0 = A.dot(V0), PA1 = A.dot(V1), PA2 = A.dot(V2);
113     Объявляет — float MinP = std::min({PA0, PA1, PA2});
114     Объявляет — float MaxP = std::max({PA0, PA1, PA2});
115     Объявляет — float R = A.cwiseAbs().dot(H);
116     Если (MinP > R || MaxP < -R)
118       Возвращает false
122 Возвращает true
```

<a id="sym-352456"></a>

## VEUV::Geometry::PointInTri

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 125 · function

```
bool VEUV::Geometry::PointInTri(const Eigen::Vector2f & P,const Eigen::Vector2f & A,const Eigen::Vector2f & B,const Eigen::Vector2f & C,float BoundaryEps=0.0f)
```

AST · строки 125–136

```
127 Объявляет — Eigen::Vector2f EAB = B - A;
128 Объявляет — Eigen::Vector2f EAC = C - A;
129 Объявляет — Eigen::Vector2f P2 = P - A;
131 Объявляет — float D = EAC.squaredNorm() * EAB.squaredNorm() - Square(EAB.dot(EAC));
132 Объявляет — float U = (EAB.squaredNorm() * P2.dot(EAC) - EAB.dot(EAC) * P2.dot(EAB)) / D;
133 Объявляет — float V = (EAC.squaredNorm() * P2.dot(EAB) - EAB.dot(EAC) * P2.dot(EAC)) / D;
135 Возвращает U >= BoundaryEps && V >= BoundaryEps && U + V <= 1.0f - BoundaryEps * 2.0f
```

<a id="sym-352457"></a>

## VEUV::Geometry::LineLineTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 138 · function

```
bool VEUV::Geometry::LineLineTest(const Eigen::Vector2f & A0,const Eigen::Vector2f & A1,const Eigen::Vector2f & B0,const Eigen::Vector2f & B1,float BoundaryEps=1e-3f)
```

AST · строки 138–164

```
140 Объявляет — constexpr float Eps = 1e-9f;
142 Объявляет — float D = (B1.y() - B0.y()) * (A1.x() - A0.x()) - (B1.x() - B0.x()) * (A1.y() - A0.y());
143 Если (std::abs(D) < Eps)
145   Если (std::abs(WEdge(B0 - A0, A1 - A0)) < Eps)
147     Объявляет — Eigen::Vector2f AMin = A0.cwiseMin(A1), AMax = A0.cwiseMax(A1);
148     Объявляет — Eigen::Vector2f BMin = B0.cwiseMin(B1), BMax = B0.cwiseMax(B1);
149     Если (AMax.x() - AMin.x() > Eps)
151       Возвращает std::max(AMin.x(), BMin.x()) + BoundaryEps <= std::min(AMax.x(), BMax.x()) - BoundaryEps
153     Иначе
155       Возвращает std::max(AMin.y(), BMin.y()) + BoundaryEps <= std::min(AMax.y(), BMax.y()) - BoundaryEps
158   Возвращает false
161 Объявляет — float U = ((B1.x() - B0.x()) * (A0.y() - B0.y()) - (B1.y() - B0.y()) * (A0.x() - B0.x())) / D;
162 Объявляет — float V = ((A1.x() - A0.x()) * (A0.y() - B0.y()) - (A1.y() - A0.y()) * (A0.x() - B0.x())) / D;
163 Возвращает (U >= BoundaryEps && U <= 1.0f - BoundaryEps) && (V >= BoundaryEps && V <= 1.0f - BoundaryEps)
```

<a id="sym-352458"></a>

## VEUV::Geometry::LineTriTestOuter

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 166 · function

```
bool VEUV::Geometry::LineTriTestOuter(const Eigen::Vector2f & A0,const Eigen::Vector2f & A1,const Eigen::Vector2f & B0,const Eigen::Vector2f & B1,const Eigen::Vector2f & B2,float BoundaryEps)
```

AST · строки 166–171

```
168 Возвращает LineLineTest(A0, A1, B0, B1, BoundaryEps) || LineLineTest(A0, A1, B1, B2, BoundaryEps) || LineLineTest(A0, A1, B2, B0, BoundaryEps)
```

<a id="sym-352459"></a>

## VEUV::Geometry::TriTriTest

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 173 · function

```
bool VEUV::Geometry::TriTriTest(const Eigen::Vector2f & A0,const Eigen::Vector2f & A1,const Eigen::Vector2f & A2,const Eigen::Vector2f & B0,const Eigen::Vector2f & B1,const Eigen::Vector2f & B2,float BoundaryEps=0.1f)
```

AST · строки 173–191

```
178 Если (LineTriTestOuter(A0, A1, B0, B1, B2, BoundaryEps) || LineTriTestOuter(A1, A2, B0, B1, B2, BoundaryEps) || LineTriTestOuter(A2, A0, B0, B1, B2, BoundaryEps))
182   Возвращает true
185 Если (PointInTri(A0, B0, B1, B2, BoundaryEps) || PointInTri(B0, A0, A1, A2, BoundaryEps))
187   Возвращает true
190 Возвращает false
```

<a id="sym-352460"></a>

## VEUV::Geometry::IntersectSegmentPlane

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 194 · function

```
void VEUV::Geometry::IntersectSegmentPlane(const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & N,float D,FuncType && Func)
```

AST · строки 194–214

```
196 Объявляет — float Num = D - N.dot(A);
197 Объявляет — float Den = (B - A).dot(N);
199 Если (std::abs(Den) < 1e-6f)
201   Если (std::abs(Num) < 1e-6f)
203     Вызывает Func(A)
204     Вызывает Func(B)
206   Завершает вызов без значения
209 Объявляет — float T = Num / Den;
210 Если (T >= 0.0f && T <= 1.0f)
212   Вызывает Func(A + (B - A) * T)
```

<a id="sym-352461"></a>

## VEUV::Geometry::IntersectTrianglePlane

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 217 · function

```
void VEUV::Geometry::IntersectTrianglePlane(const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & C,const Eigen::Vector3f & N,float D,FuncType && Func)
```

AST · строки 217–222

```
219 Вызывает IntersectSegmentPlane(A, B, N, D, Func)
220 Вызывает IntersectSegmentPlane(B, C, N, D, Func)
221 Вызывает IntersectSegmentPlane(A, C, N, D, Func)
```

<a id="sym-352462"></a>

## VEUV::Geometry::ConditionalVoxelPointAdd

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 224 · function

```
bool VEUV::Geometry::ConditionalVoxelPointAdd(const Eigen::Vector3f & A,const Eigen::Vector3f & Center,const Eigen::Vector3f & Extent,float Eps=1e-4f)
```

AST · строки 224–227

```
226 Возвращает ((A - Center).cwiseAbs().array() <= (Extent.array() + Eps)).all()
```

<a id="sym-352463"></a>

## VEUV::Geometry::TriangulatePoints

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 229 · function

```
void VEUV::Geometry::TriangulatePoints(const Eigen::Vector3f & TriA,const Eigen::Vector3f & TriB,const Eigen::Vector3f & TriC,TArray<Eigen::Vector3f> & Points,TArray<Eigen::Vector3f> & OutVertices,TArray<Eigen::Vector3f> & OutNormals,TArray<Eigen::Vector3i> & OutFaces)
```

AST · строки 229–274

```
236 Если (Points.Num() < 3)
238   Завершает вызов без значения
241 Объявляет — Eigen::Vector3f E0 = (TriB - TriA).normalized();
242 Объявляет — Eigen::Vector3f E2 = (TriC - TriA).normalized();
243 Объявляет — Eigen::Vector3f N = E0.cross(E2).normalized();
245 Объявляет — Eigen::Vector3f B0 = (TriC - TriB).normalized();
246 Объявляет — Eigen::Vector3f B1 = N.cross(B0).normalized();
248 Объявляет — Eigen::Vector2f Center = Eigen::Vector2f::Zero();
249 Перебор — for (const Eigen::Vector3f& Point : Points)
251   Обновляет Center операцией += с Eigen::Vector2f(B0.dot(Point), B1.dot(Point))
253 Обновляет Center операцией /= с static_cast<float>(Points.Num())
255 Вызывает Points.Sort([&](const Eigen::Vector3f& PA, const Eigen::Vector3f& PB) { Eigen::Vector2f AP(B0.dot(PA), B1.dot(PA)); Eigen::Vector2f BP(B0.dot(PB), B1.dot(PB)); return std::atan2(AP.y() - Center.y(), AP.x() - Center.x()) < std::atan2(BP.y() - Center.y(), BP.x() - Center.x()); })
263 Объявляет — int32 IndexOffset = OutVertices.Num();
264 Перебор — for (const Eigen::Vector3f& Point : Points)
266   Вызывает OutVertices.Add(Point)
267   Вызывает OutNormals.Add(N)
270 Цикл — for (int32 i = 1; i < Points.Num() - 1; i++)
272   Вызывает OutFaces.Add(Eigen::Vector3i(IndexOffset, IndexOffset + i, IndexOffset + i + 1))
```

<a id="sym-352464"></a>

## VEUV::Geometry::TriangulatePoints::__anon87f0f5b80102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 256 · function

```
VEUV::Geometry::TriangulatePoints::__anon87f0f5b80102(const Eigen::Vector3f& PA, const Eigen::Vector3f& PB)
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — [&]
257 Объявляет — Eigen::Vector2f AP(B0.dot(PA), B1.dot(PA));
258 Объявляет — Eigen::Vector2f BP(B0.dot(PB), B1.dot(PB));
259 Возвращает std::atan2(AP.y() - Center.y(), AP.x() - Center.x()) < std::atan2(BP.y() - Center.y(), BP.x() - Center.x())
```

<a id="sym-352465"></a>

## VEUV::Geometry::ClipTriangleToVoxel

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 276 · function

```
void VEUV::Geometry::ClipTriangleToVoxel(const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & C,const Eigen::Vector3f & Min,const Eigen::Vector3f & Max,TArray<Eigen::Vector3f> & OutPoints)
```

AST · строки 276–354

```
283 Объявляет — TArray<Eigen::Vector3f, TInlineAllocator<16>> Polygon;
284 Вызывает Polygon.Add(A)
285 Вызывает Polygon.Add(B)
286 Вызывает Polygon.Add(C)
288 Объявляет — TArray<Eigen::Vector3f, TInlineAllocator<16>> WorkingPolygon;
290 Цикл — for (int32 Axis = 0; Axis < 3; Axis++)
292   Цикл — for (int32 Side = 0; Side < 2; Side++)
294     Если (Polygon.IsEmpty())
296       Выходит из ближайшего цикла или switch — break;
299     Объявляет — float Sign = (Side == 0) ? 1.0f : -1.0f;
300     Объявляет — float Boundary = (Side == 0) ? Max[Axis] : -Min[Axis];
302     Вызывает WorkingPolygon.Reset()
304     Цикл — for (int32 VertexIndex = 0; VertexIndex < Polygon.Num(); VertexIndex++)
306       Объявляет — const Eigen::Vector3f& Current = Polygon[VertexIndex];
307       Объявляет — const Eigen::Vector3f& Next = Polygon[(VertexIndex + 1) % Polygon.Num()];
309       Объявляет — float Dist = Sign * Current[Axis] - Boundary;
310       Объявляет — float DistNext = Sign * Next[Axis] - Boundary;
312       Если (Dist <= 0.0f)
314         Вызывает WorkingPolygon.Add(Current)
317       Если (Dist * DistNext < 0.0f)
321         Объявляет — const Eigen::Vector3f* From = &Current;
322         Объявляет — const Eigen::Vector3f* To = &Next;
323         Объявляет — float DFrom = Dist;
324         Объявляет — float DTo = DistNext;
325         Если ((*To)[Axis] < (*From)[Axis])
327           Вызывает Swap(From, To)
328           Вызывает Swap(DFrom, DTo)
330         Объявляет — float T = DFrom / (DFrom - DTo);
333         Объявляет — constexpr float SnapEps = 1e-5f;
334         Если (T < SnapEps)
336           Вызывает WorkingPolygon.Add(*From)
338         Иначе
338           Если (T > 1.0f - SnapEps)
340             Вызывает WorkingPolygon.Add(*To)
342           Иначе
344             Вызывает WorkingPolygon.Add(*From + (*To - *From) * T)
349     Вызывает Swap(Polygon, WorkingPolygon)
353 Записывает в OutPoints значение MoveTemp(Polygon)
```

<a id="sym-352466"></a>

## VEUV::Geometry::GetTrilinearWeights

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 356 · function

```
void VEUV::Geometry::GetTrilinearWeights(float X,float Y,float Z,float OutW[8])
```

AST · строки 356–366

```
358 Записывает в OutW[0] значение (1-X)*(1-Y)*(1-Z)
359 Записывает в OutW[1] значение (1-X)*(1-Y)*Z
360 Записывает в OutW[2] значение (1-X)*Y*(1-Z)
361 Записывает в OutW[3] значение (1-X)*Y*Z
362 Записывает в OutW[4] значение X*(1-Y)*(1-Z)
363 Записывает в OutW[5] значение X*(1-Y)*Z
364 Записывает в OutW[6] значение X*Y*(1-Z)
365 Записывает в OutW[7] значение X*Y*Z
```

<a id="sym-352467"></a>

## VEUV::Geometry::GetTrilinearPartialXYZDerivatives

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 368 · function

```
void VEUV::Geometry::GetTrilinearPartialXYZDerivatives(float X,float Y,float Z,Eigen::Vector3f OutPD[8])
```

AST · строки 368–378

```
370 Записывает в OutPD[0] значение Eigen::Vector3f(-(1-Y)*(1-Z), -(1-X)*(1-Z), -(1-X)*(1-Y))
371 Записывает в OutPD[1] значение Eigen::Vector3f(-(1-Y)*Z, -(1-X)*Z, (1-X)*(1-Y))
372 Записывает в OutPD[2] значение Eigen::Vector3f(-Y*(1-Z), (1-X)*(1-Z), -(1-X)*Y)
373 Записывает в OutPD[3] значение Eigen::Vector3f(-Y*Z, (1-X)*Z, (1-X)*Y)
374 Записывает в OutPD[4] значение Eigen::Vector3f( (1-Y)*(1-Z), -X*(1-Z), -X*(1-Y))
375 Записывает в OutPD[5] значение Eigen::Vector3f( (1-Y)*Z, -X*Z, X*(1-Y))
376 Записывает в OutPD[6] значение Eigen::Vector3f( Y*(1-Z), X*(1-Z), -X*Y)
377 Записывает в OutPD[7] значение Eigen::Vector3f( Y*Z, X*Z, X*Y)
```

<a id="sym-352468"></a>

## VEUV::Geometry::SafeOrthogonalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 380 · function

```
Eigen::Vector3f VEUV::Geometry::SafeOrthogonalize(const Eigen::Vector3f & T1,const Eigen::Vector3f & V,const Eigen::Vector3f & Normal)
```

AST · строки 380–388

```
385 Объявляет — Eigen::Vector3f Residual = V - T1 * V.dot(T1);
386 Объявляет — float Len = Residual.norm();
387 Возвращает (Len > 1e-6f) ? Residual / Len : Normal.cross(T1).normalized()
```

<a id="sym-352469"></a>

## VEUV::Geometry::GetBarycentrics

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVGeometry.h, строка 390 · function

```
Eigen::Vector3f VEUV::Geometry::GetBarycentrics(const Eigen::Vector3f & P,const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & C)
```

AST · строки 390–414

```
392 Объявляет — Eigen::Vector3f EAB = B - A;
393 Объявляет — Eigen::Vector3f EAC = C - A;
394 Объявляет — Eigen::Vector3f P2 = P - A;
396 Объявляет — float DAB = EAB.dot(EAB);
397 Объявляет — float DAC = EAB.dot(EAC);
398 Объявляет — float DCC = EAC.dot(EAC);
399 Объявляет — float DPB = P2.dot(EAB);
400 Объявляет — float DPC = P2.dot(EAC);
401 Объявляет — float Denom = DAB * DCC - DAC * DAC;
404 Объявляет — const float NormSq = DAB * DCC;
405 Если (NormSq <= 0.0f || Denom < 1e-7f * NormSq)
407   Возвращает Eigen::Vector3f(1.0f, 0.0f, 0.0f)
410 Объявляет — float V = (DCC * DPB - DAC * DPC) / Denom;
411 Объявляет — float W = (DAB * DPC - DAC * DPB) / Denom;
412 Объявляет — float U = 1.0f - V - W;
413 Возвращает Eigen::Vector3f(U, V, W)
```

<a id="sym-352470"></a>

## FVEUVTimer::FVEUVTimer

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 39 · function

```
FVEUVTimer::FVEUVTimer()
```

AST · строки 39–42

```
39 Инициализирует — : Start(FPlatformTime::Seconds()), Last(Start)
40 Пустое тело функции.
```

<a id="sym-352471"></a>

## FVEUVTimer::Mark

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 45 · function

```
void FVEUVTimer::Mark(double & OutMs)
```

AST · строки 45–50

```
47 Объявляет — double Now = FPlatformTime::Seconds();
48 Записывает в OutMs значение (Now - Last) * 1000.0
49 Записывает в Last значение Now
```

<a id="sym-352472"></a>

## FVEUVTimer::Ignore

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 53 · function

```
void FVEUVTimer::Ignore()
```

AST · строки 53–58

```
55 Объявляет — double Now = FPlatformTime::Seconds();
56 Обновляет Ignored операцией += с (Now - Last)
57 Записывает в Last значение FPlatformTime::Seconds()
```

<a id="sym-352473"></a>

## FVEUVTimer::Total

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 61 · function

```
void FVEUVTimer::Total(double & OutMs) const
```

AST · строки 61–64

```
63 Записывает в OutMs значение (FPlatformTime::Seconds() - Start - Ignored) * 1000.0
```

<a id="sym-352474"></a>

## ToEigen

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 71 · function

```
TArray<Eigen::Vector3f> ToEigen(const TArray<FVector3f> & In)
```

AST · строки 71–82

```
73 Объявляет — TArray<Eigen::Vector3f> Out;
74 Вызывает Out.SetNumUninitialized(In.Num())
76 Цикл — for (int32 I = 0; I < In.Num(); I++)
78   Записывает в Out[I] значение Eigen::Vector3f(In[I].X, In[I].Y, In[I].Z)
81 Возвращает Out
```

<a id="sym-352475"></a>

## ToEigen

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 84 · function

```
TArray<Eigen::Vector3i> ToEigen(const TArray<FIntVector> & In)
```

AST · строки 84–95

```
86 Объявляет — TArray<Eigen::Vector3i> Out;
87 Вызывает Out.SetNumUninitialized(In.Num())
89 Цикл — for (int32 I = 0; I < In.Num(); I++)
91   Записывает в Out[I] значение Eigen::Vector3i(In[I].X, In[I].Y, In[I].Z)
94 Возвращает Out
```

<a id="sym-352476"></a>

## FromEigen

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 97 · function

```
TArray<FVector3f> FromEigen(const TArray<Eigen::Vector3f> & In)
```

AST · строки 97–108

```
99 Объявляет — TArray<FVector3f> Out;
100 Вызывает Out.SetNumUninitialized(In.Num())
102 Цикл — for (int32 I = 0; I < In.Num(); I++)
104   Записывает в Out[I] значение FVector3f(In[I].x(), In[I].y(), In[I].z())
107 Возвращает Out
```

<a id="sym-352477"></a>

## FromEigen

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 110 · function

```
TArray<FIntVector> FromEigen(const TArray<Eigen::Vector3i> & In)
```

AST · строки 110–121

```
112 Объявляет — TArray<FIntVector> Out;
113 Вызывает Out.SetNumUninitialized(In.Num())
115 Цикл — for (int32 I = 0; I < In.Num(); I++)
117   Записывает в Out[I] значение FIntVector(In[I].x(), In[I].y(), In[I].z())
120 Возвращает Out
```

<a id="sym-352478"></a>

## AssignVertexUVs

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 123 · function

```
void AssignVertexUVs(const FVEUVConfig & Config,const VEUV::FVoxelGrid & Grid,const VEUV::FGlobalSolveContext & SolveContext,const VEUV::FEigenMesh & SplitMesh,const VEUV::FEigenMesh & SeamSplitMesh,const TArray<int32> & SplitVertexVoxelIndices,TArray<FVector2f> & VertexUVs)
```

AST · строки 123–216

```
132 Вызывает VertexUVs.SetNumZeroed(SeamSplitMesh.Vertices.Num())
135 Если (Config.UVVisualizeMode == EVEUVVisualizationDebugMode::None)
137   Вызывает ParallelFor(SeamSplitMesh.Vertices.Num(), [&](int32 i) { // VoxelIdx is the voxel that contains the vertex position, so the trilinear cage interpolates rather than extrapolates. int32 VoxelIdx = SplitVertexVoxelIndices.IsValidIndex(i) ? SplitVertexVoxelIndices[i] : INDEX_NONE; if (VoxelIdx == INDEX_NONE) { return; } // Get chart from voxel int32 ChartIdx = SolveContext.VoxelChartIndices.IsValidIndex(VoxelIdx) ? SolveContext.VoxelChartIndices[VoxelIdx] : INDEX_NONE; if (ChartIdx == INDEX_NONE) { return; } // Sample the UV Eigen::Vector2f UV = Grid.SampleUV(SolveContext.Charts[ChartIdx].SolvedUV, VoxelIdx, SeamSplitMesh.Vertices[i]); VertexUVs[i] = FVector2f(UV.x(), UV.y()); })
158   Завершает вызов без значения
162 Объявляет — auto DebugWeightAssignment = [&](auto WeightGetter) { float MaxW = 0.0f; for (const VEUV::FVoxelData& Voxel : Grid.Voxels) { for (int32 i = 0; i < Voxel.Faces.Num(); i++) { MaxW = FMath::Max(MaxW, WeightGetter(Voxel, i)); } } if (MaxW < 1e-10f) { return; } // Faces guaranteed to be from voxel split mesh, so unique association for (const VEUV::FVoxelData& Voxel : Grid.Voxels) { for (int32 i = 0; i < Voxel.Faces.Num(); i++) { const Eigen::Vector3i& Face = SplitMesh.Faces[Voxel.Faces[i]]; FVector2f UV(WeightGetter(Voxel, i) / MaxW, 0); VertexUVs[Face.x()] = UV; VertexUVs[Face.y()] = UV; VertexUVs[Face.z()] = UV; } } };
193 Выбор ветви — switch (Config.UVVisualizeMode)
195   Ветка default
197     Вызывает checkNoEntry()
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EVEUVVisualizationDebugMode::P_Area
202     Вызывает DebugWeightAssignment([](const VEUV::FVoxelData& V, int32 I) { return V.FaceAreaWeights[I]; })
203     Выходит из ближайшего цикла или switch — break;
205   Ветка EVEUVVisualizationDebugMode::P_Complexity
207     Вызывает DebugWeightAssignment([](const VEUV::FVoxelData& V, int32 I) { return V.FaceComplexityWeights[I]; })
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EVEUVVisualizationDebugMode::P_Combined
212     Вызывает DebugWeightAssignment([](const VEUV::FVoxelData& V, int32 I) { return V.FaceAreaWeights[I] + V.FaceComplexityWeights[I]; })
213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-352479"></a>

## AssignVertexUVs::__anon23aad3ca0102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 138 · function

```
AssignVertexUVs::__anon23aad3ca0102(int32 i)
```

Лямбда AST · строки 138–156

```
137 Захват лямбды — [&]
140 Объявляет — int32 VoxelIdx = SplitVertexVoxelIndices.IsValidIndex(i) ? SplitVertexVoxelIndices[i] : INDEX_NONE;
141 Если (VoxelIdx == INDEX_NONE)
143   Завершает вызов без значения
147 Объявляет — int32 ChartIdx = SolveContext.VoxelChartIndices.IsValidIndex(VoxelIdx) ? SolveContext.VoxelChartIndices[VoxelIdx] : INDEX_NONE;
148 Если (ChartIdx == INDEX_NONE)
150   Завершает вызов без значения
154 Объявляет — Eigen::Vector2f UV = Grid.SampleUV(SolveContext.Charts[ChartIdx].SolvedUV, VoxelIdx, SeamSplitMesh.Vertices[i]);
155 Записывает в VertexUVs[i] значение FVector2f(UV.x(), UV.y())
```

<a id="sym-352480"></a>

## AssignVertexUVs::__anon23aad3ca0202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 163 · function

```
AssignVertexUVs::__anon23aad3ca0202(auto WeightGetter)
```

Лямбда AST · строки 163–190

```
162 Захват лямбды — [&]
164 Объявляет — float MaxW = 0.0f;
165 Перебор — for (const VEUV::FVoxelData& Voxel : Grid.Voxels)
167   Цикл — for (int32 i = 0; i < Voxel.Faces.Num(); i++)
169     Записывает в MaxW значение FMath::Max(MaxW, WeightGetter(Voxel, i))
173 Если (MaxW < 1e-10f)
175   Завершает вызов без значения
179 Перебор — for (const VEUV::FVoxelData& Voxel : Grid.Voxels)
181   Цикл — for (int32 i = 0; i < Voxel.Faces.Num(); i++)
183     Объявляет — const Eigen::Vector3i& Face = SplitMesh.Faces[Voxel.Faces[i]];
184     Объявляет — FVector2f UV(WeightGetter(Voxel, i) / MaxW, 0);
185     Записывает в VertexUVs[Face.x()] значение UV
186     Записывает в VertexUVs[Face.y()] значение UV
187     Записывает в VertexUVs[Face.z()] значение UV
```

<a id="sym-352481"></a>

## AssignVertexUVs::__anon23aad3ca0302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 202 · function

```
AssignVertexUVs::__anon23aad3ca0302(const VEUV::FVoxelData& V, int32 I)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает V.FaceAreaWeights[I]
```

<a id="sym-352482"></a>

## AssignVertexUVs::__anon23aad3ca0402

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 207 · function

```
AssignVertexUVs::__anon23aad3ca0402(const VEUV::FVoxelData& V, int32 I)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Возвращает V.FaceComplexityWeights[I]
```

<a id="sym-352483"></a>

## AssignVertexUVs::__anon23aad3ca0502

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 212 · function

```
AssignVertexUVs::__anon23aad3ca0502(const VEUV::FVoxelData& V, int32 I)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Возвращает V.FaceAreaWeights[I] + V.FaceComplexityWeights[I]
```

<a id="sym-352484"></a>

## CreateStatistics

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 218 · function

```
void CreateStatistics(VEUV::FStatistics & Stats,const FVEUVConfig & Config,const VEUV::FVoxelGrid & Grid,const VEUV::FEigenMesh & InputMesh,const VEUV::FEigenMesh & OutputMesh,const VEUV::FGlobalSolveContext & SolveContext,const VEUV::FNormalization & Norm)
```

AST · строки 218–258

```
228 Записывает в Stats.Label значение Config.Label
229 Записывает в Stats.InputVertices значение InputMesh.Vertices.Num()
230 Записывает в Stats.InputFaces значение InputMesh.Faces.Num()
231 Записывает в Stats.OutputVertices значение OutputMesh.Vertices.Num()
232 Записывает в Stats.OutputFaces значение OutputMesh.Faces.Num()
233 Записывает в Stats.ChartCount значение SolveContext.Charts.Num()
234 Записывает в Stats.VoxelCount значение Grid.Voxels.Num()
235 Записывает в Stats.RasterizationWidth значение Config.Charting.RasterizationWidth
239 Объявляет — Eigen::Vector3f Extent = Grid.LogicalMax - Grid.LogicalMin;
240 Объявляет — float CellSize = FMath::Max(Config.Sampling.ComplexityFieldCellSize, 1e-6f) / FMath::Max(Norm.Scale, 1e-6f);
241 Объявляет — int32 MaxRes = FMath::Max(2, Config.Sampling.ComplexityFieldMaxResolution);
242 Записывает в Stats.ComplexityFieldResolution значение FIntVector( FMath::Clamp(FMath::CeilToInt32(Extent.x() / CellSize), 2, MaxRes), FMath::Clamp(FMath::CeilToInt32(Extent.y() / CellSize), 2, MaxRes), FMath::Clamp(FMath::CeilToInt32(Extent.z() / CellSize), 2, MaxRes))
249 Перебор — for (const VEUV::FVoxelData& Voxel : Grid.Voxels)
251   Если (!Voxel.Samples.IsEmpty())
253     Операция — Stats.OccupiedVoxels++
256   Обновляет Stats.TotalSamples операцией += с Voxel.Samples.Num()
```

<a id="sym-352485"></a>

## ValidateResult

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 260 · function

```
void ValidateResult(VEUV::FResult & Result,const VEUV::FGlobalSolveContext & SolveContext)
```

AST · строки 260–355

```
262 Объявляет — using namespace VEUV;
265 Если (!SolveContext.bPackingSucceeded)
267   Перебор — for (FChart& Chart : Result.Charts)
269     Обновляет Chart.Status операцией |= с EChartStatus::PackingFailed
273 Объявляет — auto SignedArea = [&Result](int32 FaceIdx) -> float { const FInt32Vector3& F = Result.OutputMesh.Faces[FaceIdx]; return 0.5f * FVector2f::CrossProduct( Result.VertexUVs[F.Y] - Result.VertexUVs[F.X], Result.VertexUVs[F.Z] - Result.VertexUVs[F.X]); };
281 Объявляет — auto IsFiniteUV = [&Result](int32 FaceIdx) -> bool { const FInt32Vector3& F = Result.OutputMesh.Faces[FaceIdx]; // Note ContainsNaN returns true for NaN OR Inf return !Result.VertexUVs[F.X].ContainsNaN() && !Result.VertexUVs[F.Y].ContainsNaN() && !Result.VertexUVs[F.Z].ContainsNaN(); };
291 Объявляет — TArray<float> ChartSignedAreaSum;
292 Вызывает ChartSignedAreaSum.SetNumZeroed(Result.Charts.Num())
293 Объявляет — TArray<int32> ChartFaceCounts;
294 Вызывает ChartFaceCounts.SetNumZeroed(Result.Charts.Num())
296 Цикл — for (int32 FaceIdx = 0; FaceIdx < Result.OutputMesh.Faces.Num(); FaceIdx++)
298   Объявляет — const int32 ChartIdx = Result.FaceChartIndices.IsValidIndex(FaceIdx) ? Result.FaceChartIndices[FaceIdx] : INDEX_NONE;
299   Если (!Result.Charts.IsValidIndex(ChartIdx))
301     Операция — Result.Stats.UnassignedFaceCount++
302     Переходит к следующей итерации — continue;
305   Операция — ChartFaceCounts[ChartIdx]++
307   Если (!IsFiniteUV(FaceIdx))
309     Обновляет Result.Charts[ChartIdx].Status операцией |= с EChartStatus::NonFinite
310     Переходит к следующей итерации — continue;
313   Объявляет — const float Signed = SignedArea(FaceIdx);
314   Обновляет Result.Stats.TotalUVArea операцией += с FMath::Abs(Signed)
315   Обновляет ChartSignedAreaSum[ChartIdx] операцией += с Signed
319 Цикл — for (int32 ChartIdx = 0; ChartIdx < Result.Charts.Num(); ChartIdx++)
321   Если (ChartFaceCounts[ChartIdx] == 0)
323     Обновляет Result.Charts[ChartIdx].Status операцией |= с EChartStatus::Empty
328 Цикл — for (int32 FaceIdx = 0; FaceIdx < Result.OutputMesh.Faces.Num(); FaceIdx++)
330   Объявляет — const int32 ChartIdx = Result.FaceChartIndices.IsValidIndex(FaceIdx) ? Result.FaceChartIndices[FaceIdx] : INDEX_NONE;
331   Если (!Result.Charts.IsValidIndex(ChartIdx) || !IsFiniteUV(FaceIdx))
333     Переходит к следующей итерации — continue;
337   Объявляет — const float MajoritySign = ChartSignedAreaSum[ChartIdx] >= 0.0f ? 1.0f : -1.0f;
338   Объявляет — const float Signed = SignedArea(FaceIdx);
339   Если (Signed != 0.0f && FMath::Sign(Signed) != MajoritySign)
341     Обновляет Result.Charts[ChartIdx].Status операцией |= с EChartStatus::Inverted
342     Обновляет Result.Stats.InvertedUVArea операцией += с FMath::Abs(Signed)
343     Операция — Result.Stats.InvertedFaceCount++
348 Записывает в Result.Status значение EChartStatus::Valid
349 Записывает в Result.Stats.FailedChartCount значение 0
350 Перебор — for (const FChart& Chart : Result.Charts)
352   Обновляет Result.Status операцией |= с Chart.Status
353   Обновляет Result.Stats.FailedChartCount операцией += с int32(Chart.Status != EChartStatus::Valid)
```

<a id="sym-352486"></a>

## ValidateResult::__anon23aad3ca0602

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 274 · function

```
float ValidateResult::__anon23aad3ca0602(int32 FaceIdx)
```

Лямбда AST · строки 274–279

```
273 Захват лямбды — [&Result]
275 Объявляет — const FInt32Vector3& F = Result.OutputMesh.Faces[FaceIdx];
276 Возвращает 0.5f * FVector2f::CrossProduct( Result.VertexUVs[F.Y] - Result.VertexUVs[F.X], Result.VertexUVs[F.Z] - Result.VertexUVs[F.X])
```

<a id="sym-352487"></a>

## ValidateResult::__anon23aad3ca0702

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 282 · function

```
bool ValidateResult::__anon23aad3ca0702(int32 FaceIdx)
```

Лямбда AST · строки 282–288

```
281 Захват лямбды — [&Result]
283 Объявляет — const FInt32Vector3& F = Result.OutputMesh.Faces[FaceIdx];
285 Возвращает !Result.VertexUVs[F.X].ContainsNaN() && !Result.VertexUVs[F.Y].ContainsNaN() && !Result.VertexUVs[F.Z].ContainsNaN()
```

<a id="sym-352488"></a>

## FinalizeDebugCapture

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 357 · function

```
void FinalizeDebugCapture(const FVEUVConfig & Config,const VEUV::FResult & Result,const VEUV::FVoxelGrid & Grid,const VEUV::FGlobalSolveContext & SolveContext,const VEUV::FNormalization & Norm,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 357–437

```
366 Записывает в Capture->Timestamp значение FDateTime::Now()
367 Записывает в Capture->Config значение Config
368 Записывает в Capture->Result значение Result
370 Цикл — for (int32 i = 0; i < Grid.Voxels.Num(); i++)
372   Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[i];
375   Объявляет — VEUV::FDebugCapture::FVoxelDebug& VoxelDebug = Capture->Voxels.Emplace_GetRef();
378   Если (!Voxel.Samples.IsEmpty())
380     Записывает в VoxelDebug.bOccupied значение true
382     Объявляет — Eigen::Vector3f WMin = Norm.ToWorld(Voxel.LogicalMin);
383     Объявляет — Eigen::Vector3f WMax = Norm.ToWorld(Voxel.LogicalMax);
384     Объявляет — FVector TMin = Config.DebugWorldTransform.TransformPosition(FVector(WMin.x(), WMin.y(), WMin.z()));
385     Объявляет — FVector TMax = Config.DebugWorldTransform.TransformPosition(FVector(WMax.x(), WMax.y(), WMax.z()));
386     Записывает в VoxelDebug.Center значение (TMin + TMax) * 0.5
387     Записывает в VoxelDebug.Extent значение (TMax - TMin).GetAbs() * 0.5
391   Перебор — for (const VEUV::FSampleData& Sample : Voxel.Samples)
393     Объявляет — Eigen::Vector3f LocalPosition = Norm.ToWorld(Sample.Position);
395     Объявляет — FVector WorldPosition = Config.DebugWorldTransform.TransformPosition(FVector(LocalPosition.x(), LocalPosition.y(), LocalPosition.z()));
396     Объявляет — FVector WorldNormal = Config.DebugWorldTransform.TransformVectorNoScale(FVector(Sample.Normal.x(), Sample.Normal.y(), Sample.Normal.z()));
398     Объявляет — VEUV::FDebugCapture::FDebugSample S;
399     Записывает в S.Position значение WorldPosition + WorldNormal * 1.0f
401     Выбор ветви — switch (Sample.Type)
403       Ветка EVEUVSampleType::None
404         Записывает в S.Color значение FColor::Black
405         Записывает в S.Type значение EVEUVSampleType::None
406         Выходит из ближайшего цикла или switch — break;
407       Ветка EVEUVSampleType::Area
408         Записывает в S.Color значение FColor::White
409         Записывает в S.Type значение EVEUVSampleType::Area
410         Выходит из ближайшего цикла или switch — break;
411       Ветка EVEUVSampleType::Complexity
412         Записывает в S.Color значение FColor::Orange
413         Записывает в S.Type значение EVEUVSampleType::Complexity
414         Выходит из ближайшего цикла или switch — break;
415       Ветка EVEUVSampleType::Adaptive
416         Записывает в S.Color значение FColor::Blue
417         Записывает в S.Type значение EVEUVSampleType::Adaptive
418         Выходит из ближайшего цикла или switch — break;
421     Вызывает Capture->Samples.Add(S)
426 Вызывает Capture->ChartEVs.SetNum(SolveContext.Charts.Num())
427 Цикл — for (int32 ChartIdx = 0; ChartIdx < SolveContext.Charts.Num(); ChartIdx++)
429   Объявляет — const VEUV::FChartContext& Src = SolveContext.Charts[ChartIdx];
430   Объявляет — VEUV::FDebugCapture::FChartEVDebug& Dst = Capture->ChartEVs[ChartIdx];
431   Записывает в Dst.Mean значение FVector2f(Src.PackedEVBounds.Mean.x(), Src.PackedEVBounds.Mean.y())
432   Записывает в Dst.EV0 значение FVector2f(Src.PackedEVBounds.EV0.x(), Src.PackedEVBounds.EV0.y())
433   Записывает в Dst.EV1 значение FVector2f(Src.PackedEVBounds.EV1.x(), Src.PackedEVBounds.EV1.y())
436 Вызывает VEUV::FDebugHistory::Get().Add(Capture)
```

<a id="sym-352489"></a>

## GenerateInternal

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 439 · function

```
VEUV::FResult GenerateInternal(const VEUV::FMesh & InputMesh,const FVEUVConfig & Config)
```

AST · строки 439–652

```
441 Объявляет — VEUV::FResult Result;
443 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VEUV::Parameterize)
444 Объявляет — FVEUVTimer Timer;
446 Объявляет — TSharedPtr<VEUV::FDebugCapture> Capture;
447 Если (CVarVEUVDebugCaptureEnabled->GetBool())
449   Записывает в Capture значение MakeShared<VEUV::FDebugCapture>()
450   Записывает в Capture->bWithSnapshots значение CVarVEUVDebugSnapshotsEnabled->GetBool()
454 Объявляет — VEUV::FEigenMesh Mesh;
455 Записывает в Mesh.Vertices значение ToEigen(InputMesh.Vertices)
456 Записывает в Mesh.Faces значение ToEigen(InputMesh.Faces)
459 Объявляет — VEUV::FNormalization Norm;
460 Если (Config.bEnableVertexNormalization)
462   Записывает в Norm значение VEUV::FNormalization::Compute(Mesh.Vertices)
466 Объявляет — VEUV::FVoxelGrid Grid;
467 Вызывает Grid.Distribute(Mesh.Vertices, Config)
468 Вызывает Timer.Mark(Result.Stats.DistributeMs)
472 Объявляет — VEUV::FEigenMesh SplitMesh;
473 Объявляет — TArray<int32> SplitVertexVoxelIndices;
474 Объявляет — TArray<VEUV::FVertexSource> SplitVertexSources;
475 Вызывает VEUV::FSplitMesh::SplitByVoxels(Grid, Mesh, SplitMesh, SplitVertexVoxelIndices, SplitVertexSources)
476 Вызывает Timer.Mark(Result.Stats.SplitFacesMs)
479 Вызывает VEUV::FSampling::SampleVoxels(Grid, Config, Norm, SplitMesh.Vertices, SplitMesh.Faces)
480 Вызывает Timer.Mark(Result.Stats.SampleVoxelsMs)
483 Если (Grid.CornerAllocator == 0)
485   Обновляет Result.Status операцией |= с VEUV::EChartStatus::Empty
486   Возвращает Result
491 Объявляет — VEUV::FGlobalSolveContext SolveContext;
492 Вызывает VEUV::FSolver::SolveContinuousDenseField78(Grid, SolveContext, Capture)
493 Вызывает Timer.Mark(Result.Stats.ContinuousField78Ms)
496 Если (Config.Sampling.AdaptiveSubdivisions > 0)
498   Записывает в Result.Stats.AdaptiveSamplesAdded значение VEUV::FSampling::AdaptiveResample(Grid, Config, Norm, SolveContext, SplitMesh.Vertices, SplitMesh.Faces)
499   Вызывает Timer.Mark(Result.Stats.AdaptiveResampleMs)
504 Объявляет — VEUV::Schedulers::FAdam::FCoeffInvariantSnapshot AdamSnapshot;
505 Если (Config.Solver.bEnableGlobalSolve)
508   Записывает в Result.Stats.GlobalField10Iterations значение VEUV::FSolver::SolveGlobalFieldR10( Grid, SolveContext, SplitMesh, Config.Solver.GlobalIterations, Capture )
513   Вызывает Timer.Mark(Result.Stats.GlobalField10Ms)
516   Записывает в Result.Stats.GlobalField9Iterations значение VEUV::FSolver::SolveGlobalFieldR9AB( Grid, SolveContext, AdamSnapshot, SplitMesh, Config.Solver.GlobalIterations, true, false, Capture )
523   Вызывает Timer.Mark(Result.Stats.GlobalField9Ms)
528 Вызывает VEUV::FCharting::FillCharts(Grid, SolveContext, SplitMesh.Vertices, SplitMesh.Faces, SplitVertexVoxelIndices)
529 Вызывает Timer.Mark(Result.Stats.ChartingMs)
533 Если (Config.Solver.bEnableGlobalSolve && Config.Solver.bEnableChartRefinement)
535   Объявляет — int32 RefinementIterations = FMath::Max<int32>(1, Config.Solver.GlobalIterations * Config.Solver.ChartRefinementIterationFraction);
538   Перебор — for (VEUV::FChartContext& Chart : SolveContext.Charts)
540     Обновляет Result.Stats.ChartRefinementIterations операцией += с VEUV::FSolver::SolveGlobalFieldR9AB( Grid, Chart, AdamSnapshot, SplitMesh, RefinementIterations, false, Config.Solver.bChartRefinementForceInjectivity, Capture )
549   Вызывает Timer.Mark(Result.Stats.ChartRefinementMs)
553 Вызывает VEUV::FSolver::Normalize(Grid, SolveContext)
554 Вызывает Timer.Mark(Result.Stats.NormalizeMs)
557 Если (Config.Packing.bEnableChartReorientation)
559   Вызывает VEUV::FPacking::ReorientCharts(Grid, SolveContext, SplitMesh.Vertices, SplitMesh.Faces)
560   Вызывает Timer.Mark(Result.Stats.ReorientMs)
564 Если (Config.Packing.bEnableAtlasPacking)
566   Вызывает VEUV::FPacking::PackCharts(Grid, SolveContext)
567   Вызывает Timer.Mark(Result.Stats.PackMs)
571 Если (Config.Packing.bEnableUVNormalization)
573   Перебор — for (VEUV::FChartContext& Chart : SolveContext.Charts)
575     Вызывает VEUV::FSolver::Normalize(Grid, Chart)
578   Вызывает Timer.Mark(Result.Stats.NormalizeMs)
582 Объявляет — VEUV::FEigenMesh SeamSplitMesh;
583 Объявляет — TArray<FVector2f> VertexUVs;
587 Если (Config.UVVisualizeMode == EVEUVVisualizationDebugMode::None)
589   Вызывает SplitVertexVoxelIndices.Reset()
590   Вызывает SplitVertexSources.Reset()
592   Вызывает VEUV::FSplitMesh::SplitByChartSeams(Grid, SolveContext, Mesh, SeamSplitMesh, SplitVertexVoxelIndices, SplitVertexSources)
593   Вызывает Timer.Mark(Result.Stats.SplitFacesChartMs)
595 Иначе
598   Записывает в SeamSplitMesh значение SplitMesh
602 Вызывает Result.FaceChartIndices.SetNumUninitialized(SeamSplitMesh.Faces.Num())
603 Цикл — for (int32 FaceIdx = 0; FaceIdx < SeamSplitMesh.Faces.Num(); FaceIdx++)
605   Объявляет — const Eigen::Vector3i& Face = SeamSplitMesh.Faces[FaceIdx];
606   Объявляет — int32 VoxelIdx = SplitVertexVoxelIndices.IsValidIndex(Face.x()) ? SplitVertexVoxelIndices[Face.x()] : INDEX_NONE;
607   Записывает в Result.FaceChartIndices[FaceIdx] значение (VoxelIdx != INDEX_NONE && SolveContext.VoxelChartIndices.IsValidIndex(VoxelIdx)) ? SolveContext.VoxelChartIndices[VoxelIdx] : INDEX_NONE
616 Вызывает AssignVertexUVs(Config, Grid, SolveContext, SplitMesh, SeamSplitMesh, SplitVertexVoxelIndices, VertexUVs)
617 Вызывает Timer.Mark(Result.Stats.EvalUVsMs)
620 Вызывает Timer.Total(Result.Stats.TotalMs)
621 Вызывает CreateStatistics(Result.Stats, Config, Grid, Mesh, SeamSplitMesh, SolveContext, Norm)
624 Вызывает Norm.Denormalize(SeamSplitMesh.Vertices)
625 Записывает в Result.OutputMesh.Vertices значение FromEigen(SeamSplitMesh.Vertices)
626 Записывает в Result.OutputMesh.Faces значение FromEigen(SeamSplitMesh.Faces)
627 Записывает в Result.VertexUVs значение MoveTemp(VertexUVs)
628 Записывает в Result.VertexSources значение MoveTemp(SplitVertexSources)
631 Вызывает Result.Charts.SetNum(SolveContext.Charts.Num())
632 Цикл — for (int32 I = 0; I < SolveContext.Charts.Num(); I++)
634   Объявляет — const VEUV::FChartContext& Src = SolveContext.Charts[I];
635   Объявляет — VEUV::FChart& Dst = Result.Charts[I];
636   Записывает в Dst.VoxelIndices значение Src.VoxelIndices
637   Записывает в Dst.Bounds значение FBox2f(FVector2f(Src.AABounds.Min.x(), Src.AABounds.Min.y()), FVector2f(Src.AABounds.Max.x(), Src.AABounds.Max.y()))
638   Записывает в Dst.PackedBounds значение FBox2f(FVector2f(Src.PackedAABounds.Min.x(), Src.PackedAABounds.Min.y()), FVector2f(Src.PackedAABounds.Max.x(), Src.PackedAABounds.Max.y()))
639   Записывает в Dst.Area значение Src.Area
643 Вызывает ValidateResult(Result, SolveContext)
646 Если (Capture)
648   Вызывает FinalizeDebugCapture(Config, Result, Grid, SolveContext, Norm, Capture)
651 Возвращает MoveTemp(Result)
```

<a id="sym-352490"></a>

## VEUV::FOptimizer::Compute

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVOptimizer.cpp, строка 654 · function

```
VEUV::FResult VEUV::FOptimizer::Compute(const FMesh & InputMesh,const FVEUVConfig & Config)
```

Границы Ctags · строки 654–665

```
656 Объявляет — const int32 ProfileIterations = FMath::Max(1, CVarVEUVProfileIterations.GetValueOnAnyThread());
658 Объявляет — FResult Result;
659 Цикл — for (int32 i = 0; i < ProfileIterations; i++)
661   Записывает в Result значение GenerateInternal(InputMesh, Config)
664 Возвращает Result
```

<a id="sym-352491"></a>

## ComputeEVBounds

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 7 · function

```
VEUV::FEVBounds ComputeEVBounds(const Eigen::MatrixXf & SampleData)
```

AST · строки 7–37

```
10 Объявляет — Eigen::RowVectorXf Mean = SampleData.colwise().mean();
11 Объявляет — Eigen::MatrixXf Centered = SampleData.rowwise() - Mean;
14 Объявляет — Eigen::MatrixXf Cov = Centered.transpose() * Centered * (1.0f / (SampleData.rows() - 1));
15 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::MatrixXf> Solver(Cov);
16 Объявляет — Eigen::MatrixXf EV = Solver.eigenvectors().real();
19 Объявляет — VEUV::FEVBounds Out;
20 Записывает в Out.Mean значение Mean
21 Записывает в Out.EV0 значение EV.col(EV.cols() - 1).normalized()
22 Записывает в Out.EV1 значение EV.col(EV.cols() - 2).normalized()
25 Объявляет — float D0 = 0, D1 = 0;
26 Цикл — for (int32 I = 0; I < SampleData.rows(); I++)
28   Записывает в D0 значение std::max(D0, std::abs(Out.EV0.dot(SampleData.row(I).transpose() - Out.Mean)))
29   Записывает в D1 значение std::max(D1, std::abs(Out.EV1.dot(SampleData.row(I).transpose() - Out.Mean)))
33 Обновляет Out.EV0 операцией *= с D0
34 Обновляет Out.EV1 операцией *= с D1
36 Возвращает Out
```

<a id="sym-352492"></a>

## SampleChartUVs

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 39 · function

```
void SampleChartUVs(VEUV::FVoxelGrid & Grid,VEUV::FChartContext & Chart,TArray<Eigen::Vector2f> & UVs)
```

AST · строки 39–75

```
44 Объявляет — TArray<uint32, TInlineAllocator<64>> SamplePrefixes;
47 Объявляет — uint32 TotalSampleCount = 0;
48 Перебор — for (int32 VoxelIndex : Chart.VoxelIndices)
50   Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
51   Вызывает SamplePrefixes.Add(TotalSampleCount)
52   Обновляет TotalSampleCount операцией += с Voxel.Samples.Num()
55 Вызывает UVs.SetNumUninitialized(TotalSampleCount)
58 Вызывает ParallelFor(Chart.VoxelIndices.Num(), [&](int32 VoxelChartIndex) { int32 VoxelIndex = Chart.VoxelIndices[VoxelChartIndex]; // Get the prefix const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; uint32 SamplePrefix = SamplePrefixes[VoxelChartIndex]; // Sample UVs for all samples ParallelFor(Voxel.Samples.Num(), [&](int32 SampleIndex) { const VEUV::FSampleData& Sample = Voxel.Samples[SampleIndex]; uint32 WriteOffset = SamplePrefix + SampleIndex; UVs[WriteOffset] = Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Sample.Position); }); })
```

<a id="sym-352493"></a>

## SampleChartUVs::__anonfcc985e40102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 59 · function

```
SampleChartUVs::__anonfcc985e40102(int32 VoxelChartIndex)
```

Лямбда AST · строки 59–74

```
58 Захват лямбды — [&]
60 Объявляет — int32 VoxelIndex = Chart.VoxelIndices[VoxelChartIndex];
63 Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
64 Объявляет — uint32 SamplePrefix = SamplePrefixes[VoxelChartIndex];
67 Вызывает ParallelFor(Voxel.Samples.Num(), [&](int32 SampleIndex) { const VEUV::FSampleData& Sample = Voxel.Samples[SampleIndex]; uint32 WriteOffset = SamplePrefix + SampleIndex; UVs[WriteOffset] = Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Sample.Position); })
```

<a id="sym-352494"></a>

## SampleChartUVs::__anonfcc985e40102::__anonfcc985e40202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 68 · function

```
SampleChartUVs::__anonfcc985e40102::__anonfcc985e40202(int32 SampleIndex)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [&]
69 Объявляет — const VEUV::FSampleData& Sample = Voxel.Samples[SampleIndex];
71 Объявляет — uint32 WriteOffset = SamplePrefix + SampleIndex;
72 Записывает в UVs[WriteOffset] значение Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Sample.Position)
```

<a id="sym-352495"></a>

## SampleChartAABounds

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 77 · function

```
void SampleChartAABounds(VEUV::FVoxelGrid & Grid,VEUV::FChartContext & Chart,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

AST · строки 77–129

```
83 Объявляет — TArray<VEUV::FAABounds> VoxelAA;
84 Вызывает VoxelAA.SetNum(Chart.VoxelIndices.Num())
87 Вызывает ParallelFor(Chart.VoxelIndices.Num(), [&](int32 VoxelChartIndex) { int32 VoxelIndex = Chart.VoxelIndices[VoxelChartIndex]; const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; // Collect unique vertices TSet<uint32> UniqueVertices; for (int32 FaceIdx : Voxel.Faces) { const Eigen::Vector3i& Face = Faces[FaceIdx]; UniqueVertices.Add(Face.x()); UniqueVertices.Add(Face.y()); UniqueVertices.Add(Face.z()); } TArray<uint32> Iterable = UniqueVertices.Array(); TArray<Eigen::Vector2f> UVs; UVs.SetNumUninitialized(Iterable.Num()); // Build UVs in parallel ParallelFor(Iterable.Num(), [&](int32 VertexIndex) { UVs[VertexIndex] = Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Vertices[Iterable[VertexIndex]]); }); VEUV::FAABounds& Bounds = VoxelAA[VoxelChartIndex]; // Get the bounds for (const Eigen::Vector2f& UV : UVs) { Bounds.Min = Bounds.Min.cwiseMin(UV); Bounds.Max = Bounds.Max.cwiseMax(UV); } })
124 Цикл — for (int32 i = 0; i < Chart.VoxelIndices.Num(); i++)
126   Записывает в Chart.AABounds.Min значение Chart.AABounds.Min.cwiseMin(VoxelAA[i].Min)
127   Записывает в Chart.AABounds.Max значение Chart.AABounds.Max.cwiseMax(VoxelAA[i].Max)
```

<a id="sym-352496"></a>

## SampleChartAABounds::__anonfcc985e40302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 88 · function

```
SampleChartAABounds::__anonfcc985e40302(int32 VoxelChartIndex)
```

Лямбда AST · строки 88–121

```
87 Захват лямбды — [&]
89 Объявляет — int32 VoxelIndex = Chart.VoxelIndices[VoxelChartIndex];
90 Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
93 Объявляет — TSet<uint32> UniqueVertices;
94 Перебор — for (int32 FaceIdx : Voxel.Faces)
96   Объявляет — const Eigen::Vector3i& Face = Faces[FaceIdx];
97   Вызывает UniqueVertices.Add(Face.x())
98   Вызывает UniqueVertices.Add(Face.y())
99   Вызывает UniqueVertices.Add(Face.z())
102 Объявляет — TArray<uint32> Iterable = UniqueVertices.Array();
104 Объявляет — TArray<Eigen::Vector2f> UVs;
105 Вызывает UVs.SetNumUninitialized(Iterable.Num())
108 Вызывает ParallelFor(Iterable.Num(), [&](int32 VertexIndex) { UVs[VertexIndex] = Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Vertices[Iterable[VertexIndex]]); })
113 Объявляет — VEUV::FAABounds& Bounds = VoxelAA[VoxelChartIndex];
116 Перебор — for (const Eigen::Vector2f& UV : UVs)
118   Записывает в Bounds.Min значение Bounds.Min.cwiseMin(UV)
119   Записывает в Bounds.Max значение Bounds.Max.cwiseMax(UV)
```

<a id="sym-352497"></a>

## SampleChartAABounds::__anonfcc985e40302::__anonfcc985e40402

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 109 · function

```
SampleChartAABounds::__anonfcc985e40302::__anonfcc985e40402(int32 VertexIndex)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&]
110 Записывает в UVs[VertexIndex] значение Grid.SampleUV(Chart.SolvedUV, VoxelIndex, Vertices[Iterable[VertexIndex]])
```

<a id="sym-352498"></a>

## VEUV::FPacking::ReorientCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 131 · function

```
void VEUV::FPacking::ReorientCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

Границы Ctags · строки 131–210

```
138 Вызывает ParallelFor(SolveContext.Charts.Num(), [&](int32 ChartIndex) { FChartContext& Chart = SolveContext.Charts[ChartIndex]; // Sample UVs TArray<Eigen::Vector2f> UVs; SampleChartUVs(Grid, Chart, UVs); // Traverse voxels in chart for (int32 VoxelIndex : Chart.VoxelIndices) { const FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; // Accumulate triangle area for (int32 FaceIdx : Voxel.Faces) { const Eigen::Vector3i& Face = Faces[FaceIdx]; Chart.Area += 0.5f * (Vertices[Face.y()] - Vertices[Face.x()]).cross(Vertices[Face.z()] - Vertices[Face.x()]).norm(); } } // Create sample set Eigen::MatrixXf Samples(UVs.Num(), 2); for (int32 I = 0; I < UVs.Num(); I++) { Samples.row(I) = UVs[I]; } // Extract the EV bounds Chart.EVBounds = ComputeEVBounds(Samples); // Rotate the bounds so they're axis aligned Eigen::Rotation2Df Rot(-std::atan2(Chart.EVBounds.EV0.y(), Chart.EVBounds.EV0.x())); Eigen::Vector2f MeanVec(Chart.EVBounds.Mean.x(), Chart.EVBounds.Mean.y()); // Apply the transformation on all UVs for (int32 i = 0; i < Chart.SolvedUV.size() / 2; i++) { Eigen::Vector2f UV(Chart.SolvedUV[i * 2 + 0], Chart.SolvedUV[i * 2 + 1]); UV = MeanVec + Rot * (UV - MeanVec); Chart.SolvedUV[i * 2 + 0] = UV.x(); Chart.SolvedUV[i * 2 + 1] = UV.y(); } // Transform EVs Chart.EVBounds.Mean = MeanVec + Rot * (Chart.EVBounds.Mean - MeanVec); Chart.EVBounds.EV0 = Rot * Chart.EVBounds.EV0; Chart.EVBounds.EV1 = Rot * Chart.EVBounds.EV1; // Axis aligned bounds Chart.AABounds.Min = Eigen::Vector2f::Constant(FLT_MAX); Chart.AABounds.Max = Eigen::Vector2f::Constant(-FLT_MAX); // Re-sample the rotated UVs for their bounds SampleChartAABounds(Grid, Chart, Vertices, Faces); })
196 Объявляет — float TotalArea = 0.0f;
197 Перебор — for (FChartContext& Chart : SolveContext.Charts)
199   Обновляет TotalArea операцией += с Chart.Area
203 Если (TotalArea > 0.0f)
205   Перебор — for (FChartContext& Chart : SolveContext.Charts)
207     Обновляет Chart.Area операцией /= с TotalArea
```

<a id="sym-352499"></a>

## VEUV::FPacking::ReorientCharts::__anonfcc985e40502

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 139 · function

```
VEUV::FPacking::ReorientCharts::__anonfcc985e40502(int32 ChartIndex)
```

Лямбда AST · строки 139–193

```
138 Захват лямбды — [&]
140 Объявляет — FChartContext& Chart = SolveContext.Charts[ChartIndex];
143 Объявляет — TArray<Eigen::Vector2f> UVs;
144 Вызывает SampleChartUVs(Grid, Chart, UVs)
147 Перебор — for (int32 VoxelIndex : Chart.VoxelIndices)
149   Объявляет — const FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
152   Перебор — for (int32 FaceIdx : Voxel.Faces)
154     Объявляет — const Eigen::Vector3i& Face = Faces[FaceIdx];
155     Обновляет Chart.Area операцией += с 0.5f * (Vertices[Face.y()] - Vertices[Face.x()]).cross(Vertices[Face.z()] - Vertices[Face.x()]).norm()
160 Объявляет — Eigen::MatrixXf Samples(UVs.Num(), 2);
161 Цикл — for (int32 I = 0; I < UVs.Num(); I++)
163   Записывает в Samples.row(I) значение UVs[I]
167 Записывает в Chart.EVBounds значение ComputeEVBounds(Samples)
170 Объявляет — Eigen::Rotation2Df Rot(-std::atan2(Chart.EVBounds.EV0.y(), Chart.EVBounds.EV0.x()));
171 Объявляет — Eigen::Vector2f MeanVec(Chart.EVBounds.Mean.x(), Chart.EVBounds.Mean.y());
174 Цикл — for (int32 i = 0; i < Chart.SolvedUV.size() / 2; i++)
176   Объявляет — Eigen::Vector2f UV(Chart.SolvedUV[i * 2 + 0], Chart.SolvedUV[i * 2 + 1]);
177   Записывает в UV значение MeanVec + Rot * (UV - MeanVec)
178   Записывает в Chart.SolvedUV[i * 2 + 0] значение UV.x()
179   Записывает в Chart.SolvedUV[i * 2 + 1] значение UV.y()
183 Записывает в Chart.EVBounds.Mean значение MeanVec + Rot * (Chart.EVBounds.Mean - MeanVec)
184 Записывает в Chart.EVBounds.EV0 значение Rot * Chart.EVBounds.EV0
185 Записывает в Chart.EVBounds.EV1 значение Rot * Chart.EVBounds.EV1
188 Записывает в Chart.AABounds.Min значение Eigen::Vector2f::Constant(FLT_MAX)
189 Записывает в Chart.AABounds.Max значение Eigen::Vector2f::Constant(-FLT_MAX)
192 Вызывает SampleChartAABounds(Grid, Chart, Vertices, Faces)
```

<a id="sym-352500"></a>

## VEUV::FPacking::PackCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.cpp, строка 212 · function

```
void VEUV::FPacking::PackCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext)
```

Границы Ctags · строки 212–295

```
216 Объявляет — uint32 AtlasWidth = static_cast<uint32>(Grid.Config.Packing.AtlasPackWidth);
220 Записывает в SolveContext.bPackingSucceeded значение false
223 Цикл — for (float Power = 2.0f; Power > 0.1f; Power -= 0.1f)
225   Объявляет — bool bAnyFailed = false;
228   Объявляет — FTextureLayout Layout(1, 1, AtlasWidth, AtlasWidth, false);
229   Объявляет — TArray<Eigen::VectorXf> AtlasUVs;
232   Цикл — for (int32 ChartIdx = 0; ChartIdx < SolveContext.Charts.Num(); ChartIdx++)
234     Объявляет — FChartContext& Chart = SolveContext.Charts[ChartIdx];
238     Объявляет — Eigen::Vector2f ProportionalExtent = (Chart.AABounds.Max - Chart.AABounds.Min).normalized();
239     Объявляет — Eigen::Vector2f NormExtent = std::sqrt(Chart.Area) * ProportionalExtent * Power;
242     Объявляет — uint32 Width = FMath::Max(1u, static_cast<uint32>(NormExtent.x() * AtlasWidth));
243     Объявляет — uint32 Height = FMath::Max(1u, static_cast<uint32>(NormExtent.y() * AtlasWidth));
246     Объявляет — uint32 PosX = 0, PosY = 0;
247     Если (!Layout.AddElement(PosX, PosY, Width, Height))
249       Записывает в bAnyFailed значение true
250       Выходит из ближайшего цикла или switch — break;
254     Объявляет — Eigen::Vector2f PackedOffset(static_cast<float>(PosX) / AtlasWidth, static_cast<float>(PosY) / AtlasWidth);
255     Объявляет — Eigen::Vector2f PackedScale(static_cast<float>(Width) / AtlasWidth, static_cast<float>(Height) / AtlasWidth);
256     Объявляет — Eigen::VectorXf AtlasUV(Chart.SolvedUV.size());
258     Объявляет — Eigen::Vector2f AAExtent = Chart.AABounds.Max - Chart.AABounds.Min;
261     Цикл — for (int32 i = 0; i < Chart.SolvedUV.size() / 2; i++)
263       Объявляет — Eigen::Vector2f UV(Chart.SolvedUV[i * 2 + 0], Chart.SolvedUV[i * 2 + 1]);
264       Записывает в UV значение PackedOffset + (UV - Chart.AABounds.Min).cwiseQuotient(AAExtent).cwiseProduct(PackedScale)
265       Записывает в AtlasUV[i * 2 + 0] значение UV.x()
266       Записывает в AtlasUV[i * 2 + 1] значение UV.y()
270     Записывает в Chart.PackedEVBounds.Mean значение PackedOffset + (Chart.EVBounds.Mean - Chart.AABounds.Min).cwiseQuotient(AAExtent).cwiseProduct(PackedScale)
271     Записывает в Chart.PackedEVBounds.EV0 значение Chart.EVBounds.EV0.cwiseQuotient(AAExtent).cwiseProduct(PackedScale)
272     Записывает в Chart.PackedEVBounds.EV1 значение Chart.EVBounds.EV1.cwiseQuotient(AAExtent).cwiseProduct(PackedScale)
275     Записывает в Chart.PackedAABounds.Min значение PackedOffset
276     Записывает в Chart.PackedAABounds.Max значение PackedOffset + PackedScale
277     Вызывает AtlasUVs.Add(AtlasUV)
281   Если (bAnyFailed)
283     Переходит к следующей итерации — continue;
287   Цикл — for (int32 i = 0; i < SolveContext.Charts.Num(); i++)
289     Записывает в SolveContext.Charts[i].SolvedUV значение AtlasUVs[i]
292   Записывает в SolveContext.bPackingSucceeded значение true
293   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-352501"></a>

## VEUV::FPacking::ReorientCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.h, строка 21 · prototype

```
void VEUV::FPacking::ReorientCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

[Разбор связанной реализации](symbols-0353.md#sym-352498)

Комментарий исходника

```
Reorient the charts to be axis aligned, rotation determined by primary EVs
@param Grid Parent grid
@param SolveContext Solution to orient against
@param Vertices All vertex
@param Faces All faces
```

<a id="sym-352502"></a>

## VEUV::FPacking::PackCharts

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVPacking.h, строка 33 · prototype

```
void VEUV::FPacking::PackCharts(FVoxelGrid & Grid,FGlobalSolveContext & SolveContext)
```

[Разбор связанной реализации](symbols-0353.md#sym-352500)

Комментарий исходника

```
Pack a chart atlas
@param Grid Parent grid
@param SolveContext Solution to pack
```

<a id="sym-352503"></a>

## FComplexityField::Sample

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 19 · function

```
float FComplexityField::Sample(const Eigen::Vector3f & Position) const
```

AST · строки 19–55

```
21 Если ((Resolution.array() <= 0).any())
23   Возвращает 0.0f
27 Объявляет — Eigen::Vector3f Res = Resolution.cast<float>();
28 Объявляет — Eigen::Vector3f NormPos = (Position - Min).cwiseQuotient(Max - Min).cwiseProduct(Res);
31 Объявляет — Eigen::Vector3f CenterPos = (NormPos - Eigen::Vector3f::Constant(0.5f)).cwiseMax(Eigen::Vector3f::Zero()).cwiseMin(Res - Eigen::Vector3f::Ones());
32 Объявляет — Eigen::Vector3i Base = CenterPos.cast<int>().cwiseMin(Resolution - Eigen::Vector3i::Constant(2));
35 Объявляет — Eigen::Vector3f CellPos = CenterPos - Base.cast<float>();
37 Объявляет — float W[8];
38 Вызывает VEUV::Geometry::GetTrilinearWeights(CellPos.x(), CellPos.y(), CellPos.z(), W)
40 Объявляет — float Complexity = 0.0f;
43 Цикл — for (int32 i = 0; i < 2; i++)
45   Цикл — for (int32 j = 0; j < 2; j++)
47     Цикл — for (int32 k = 0; k < 2; k++)
49       Обновляет Complexity операцией += с W[i * 4 + j * 2 + k] * Values[CellIndex(Base.x() + i, Base.y() + j, Base.z() + k)]
54 Возвращает Complexity
```

<a id="sym-352504"></a>

## FComplexityField::CellIndex

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 57 · function

```
int32 FComplexityField::CellIndex(int32 X,int32 Y,int32 Z) const
```

AST · строки 57–60

```
59 Возвращает Z * Resolution.y() * Resolution.x() + Y * Resolution.x() + X
```

<a id="sym-352505"></a>

## FComplexityField::Normalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 62 · function

```
void FComplexityField::Normalize()
```

AST · строки 62–80

```
64 Объявляет — float MaxValue = 0.0f;
65 Перебор — for (float Value : Values)
67   Записывает в MaxValue значение FMath::Max(MaxValue, Value)
70 Если (MaxValue < 1e-10f)
72   Завершает вызов без значения
75 Объявляет — float Inv = 1.0f / MaxValue;
76 Перебор — for (float& Value : Values)
78   Обновляет Value операцией *= с Inv
```

<a id="sym-352506"></a>

## BuildComplexityField

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 89 · function

```
FComplexityField BuildComplexityField(const VEUV::FVoxelGrid & Grid,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,const FVEUVConfig & Config,const VEUV::FNormalization & Norm)
```

AST · строки 89–220

```
96 Объявляет — FComplexityField Field;
97 Записывает в Field.Min значение Grid.LogicalMin
98 Записывает в Field.Max значение Grid.LogicalMax
100 Объявляет — Eigen::Vector3f Extent = Field.Max - Field.Min;
101 Объявляет — float CellSize = FMath::Max(Config.Sampling.ComplexityFieldCellSize, 1e-6f) / FMath::Max(Norm.Scale, 1e-6f);
102 Объявляет — int32 MaxRes = FMath::Max(2, Config.Sampling.ComplexityFieldMaxResolution);
105 Записывает в Field.Resolution значение Eigen::Vector3i( FMath::Clamp(FMath::CeilToInt32(Extent.x() / CellSize), 2, MaxRes), FMath::Clamp(FMath::CeilToInt32(Extent.y() / CellSize), 2, MaxRes), FMath::Clamp(FMath::CeilToInt32(Extent.z() / CellSize), 2, MaxRes))
111 Объявляет — int32 NumCells = Field.Resolution.x() * Field.Resolution.y() * Field.Resolution.z();
112 Вызывает Field.Values.SetNumZeroed(NumCells)
115 Объявляет — TArray<Eigen::Vector3f> CellNormalSum;
116 Объявляет — TArray<float> CellTotalArea;
117 Вызывает CellNormalSum.SetNumZeroed(NumCells)
118 Вызывает CellTotalArea.SetNumZeroed(NumCells)
121 Перебор — for (const Eigen::Vector3i& Face : Faces)
123   Объявляет — const Eigen::Vector3f& P0 = Vertices[Face.x()];
124   Объявляет — const Eigen::Vector3f& P1 = Vertices[Face.y()];
125   Объявляет — const Eigen::Vector3f& P2 = Vertices[Face.z()];
128   Объявляет — Eigen::Vector3f Cross = (P1 - P0).cross(P2 - P0);
131   Объявляет — float Area = 0.5f * Cross.norm();
132   Если (Area < FLT_EPSILON)
134     Переходит к следующей итерации — continue;
138   Объявляет — Eigen::Vector3f Centroid = (P0 + P1 + P2) / 3.0f;
139   Объявляет — Eigen::Vector3f NormCentroid = (Centroid - Field.Min).cwiseQuotient(Extent);
142   Объявляет — Eigen::Vector3i Cell = NormCentroid.cwiseProduct(Field.Resolution.cast<float>()).cast<int>() .cwiseMax(Eigen::Vector3i::Zero()).cwiseMin(Field.Resolution - Eigen::Vector3i::Ones());
147   Объявляет — int32 CellIdx = Field.CellIndex(Cell.x(), Cell.y(), Cell.z());
148   Обновляет CellNormalSum[CellIdx] операцией += с Area * Cross.normalized()
149   Обновляет CellTotalArea[CellIdx] операцией += с Area
153 Объявляет — float Alpha = FMath::Max(0.0f, Config.Sampling.ComplexityAlpha);
154 Цикл — for (int32 I = 0; I < NumCells; I++)
156   Если (CellTotalArea[I] > FLT_EPSILON)
158     Объявляет — float Dispersion = 1.0f - CellNormalSum[I].norm() / CellTotalArea[I];
159     Записывает в Field.Values[I] значение Alpha * Dispersion
164 Цикл — for (int32 Iter = 0; Iter < Config.Sampling.ComplexityDilutionIterations; Iter++)
166   Объявляет — constexpr float Decay = 0.5f;
168   Объявляет — static const Eigen::Vector3i DilutionOffsets[] = { {-1,0,0}, {1,0,0}, {0,-1,0}, {0,1,0}, {0,0,-1}, {0,0,1} };
177   Объявляет — TArray<float> WorkingValues;
178   Вызывает WorkingValues.SetNumZeroed(NumCells)
181   Цикл — for (int32 z = 0; z < Field.Resolution.z(); z++)
183     Цикл — for (int32 y = 0; y < Field.Resolution.y(); y++)
185       Цикл — for (int32 x = 0; x < Field.Resolution.x(); x++)
187         Объявляет — float MaxNeighbouring = 0.0f;
190         Перебор — for (const Eigen::Vector3i& Offset : DilutionOffsets)
192           Объявляет — Eigen::Vector3i Pos = Eigen::Vector3i(x, y, z) + Offset;
194           Если ((Pos.array() >= 0).all() && (Pos.array() < Field.Resolution.array()).all())
196             Записывает в MaxNeighbouring значение FMath::Max(MaxNeighbouring, Field.Values[Field.CellIndex(Pos.x(), Pos.y(), Pos.z())])
201         Объявляет — int32 Idx = Field.CellIndex(x, y, z);
202         Записывает в WorkingValues[Idx] значение FMath::Max(Field.Values[Idx], MaxNeighbouring * Decay)
207   Записывает в Field.Values значение MoveTemp(WorkingValues)
211 Вызывает Field.Normalize()
214 Перебор — for (float& Value : Field.Values)
216   Записывает в Value значение FMath::Pow(Value, 2.0f)
219 Возвращает Field
```

<a id="sym-352507"></a>

## ComputeFaceWeights

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 222 · function

```
void ComputeFaceWeights(VEUV::FVoxelGrid & Grid,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,const FComplexityField & Field)
```

AST · строки 222–269

```
229 Объявляет — float MaxArea = 0.0f;
230 Цикл — for (int32 FaceIdx = 0; FaceIdx < Faces.Num(); FaceIdx++)
232   Объявляет — const Eigen::Vector3i& Face = Faces[FaceIdx];
233   Объявляет — const Eigen::Vector3f& P0 = Vertices[Face.x()];
234   Объявляет — const Eigen::Vector3f& P1 = Vertices[Face.y()];
235   Объявляет — const Eigen::Vector3f& P2 = Vertices[Face.z()];
236   Записывает в MaxArea значение FMath::Max(MaxArea, (P1 - P0).cross(P2 - P0).norm() * 0.5f)
240 Если (MaxArea < FLT_EPSILON)
242   Записывает в MaxArea значение 1.0f
246 Вызывает ParallelFor(Grid.Voxels.Num(), [&](int32 VoxelIndex) { VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; Voxel.FaceAreaWeights.SetNumUninitialized(Voxel.Faces.Num()); Voxel.FaceComplexityWeights.SetNumUninitialized(Voxel.Faces.Num()); // Compute weights for all faces ParallelFor(Voxel.Faces.Num(), [&](int32 FaceIndex) { const Eigen::Vector3i& Face = Faces[Voxel.Faces[FaceIndex]]; const Eigen::Vector3f& P0 = Vertices[Face.x()]; const Eigen::Vector3f& P1 = Vertices[Face.y()]; const Eigen::Vector3f& P2 = Vertices[Face.z()]; // Add area weight float NormArea = ((P1 - P0).cross(P2 - P0).norm() * 0.5f) / MaxArea; Voxel.FaceAreaWeights[FaceIndex] = NormArea; // Add normal complexity weight float Complexity = Field.Sample((P0 + P1 + P2) / 3.0f); Voxel.FaceComplexityWeights[FaceIndex] = Complexity; }); })
```

<a id="sym-352508"></a>

## ComputeFaceWeights::__anonefccd3e20102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 247 · function

```
ComputeFaceWeights::__anonefccd3e20102(int32 VoxelIndex)
```

Лямбда AST · строки 247–268

```
246 Захват лямбды — [&]
248 Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
249 Вызывает Voxel.FaceAreaWeights.SetNumUninitialized(Voxel.Faces.Num())
250 Вызывает Voxel.FaceComplexityWeights.SetNumUninitialized(Voxel.Faces.Num())
253 Вызывает ParallelFor(Voxel.Faces.Num(), [&](int32 FaceIndex) { const Eigen::Vector3i& Face = Faces[Voxel.Faces[FaceIndex]]; const Eigen::Vector3f& P0 = Vertices[Face.x()]; const Eigen::Vector3f& P1 = Vertices[Face.y()]; const Eigen::Vector3f& P2 = Vertices[Face.z()]; // Add area weight float NormArea = ((P1 - P0).cross(P2 - P0).norm() * 0.5f) / MaxArea; Voxel.FaceAreaWeights[FaceIndex] = NormArea; // Add normal complexity weight float Complexity = Field.Sample((P0 + P1 + P2) / 3.0f); Voxel.FaceComplexityWeights[FaceIndex] = Complexity; })
```

<a id="sym-352509"></a>

## ComputeFaceWeights::__anonefccd3e20102::__anonefccd3e20202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 254 · function

```
ComputeFaceWeights::__anonefccd3e20102::__anonefccd3e20202(int32 FaceIndex)
```

Лямбда AST · строки 254–267

```
253 Захват лямбды — [&]
255 Объявляет — const Eigen::Vector3i& Face = Faces[Voxel.Faces[FaceIndex]];
256 Объявляет — const Eigen::Vector3f& P0 = Vertices[Face.x()];
257 Объявляет — const Eigen::Vector3f& P1 = Vertices[Face.y()];
258 Объявляет — const Eigen::Vector3f& P2 = Vertices[Face.z()];
261 Объявляет — float NormArea = ((P1 - P0).cross(P2 - P0).norm() * 0.5f) / MaxArea;
262 Записывает в Voxel.FaceAreaWeights[FaceIndex] значение NormArea
265 Объявляет — float Complexity = Field.Sample((P0 + P1 + P2) / 3.0f);
266 Записывает в Voxel.FaceComplexityWeights[FaceIndex] значение Complexity
```

<a id="sym-352510"></a>

## CreateFibonacciGABins

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 271 · function

```
void CreateFibonacciGABins(int32 Count,TArray<Eigen::Vector3f> & OutDirections)
```

AST · строки 271–285

```
273 Вызывает OutDirections.SetNum(Count)
276 Объявляет — float GoldenAngle = PI * (3.0f - std::sqrt(5.0f));
278 Цикл — for (int32 i = 0; i < Count; i++)
280   Объявляет — float Z = 1.0f - (2.0f * i + 1.0f) / static_cast<float>(Count);
281   Объявляет — float R = std::sqrt(1.0f - Z * Z);
282   Объявляет — float Theta = GoldenAngle * static_cast<float>(i);
283   Записывает в OutDirections[i] значение Eigen::Vector3f(R * std::cos(Theta), R * std::sin(Theta), Z)
```

<a id="sym-352511"></a>

## FindNearestBin

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 287 · function

```
int32 FindNearestBin(const Eigen::Vector3f & Normal,const TArray<Eigen::Vector3f> & Directions)
```

AST · строки 287–304

```
289 Объявляет — int32 Candidate = 0;
290 Объявляет — float CandidateW = -FLT_MAX;
293 Цикл — for (int32 i = 0; i < Directions.Num(); i++)
295   Объявляет — float W = std::abs(Normal.dot(Directions[i]));
296   Если (W > CandidateW)
298     Записывает в CandidateW значение W
299     Записывает в Candidate значение i
303 Возвращает Candidate
```

<a id="sym-352512"></a>

## SampleFace

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 306 · function

```
bool SampleFace(std::mt19937 & Generator,std::uniform_real_distribution<float> & Dist,const TArray<Eigen::Vector3f> & Vertices,VEUV::FVoxelData & Voxel,const Eigen::Vector3i & Face,const Eigen::Vector3f & Min,const Eigen::Vector3f & Max,EVEUVSampleType Type)
```

AST · строки 306–341

```
316 Объявляет — float U = Dist(Generator);
317 Объявляет — float V = Dist(Generator);
319 Объявляет — float B0 = 1.0f - std::sqrt(U);
320 Объявляет — float B1 = std::sqrt(U) * (1.0f - V);
321 Объявляет — float B2 = std::sqrt(U) * V;
323 Объявляет — const Eigen::Vector3f& P0 = Vertices[Face.x()];
324 Объявляет — const Eigen::Vector3f& P1 = Vertices[Face.y()];
325 Объявляет — const Eigen::Vector3f& P2 = Vertices[Face.z()];
327 Объявляет — Eigen::Vector3f P = B0 * P0 + B1 * P1 + B2 * P2;
329 Если ((P.array() < Min.array()).any() || (P.array() > Max.array()).any())
331   Возвращает false
334 Объявляет — VEUV::FSampleData& Sample = Voxel.Samples.AddDefaulted_GetRef();
335 Записывает в Sample.Position значение P
336 Записывает в Sample.Normal значение (P1 - P0).cross(P2 - P0).normalized()
337 Записывает в Sample.Type значение Type
339 Обновляет Voxel.SampleAverageNormal операцией += с Sample.Normal
340 Возвращает true
```

<a id="sym-352513"></a>

## SampleSingleVoxel

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 343 · function

```
void SampleSingleVoxel(VEUV::FVoxelData & Voxel,const FVEUVConfig & Config,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,int32 NumSamples)
```

AST · строки 343–490

```
350 Объявляет — constexpr int32 MaxRejectionMultiplier = 64;
353 Записывает в Voxel.SampleAverageNormal значение Eigen::Vector3f::Zero()
356 Если (Voxel.Faces.IsEmpty() || NumSamples <= 0)
358   Завершает вызов без значения
363 Объявляет — uint32 Seed = static_cast<uint32>( std::hash<float>()(Voxel.LogicalMin.x()) ^ std::hash<float>()(Voxel.LogicalMin.y()) ^ std::hash<float>()(Voxel.LogicalMin.z()) );
370 Объявляет — std::mt19937 Generator(Seed);
373 Объявляет — std::uniform_real_distribution<float> BarycentricDistribution(0.0f, 1.0f);
376 Объявляет — int32 ComplexitySamples = FMath::RoundToInt32(NumSamples * Config.Sampling.ComplexityBlend);
377 Объявляет — int32 AreaSamples = NumSamples - ComplexitySamples;
382 Объявляет — std::discrete_distribution<int> AreaDist(Voxel.FaceAreaWeights.GetData(), Voxel.FaceAreaWeights.GetData() + Voxel.FaceAreaWeights.Num());
385 Объявляет — int32 MaxAttempts = AreaSamples * MaxRejectionMultiplier;
386 Объявляет — int32 Count = 0;
387 Объявляет — int32 Attempts = 0;
389 Цикл с условием — while (Count < AreaSamples && Attempts < MaxAttempts)
391   Операция — Attempts++
393   Объявляет — uint32 FaceIndex = Voxel.Faces[AreaDist(Generator)];
394   Объявляет — const Eigen::Vector3i& Face = Faces[FaceIndex];
396   Если (SampleFace(Generator, BarycentricDistribution, Vertices, Voxel, Face, Voxel.LogicalMin, Voxel.LogicalMax, EVEUVSampleType::Area))
398     Операция — Count++
404 Если (ComplexitySamples > 0)
406   Объявляет — TArray<FComplexityDirectionBin> Bins;
407   Вызывает Bins.SetNum(Config.Sampling.ComplexityNormalBins)
410   Объявляет — TArray<Eigen::Vector3f> BinDirections;
411   Вызывает CreateFibonacciGABins(Config.Sampling.ComplexityNormalBins, BinDirections)
414   Цикл — for (int32 i = 0; i < Voxel.Faces.Num(); i++)
416     Объявляет — const Eigen::Vector3i& Face = Faces[Voxel.Faces[i]];
417     Объявляет — const Eigen::Vector3f& P0 = Vertices[Face.x()];
418     Объявляет — const Eigen::Vector3f& P1 = Vertices[Face.y()];
419     Объявляет — const Eigen::Vector3f& P2 = Vertices[Face.z()];
420     Объявляет — Eigen::Vector3f N = (P1 - P0).cross(P2 - P0);
423     Если (N.norm() < FLT_EPSILON)
425       Переходит к следующей итерации — continue;
429     Объявляет — int32 BinIdx = FindNearestBin(N.normalized(), BinDirections);
430     Вызывает Bins[BinIdx].Faces.Add(Voxel.Faces[i])
431     Вызывает Bins[BinIdx].Weights.Add(Voxel.FaceComplexityWeights[i])
435   Объявляет — int32 ActiveBins = 0;
436   Перебор — for (const FComplexityDirectionBin& Bin : Bins)
438     Если (!Bin.Faces.IsEmpty())
440       Операция — ActiveBins++
445   Если (ActiveBins > 0)
449     Объявляет — int32 MinBudgetPerBin = ComplexitySamples / ActiveBins;
450     Объявляет — int32 ExtraSamples = ComplexitySamples - MinBudgetPerBin * ActiveBins;
452     Перебор — for (FComplexityDirectionBin& Bin : Bins)
454       Если (Bin.Faces.IsEmpty())
456         Переходит к следующей итерации — continue;
459       Объявляет — int32 BinBudget = MinBudgetPerBin + int32(ExtraSamples-- > 0);
462       Объявляет — std::discrete_distribution<int> BinDist(Bin.Weights.GetData(), Bin.Weights.GetData() + Bin.Weights.Num());
465       Объявляет — int32 MaxAttempts = BinBudget * MaxRejectionMultiplier;
466       Объявляет — int32 Count = 0;
467       Объявляет — int32 Attempts = 0;
469       Цикл с условием — while (Count < BinBudget && Attempts < MaxAttempts)
471         Операция — Attempts++
473         Объявляет — uint32 FaceIndex = Bin.Faces[BinDist(Generator)];
474         Объявляет — const Eigen::Vector3i& Face = Faces[FaceIndex];
476         Если (SampleFace(Generator, BarycentricDistribution, Vertices, Voxel, Face, Voxel.LogicalMin, Voxel.LogicalMax, EVEUVSampleType::Complexity))
478           Операция — Count++
486 Если (!Voxel.Samples.IsEmpty())
488   Вызывает Voxel.SampleAverageNormal.normalize()
```

<a id="sym-352514"></a>

## VEUV::FSampling::EvaluateSampleErrorR78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 492 · function

```
float VEUV::FSampling::EvaluateSampleErrorR78(const FVoxelGrid & Grid,const FSolveRegion & Region,const FVoxelData & Voxel,const FSampleData & Sample)
```

Границы Ctags · строки 492–533

```
498 Объявляет — Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin;
499 Объявляет — Eigen::Vector3f NormPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent);
501 Объявляет — Eigen::Vector3f UVPD[8];
502 Вызывает Geometry::GetTrilinearPartialXYZDerivatives(NormPos.x(), NormPos.y(), NormPos.z(), UVPD)
504 Объявляет — Eigen::Vector3f GradU = Eigen::Vector3f::Zero();
505 Объявляет — Eigen::Vector3f GradV = Eigen::Vector3f::Zero();
508 Цикл — for (int32 i = 0; i < 2; i++)
510   Цикл — for (int32 j = 0; j < 2; j++)
512     Цикл — for (int32 k = 0; k < 2; k++)
514       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
515       Если (CornerIdx == INDEX_NONE)
517         Возвращает 0.0f
520       Объявляет — Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent);
521       Обновляет GradU операцией += с Region.SolvedUV[CornerIdx * 2 + 0] * J_c
522       Обновляет GradV операцией += с Region.SolvedUV[CornerIdx * 2 + 1] * J_c
528 Объявляет — Eigen::Vector3f R7 = Sample.Normal.cross(GradU) - GradV;
529 Объявляет — Eigen::Vector3f R8 = -GradU + GradV.cross(Sample.Normal);
532 Возвращает R7.squaredNorm() + R8.squaredNorm()
```

<a id="sym-352515"></a>

## AdaptiveSampleSubCell

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 535 · function

```
int32 AdaptiveSampleSubCell(VEUV::FVoxelData & Voxel,const Eigen::Vector3f & SubCellMin,const Eigen::Vector3f & SubCellMax,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces,int32 NumSamples)
```

AST · строки 535–588

```
543 Объявляет — constexpr int32 MaxRejectionMultiplier = 32;
546 Если (Voxel.Faces.IsEmpty() || NumSamples <= 0)
548   Возвращает 0
553 Объявляет — uint32 Seed = static_cast<uint32>( std::hash<float>()(Voxel.LogicalMin.x()) ^ std::hash<float>()(Voxel.LogicalMin.y()) ^ std::hash<float>()(Voxel.LogicalMin.z()) );
560 Объявляет — std::mt19937 Gen(Seed);
563 Объявляет — std::uniform_real_distribution<float> BarycentricDistribution(0.0f, 1.0f);
566 Объявляет — std::discrete_distribution<int> FaceDist(Voxel.FaceAreaWeights.GetData(), Voxel.FaceAreaWeights.GetData() + Voxel.FaceAreaWeights.Num());
569 Объявляет — int32 MaxAttempts = NumSamples * MaxRejectionMultiplier;
570 Объявляет — int32 Count = 0;
571 Объявляет — int32 Attempts = 0;
574 Цикл с условием — while (Count < NumSamples && Attempts < MaxAttempts)
576   Операция — Attempts++
578   Объявляет — uint32 FaceIndex = Voxel.Faces[FaceDist(Gen)];
579   Объявляет — const Eigen::Vector3i& Face = Faces[FaceIndex];
581   Если (SampleFace(Gen, BarycentricDistribution, Vertices, Voxel, Face, SubCellMin, SubCellMax, EVEUVSampleType::Adaptive))
583     Операция — Count++
587 Возвращает Count
```

<a id="sym-352516"></a>

## VEUV::FSampling::AdaptiveResample

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 590 · function

```
int32 VEUV::FSampling::AdaptiveResample(FVoxelGrid & Grid,const FVEUVConfig & Config,const FNormalization & Norm,const FSolveRegion & Region,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

Границы Ctags · строки 590–719

```
599 Объявляет — int32 SamplesAdded = 0;
602 Если (Config.Sampling.AdaptiveSubdivisions <= 0 || Config.Sampling.AdaptiveFraction <= 0.0f)
604   Возвращает 0
608 Объявляет — int32 ActiveVoxels = 0;
609 Перебор — for (const FVoxelData& V : Grid.Voxels)
611   Если (!V.Samples.IsEmpty())
613     Операция — ActiveVoxels++
618 Если (!ActiveVoxels)
620   Возвращает 0
624 Объявляет — int32 NumSubCells = Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions;
627 Вызывает ParallelFor(Region.VoxelIndices.Num(), [&](int32 RegionVoxelIndex) { FVoxelData& Voxel = Grid.Voxels[Region.VoxelIndices[RegionVoxelIndex]]; if (Voxel.Samples.IsEmpty()) { return; } // Number of adaptive samples we're allowed int32 AdaptiveSamples = FMath::Max(1, FMath::RoundToInt32(Voxel.Samples.Num() * Config.Sampling.AdaptiveFraction)); // Extent of a single sub-cell Eigen::Vector3f SubCellExtent = (Voxel.LogicalMax - Voxel.LogicalMin) / static_cast<float>(Config.Sampling.AdaptiveSubdivisions); // Cell working data TArray<float> SubCellError; TArray<int32> SubCellSampleCount; SubCellError.SetNumZeroed(NumSubCells); SubCellSampleCount.SetNumZeroed(NumSubCells); // Accumulate error per sample for (const FSampleData& Sample : Voxel.Samples) { Eigen::Vector3f LocalPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(SubCellExtent); Eigen::Vector3i Cell = LocalPos.cast<int>().cwiseMax(Eigen::Vector3i::Zero()).cwiseMin(Eigen::Vector3i::Constant(Config.Sampling.AdaptiveSubdivisions - 1)); // To cell index // TODO: Again, have some generic field helper int32 CellIdx = Cell.z() * Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions + Cell.y() * Config.Sampling.AdaptiveSubdivisions + Cell.x(); SubCellError[CellIdx] += EvaluateSampleErrorR78(Grid, Region, Voxel, Sample); SubCellSampleCount[CellIdx]++; } // Normalize cell sample errors float TotalWeight = 0.0f; for (int32 I = 0; I < NumSubCells; I++) { if (SubCellSampleCount[I] > 0) { SubCellError[I] /= static_cast<float>(SubCellSampleCount[I]); } TotalWeight += SubCellError[I]; } if (TotalWeight < FLT_EPSILON) { return; } // Adaptive re-sample each cell for (int32 z = 0; z < Config.Sampling.AdaptiveSubdivisions; z++) { for (int32 y = 0; y < Config.Sampling.AdaptiveSubdivisions; y++) { for (int32 x = 0; x < Config.Sampling.AdaptiveSubdivisions; x++) { // To cell index int32 CellIdx = z * Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions + y * Config.Sampling.AdaptiveSubdivisions + x; // Allocate budget against normalized error float NormError = SubCellError[CellIdx] / TotalWeight; int32 CellSampleCount = FMath::RoundToInt32(AdaptiveSamples * NormError); if (CellSampleCount > 0) { Eigen::Vector3f SubCellMin = Voxel.LogicalMin + Eigen::Vector3f(x, y, z).cwiseProduct(SubCellExtent); Eigen::Vector3f SubCellMax = SubCellMin + SubCellExtent; int32 LocalSamplesAdded = AdaptiveSampleSubCell( Voxel, SubCellMin, SubCellMax, Vertices, Faces, CellSampleCount ); FPlatformAtomics::InterlockedAdd(&SamplesAdded, LocalSamplesAdded); } } } } // Re-normalize sample normal // TODO: This is incorrect... if (!Voxel.Samples.IsEmpty()) { Voxel.SampleAverageNormal.normalize(); } })
718 Возвращает SamplesAdded
```

<a id="sym-352517"></a>

## VEUV::FSampling::AdaptiveResample::__anonefccd3e20302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 628 · function

```
VEUV::FSampling::AdaptiveResample::__anonefccd3e20302(int32 RegionVoxelIndex)
```

Лямбда AST · строки 628–716

```
627 Захват лямбды — [&]
629 Объявляет — FVoxelData& Voxel = Grid.Voxels[Region.VoxelIndices[RegionVoxelIndex]];
630 Если (Voxel.Samples.IsEmpty())
632   Завершает вызов без значения
636 Объявляет — int32 AdaptiveSamples = FMath::Max(1, FMath::RoundToInt32(Voxel.Samples.Num() * Config.Sampling.AdaptiveFraction));
639 Объявляет — Eigen::Vector3f SubCellExtent = (Voxel.LogicalMax - Voxel.LogicalMin) / static_cast<float>(Config.Sampling.AdaptiveSubdivisions);
642 Объявляет — TArray<float> SubCellError;
643 Объявляет — TArray<int32> SubCellSampleCount;
644 Вызывает SubCellError.SetNumZeroed(NumSubCells)
645 Вызывает SubCellSampleCount.SetNumZeroed(NumSubCells)
648 Перебор — for (const FSampleData& Sample : Voxel.Samples)
650   Объявляет — Eigen::Vector3f LocalPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(SubCellExtent);
651   Объявляет — Eigen::Vector3i Cell = LocalPos.cast<int>().cwiseMax(Eigen::Vector3i::Zero()).cwiseMin(Eigen::Vector3i::Constant(Config.Sampling.AdaptiveSubdivisions - 1));
655   Объявляет — int32 CellIdx = Cell.z() * Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions + Cell.y() * Config.Sampling.AdaptiveSubdivisions + Cell.x();
657   Обновляет SubCellError[CellIdx] операцией += с EvaluateSampleErrorR78(Grid, Region, Voxel, Sample)
658   Операция — SubCellSampleCount[CellIdx]++
662 Объявляет — float TotalWeight = 0.0f;
663 Цикл — for (int32 I = 0; I < NumSubCells; I++)
665   Если (SubCellSampleCount[I] > 0)
667     Обновляет SubCellError[I] операцией /= с static_cast<float>(SubCellSampleCount[I])
670   Обновляет TotalWeight операцией += с SubCellError[I]
673 Если (TotalWeight < FLT_EPSILON)
675   Завершает вызов без значения
679 Цикл — for (int32 z = 0; z < Config.Sampling.AdaptiveSubdivisions; z++)
681   Цикл — for (int32 y = 0; y < Config.Sampling.AdaptiveSubdivisions; y++)
683     Цикл — for (int32 x = 0; x < Config.Sampling.AdaptiveSubdivisions; x++)
686       Объявляет — int32 CellIdx = z * Config.Sampling.AdaptiveSubdivisions * Config.Sampling.AdaptiveSubdivisions + y * Config.Sampling.AdaptiveSubdivisions + x;
689       Объявляет — float NormError = SubCellError[CellIdx] / TotalWeight;
690       Объявляет — int32 CellSampleCount = FMath::RoundToInt32(AdaptiveSamples * NormError);
692       Если (CellSampleCount > 0)
694         Объявляет — Eigen::Vector3f SubCellMin = Voxel.LogicalMin + Eigen::Vector3f(x, y, z).cwiseProduct(SubCellExtent);
695         Объявляет — Eigen::Vector3f SubCellMax = SubCellMin + SubCellExtent;
697         Объявляет — int32 LocalSamplesAdded = AdaptiveSampleSubCell( Voxel, SubCellMin, SubCellMax, Vertices, Faces, CellSampleCount );
704         Вызывает FPlatformAtomics::InterlockedAdd(&SamplesAdded, LocalSamplesAdded)
712 Если (!Voxel.Samples.IsEmpty())
714   Вызывает Voxel.SampleAverageNormal.normalize()
```

<a id="sym-352518"></a>

## VEUV::FSampling::SampleVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 721 · function

```
void VEUV::FSampling::SampleVoxels(FVoxelGrid & Grid,const FVEUVConfig & Config,const FNormalization & Norm,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

Границы Ctags · строки 721–791

```
729 Объявляет — FComplexityField Field = BuildComplexityField(Grid, Vertices, Faces, Config, Norm);
732 Вызывает ComputeFaceWeights(Grid, Vertices, Faces, Field)
735 Объявляет — TArray<float> VoxelWeights;
736 Вызывает VoxelWeights.SetNumZeroed(Grid.Voxels.Num())
739 Объявляет — float TotalWeight = 0.0f;
740 Цикл — for (int32 VoxelIndex = 0; VoxelIndex < Grid.Voxels.Num(); VoxelIndex++)
742   Объявляет — const FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
745   Объявляет — float Weight = 0.0f;
746   Цикл — for (int32 FaceIndex = 0; FaceIndex < Voxel.Faces.Num(); FaceIndex++)
748     Обновляет Weight операцией += с Voxel.FaceAreaWeights[FaceIndex] + Voxel.FaceComplexityWeights[FaceIndex]
751   Записывает в VoxelWeights[VoxelIndex] значение Weight
752   Обновляет TotalWeight операцией += с Weight
756 Вызывает ParallelFor(Grid.Voxels.Num(), [&](int32 VoxelIndex) { FVoxelData& Voxel = Grid.Voxels[VoxelIndex]; if (!Voxel.Faces.IsEmpty()) { // Budget the samples based on the relative weight int32 VoxelSamples = FMath::Max(1, FMath::RoundToInt32(Config.Sampling.TotalSamples * VoxelWeights[VoxelIndex] / TotalWeight)); // Actually sample the voxel SampleSingleVoxel(Voxel, Config, Vertices, Faces, VoxelSamples); } })
770 Перебор — for (FVoxelData& Voxel : Grid.Voxels)
774   Если (Voxel.Faces.IsEmpty())
776     Переходит к следующей итерации — continue;
780   Цикл — for (int32 i = 0; i < 2; i++)
782     Цикл — for (int32 j = 0; j < 2; j++)
784       Цикл — for (int32 k = 0; k < 2; k++)
786         Вызывает Grid.AllocateCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k)
```

<a id="sym-352519"></a>

## VEUV::FSampling::SampleVoxels::__anonefccd3e20402

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.cpp, строка 757 · function

```
VEUV::FSampling::SampleVoxels::__anonefccd3e20402(int32 VoxelIndex)
```

Лямбда AST · строки 757–767

```
756 Захват лямбды — [&]
758 Объявляет — FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
759 Если (!Voxel.Faces.IsEmpty())
762   Объявляет — int32 VoxelSamples = FMath::Max(1, FMath::RoundToInt32(Config.Sampling.TotalSamples * VoxelWeights[VoxelIndex] / TotalWeight));
765   Вызывает SampleSingleVoxel(Voxel, Config, Vertices, Faces, VoxelSamples)
```

<a id="sym-352520"></a>

## VEUV::FSampling::SampleVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.h, строка 25 · prototype

```
void VEUV::FSampling::SampleVoxels(FVoxelGrid & Grid,const FVEUVConfig & Config,const FNormalization & Norm,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

[Разбор связанной реализации](symbols-0353.md#sym-352518)

Комментарий исходника

```
Sample all voxels
@param Grid Parent grid
@param Config Build config
@param Norm Normalization state
@param Vertices Mesh vertex set
@param Faces Mesh face set
@param VertexVoxelIndices All vertex to voxel associations
```

<a id="sym-352521"></a>

## VEUV::FSampling::AdaptiveResample

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.h, строка 42 · prototype

```
int32 VEUV::FSampling::AdaptiveResample(FVoxelGrid & Grid,const FVEUVConfig & Config,const FNormalization & Norm,const FSolveRegion & Region,const TArray<Eigen::Vector3f> & Vertices,const TArray<Eigen::Vector3i> & Faces)
```

[Разбор связанной реализации](symbols-0353.md#sym-352516)

Комментарий исходника

```
Adaptively resample voxels on error
@param Grid Parent grid
@param Config Build config
@param Norm Normalization state
@param Region The solve region to evaluate error against
@param Vertices Mesh vertex set
@param Faces Mesh face set
```

<a id="sym-352522"></a>

## VEUV::FSampling::EvaluateSampleErrorR78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSampling.h, строка 59 · prototype

```
float VEUV::FSampling::EvaluateSampleErrorR78(const FVoxelGrid & Grid,const FSolveRegion & Region,const FVoxelData & Voxel,const FSampleData & Sample)
```

[Разбор связанной реализации](symbols-0353.md#sym-352514)

Комментарий исходника

```
Evaluate a sample error
@param Grid Parent grid
@param Region The solve region to evaluate error against
@param Voxel Voxel of the sample
@param Sample Sample to evaluate
@return
```

<a id="sym-352523"></a>

## VEUV::Schedulers::FAdam::Init

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 22 · function

```
void VEUV::Schedulers::FAdam::Init(int32 CoeffCount)
```

AST · строки 22–26

```
24 Записывает в MomentA значение Eigen::VectorXf::Zero(CoeffCount)
25 Записывает в MomentB значение Eigen::VectorXf::Zero(CoeffCount)
```

<a id="sym-352524"></a>

## VEUV::Schedulers::FAdam::Step

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 28 · function

```
Eigen::VectorXf VEUV::Schedulers::FAdam::Step(Eigen::VectorXf & Gradient,float LR)
```

AST · строки 28–42

```
30 Обновляет Time операцией += с 1.0f
33 Записывает в MomentA значение Beta1 * MomentA + (1.0f - Beta1) * Gradient
34 Записывает в MomentB значение Beta2 * MomentB.array() + (1.0f - Beta2) * Gradient.array().square()
37 Объявляет — Eigen::VectorXf MAHat = MomentA / (1.0f - std::pow(Beta1, Time));
38 Объявляет — Eigen::VectorXf MBHat = MomentB / (1.0f - std::pow(Beta2, Time));
40 Объявляет — constexpr float Epsilon = 1e-8f;
41 Возвращает LR * (MAHat.array() / (MBHat.array().sqrt() + Epsilon)).matrix()
```

<a id="sym-352525"></a>

## VEUV::Schedulers::FAdam::SetFromSnapshot

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 44 · function

```
void VEUV::Schedulers::FAdam::SetFromSnapshot(const FCoeffInvariantSnapshot & Snapshot)
```

AST · строки 44–49

```
46 Вызывает MomentA.setConstant(Snapshot.MomentAMean)
47 Вызывает MomentB.setConstant(Snapshot.MomentBMean)
48 Записывает в Time значение Snapshot.Time
```

<a id="sym-352526"></a>

## VEUV::Schedulers::FAdam::GetSnapshot

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 51 · function

```
FCoeffInvariantSnapshot VEUV::Schedulers::FAdam::GetSnapshot()
```

AST · строки 51–58

```
53 Объявляет — FCoeffInvariantSnapshot Out;
54 Записывает в Out.MomentAMean значение MomentA.mean()
55 Записывает в Out.MomentBMean значение MomentB.mean()
56 Записывает в Out.Time значение Time
57 Возвращает Out
```

<a id="sym-352527"></a>

## VEUV::Schedulers::FNormSlopeCondition::Step

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 71 · function

```
bool VEUV::Schedulers::FNormSlopeCondition::Step(float CurrentMetric)
```

AST · строки 71–97

```
73 Вызывает History.Add(CurrentMetric)
76 Если (History.Num() < Window)
78   Возвращает false
82 Если (History.Num() > Window)
84   Вызывает History.RemoveAt(0)
88 Объявляет — float Slope, MeanMetric;
89 Если (!GetWindowSlopeLS(Slope, MeanMetric))
91   Возвращает false
95 Объявляет — float NormSlope = Slope / FMath::Max(FMath::Abs(MeanMetric), Eps);
96 Возвращает -NormSlope < Threshold
```

<a id="sym-352528"></a>

## VEUV::Schedulers::FNormSlopeCondition::GetWindowSlopeLS

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSchedulers.h, строка 100 · function

```
bool VEUV::Schedulers::FNormSlopeCondition::GetWindowSlopeLS(float & Slope,float & MeanMetric)
```

AST · строки 100–134

```
104 Объявляет — float SumX = 0.0f;
105 Объявляет — float SumY = 0.0f;
106 Объявляет — float SumX2 = 0.0f;
107 Объявляет — float SumXY = 0.0f;
110 Цикл — for (int32 i = 0; i < Window; ++i)
112   Объявляет — float X = static_cast<float>(i);
113   Объявляет — float Y = History[i];
115   Обновляет SumX операцией += с X
116   Обновляет SumY операцией += с Y
117   Обновляет SumX2 операцией += с X * X
118   Обновляет SumXY операцией += с X * Y
122 Объявляет — float N = static_cast<float>(Window);
123 Объявляет — float D = N * SumX2 - SumX * SumX;
126 Если (FMath::Abs(D) < Eps)
128   Возвращает false
131 Записывает в MeanMetric значение SumY / N
132 Записывает в Slope значение (N * SumXY - SumX * SumY) / D
133 Возвращает true
```

<a id="sym-352529"></a>

## AllocateControl

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 31 · function

```
VEUV::FSparseResidualRowControl & AllocateControl(VEUV::FSparseResidualArray & Array,int32 InfluenceCount,int32 RowCount)
```

Границы Ctags · строки 31–66

```
33 Вызывает check(InfluenceCount < 255 && RowCount < 255)
36 Вызывает check(Array.ControlOffset < Array.Controls.Num())
37 Вызывает check(Array.IndexOffset + InfluenceCount <= Array.Indices.Num())
38 Вызывает check(Array.RowOffset + RowCount <= Array.Rows.Num())
39 Вызывает check(Array.JacobianOffset + InfluenceCount * RowCount * 2 <= Array.JacobianResiduals.Num())
42 Объявляет — VEUV::FSparseResidualRowControl& Control = Array.Controls[Array.ControlOffset++];
43 Записывает в Control.InfluenceCount значение static_cast<uint8>(InfluenceCount)
44 Записывает в Control.RowCount значение static_cast<uint8>(RowCount)
47 Записывает в Control.InfluenceOffset значение Array.IndexOffset
48 Обновляет Array.IndexOffset операцией += с InfluenceCount
51 Записывает в Control.RowOffset значение Array.RowOffset
52 Обновляет Array.RowOffset операцией += с RowCount
55 Объявляет — int32 JacobianOffset = Array.JacobianOffset;
56 Обновляет Array.JacobianOffset операцией += с InfluenceCount * RowCount * 2
59 Цикл — for (int32 i = 0; i < RowCount; i++)
61   Объявляет — VEUV::FSparseResidualRow& Row = Array.Rows[Control.RowOffset + i];
62   Записывает в Row.JacobianResidualOffset значение JacobianOffset + i * InfluenceCount * 2
65 Возвращает Control
```

<a id="sym-352530"></a>

## SortControl

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 68 · function

```
void SortControl(VEUV::FSparseResidualArray & Array,VEUV::FSparseResidualRowControl & Control)
```

AST · строки 68–93

```
71 Цикл — for (int32 i = 1; i < Control.InfluenceCount; i++)
73   Цикл — for (int32 j = i; j > 0; j--)
75     Если (Array.Indices[Control.InfluenceOffset + j - 1] <= Array.Indices[Control.InfluenceOffset + j])
77       Выходит из ближайшего цикла или switch — break;
80     Вызывает Swap(Array.Indices[Control.InfluenceOffset + j - 1], Array.Indices[Control.InfluenceOffset + j])
82     Цикл — for (int32 RowIndex = 0; RowIndex < Control.RowCount; RowIndex++)
84       Объявляет — VEUV::FSparseResidualRow& Row = Array.Rows[Control.RowOffset + RowIndex];
86       Вызывает Swap(Array.JacobianResiduals[Row.JacobianResidualOffset + (j - 1) * 2 + 0], Array.JacobianResiduals[Row.JacobianResidualOffset + j * 2 + 0])
88       Вызывает Swap(Array.JacobianResiduals[Row.JacobianResidualOffset + (j - 1) * 2 + 1], Array.JacobianResiduals[Row.JacobianResidualOffset + j * 2 + 1])
```

<a id="sym-352531"></a>

## SortArray

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 95 · function

```
void SortArray(VEUV::FSparseResidualArray & Array)
```

AST · строки 95–101

```
97 Вызывает ParallelFor(Array.ControlOffset, [&](int32 i) { SortControl(Array, Array.Controls[i]); })
```

<a id="sym-352532"></a>

## SortArray::__anon350901a20102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 98 · function

```
SortArray::__anon350901a20102(int32 i)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&]
99 Вызывает SortControl(Array, Array.Controls[i])
```

<a id="sym-352533"></a>

## CreateResidualMatrix

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 103 · function

```
FResidualMatrix CreateResidualMatrix(uint32 UnknownCount)
```

AST · строки 103–109

```
105 Объявляет — FResidualMatrix Set;
106 Записывает в Set.Hessian значение Eigen::MatrixXf::Zero(UnknownCount * 2, UnknownCount * 2)
107 Записывает в Set.G значение Eigen::VectorXf::Zero(UnknownCount * 2)
108 Возвращает MoveTemp(Set)
```

<a id="sym-352534"></a>

## MultiplyLocalResidualsWithGlobalScatter

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 111 · function

```
void MultiplyLocalResidualsWithGlobalScatter(const VEUV::FSparseResidualArray & Array,uint32 ControlOffset,FResidualMatrix & Set)
```

AST с фрагментами · строки 111–185

```
113 Объявляет — const int32* RESTRICT IndexData = Array.Indices.GetData();
114 Объявляет — const float* RESTRICT JacobianData = Array.JacobianResiduals.GetData();
116 Объявляет — float* RESTRICT HessianData = Set.Hessian.data();
117 Объявляет — float* RESTRICT GData = Set.G.data();
119 Объявляет — const int32 HessianStride = static_cast<int32>(Set.Hessian.outerStride());
122 Цикл — for (int32 i = ControlOffset; i < Array.ControlOffset; i++)
124   Объявляет — const VEUV::FSparseResidualRowControl& Control = Array.Controls[i];
125   Объявляет — const int32 InfluenceCountUV = Control.InfluenceCount * 2;
128   Если (!InfluenceCountUV)
130     Переходит к следующей итерации — continue;
134   Объявляет — int32 GlobalIndices[16];
135   Цикл — for (int32 C = 0; C < InfluenceCountUV; C++)
137     Записывает в GlobalIndices[C] значение IndexData[Control.InfluenceOffset + C / 2] * 2 + C % 2
142   Объявляет — float LocalHessian[16 * 16] = {};
143   Объявляет — float LocalGTarget[16] = {};
145   Цикл — for (int32 RowIndex = 0; RowIndex < Control.RowCount; RowIndex++)
147     Объявляет — const VEUV::FSparseResidualRow& Row = Array.Rows[Control.RowOffset + RowIndex];
148     Объявляет — const float* RESTRICT RowJacobian = JacobianData + Row.JacobianResidualOffset;
151     Цикл — for (int32 InfIndex = 0; InfIndex < InfluenceCountUV; InfIndex++)
153       Обновляет LocalGTarget[InfIndex] операцией += с Row.Target * RowJacobian[InfIndex]
157     Цикл — for (int32 A = 0; A < InfluenceCountUV; A++)
159       Объявляет — const float ValueA = RowJacobian[A];
160       Цикл — for (int32 B = A; B < InfluenceCountUV; B++)
162         Объявляет — float ValueB = RowJacobian[B];
163         Обновляет LocalHessian[A * 16 + B] операцией += с ValueA * ValueB
169   Цикл — for (int32 InfIndex = 0; InfIndex < InfluenceCountUV; InfIndex++)
171     Обновляет GData[GlobalIndices[InfIndex]] операцией += с LocalGTarget[InfIndex]
175   Цикл — for (int32 A = 0; A < InfluenceCountUV; A++)
177     Объявляет — const int32 IdxA = GlobalIndices[A];
178     Цикл — for (int32 B = A; B < InfluenceCountUV; B++)
180       Объявляет — const int32 IdxB = GlobalIndices[B];
181       Обновляет HessianData[IdxB * HessianStride + IdxA] операцией += с LocalHessian[A * 16 + B]
```

<a id="sym-352535"></a>

## RegularizeHessianInPlace

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 187 · function

```
void RegularizeHessianInPlace(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,const VEUV::FLocalSolveContext & LocalSolve,FResidualMatrix & Set,int32 UnknownCount)
```

AST · строки 187–274

```
195 Записывает в Set.Hessian значение Set.Hessian.selfadjointView<Eigen::Upper>()
198 Если (Grid.Config.Solver.bEnableDiscreteLaplace)
200   Объявляет — float Alpha = 1e-3f;
201   Объявляет — Eigen::Vector3f Extent = Grid.Voxels[0].LogicalMax - Grid.Voxels[0].LogicalMin;
204   Объявляет — float FieldNudge = Alpha * std::sqrt(Extent.x());
207   Перебор — for (int32 VoxelIdx : Region.VoxelIndices)
209     Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIdx];
212     Если (Voxel.Samples.IsEmpty())
214       Переходит к следующей итерации — continue;
218     Перебор — for (const VEUV::FVoxelEdge& Edge : VEUV::GVoxelLocalPositiveEdges)
220       Объявляет — int32 A = Grid.GetCornerIndex(Voxel.ID.x() + Edge.A.x(), Voxel.ID.y() + Edge.A.y(), Voxel.ID.z() + Edge.A.z());
221       Объявляет — int32 B = Grid.GetCornerIndex(Voxel.ID.x() + Edge.B.x(), Voxel.ID.y() + Edge.B.y(), Voxel.ID.z() + Edge.B.z());
224       Если (!LocalSolve.CornerStates.IsEmpty())
226         Если (const VEUV::FLocalCornerState* State = LocalSolve.CornerStates.Find(A))
228           Записывает в A значение State->bSolved ? INDEX_NONE : State->Mapping
230         Иначе
232           Переходит к следующей итерации — continue;
237       Если (!LocalSolve.CornerStates.IsEmpty())
239         Если (const VEUV::FLocalCornerState* State = LocalSolve.CornerStates.Find(B))
241           Записывает в B значение State->bSolved ? INDEX_NONE : State->Mapping
243         Иначе
245           Переходит к следующей итерации — continue;
250       Вызывает check(A == INDEX_NONE || A < UnknownCount)
251       Вызывает check(B == INDEX_NONE || B < UnknownCount)
254       Если (A != INDEX_NONE)
254         Обновляет Set.Hessian(A * 2 + 0, A * 2 + 0) операцией += с FieldNudge
255       Если (B != INDEX_NONE)
255         Обновляет Set.Hessian(B * 2 + 0, B * 2 + 0) операцией += с FieldNudge
256       Если (A != INDEX_NONE && B != INDEX_NONE)
256         Обновляет Set.Hessian(A * 2 + 0, B * 2 + 0) операцией -= с FieldNudge
257       Если (A != INDEX_NONE && B != INDEX_NONE)
257         Обновляет Set.Hessian(B * 2 + 0, A * 2 + 0) операцией -= с FieldNudge
260       Если (A != INDEX_NONE)
260         Обновляет Set.Hessian(A * 2 + 1, A * 2 + 1) операцией += с FieldNudge
261       Если (B != INDEX_NONE)
261         Обновляет Set.Hessian(B * 2 + 1, B * 2 + 1) операцией += с FieldNudge
262       Если (A != INDEX_NONE && B != INDEX_NONE)
262         Обновляет Set.Hessian(A * 2 + 1, B * 2 + 1) операцией -= с FieldNudge
263       Если (A != INDEX_NONE && B != INDEX_NONE)
263         Обновляет Set.Hessian(B * 2 + 1, A * 2 + 1) операцией -= с FieldNudge
269 Если (Grid.Config.Solver.bEnableDiagonalLMDamping)
271   Объявляет — float DiagNudge = Grid.Config.Solver.DiagonalNudgeAlpha * Set.Hessian.diagonal().mean();
272   Обновляет Set.Hessian.diagonal().array() операцией += с DiagNudge
```

<a id="sym-352536"></a>

## RegularizeGradientInPlace

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 276 · function

```
void RegularizeGradientInPlace(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,Eigen::VectorXf & Gradient)
```

AST · строки 276–328

```
281 Если (Grid.Config.Solver.bEnableDiscreteLaplace)
283   Объявляет — float Alpha = 1e-3f;
284   Объявляет — Eigen::Vector3f Extent = Grid.Voxels[0].LogicalMax - Grid.Voxels[0].LogicalMin;
287   Объявляет — float FieldNudge = Alpha * std::sqrt(Extent.x());
289   Перебор — for (int32 VoxelIdx : Region.VoxelIndices)
291     Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIdx];
294     Если (Voxel.Samples.IsEmpty())
296       Переходит к следующей итерации — continue;
299     Перебор — for (const VEUV::FVoxelEdge& Edge : VEUV::GVoxelLocalPositiveEdges)
301       Объявляет — int32 A = Grid.GetCornerIndex(Voxel.ID.x() + Edge.A.x(), Voxel.ID.y() + Edge.A.y(), Voxel.ID.z() + Edge.A.z());
302       Объявляет — int32 B = Grid.GetCornerIndex(Voxel.ID.x() + Edge.B.x(), Voxel.ID.y() + Edge.B.y(), Voxel.ID.z() + Edge.B.z());
305       Если (A == INDEX_NONE || B == INDEX_NONE)
307         Переходит к следующей итерации — continue;
311       Объявляет — float DD_U = Region.SolvedUV[A * 2 + 0] - Region.SolvedUV[B * 2 + 0];
312       Обновляет Gradient[A * 2 + 0] операцией += с FieldNudge * DD_U
313       Обновляет Gradient[B * 2 + 0] операцией -= с FieldNudge * DD_U
316       Объявляет — float DD_V = Region.SolvedUV[A * 2 + 1] - Region.SolvedUV[B * 2 + 1];
317       Обновляет Gradient[A * 2 + 1] операцией += с FieldNudge * DD_V
318       Обновляет Gradient[B * 2 + 1] операцией -= с FieldNudge * DD_V
324 Если (Grid.Config.Solver.bEnableDiagonalLMDamping)
326   Обновляет Gradient операцией += с Grid.Config.Solver.DiagonalNudgeAlpha * Region.SolvedUV
```

<a id="sym-352537"></a>

## SolveFromResidualsInPlace

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 330 · function

```
Eigen::VectorXf SolveFromResidualsInPlace(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,const VEUV::FLocalSolveContext & LocalSolve,FResidualMatrix & Set,int32 UnknownCount)
```

AST · строки 330–343

```
337 Вызывает RegularizeHessianInPlace(Grid, Region, LocalSolve, Set, UnknownCount)
340 Объявляет — Eigen::LLT<Eigen::MatrixXf> Cholesky;
341 Вызывает Cholesky.compute(Set.Hessian)
342 Возвращает Cholesky.solve(Set.G)
```

<a id="sym-352538"></a>

## ComputeSampleResidual78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 345 · function

```
float ComputeSampleResidual78(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,VEUV::FLocalSolveContext & LocalSolve,const VEUV::FVoxelData & Voxel,bool bCaptureError)
```

AST · строки 345–531

```
352 Объявляет — Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin;
354 Объявляет — TArray<int32> ControlIndices;
355 Вызывает ControlIndices.SetNumUninitialized(Voxel.Samples.Num())
358 Цикл — for (int32 i = 0; i < Voxel.Samples.Num(); i++)
360   Записывает в ControlIndices[i] значение LocalSolve.SparseResiduals.ControlOffset
361   Вызывает AllocateControl(LocalSolve.SparseResiduals, 8, 6)
365 Вызывает ParallelFor(Voxel.Samples.Num(), [&](int32 SampleIndex) { const VEUV::FSampleData& Sample = Voxel.Samples[SampleIndex]; Eigen::Vector3f NormPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent); VEUV::CheckFinite(NormPos); VEUV::CheckFinite(Sample.Normal); struct FUnknown { Eigen::Vector3f J_c; Eigen::Vector3f NxJc; Eigen::Vector3f JxNc; int32 Idx; }; FUnknown Unknowns[8]; int32 UnknownCount = 0; float R7xB = 0, R7yB = 0, R7zB = 0; float R8xB = 0, R8yB = 0, R8zB = 0; Eigen::Vector3f UVPD[8]; VEUV::Geometry::GetTrilinearPartialXYZDerivatives(NormPos.x(), NormPos.y(), NormPos.z(), UVPD); // Evaluate against all corners for (int32 i = 0; i < 2; i++) { for (int32 j = 0; j < 2; j++) { for (int32 k = 0; k < 2; k++) { int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k); // Get corner lattice VEUV::FLocalCornerState Lattice; if (!LocalSolve.CornerStates.IsEmpty()) { // May not be mapped const VEUV::FLocalCornerState* Found = LocalSolve.CornerStates.Find(CornerIdx); if (!Found) { continue; } Lattice = *Found; CornerIdx = Lattice.Mapping; } Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent); Eigen::Vector3f NxJc = Sample.Normal.cross(J_c); Eigen::Vector3f JxNc = J_c.cross(Sample.Normal); VEUV::CheckFinite(J_c); VEUV::CheckFinite(NxJc); VEUV::CheckFinite(JxNc); // If the lattice is solved, we instead apply it on the target if (!Lattice.bSolved) { FUnknown& Unknown = Unknowns[UnknownCount++]; Unknown.J_c = J_c; Unknown.NxJc = NxJc; Unknown.JxNc = JxNc; Unknown.Idx = CornerIdx; } else { float SolvedU = Region.SolvedUV(CornerIdx * 2 + 0); float SolvedV = Region.SolvedUV(CornerIdx * 2 + 1); VEUV::CheckFinite(SolvedU); VEUV::CheckFinite(SolvedV); R7xB -= NxJc.x() * SolvedU + (-J_c.x()) * SolvedV; R7yB -= NxJc.y() * SolvedU + (-J_c.y()) * SolvedV; R7zB -= NxJc.z() * SolvedU + (-J_c.z()) * SolvedV; R8xB -= (-J_c.x()) * SolvedU + JxNc.x() * SolvedV; R8yB -= (-J_c.y()) * SolvedU + JxNc.y() * SolvedV; R8zB -= (-J_c.z()) * SolvedU + JxNc.z() * SolvedV; } } } } // Overwrite the actual influence count VEUV::FSparseResidualRowControl& Control = LocalSolve.SparseResiduals.Controls[ControlIndices[SampleIndex]]; Control.InfluenceCount = UnknownCount; // All solved? if (UnknownCount == 0) { return; } // Get rows VEUV::FSparseResidualRow& R7x = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 0]; VEUV::FSparseResidualRow& R7y = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 1]; VEUV::FSparseResidualRow& R7z = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 2]; VEUV::FSparseResidualRow& R8x = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 3]; VEUV::FSparseResidualRow& R8y = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 4]; VEUV::FSparseResidualRow& R8z = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 5]; // Assign targets R7x.Target = R7xB; R7y.Target = R7yB; R7z.Target = R7zB; R8x.Target = R8xB; R8y.Target = R8yB; R8z.Target = R8zB; VEUV::CheckFinite(R7xB); VEUV::CheckFinite(R7yB); VEUV::CheckFinite(R7zB); VEUV::CheckFinite(R8xB); VEUV::CheckFinite(R8yB); VEUV::CheckFinite(R8zB); // Accumulate all unknowns for (int32 Idx = 0; Idx < UnknownCount; Idx++) { const FUnknown& Unknown = Unknowns[Idx]; LocalSolve.SparseResiduals.Indices[Control.InfluenceOffset + Idx] = Unknown.Idx; LocalSolve.SparseResiduals.JacobianResiduals[R7x.JacobianResidualOffset + Idx * 2 + 0] = Unknown.NxJc.x(); LocalSolve.SparseResiduals.JacobianResiduals[R7x.JacobianResidualOffset + Idx * 2 + 1] = -Unknown.J_c.x(); LocalSolve.SparseResiduals.JacobianResiduals[R7y.JacobianResidualOffset + Idx * 2 + 0] = Unknown.NxJc.y(); LocalSolve.SparseResiduals.JacobianResiduals[R7y.JacobianResidualOffset + Idx * 2 + 1] = -Unknown.J_c.y(); LocalSolve.SparseResiduals.JacobianResiduals[R7z.JacobianResidualOffset + Idx * 2 + 0] = Unknown.NxJc.z(); LocalSolve.SparseResiduals.JacobianResiduals[R7z.JacobianResidualOffset + Idx * 2 + 1] = -Unknown.J_c.z(); LocalSolve.SparseResiduals.JacobianResiduals[R8x.JacobianResidualOffset + Idx * 2 + 0] = -Unknown.J_c.x(); LocalSolve.SparseResiduals.JacobianResiduals[R8x.JacobianResidualOffset + Idx * 2 + 1] = Unknown.JxNc.x(); LocalSolve.SparseResiduals.JacobianResiduals[R8y.JacobianResidualOffset + Idx * 2 + 0] = -Unknown.J_c.y(); LocalSolve.SparseResiduals.JacobianResiduals[R8y.JacobianResidualOffset + Idx * 2 + 1] = Unknown.JxNc.y(); LocalSolve.SparseResiduals.JacobianResiduals[R8z.JacobianResidualOffset + Idx * 2 + 0] = -Unknown.J_c.z(); LocalSolve.SparseResiduals.JacobianResiduals[R8z.JacobianResidualOffset + Idx * 2 + 1] = Unknown.JxNc.z(); } })
508 Вызывает SortArray(LocalSolve.SparseResiduals)
510 Если (bCaptureError)
512   Объявляет — TArray<float> Errors;
513   Вызывает Errors.SetNumUninitialized(Voxel.Samples.Num())
516   Вызывает ParallelFor(Voxel.Samples.Num(), [&](int32 i) { Errors[i] = VEUV::FSampling::EvaluateSampleErrorR78(Grid, Region, Voxel, Voxel.Samples[i]); })
521   Объявляет — float ErrorSum = 0.0f;
522   Перебор — for (float Error : Errors)
524     Обновляет ErrorSum операцией += с Error
527   Возвращает ErrorSum
530 Возвращает 0
```

<a id="sym-352539"></a>

## ComputeSampleResidual78::__anon350901a20202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 366 · function

```
ComputeSampleResidual78::__anon350901a20202(int32 SampleIndex)
```

Лямбда AST · строки 366–505

```
365 Захват лямбды — [&]
367 Объявляет — const VEUV::FSampleData& Sample = Voxel.Samples[SampleIndex];
369 Объявляет — Eigen::Vector3f NormPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent);
371 Вызывает VEUV::CheckFinite(NormPos)
372 Вызывает VEUV::CheckFinite(Sample.Normal)
374 Операция — struct FUnknown { Eigen::Vector3f J_c; Eigen::Vector3f NxJc; Eigen::Vector3f JxNc; int32 Idx; }
382 Объявляет — FUnknown Unknowns[8];
383 Объявляет — int32 UnknownCount = 0;
385 Объявляет — float R7xB = 0, R7yB = 0, R7zB = 0;
386 Объявляет — float R8xB = 0, R8yB = 0, R8zB = 0;
388 Объявляет — Eigen::Vector3f UVPD[8];
389 Вызывает VEUV::Geometry::GetTrilinearPartialXYZDerivatives(NormPos.x(), NormPos.y(), NormPos.z(), UVPD)
392 Цикл — for (int32 i = 0; i < 2; i++)
394   Цикл — for (int32 j = 0; j < 2; j++)
396     Цикл — for (int32 k = 0; k < 2; k++)
398       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
401       Объявляет — VEUV::FLocalCornerState Lattice;
402       Если (!LocalSolve.CornerStates.IsEmpty())
405         Объявляет — const VEUV::FLocalCornerState* Found = LocalSolve.CornerStates.Find(CornerIdx);
406         Если (!Found)
408           Переходит к следующей итерации — continue;
411         Записывает в Lattice значение *Found
412         Записывает в CornerIdx значение Lattice.Mapping
415       Объявляет — Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent);
416       Объявляет — Eigen::Vector3f NxJc = Sample.Normal.cross(J_c);
417       Объявляет — Eigen::Vector3f JxNc = J_c.cross(Sample.Normal);
419       Вызывает VEUV::CheckFinite(J_c)
420       Вызывает VEUV::CheckFinite(NxJc)
421       Вызывает VEUV::CheckFinite(JxNc)
424       Если (!Lattice.bSolved)
426         Объявляет — FUnknown& Unknown = Unknowns[UnknownCount++];
427         Записывает в Unknown.J_c значение J_c
428         Записывает в Unknown.NxJc значение NxJc
429         Записывает в Unknown.JxNc значение JxNc
430         Записывает в Unknown.Idx значение CornerIdx
432       Иначе
434         Объявляет — float SolvedU = Region.SolvedUV(CornerIdx * 2 + 0);
435         Объявляет — float SolvedV = Region.SolvedUV(CornerIdx * 2 + 1);
437         Вызывает VEUV::CheckFinite(SolvedU)
438         Вызывает VEUV::CheckFinite(SolvedV)
440         Обновляет R7xB операцией -= с NxJc.x() * SolvedU + (-J_c.x()) * SolvedV
441         Обновляет R7yB операцией -= с NxJc.y() * SolvedU + (-J_c.y()) * SolvedV
442         Обновляет R7zB операцией -= с NxJc.z() * SolvedU + (-J_c.z()) * SolvedV
444         Обновляет R8xB операцией -= с (-J_c.x()) * SolvedU + JxNc.x() * SolvedV
445         Обновляет R8yB операцией -= с (-J_c.y()) * SolvedU + JxNc.y() * SolvedV
446         Обновляет R8zB операцией -= с (-J_c.z()) * SolvedU + JxNc.z() * SolvedV
453 Объявляет — VEUV::FSparseResidualRowControl& Control = LocalSolve.SparseResiduals.Controls[ControlIndices[SampleIndex]];
454 Записывает в Control.InfluenceCount значение UnknownCount
457 Если (UnknownCount == 0)
459   Завершает вызов без значения
463 Объявляет — VEUV::FSparseResidualRow& R7x = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 0];
464 Объявляет — VEUV::FSparseResidualRow& R7y = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 1];
465 Объявляет — VEUV::FSparseResidualRow& R7z = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 2];
466 Объявляет — VEUV::FSparseResidualRow& R8x = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 3];
467 Объявляет — VEUV::FSparseResidualRow& R8y = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 4];
468 Объявляет — VEUV::FSparseResidualRow& R8z = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 5];
471 Записывает в R7x.Target значение R7xB
472 Записывает в R7y.Target значение R7yB
473 Записывает в R7z.Target значение R7zB
474 Записывает в R8x.Target значение R8xB
475 Записывает в R8y.Target значение R8yB
476 Записывает в R8z.Target значение R8zB
478 Вызывает VEUV::CheckFinite(R7xB)
479 Вызывает VEUV::CheckFinite(R7yB)
480 Вызывает VEUV::CheckFinite(R7zB)
481 Вызывает VEUV::CheckFinite(R8xB)
482 Вызывает VEUV::CheckFinite(R8yB)
483 Вызывает VEUV::CheckFinite(R8zB)
486 Цикл — for (int32 Idx = 0; Idx < UnknownCount; Idx++)
488   Объявляет — const FUnknown& Unknown = Unknowns[Idx];
489   Записывает в LocalSolve.SparseResiduals.Indices[Control.InfluenceOffset + Idx] значение Unknown.Idx
491   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7x.JacobianResidualOffset + Idx * 2 + 0] значение Unknown.NxJc.x()
492   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7x.JacobianResidualOffset + Idx * 2 + 1] значение -Unknown.J_c.x()
493   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7y.JacobianResidualOffset + Idx * 2 + 0] значение Unknown.NxJc.y()
494   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7y.JacobianResidualOffset + Idx * 2 + 1] значение -Unknown.J_c.y()
495   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7z.JacobianResidualOffset + Idx * 2 + 0] значение Unknown.NxJc.z()
496   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R7z.JacobianResidualOffset + Idx * 2 + 1] значение -Unknown.J_c.z()
498   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8x.JacobianResidualOffset + Idx * 2 + 0] значение -Unknown.J_c.x()
499   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8x.JacobianResidualOffset + Idx * 2 + 1] значение Unknown.JxNc.x()
500   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8y.JacobianResidualOffset + Idx * 2 + 0] значение -Unknown.J_c.y()
501   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8y.JacobianResidualOffset + Idx * 2 + 1] значение Unknown.JxNc.y()
502   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8z.JacobianResidualOffset + Idx * 2 + 0] значение -Unknown.J_c.z()
503   Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R8z.JacobianResidualOffset + Idx * 2 + 1] значение Unknown.JxNc.z()
```

<a id="sym-352540"></a>

## ComputeSampleResidual78::__anon350901a20302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 517 · function

```
ComputeSampleResidual78::__anon350901a20302(int32 i)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [&]
518 Записывает в Errors[i] значение VEUV::FSampling::EvaluateSampleErrorR78(Grid, Region, Voxel, Voxel.Samples[i])
```

<a id="sym-352541"></a>

## FImplicitGradients::FImplicitGradients

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 535 · prototype

```
FImplicitGradients::FImplicitGradients()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-352542"></a>

## FImplicitGradients::FImplicitGradients

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 537 · function

```
FImplicitGradients::FImplicitGradients(int32 Count)
```

AST · строки 537–542

```
539 Записывает в G_R78 значение Eigen::VectorXf::Zero(Count)
540 Записывает в G_R9ab значение Eigen::VectorXf::Zero(Count)
541 Записывает в G_R10 значение Eigen::VectorXf::Zero(Count)
```

<a id="sym-352543"></a>

## FImplicitGradients::operator +=

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 544 · function

```
FImplicitGradients & FImplicitGradients::operator +=(const FImplicitGradients & Other)
```

Границы Ctags · строки 544–563

```
546 Обновляет G_R78 операцией += с Other.G_R78
547 Обновляет T_R78 операцией += с Other.T_R78
549 Если (Other.G_R9ab.size())
551   Обновляет G_R9ab операцией += с Other.G_R9ab
552   Обновляет T_R9ab операцией += с Other.T_R9ab
555 Если (Other.G_R10.size())
557   Обновляет G_R10 операцией += с Other.G_R10
558   Обновляет T_R10 операцией += с Other.T_R10
561 Обновляет SurfaceError операцией += с Other.SurfaceError
562 Возвращает *this
```

<a id="sym-352544"></a>

## FImplicitGradients::Reset

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 565 · function

```
void FImplicitGradients::Reset()
```

AST · строки 565–574

```
567 Вызывает G_R78.setZero()
568 Вызывает G_R9ab.setZero()
569 Вызывает G_R10.setZero()
570 Записывает в T_R78 значение 0
571 Записывает в T_R9ab значение 0
572 Записывает в T_R10 значение 0
573 Записывает в SurfaceError значение 0
```

<a id="sym-352545"></a>

## CollectResidualSamples

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 585 · function

```
void CollectResidualSamples(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,TArray<FSampleResidualData> & Out)
```

AST · строки 585–618

```
590 Объявляет — uint32 Count = 0;
593 Перебор — for (int32 Idx : Region.VoxelIndices)
595   Обновляет Count операцией += с Grid.Voxels[Idx].Samples.Num()
598 Вызывает Out.SetNumUninitialized(Count)
600 Объявляет — uint32 Offset = 0;
603 Перебор — for (int32 Idx : Region.VoxelIndices)
605   Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[Idx];
607   Объявляет — Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin;
609   Перебор — for (const VEUV::FSampleData& Sample : Voxel.Samples)
611     Объявляет — FSampleResidualData& Data = Out[Offset++];
612     Записывает в Data.NormPosition значение (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent)
613     Записывает в Data.VoxelIndex значение Idx
614     Записывает в Data.Normal значение Sample.Normal
615     Записывает в Data.Type значение Sample.Type
```

<a id="sym-352546"></a>

## ImplicitGradientResidualR78_R9ab_R10

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 628 · function

```
FImplicitGradients ImplicitGradientResidualR78_R9ab_R10(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,const TArray<FSampleResidualData> & Samples,TArray<FImplicitGradients> & TaskContexts,FImplicitGradientConfig Config)
```

AST · строки 628–908

```
636 Перебор — for (FImplicitGradients& TaskContext : TaskContexts)
638   Вызывает TaskContext.Reset()
642 Вызывает ParallelForWithExistingTaskContext(MakeArrayView(TaskContexts), Samples.Num(), 1024, [&](FImplicitGradients& Data, int32 SampleIndex) { const FSampleResidualData& Sample = Samples[SampleIndex]; const VEUV::FVoxelData& Voxel = Grid.Voxels[Sample.VoxelIndex]; // TODO: Precompute per voxel, should mostly fit in cache int32 CornerIndices[8]; for (int32 i = 0; i < 2; i++) { for (int32 j = 0; j < 2; j++) { for (int32 k = 0; k < 2; k++) { int32 LocalIndex = i * 4 + j * 2 + k; CornerIndices[LocalIndex] = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k); } } } Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin; // Get partial derivatives Eigen::Vector3f UVPD[8]; VEUV::Geometry::GetTrilinearPartialXYZDerivatives(Sample.NormPosition.x(), Sample.NormPosition.y(), Sample.NormPosition.z(), UVPD); // Get all jacobians, re-used numerous times Eigen::Vector3f J_C8[8]; for (int32 i = 0; i < 8; i++) { J_C8[i] = UVPD[i].cwiseQuotient(VoxelExtent); } // Both R78 and R9ab can reuse Nabla_U/V Eigen::Vector3f Nabla_U = Eigen::Vector3f::Zero(); Eigen::Vector3f Nabla_V = Eigen::Vector3f::Zero(); // Accumulate against all corners for (int32 i = 0; i < 8; i++) { int32 CornerIndex = CornerIndices[i]; const Eigen::Vector3f& J_C = J_C8[i]; Eigen::Vector2f UV(Region.SolvedUV[CornerIndex * 2 + 0], Region.SolvedUV[CornerIndex * 2 + 1]); Nabla_U += UV.x() * J_C; Nabla_V += UV.y() * J_C; } // Certain samples may not have a valid frame, skip them for area weighting // This is a hard condition to "solve" for other than accepting that as the solution // space changes, certain samples may fall out of the valid manifold. Just keep solving // and we'll land in a good spot.
		const bool bValidFrame = Nabla_U.norm() > 1e-6f && Nabla_V.norm() > 1e-6f;
	
		// Optional error data, before orthonormalization
		if (Config.bCaptureError)
		{
			Data.SurfaceError += (Nabla_U.cross(Nabla_V) - Sample.Normal).squaredNorm();
		}
		
		VEUV::CheckFinite(Nabla_U);
		VEUV::CheckFinite(Nabla_V);

		// Forward, evaluate R78 energy terms
		Eigen::Vector3f R7 = Sample.Normal.cross(Nabla_U) - Nabla_V;
		Eigen::Vector3f R8 = -Nabla_U + Nabla_V.cross(Sample.Normal);
		
		// Forward, accumulated R9ab
		Eigen::Vector3f R9a;
		Eigen::Vector3f R9b;
			
		// R9ab temporaries
		Eigen::Vector3f U;
		Eigen::Vector3f V;
			
		// R10 barrier term
		float R10 = 0.0f;
			
		// R9ab & R10 samples only run per area sample, any other form of sample biasing requires voronoi area normalization or equiv.
		bool bAreaWeighted = bValidFrame && Sample.Type == EVEUVSampleType::Area;
		if (bAreaWeighted)
		{
			// Injectivity term
			if (Config.bWithR10)
			{
				// TODO: Should vary!
				float Eps = 1e-3f;
				float FoldWeight = 1.0f;
				
				// Injective regularization term
				// https://arxiv.org/pdf/2102.03069
				// X(D, e) = (D + sqrt(e^2 + D^2)) / 2
				
				// Log barrier term
				// https://web.stanford.edu/class/ee364a/lectures/barrier.pdf
				// R10(D, e) = -log(X(D, e))
				
				// Constraint term
				// R10(D, e) = 1/X
				
				// With that (S lazy hand)
				//  X'(D, E) = // S[ (D + sqrt(e^2 + D^2)) / 2 ] // 1/2 + S[ (e^2+D^2)^0.5 / 2 ] // 1/2 + 1/2 1/2 (e^2+D^2)^-0.5 S(e^2+D^2) // 1/2 + 1/2 1/2 (e^2+D^2)^-0.5 2 D // 1/2 + 1/2 (e^2+D^2)^-0.5 D // 1/2 (1 + D/sqrt(e^2+D^2)) // // Naturally follows that // R10'(D, e) = 
				//		S[ -log(X(D, e)) ]
				//      - 1/Y X'(D, e) // - 1/Y ( 1/2 (1 + D/sqrt(e^2+D^2)) ) // - 1/Y ( 1/2 (D + sqrt(e^2+D^2)) / sqrt(e^2+D^2) ) // - 1/Y ( 1/2 ( 2Y / sqrt(e^2+D^2) ) ) // - 1/Y ( Y / sqrt(e^2+D^2) ) // - 1 / sqrt(e^2+D^2) // // And for the constraint term // R10'(D, e) = // S[ 1/X(D, e) ] // -Y^-2 S[X(D, e)] // ... // -Y^-2 ( Y / sqrt(e^2+D^2) ) // -1 / Y^2 Y/sqrt(e^2+D^2) // -1 / Y^2 Y/sqrt(e^2+D^2) // -1 / (Y sqrt(e^2+D^2)) // TODO: max(small, ...), we have no need to reward/bias injective portions, // we only need to penalize non-injective parts. float Determinant = Nabla_U.cross(Nabla_V).dot(Sample.Normal); // Constraint or log barrier? if (Config.bR10HardConstraint) { float SqD2E2 = std::sqrt(Determinant * Determinant + Eps * Eps); float Y = 0.5f * (Determinant + SqD2E2); float DenomDD = FMath::Max(1e-6f, Y * SqD2E2); R10 = - FoldWeight / DenomDD; } else { float Denom = FMath::Max(1e-6f, std::sqrt(Determinant * Determinant + Eps * Eps)); R10 = - FoldWeight / Denom; } VEUV::CheckFinite(R10); } // Area term if (Config.bWithR9ab) { R9a = Eigen::Vector3f::Zero(); R9b = Eigen::Vector3f::Zero(); // Project onto tangent plane Eigen::Vector3f GProj_U = Nabla_U - Sample.Normal * Nabla_U.dot(Sample.Normal); Eigen::Vector3f GProj_V = Nabla_V - Sample.Normal * Nabla_V.dot(Sample.Normal); // Orthonormalize Eigen::Vector3f OrthT1 = GProj_U.normalized(); Eigen::Vector3f OrthT2 = VEUV::Geometry::SafeOrthogonalize(OrthT1, GProj_V, Sample.Normal); VEUV::CheckNormalized(OrthT1); VEUV::CheckNormalized(OrthT2); // Effectively the strength of the term // < 1, compresses the area to optimize others // > 1, allocates more area to it float AreaPreservationRatio = 1.0f; U = std::sqrt(AreaPreservationRatio) * OrthT1; V = std::sqrt(AreaPreservationRatio) * OrthT2; // Flip if needed if (U.cross(V).dot(Sample.Normal) < 0.0f) { V = -V; } // Accumulate all unknowns for (int32 i = 0; i < 8; i++) { int32 CornerIndex = CornerIndices[i]; const Eigen::Vector3f& J_c = J_C8[i]; Eigen::Vector3f JxVc = J_c.cross(V); Eigen::Vector3f UxJc = U.cross(J_c); float SolvedU = Region.SolvedUV(CornerIndex * 2 + 0); float SolvedV = Region.SolvedUV(CornerIndex * 2 + 1); R9a += SolvedU * JxVc; R9b += SolvedV * UxJc; } R9a -= AreaPreservationRatio * Sample.Normal; R9b -= AreaPreservationRatio * Sample.Normal; VEUV::CheckFinite(R9a); VEUV::CheckFinite(R9b); } } // Backwards propagation for (int32 i = 0; i < 8; i++) { int32 CornerIndex = CornerIndices[i]; const Eigen::Vector3f& J_C = J_C8[i]; // J frame by normal Eigen::Vector3f NxJc = Sample.Normal.cross(J_C); Eigen::Vector3f JxNc = J_C.cross(Sample.Normal); // Accumulate R78 grad Data.G_R78[CornerIndex * 2 + 0] += NxJc.dot(R7) - J_C.dot(R8); Data.G_R78[CornerIndex * 2 + 1] += JxNc.dot(R8) - J_C.dot(R7); // Accumulate R78 trace Data.T_R78 += NxJc.squaredNorm() + J_C.squaredNorm(); Data.T_R78 += J_C.squaredNorm() + JxNc.squaredNorm(); if (bAreaWeighted) { if (Config.bWithR9ab) { Eigen::Vector3f JxVc = J_C.cross(V); Eigen::Vector3f UxJc = U.cross(J_C); // Accumulate R9ab grad Data.G_R9ab[CornerIndex * 2 + 0] += JxVc.dot(R9a); Data.G_R9ab[CornerIndex * 2 + 1] += UxJc.dot(R9b); // Accumulate R9ab trace Data.T_R9ab += JxVc.squaredNorm(); Data.T_R9ab += UxJc.squaredNorm(); } if (Config.bWithR10) { float DD_DU = J_C.cross(Nabla_V).dot(Sample.Normal); float DD_DV = Nabla_U.cross(J_C).dot(Sample.Normal); // Accumulate R10 grad Data.G_R10[CornerIndex * 2 + 0] += R10 * DD_DU; Data.G_R10[CornerIndex * 2 + 1] += R10 * DD_DV; // Accumulate R10 trace Data.T_R10 += DD_DU * DD_DU + DD_DV * DD_DV; } } } })
899 Объявляет — FImplicitGradients ImplicitGradients(Region.SolvedUV.size());
902 Перебор — for (const FImplicitGradients& Gradients : TaskContexts)
904   Обновляет ImplicitGradients операцией += с Gradients
907 Возвращает ImplicitGradients
```

<a id="sym-352547"></a>

## ImplicitGradientResidualR78_R9ab_R10::__anon350901a20402

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 643 · function

```
ImplicitGradientResidualR78_R9ab_R10::__anon350901a20402(FImplicitGradients& Data, int32 SampleIndex)
```

Лямбда AST · строки 643–897

```
642 Захват лямбды — [&]
644 Объявляет — const FSampleResidualData& Sample = Samples[SampleIndex];
645 Объявляет — const VEUV::FVoxelData& Voxel = Grid.Voxels[Sample.VoxelIndex];
648 Объявляет — int32 CornerIndices[8];
649 Цикл — for (int32 i = 0; i < 2; i++)
651   Цикл — for (int32 j = 0; j < 2; j++)
653     Цикл — for (int32 k = 0; k < 2; k++)
655       Объявляет — int32 LocalIndex = i * 4 + j * 2 + k;
656       Записывает в CornerIndices[LocalIndex] значение Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k)
661 Объявляет — Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin;
664 Объявляет — Eigen::Vector3f UVPD[8];
665 Вызывает VEUV::Geometry::GetTrilinearPartialXYZDerivatives(Sample.NormPosition.x(), Sample.NormPosition.y(), Sample.NormPosition.z(), UVPD)
668 Объявляет — Eigen::Vector3f J_C8[8];
669 Цикл — for (int32 i = 0; i < 8; i++)
671   Записывает в J_C8[i] значение UVPD[i].cwiseQuotient(VoxelExtent)
675 Объявляет — Eigen::Vector3f Nabla_U = Eigen::Vector3f::Zero();
676 Объявляет — Eigen::Vector3f Nabla_V = Eigen::Vector3f::Zero();
679 Цикл — for (int32 i = 0; i < 8; i++)
681   Объявляет — int32 CornerIndex = CornerIndices[i];
683   Объявляет — const Eigen::Vector3f& J_C = J_C8[i];
685   Объявляет — Eigen::Vector2f UV(Region.SolvedUV[CornerIndex * 2 + 0], Region.SolvedUV[CornerIndex * 2 + 1]);
686   Обновляет Nabla_U операцией += с UV.x() * J_C
687   Обновляет Nabla_V операцией += с UV.y() * J_C
694 Объявляет — const bool bValidFrame = Nabla_U.norm() > 1e-6f && Nabla_V.norm() > 1e-6f;
697 Если (Config.bCaptureError)
699   Обновляет Data.SurfaceError операцией += с (Nabla_U.cross(Nabla_V) - Sample.Normal).squaredNorm()
702 Вызывает VEUV::CheckFinite(Nabla_U)
703 Вызывает VEUV::CheckFinite(Nabla_V)
706 Объявляет — Eigen::Vector3f R7 = Sample.Normal.cross(Nabla_U) - Nabla_V;
707 Объявляет — Eigen::Vector3f R8 = -Nabla_U + Nabla_V.cross(Sample.Normal);
710 Объявляет — Eigen::Vector3f R9a;
711 Объявляет — Eigen::Vector3f R9b;
714 Объявляет — Eigen::Vector3f U;
715 Объявляет — Eigen::Vector3f V;
718 Объявляет — float R10 = 0.0f;
721 Объявляет — bool bAreaWeighted = bValidFrame && Sample.Type == EVEUVSampleType::Area;
722 Если (bAreaWeighted)
725   Если (Config.bWithR10)
728     Объявляет — float Eps = 1e-3f;
729     Объявляет — float FoldWeight = 1.0f;
774     Объявляет — float Determinant = Nabla_U.cross(Nabla_V).dot(Sample.Normal);
777     Если (Config.bR10HardConstraint)
779       Объявляет — float SqD2E2 = std::sqrt(Determinant * Determinant + Eps * Eps);
780       Объявляет — float Y = 0.5f * (Determinant + SqD2E2);
781       Объявляет — float DenomDD = FMath::Max(1e-6f, Y * SqD2E2);
782       Записывает в R10 значение - FoldWeight / DenomDD
784     Иначе
786       Объявляет — float Denom = FMath::Max(1e-6f, std::sqrt(Determinant * Determinant + Eps * Eps));
787       Записывает в R10 значение - FoldWeight / Denom
790     Вызывает VEUV::CheckFinite(R10)
794   Если (Config.bWithR9ab)
796     Записывает в R9a значение Eigen::Vector3f::Zero()
797     Записывает в R9b значение Eigen::Vector3f::Zero()
800     Объявляет — Eigen::Vector3f GProj_U = Nabla_U - Sample.Normal * Nabla_U.dot(Sample.Normal);
801     Объявляет — Eigen::Vector3f GProj_V = Nabla_V - Sample.Normal * Nabla_V.dot(Sample.Normal);
804     Объявляет — Eigen::Vector3f OrthT1 = GProj_U.normalized();
805     Объявляет — Eigen::Vector3f OrthT2 = VEUV::Geometry::SafeOrthogonalize(OrthT1, GProj_V, Sample.Normal);
807     Вызывает VEUV::CheckNormalized(OrthT1)
808     Вызывает VEUV::CheckNormalized(OrthT2)
813     Объявляет — float AreaPreservationRatio = 1.0f;
814     Записывает в U значение std::sqrt(AreaPreservationRatio) * OrthT1
815     Записывает в V значение std::sqrt(AreaPreservationRatio) * OrthT2
818     Если (U.cross(V).dot(Sample.Normal) < 0.0f)
820       Записывает в V значение -V
824     Цикл — for (int32 i = 0; i < 8; i++)
826       Объявляет — int32 CornerIndex = CornerIndices[i];
828       Объявляет — const Eigen::Vector3f& J_c = J_C8[i];
830       Объявляет — Eigen::Vector3f JxVc = J_c.cross(V);
831       Объявляет — Eigen::Vector3f UxJc = U.cross(J_c);
833       Объявляет — float SolvedU = Region.SolvedUV(CornerIndex * 2 + 0);
834       Объявляет — float SolvedV = Region.SolvedUV(CornerIndex * 2 + 1);
836       Обновляет R9a операцией += с SolvedU * JxVc
837       Обновляет R9b операцией += с SolvedV * UxJc
840     Обновляет R9a операцией -= с AreaPreservationRatio * Sample.Normal
841     Обновляет R9b операцией -= с AreaPreservationRatio * Sample.Normal
843     Вызывает VEUV::CheckFinite(R9a)
844     Вызывает VEUV::CheckFinite(R9b)
849 Цикл — for (int32 i = 0; i < 8; i++)
851   Объявляет — int32 CornerIndex = CornerIndices[i];
853   Объявляет — const Eigen::Vector3f& J_C = J_C8[i];
856   Объявляет — Eigen::Vector3f NxJc = Sample.Normal.cross(J_C);
857   Объявляет — Eigen::Vector3f JxNc = J_C.cross(Sample.Normal);
860   Обновляет Data.G_R78[CornerIndex * 2 + 0] операцией += с NxJc.dot(R7) - J_C.dot(R8)
861   Обновляет Data.G_R78[CornerIndex * 2 + 1] операцией += с JxNc.dot(R8) - J_C.dot(R7)
864   Обновляет Data.T_R78 операцией += с NxJc.squaredNorm() + J_C.squaredNorm()
865   Обновляет Data.T_R78 операцией += с J_C.squaredNorm() + JxNc.squaredNorm()
867   Если (bAreaWeighted)
869     Если (Config.bWithR9ab)
871       Объявляет — Eigen::Vector3f JxVc = J_C.cross(V);
872       Объявляет — Eigen::Vector3f UxJc = U.cross(J_C);
875       Обновляет Data.G_R9ab[CornerIndex * 2 + 0] операцией += с JxVc.dot(R9a)
876       Обновляет Data.G_R9ab[CornerIndex * 2 + 1] операцией += с UxJc.dot(R9b)
879       Обновляет Data.T_R9ab операцией += с JxVc.squaredNorm()
880       Обновляет Data.T_R9ab операцией += с UxJc.squaredNorm()
883     Если (Config.bWithR10)
885       Объявляет — float DD_DU = J_C.cross(Nabla_V).dot(Sample.Normal);
886       Объявляет — float DD_DV = Nabla_U.cross(J_C).dot(Sample.Normal);
889       Обновляет Data.G_R10[CornerIndex * 2 + 0] операцией += с R10 * DD_DU
890       Обновляет Data.G_R10[CornerIndex * 2 + 1] операцией += с R10 * DD_DV
893       Обновляет Data.T_R10 операцией += с DD_DU * DD_DU + DD_DV * DD_DV
```

<a id="sym-352548"></a>

## ComputeSampleResidual9

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 910 · function

```
float ComputeSampleResidual9(const VEUV::FVoxelGrid & Grid,const VEUV::FSolveRegion & Region,VEUV::FLocalSolveContext & LocalSolve,const VEUV::FVoxelData & Voxel,bool bCaptureError)
```

AST · строки 910–1072

```
917 Объявляет — Eigen::Vector3f VoxelExtent = Voxel.LogicalMax - Voxel.LogicalMin;
922 Объявляет — TArray<uint32> AreaSamples;
923 Вызывает AreaSamples.Reserve(Voxel.Samples.Num())
926 Цикл — for (int32 i = 0; i < Voxel.Samples.Num(); i++)
928   Если (Voxel.Samples[i].Type == EVEUVSampleType::Area)
930     Вызывает AreaSamples.Add(i)
934 Объявляет — TArray<VEUV::FSparseResidualRowControl> Controls;
935 Вызывает Controls.SetNumUninitialized(AreaSamples.Num())
937 Объявляет — TArray<float> Errors;
938 Если (bCaptureError)
940   Вызывает Errors.SetNumUninitialized(AreaSamples.Num())
944 Цикл — for (int32 i = 0; i < AreaSamples.Num(); i++)
946   Записывает в Controls[i] значение AllocateControl(LocalSolve.SparseResiduals, 8, 6)
950 Вызывает ParallelFor(AreaSamples.Num(), [&](int32 SampleIndex) { const VEUV::FSampleData& Sample = Voxel.Samples[AreaSamples[SampleIndex]]; Eigen::Vector3f NormPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent); Eigen::Vector3f Nabla_U = Eigen::Vector3f::Zero(); Eigen::Vector3f Nabla_V = Eigen::Vector3f::Zero(); Eigen::Vector3f UVPD[8]; VEUV::Geometry::GetTrilinearPartialXYZDerivatives(NormPos.x(), NormPos.y(), NormPos.z(), UVPD); // Evaluate against all corners for (int32 i = 0; i < 2; i++) { for (int32 j = 0; j < 2; j++) { for (int32 k = 0; k < 2; k++) { int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k); Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent); Eigen::Vector2f UV(Region.SolvedUV[CornerIdx * 2 + 0], Region.SolvedUV[CornerIdx * 2 + 1]); Nabla_U += UV.x() * J_c; Nabla_V += UV.y() * J_c; } } } // Optional error data if (bCaptureError) { Errors[SampleIndex] = (Nabla_U.cross(Nabla_V) - Sample.Normal).squaredNorm(); } // Project onto tangent plane Nabla_U -= Sample.Normal * Nabla_U.dot(Sample.Normal); Nabla_V -= Sample.Normal * Nabla_V.dot(Sample.Normal); // Orthonormalize Eigen::Vector3f OrthT1 = Nabla_U.normalized(); Eigen::Vector3f OrthT2 = VEUV::Geometry::SafeOrthogonalize(OrthT1, Nabla_V, Sample.Normal); // TODO: Why the ratio, there was a reason float Ratio = 1.0f; Eigen::Vector3f U = std::sqrt(Ratio) * OrthT1; Eigen::Vector3f V = std::sqrt(Ratio) * OrthT2; // Flip if needed if (U.cross(V).dot(Sample.Normal) < 0.0f) { V = -V; } VEUV::FSparseResidualRowControl& Control = Controls[SampleIndex]; // Get rows VEUV::FSparseResidualRow& R9Ax = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 0]; VEUV::FSparseResidualRow& R9Ay = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 1]; VEUV::FSparseResidualRow& R9Az = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 2]; VEUV::FSparseResidualRow& R9Bx = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 3]; VEUV::FSparseResidualRow& R9By = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 4]; VEUV::FSparseResidualRow& R9Bz = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 5]; // R9ab targets are the normals R9Ax.Target = Ratio * Sample.Normal.x(); R9Ay.Target = Ratio * Sample.Normal.y(); R9Az.Target = Ratio * Sample.Normal.z(); R9Bx.Target = Ratio * Sample.Normal.x(); R9By.Target = Ratio * Sample.Normal.y(); R9Bz.Target = Ratio * Sample.Normal.z(); int32 IndexOffset = 0; // Accumulate all unknowns for (int32 i = 0; i < 2; i++) { for (int32 j = 0; j < 2; j++) { for (int32 k = 0; k < 2; k++) { int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k); Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent); Eigen::Vector3f JxVc = J_c.cross(V); Eigen::Vector3f UxJc = U.cross(J_c); LocalSolve.SparseResiduals.Indices[Control.InfluenceOffset + IndexOffset] = CornerIdx; LocalSolve.SparseResiduals.JacobianResiduals[R9Ax.JacobianResidualOffset + IndexOffset * 2 + 0] = JxVc.x(); LocalSolve.SparseResiduals.JacobianResiduals[R9Ax.JacobianResidualOffset + IndexOffset * 2 + 1] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9Ay.JacobianResidualOffset + IndexOffset * 2 + 0] = JxVc.y(); LocalSolve.SparseResiduals.JacobianResiduals[R9Ay.JacobianResidualOffset + IndexOffset * 2 + 1] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9Az.JacobianResidualOffset + IndexOffset * 2 + 0] = JxVc.z(); LocalSolve.SparseResiduals.JacobianResiduals[R9Az.JacobianResidualOffset + IndexOffset * 2 + 1] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9Bx.JacobianResidualOffset + IndexOffset * 2 + 0] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9Bx.JacobianResidualOffset + IndexOffset * 2 + 1] = UxJc.x(); LocalSolve.SparseResiduals.JacobianResiduals[R9By.JacobianResidualOffset + IndexOffset * 2 + 0] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9By.JacobianResidualOffset + IndexOffset * 2 + 1] = UxJc.y(); LocalSolve.SparseResiduals.JacobianResiduals[R9Bz.JacobianResidualOffset + IndexOffset * 2 + 0] = 0; LocalSolve.SparseResiduals.JacobianResiduals[R9Bz.JacobianResidualOffset + IndexOffset * 2 + 1] = UxJc.z(); IndexOffset++; } } } check(IndexOffset == Control.InfluenceCount); })
1063 Вызывает SortArray(LocalSolve.SparseResiduals)
1065 Объявляет — float ErrorSum = 0.0f;
1066 Перебор — for (float Error : Errors)
1068   Обновляет ErrorSum операцией += с Error
1071 Возвращает ErrorSum
```

<a id="sym-352549"></a>

## ComputeSampleResidual9::__anon350901a20502

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 951 · function

```
ComputeSampleResidual9::__anon350901a20502(int32 SampleIndex)
```

Лямбда AST · строки 951–1060

```
950 Захват лямбды — [&]
952 Объявляет — const VEUV::FSampleData& Sample = Voxel.Samples[AreaSamples[SampleIndex]];
954 Объявляет — Eigen::Vector3f NormPos = (Sample.Position - Voxel.LogicalMin).cwiseQuotient(VoxelExtent);
956 Объявляет — Eigen::Vector3f Nabla_U = Eigen::Vector3f::Zero();
957 Объявляет — Eigen::Vector3f Nabla_V = Eigen::Vector3f::Zero();
959 Объявляет — Eigen::Vector3f UVPD[8];
960 Вызывает VEUV::Geometry::GetTrilinearPartialXYZDerivatives(NormPos.x(), NormPos.y(), NormPos.z(), UVPD)
963 Цикл — for (int32 i = 0; i < 2; i++)
965   Цикл — for (int32 j = 0; j < 2; j++)
967     Цикл — for (int32 k = 0; k < 2; k++)
969       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
971       Объявляет — Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent);
973       Объявляет — Eigen::Vector2f UV(Region.SolvedUV[CornerIdx * 2 + 0], Region.SolvedUV[CornerIdx * 2 + 1]);
974       Обновляет Nabla_U операцией += с UV.x() * J_c
975       Обновляет Nabla_V операцией += с UV.y() * J_c
981 Если (bCaptureError)
983   Записывает в Errors[SampleIndex] значение (Nabla_U.cross(Nabla_V) - Sample.Normal).squaredNorm()
987 Обновляет Nabla_U операцией -= с Sample.Normal * Nabla_U.dot(Sample.Normal)
988 Обновляет Nabla_V операцией -= с Sample.Normal * Nabla_V.dot(Sample.Normal)
991 Объявляет — Eigen::Vector3f OrthT1 = Nabla_U.normalized();
992 Объявляет — Eigen::Vector3f OrthT2 = VEUV::Geometry::SafeOrthogonalize(OrthT1, Nabla_V, Sample.Normal);
995 Объявляет — float Ratio = 1.0f;
996 Объявляет — Eigen::Vector3f U = std::sqrt(Ratio) * OrthT1;
997 Объявляет — Eigen::Vector3f V = std::sqrt(Ratio) * OrthT2;
1000 Если (U.cross(V).dot(Sample.Normal) < 0.0f)
1002   Записывает в V значение -V
1005 Объявляет — VEUV::FSparseResidualRowControl& Control = Controls[SampleIndex];
1008 Объявляет — VEUV::FSparseResidualRow& R9Ax = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 0];
1009 Объявляет — VEUV::FSparseResidualRow& R9Ay = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 1];
1010 Объявляет — VEUV::FSparseResidualRow& R9Az = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 2];
1011 Объявляет — VEUV::FSparseResidualRow& R9Bx = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 3];
1012 Объявляет — VEUV::FSparseResidualRow& R9By = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 4];
1013 Объявляет — VEUV::FSparseResidualRow& R9Bz = LocalSolve.SparseResiduals.Rows[Control.RowOffset + 5];
1016 Записывает в R9Ax.Target значение Ratio * Sample.Normal.x()
1017 Записывает в R9Ay.Target значение Ratio * Sample.Normal.y()
1018 Записывает в R9Az.Target значение Ratio * Sample.Normal.z()
1019 Записывает в R9Bx.Target значение Ratio * Sample.Normal.x()
1020 Записывает в R9By.Target значение Ratio * Sample.Normal.y()
1021 Записывает в R9Bz.Target значение Ratio * Sample.Normal.z()
1023 Объявляет — int32 IndexOffset = 0;
1026 Цикл — for (int32 i = 0; i < 2; i++)
1028   Цикл — for (int32 j = 0; j < 2; j++)
1030     Цикл — for (int32 k = 0; k < 2; k++)
1032       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
1034       Объявляет — Eigen::Vector3f J_c = UVPD[i * 4 + j * 2 + k].cwiseQuotient(VoxelExtent);
1035       Объявляет — Eigen::Vector3f JxVc = J_c.cross(V);
1036       Объявляет — Eigen::Vector3f UxJc = U.cross(J_c);
1038       Записывает в LocalSolve.SparseResiduals.Indices[Control.InfluenceOffset + IndexOffset] значение CornerIdx
1040       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Ax.JacobianResidualOffset + IndexOffset * 2 + 0] значение JxVc.x()
1041       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Ax.JacobianResidualOffset + IndexOffset * 2 + 1] значение 0
1042       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Ay.JacobianResidualOffset + IndexOffset * 2 + 0] значение JxVc.y()
1043       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Ay.JacobianResidualOffset + IndexOffset * 2 + 1] значение 0
1044       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Az.JacobianResidualOffset + IndexOffset * 2 + 0] значение JxVc.z()
1045       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Az.JacobianResidualOffset + IndexOffset * 2 + 1] значение 0
1047       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Bx.JacobianResidualOffset + IndexOffset * 2 + 0] значение 0
1048       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Bx.JacobianResidualOffset + IndexOffset * 2 + 1] значение UxJc.x()
1049       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9By.JacobianResidualOffset + IndexOffset * 2 + 0] значение 0
1050       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9By.JacobianResidualOffset + IndexOffset * 2 + 1] значение UxJc.y()
1051       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Bz.JacobianResidualOffset + IndexOffset * 2 + 0] значение 0
1052       Записывает в LocalSolve.SparseResiduals.JacobianResiduals[R9Bz.JacobianResidualOffset + IndexOffset * 2 + 1] значение UxJc.z()
1054       Операция — IndexOffset++
1059 Вызывает check(IndexOffset == Control.InfluenceCount)
```

<a id="sym-352550"></a>

## CreateCornerMappings

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1074 · function

```
void CreateCornerMappings(const VEUV::FVoxelGrid & Grid,const TSet<int32> & SolvedCornerIndices,VEUV::FLocalSolveContext & LocalSolve,const VEUV::FVoxelData & Voxel)
```

AST · строки 1074–1101

```
1081 Цикл — for (int32 i = 0; i < 2; i++)
1083   Цикл — for (int32 j = 0; j < 2; j++)
1085     Цикл — for (int32 k = 0; k < 2; k++)
1087       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
1088       Если (LocalSolve.CornerStates.Contains(CornerIdx))
1090         Переходит к следующей итерации — continue;
1094       Объявляет — VEUV::FLocalCornerState State;
1095       Записывает в State.bSolved значение SolvedCornerIndices.Contains(CornerIdx)
1096       Записывает в State.Mapping значение State.bSolved ? CornerIdx : LocalSolve.LocalCornerCount++
1097       Вызывает LocalSolve.CornerStates.Add(CornerIdx, State)
```

<a id="sym-352551"></a>

## MarkCornersAsSolved

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1103 · function

```
void MarkCornersAsSolved(const VEUV::FVoxelGrid & Grid,TSet<int32> & SolvedCornerIndices,const VEUV::FVoxelData & Voxel)
```

AST · строки 1103–1119

```
1109 Цикл — for (int32 i = 0; i < 2; i++)
1111   Цикл — for (int32 j = 0; j < 2; j++)
1113     Цикл — for (int32 k = 0; k < 2; k++)
1115       Вызывает SolvedCornerIndices.Add(Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k))
```

<a id="sym-352552"></a>

## HasAnyUnsolvedCorners

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1121 · function

```
bool HasAnyUnsolvedCorners(const VEUV::FVoxelGrid & Grid,const VEUV::FLocalSolveContext & LocalSolve,const VEUV::FVoxelData & Voxel)
```

AST · строки 1121–1143

```
1126 Цикл — for (int32 i = 0; i < 2; i++)
1128   Цикл — for (int32 j = 0; j < 2; j++)
1130     Цикл — for (int32 k = 0; k < 2; k++)
1132       Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
1133       Объявляет — const VEUV::FLocalCornerState* State = LocalSolve.CornerStates.Find(CornerIdx);
1134       Если (State && !State->bSolved)
1136         Возвращает true
1142 Возвращает false
```

<a id="sym-352553"></a>

## SolveLLSLocal

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1145 · function

```
void SolveLLSLocal(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,TSet<int32> & SolvedCornerIndices,const VEUV::FVoxelData & Voxel,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1145–1259

```
1152 Объявляет — VEUV::FLocalSolveContext LocalSolve;
1155 Объявляет — int32 NeighbourhoodSamples = 0;
1156 Цикл — for (int32 z = -1; z < 2; z++)
1158   Цикл — for (int32 y = -1; y < 2; y++)
1160     Цикл — for (int32 x = -1; x < 2; x++)
1162       Объявляет — Eigen::Vector3i ID = Voxel.ID + Eigen::Vector3i(x, y, z);
1165       Если ((ID.array() < 0).any() || ID.x() >= Grid.VoxelCount.X || ID.y() >= Grid.VoxelCount.Y || ID.z() >= Grid.VoxelCount.Z)
1170         Переходит к следующей итерации — continue;
1174       Если (const int32* IdxPtr = Grid.VoxelIndexMap.Find(FIntVector(ID.x(), ID.y(), ID.z())))
1176         Обновляет NeighbourhoodSamples операцией += с Grid.Voxels[*IdxPtr].Samples.Num()
1183 Вызывает LocalSolve.SparseResiduals.Preallocate(NeighbourhoodSamples, 8, 6)
1185 Объявляет — float ErrorSum = 0;
1188 Цикл — for (int32 z = -1; z < 2; z++)
1190   Цикл — for (int32 y = -1; y < 2; y++)
1192     Цикл — for (int32 x = -1; x < 2; x++)
1194       Объявляет — Eigen::Vector3i NeighbourID = Voxel.ID + Eigen::Vector3i(x, y, z);
1197       Если ((NeighbourID.array() < 0).any() || NeighbourID.x() >= Grid.VoxelCount.X || NeighbourID.y() >= Grid.VoxelCount.Y || NeighbourID.z() >= Grid.VoxelCount.Z)
1202         Переходит к следующей итерации — continue;
1206       Объявляет — const int32* IdxPtr = Grid.VoxelIndexMap.Find(FIntVector(NeighbourID.x(), NeighbourID.y(), NeighbourID.z()));
1207       Вызывает check(IdxPtr)
1210       Объявляет — const VEUV::FVoxelData& Neighbour = Grid.Voxels[*IdxPtr];
1211       Вызывает CreateCornerMappings(Grid, SolvedCornerIndices, LocalSolve, Neighbour)
1214       Если (!HasAnyUnsolvedCorners(Grid, LocalSolve, Neighbour))
1216         Переходит к следующей итерации — continue;
1220       Обновляет ErrorSum операцией += с ComputeSampleResidual78(Grid, Region, LocalSolve, Neighbour, Capture.IsValid())
1225 Если (Capture)
1227   Вызывает Capture->R78ErrorHistory.Add(ErrorSum)
1231 Если (LocalSolve.LocalCornerCount > 0)
1233   Если (!LocalSolve.SparseResiduals.Rows.IsEmpty())
1236     Объявляет — FResidualMatrix Matrix = CreateResidualMatrix(LocalSolve.LocalCornerCount);
1237     Вызывает MultiplyLocalResidualsWithGlobalScatter(LocalSolve.SparseResiduals, 0, Matrix)
1240     Объявляет — Eigen::VectorXf LocalSolution = SolveFromResidualsInPlace(Grid, Region, LocalSolve, Matrix, LocalSolve.LocalCornerCount);
1243     Перебор — for (auto&& [GlobalIdx, State] : LocalSolve.CornerStates)
1245       Если (!State.bSolved)
1247         Записывает в Region.SolvedUV[GlobalIdx * 2 + 0] значение LocalSolution[State.Mapping * 2 + 0]
1248         Записывает в Region.SolvedUV[GlobalIdx * 2 + 1] значение LocalSolution[State.Mapping * 2 + 1]
1254   Вызывает MarkCornersAsSolved(Grid, SolvedCornerIndices, Voxel)
1258 Вызывает Region.VoxelIndices.Add(*Grid.VoxelIndexMap.Find(FIntVector(Voxel.ID.x(), Voxel.ID.y(), Voxel.ID.z())))
```

<a id="sym-352554"></a>

## SeedCorner

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1261 · function

```
void SeedCorner(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,TSet<int32> & SolvedCornerIndices,VEUV::FVoxelData & Voxel,int32 X,int32 Y,int32 Z,const Eigen::Vector2f & UV)
```

AST · строки 1261–1274

```
1270 Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + X, Voxel.ID.y() + Y, Voxel.ID.z() + Z);
1271 Записывает в Region.SolvedUV[CornerIdx * 2 + 0] значение UV.x()
1272 Записывает в Region.SolvedUV[CornerIdx * 2 + 1] значение UV.y()
1273 Вызывает SolvedCornerIndices.Add(CornerIdx)
```

<a id="sym-352555"></a>

## SetAndSolveSeedVoxel

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1276 · function

```
void SetAndSolveSeedVoxel(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,TSet<int32> & SolvedCornerIndices,VEUV::FChartTraversalContext & Flood,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1276–1311

```
1283 Объявляет — int32 Candidate = 0;
1284 Объявляет — int32 CandidateSamples = 0;
1287 Цикл — for (int32 I = 0; I < Grid.Voxels.Num(); I++)
1289   Если (Grid.Voxels[I].Samples.Num() > CandidateSamples)
1291     Записывает в CandidateSamples значение Grid.Voxels[I].Samples.Num()
1292     Записывает в Candidate значение I
1297 Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[Candidate];
1298 Записывает в Grid.SeedVoxelIndex значение Candidate
1302 Вызывает SeedCorner(Grid, Region, SolvedCornerIndices, Voxel, 0, 0, 0, Eigen::Vector2f(0, 0))
1303 Вызывает SeedCorner(Grid, Region, SolvedCornerIndices, Voxel, 1, 0, 0, Eigen::Vector2f(1, 0))
1306 Вызывает SolveLLSLocal(Grid, Region, SolvedCornerIndices, Voxel, Capture)
1309 Записывает в Voxel.bVisited значение true
1310 Вызывает Flood.Visited.Add(Candidate)
```

<a id="sym-352556"></a>

## VEUV::FSolver::SolveContinuousField78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1313 · function

```
void VEUV::FSolver::SolveContinuousField78(FVoxelGrid & Grid,FSolveRegion & Region,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

Границы Ctags · строки 1313–1346

```
1315 Объявляет — FChartTraversalContext Flood;
1318 Записывает в Region.SolvedUV значение Eigen::VectorXf::Zero(Grid.CornerAllocator * 2)
1321 Объявляет — TSet<int32> SolvedCornerIndices;
1322 Вызывает SetAndSolveSeedVoxel(Grid, Region, SolvedCornerIndices, Flood, Capture)
1325 Цикл с условием — while (Flood.Visited.Num() + Flood.Skipped.Num() < Grid.Voxels.Num())
1327   Объявляет — FTraversalInfo Info = FCharting::TraverseLowestCut(Grid, Flood);
1328   Если (Info.From == INDEX_NONE)
1331     Записывает в Info.To значение FCharting::FirstUnvisited(Grid, Flood)
1332     Если (Info.To == INDEX_NONE)
1334       Выходит из ближайшего цикла или switch — break;
1339   Объявляет — FVoxelData& ToVoxel = Grid.Voxels[Info.To];
1340   Вызывает SolveLLSLocal(Grid, Region, SolvedCornerIndices, ToVoxel, Capture)
1343   Записывает в ToVoxel.bVisited значение true
1344   Вызывает Flood.Visited.Add(Info.To)
```

<a id="sym-352557"></a>

## SetSeedVoxel

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1348 · function

```
void SetSeedVoxel(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,TSet<int32> & SolvedCornerIndices)
```

AST · строки 1348–1371

```
1350 Объявляет — int32 Candidate = 0;
1351 Объявляет — int32 CandidateSamples = 0;
1354 Цикл — for (int32 i = 0; i < Grid.Voxels.Num(); i++)
1356   Если (Grid.Voxels[i].Samples.Num() > CandidateSamples)
1358     Записывает в CandidateSamples значение Grid.Voxels[i].Samples.Num()
1359     Записывает в Candidate значение i
1364 Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[Candidate];
1365 Записывает в Grid.SeedVoxelIndex значение Candidate
1369 Вызывает SeedCorner(Grid, Region, SolvedCornerIndices, Voxel, 0, 0, 0, Eigen::Vector2f(0, 0))
1370 Вызывает SeedCorner(Grid, Region, SolvedCornerIndices, Voxel, 1, 0, 0, Eigen::Vector2f(1, 0))
```

<a id="sym-352558"></a>

## VEUV::FSolver::SolveContinuousDenseField78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1373 · function

```
void VEUV::FSolver::SolveContinuousDenseField78(FVoxelGrid & Grid,FSolveRegion & Region,const TSharedPtr<FDebugCapture> & Capture)
```

Границы Ctags · строки 1373–1458

```
1376 Записывает в Region.SolvedUV значение Eigen::VectorXf::Zero(Grid.CornerAllocator * 2)
1379 Объявляет — TSet<int32> SolvedCornerIndices;
1380 Вызывает SetSeedVoxel(Grid, Region, SolvedCornerIndices)
1382 Объявляет — TArray<int32> CornerMappings;
1383 Вызывает CornerMappings.Init(INDEX_NONE, Grid.CornerAllocator)
1386 Объявляет — int32 UnknownCount = 0;
1387 Цикл — for (int32 i = 0; i < Grid.CornerAllocator; i++)
1389   Если (!SolvedCornerIndices.Contains(i))
1391     Записывает в CornerMappings[i] значение UnknownCount++
1395 Объявляет — FLocalSolveContext LocalSolve;
1396 Записывает в LocalSolve.LocalCornerCount значение UnknownCount
1399 Цикл — for (int32 i = 0; i < Grid.CornerAllocator; i++)
1401   Объявляет — FLocalCornerState State;
1402   Записывает в State.bSolved значение SolvedCornerIndices.Contains(i)
1403   Записывает в State.Mapping значение State.bSolved ? i : CornerMappings[i]
1404   Вызывает LocalSolve.CornerStates.Add(i, State)
1408 Объявляет — int32 TotalSamples = 0;
1409 Перебор — for (const FVoxelData& Voxel : Grid.Voxels)
1411   Обновляет TotalSamples операцией += с Voxel.Samples.Num()
1415 Вызывает LocalSolve.SparseResiduals.Preallocate(TotalSamples, 8, 6)
1418 Объявляет — float ErrorSum = 0;
1419 Цикл — for (int32 i = 0; i < Grid.Voxels.Num(); i++)
1421   Объявляет — FVoxelData& Voxel = Grid.Voxels[i];
1423   Если (!Voxel.Samples.IsEmpty())
1425     Обновляет ErrorSum операцией += с ComputeSampleResidual78(Grid, Region, LocalSolve, Voxel, Capture.IsValid())
1426     Вызывает Region.VoxelIndices.Add(i)
1431 Если (Capture)
1433   Вызывает Capture->R78ErrorHistory.Add(ErrorSum)
1437 Если (!UnknownCount || LocalSolve.SparseResiduals.Rows.IsEmpty())
1439   Завершает вызов без значения
1443 Объявляет — FResidualMatrix Matrix = CreateResidualMatrix(UnknownCount);
1444 Вызывает MultiplyLocalResidualsWithGlobalScatter(LocalSolve.SparseResiduals, 0, Matrix)
1447 Объявляет — Eigen::VectorXf Solution = SolveFromResidualsInPlace(Grid, Region, LocalSolve, Matrix, UnknownCount);
1450 Перебор — for (auto&& [GlobalIdx, State] : LocalSolve.CornerStates)
1452   Если (!State.bSolved)
1454     Записывает в Region.SolvedUV[GlobalIdx * 2 + 0] значение Solution[State.Mapping * 2 + 0]
1455     Записывает в Region.SolvedUV[GlobalIdx * 2 + 1] значение Solution[State.Mapping * 2 + 1]
```

<a id="sym-352559"></a>

## SolveGlobalFieldHessianR9AB

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1460 · function

```
void SolveGlobalFieldHessianR9AB(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,int32 Iterations,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1460–1548

```
1462 Объявляет — VEUV::FLocalSolveContext LocalSolve;
1463 Записывает в LocalSolve.LocalCornerCount значение Grid.CornerAllocator
1466 Объявляет — int32 TotalSamples = 0;
1467 Перебор — for (int32 Idx : Region.VoxelIndices)
1469   Обновляет TotalSamples операцией += с Grid.Voxels[Idx].Samples.Num()
1473 Вызывает LocalSolve.SparseResiduals.Preallocate(TotalSamples * 2, 8, 6)
1477 Перебор — for (int32 Idx : Region.VoxelIndices)
1479   Вызывает ComputeSampleResidual78(Grid, Region, LocalSolve, Grid.Voxels[Idx], false)
1483 Объявляет — FResidualMatrix M_R78 = CreateResidualMatrix(LocalSolve.LocalCornerCount);
1484 Вызывает MultiplyLocalResidualsWithGlobalScatter(LocalSolve.SparseResiduals, 0, M_R78)
1487 Объявляет — float TraceR78 = M_R78.Hessian.trace();
1490 Объявляет — VEUV::FSparseResidualArray::FSnapshot Snapshot = LocalSolve.SparseResiduals.Snapshot();
1493 Объявляет — VEUV::Schedulers::FAdam Scheduler;
1494 Вызывает Scheduler.Init(LocalSolve.LocalCornerCount * 2)
1496 Цикл — for (int32 Iteration = 0; Iteration < Iterations; Iteration++)
1498   Вызывает LocalSolve.SparseResiduals.Restore(Snapshot)
1501   Объявляет — float ErrorSum = 0;
1502   Перебор — for (int32 Idx : Region.VoxelIndices)
1504     Обновляет ErrorSum операцией += с ComputeSampleResidual9(Grid, Region, LocalSolve, Grid.Voxels[Idx], Capture.IsValid())
1508   Если (Capture)
1510     Вызывает Capture->R9ErrorHistory.Add(ErrorSum)
1514   Объявляет — FResidualMatrix M_R9ab = CreateResidualMatrix(LocalSolve.LocalCornerCount);
1515   Вызывает MultiplyLocalResidualsWithGlobalScatter(LocalSolve.SparseResiduals, Snapshot.ControlsCount, M_R9ab)
1518   Объявляет — float TraceR9ab = M_R9ab.Hessian.trace();
1519   Если (TraceR9ab < FLT_EPSILON)
1521     Записывает в TraceR9ab значение 1
1525   Объявляет — float TraceLambda = (TraceR78 / TraceR9ab) * Grid.Config.Solver.GlobalSolveR9abRegAlpha;
1528   Объявляет — FResidualMatrix M_Combined;
1529   Записывает в M_Combined.Hessian значение M_R78.Hessian + M_R9ab.Hessian * TraceLambda
1530   Записывает в M_Combined.G значение M_R78.G + M_R9ab.G * TraceLambda
1533   Вызывает RegularizeHessianInPlace(Grid, Region, LocalSolve, M_Combined, LocalSolve.LocalCornerCount)
1536   Объявляет — Eigen::VectorXf Gradient = M_Combined.Hessian * Region.SolvedUV - M_Combined.G;
1539   Если (Capture)
1541     Вызывает Capture->R9GradNormHistory.Add(Gradient.norm())
1545   Объявляет — Eigen::VectorXf Delta = Scheduler.Step(Gradient, Grid.Config.Solver.GlobalSolveLR);
1546   Обновляет Region.SolvedUV операцией -= с Delta
```

<a id="sym-352560"></a>

## AddSnapshot

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1550 · function

```
void AddSnapshot(const VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,const VEUV::FEigenMesh & Mesh,const FString & Name,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1550–1595

```
1552 Объявляет — VEUV::FDebugCapture::FGeometrySnapshot& Snapshot = Capture->Snapshots.Emplace_GetRef();
1553 Записывает в Snapshot.Name значение Name
1556 Перебор — for (Eigen::Vector3i Face : Mesh.Faces)
1558   Вызывает Snapshot.Faces.Add(FInt32Vector3(Face.x(), Face.y(), Face.z()))
1562 Вызывает Snapshot.VertexUVs.SetNumUninitialized(Mesh.Vertices.Num())
1563 Вызывает ParallelFor(Mesh.Vertices.Num(), [&](int32 i) { Eigen::Vector2f UV = Grid.SampleUV(Region.SolvedUV, Mesh.Vertices[i]); Snapshot.VertexUVs[i] = FVector2f(UV.x(), UV.y()); })
1570 Если (Snapshot.VertexUVs.Num() > 0)
1572   Объявляет — FVector2f Min(FLT_MAX, FLT_MAX);
1573   Объявляет — FVector2f Max(-FLT_MAX, -FLT_MAX);
1575   Перебор — for (const FVector2f& UV : Snapshot.VertexUVs)
1577     Записывает в Min.X значение FMath::Min(Min.X, UV.X)
1578     Записывает в Min.Y значение FMath::Min(Min.Y, UV.Y)
1579     Записывает в Max.X значение FMath::Max(Max.X, UV.X)
1580     Записывает в Max.Y значение FMath::Max(Max.Y, UV.Y)
1583   Объявляет — FVector2f Extent = Max - Min;
1584   Объявляет — FVector2f InvExtent( Extent.X > FLT_EPSILON ? 1.0f / Extent.X : 0.0f, Extent.Y > FLT_EPSILON ? 1.0f / Extent.Y : 0.0f );
1590   Вызывает ParallelFor(Snapshot.VertexUVs.Num(), [&](int32 i) { Snapshot.VertexUVs[i] = (Snapshot.VertexUVs[i] - Min) * InvExtent; })
```

<a id="sym-352561"></a>

## AddSnapshot::__anon350901a20602

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1564 · function

```
AddSnapshot::__anon350901a20602(int32 i)
```

Лямбда AST · строки 1564–1567

```
1563 Захват лямбды — [&]
1565 Объявляет — Eigen::Vector2f UV = Grid.SampleUV(Region.SolvedUV, Mesh.Vertices[i]);
1566 Записывает в Snapshot.VertexUVs[i] значение FVector2f(UV.x(), UV.y())
```

<a id="sym-352562"></a>

## AddSnapshot::__anon350901a20702

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1591 · function

```
AddSnapshot::__anon350901a20702(int32 i)
```

Лямбда AST · строки 1591–1593

```
1590 Захват лямбды — [&]
1592 Записывает в Snapshot.VertexUVs[i] значение (Snapshot.VertexUVs[i] - Min) * InvExtent
```

<a id="sym-352563"></a>

## SolveGlobalFieldImplicitR10

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1597 · function

```
int32 SolveGlobalFieldImplicitR10(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,const VEUV::FEigenMesh & Mesh,int32 MaxIterations,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1597–1668

```
1599 Объявляет — TArray<FSampleResidualData> Samples;
1600 Вызывает CollectResidualSamples(Grid, Region, Samples)
1603 Объявляет — TArray<FImplicitGradients> Tasks;
1604 Вызывает Tasks.SetNum(FPlatformMisc::NumberOfCores())
1607 Перебор — for (FImplicitGradients& Task : Tasks)
1609   Записывает в Task.G_R78 значение Eigen::VectorXf::Zero(Region.SolvedUV.size())
1610   Записывает в Task.G_R10 значение Eigen::VectorXf::Zero(Region.SolvedUV.size())
1613 Объявляет — VEUV::Schedulers::FAdam Scheduler;
1614 Вызывает Scheduler.Init(Grid.CornerAllocator * 2)
1617 Объявляет — VEUV::Schedulers::FNormSlopeCondition StopCondition;
1618 Записывает в StopCondition.Threshold значение 0.01f
1621 Объявляет — FImplicitGradientConfig Config;
1622 Записывает в Config.bWithR10 значение true
1625 Объявляет — int32 WarmupIterations = MaxIterations / 5;
1627 Цикл — for (int32 Iteration = 0; Iteration < MaxIterations; Iteration++)
1629   Объявляет — FImplicitGradients ImplicitGradients = ImplicitGradientResidualR78_R9ab_R10( Grid, Region, Samples, Tasks, Config );
1635   Записывает в ImplicitGradients.T_R10 значение ImplicitGradients.T_R10 < FLT_EPSILON ? 1.0f : ImplicitGradients.T_R10
1638   Объявляет — float TraceR10Lambda = (ImplicitGradients.T_R78 / ImplicitGradients.T_R10 ) * Grid.Config.Solver.GlobalSolveR10RegAlpha;
1641   Объявляет — Eigen::VectorXf Gradient = ImplicitGradients.G_R78 + ImplicitGradients.G_R10 * TraceR10Lambda;
1644   Вызывает RegularizeGradientInPlace(Grid, Region, Gradient)
1647   Если (Capture)
1649     Вызывает Capture->R10GradNormHistory.Add(Gradient.norm())
1650     Если (Capture->bWithSnapshots)
1652       Вызывает AddSnapshot(Grid, Region, Mesh, FString::Printf(TEXT("R78-R10-%i"), Iteration), Capture)
1657   Объявляет — Eigen::VectorXf Delta = Scheduler.Step(Gradient, Grid.Config.Solver.GlobalSolveLR);
1658   Обновляет Region.SolvedUV операцией -= с Delta
1661   Если (Iteration > WarmupIterations && StopCondition.Step(Gradient.norm()))
1663     Возвращает Iteration + 1
1667 Возвращает MaxIterations
```

<a id="sym-352564"></a>

## SolveGlobalFieldImplicitR9AB

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1670 · function

```
int32 SolveGlobalFieldImplicitR9AB(VEUV::FVoxelGrid & Grid,VEUV::FSolveRegion & Region,VEUV::Schedulers::FAdam::FCoeffInvariantSnapshot & Snapshot,const VEUV::FEigenMesh & Mesh,int32 MaxIterations,bool bIsInitialSolve,bool bForceInjectivity,const TSharedPtr<VEUV::FDebugCapture> & Capture)
```

AST · строки 1670–1785

```
1682 Если (bIsInitialSolve && Grid.Config.Solver.bGlobalSolveEnableLinearPrecond)
1684   Вызывает SolveGlobalFieldHessianR9AB(Grid, Region, 1, Capture)
1688 Объявляет — TArray<FImplicitGradients> Tasks;
1689 Вызывает Tasks.SetNum(FPlatformMisc::NumberOfCores())
1692 Перебор — for (FImplicitGradients& Task : Tasks)
1694   Записывает в Task.G_R78 значение Eigen::VectorXf::Zero(Region.SolvedUV.size())
1695   Записывает в Task.G_R9ab значение Eigen::VectorXf::Zero(Region.SolvedUV.size())
1696   Записывает в Task.G_R10 значение Eigen::VectorXf::Zero(Region.SolvedUV.size())
1699 Объявляет — TArray<FSampleResidualData> Samples;
1700 Вызывает CollectResidualSamples(Grid, Region, Samples)
1703 Объявляет — VEUV::Schedulers::FAdam Scheduler;
1704 Вызывает Scheduler.Init(Grid.CornerAllocator * 2)
1707 Если (!bIsInitialSolve)
1709   Вызывает Scheduler.SetFromSnapshot(Snapshot)
1713 Объявляет — VEUV::Schedulers::FNormSlopeCondition StopCondition;
1714 Записывает в StopCondition.Threshold значение 0.01f
1717 Объявляет — int32 WarmupIterations = bIsInitialSolve ? MaxIterations / 5 : 0;
1720 Объявляет — FImplicitGradientConfig Config;
1721 Записывает в Config.bWithR9ab значение true
1722 Записывает в Config.bWithR10 значение Grid.Config.Solver.bEnableInjectiveTerm
1723 Записывает в Config.bR10HardConstraint значение bForceInjectivity
1724 Записывает в Config.bCaptureError значение Capture.IsValid()
1726 Объявляет — int32 Iteration = 0;
1727 Цикл — for (; Iteration < MaxIterations; Iteration++)
1729   Объявляет — FImplicitGradients ImplicitGradients = ImplicitGradientResidualR78_R9ab_R10( Grid, Region, Samples, Tasks, Config );
1735   Если (Capture)
1737     Вызывает Capture->R9ErrorHistory.Add(ImplicitGradients.SurfaceError)
1738     Если (Capture->bWithSnapshots)
1740       Вызывает AddSnapshot(Grid, Region, Mesh, FString::Printf(TEXT("R78-R9AB-R10-%i"), Iteration), Capture)
1745   Записывает в ImplicitGradients.T_R9ab значение ImplicitGradients.T_R9ab < FLT_EPSILON ? 1.0f : ImplicitGradients.T_R9ab
1746   Записывает в ImplicitGradients.T_R10 значение ImplicitGradients.T_R10 < FLT_EPSILON ? 1.0f : ImplicitGradients.T_R10
1749   Объявляет — float TraceR9Lambda = (ImplicitGradients.T_R78 / ImplicitGradients.T_R9ab) * Grid.Config.Solver.GlobalSolveR9abRegAlpha;
1750   Объявляет — float TraceR10Lambda = (ImplicitGradients.T_R78 / ImplicitGradients.T_R10 ) * Grid.Config.Solver.GlobalSolveR10RegAlpha;
1753   Объявляет — Eigen::VectorXf Gradient = ImplicitGradients.G_R78 + ImplicitGradients.G_R9ab * TraceR9Lambda + ImplicitGradients.G_R10 * TraceR10Lambda;
1759   Вызывает RegularizeGradientInPlace(Grid, Region, Gradient)
1762   Если (Capture)
1764     Вызывает Capture->R9GradNormHistory.Add(Gradient.norm())
1768   Объявляет — Eigen::VectorXf Delta = Scheduler.Step(Gradient, Grid.Config.Solver.GlobalSolveLR);
1769   Обновляет Region.SolvedUV операцией -= с Delta
1772   Если (Iteration > WarmupIterations && StopCondition.Step(ImplicitGradients.SurfaceError))
1774     Выходит из ближайшего цикла или switch — break;
1779 Если (bIsInitialSolve)
1781   Записывает в Snapshot значение Scheduler.GetSnapshot()
1784 Возвращает Iteration
```

<a id="sym-352565"></a>

## VEUV::FSolver::SolveGlobalFieldR10

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1787 · function

```
int32 VEUV::FSolver::SolveGlobalFieldR10(FVoxelGrid & Grid,FSolveRegion & Region,const FEigenMesh & Mesh,int32 MaxIterations,const TSharedPtr<FDebugCapture> & Capture)
```

Границы Ctags · строки 1787–1795

```
1789 Если (Grid.Config.Solver.bEnableInjectiveTerm)
1791   Возвращает SolveGlobalFieldImplicitR10(Grid, Region, Mesh, MaxIterations, Capture)
1794 Возвращает 0
```

<a id="sym-352566"></a>

## VEUV::FSolver::SolveGlobalFieldR9AB

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1797 · function

```
int32 VEUV::FSolver::SolveGlobalFieldR9AB(FVoxelGrid & Grid,FSolveRegion & Region,Schedulers::FAdam::FCoeffInvariantSnapshot & Snapshot,const VEUV::FEigenMesh & Mesh,int32 MaxIterations,bool bIsInitialSolve,bool bForceInjectivity,const TSharedPtr<FDebugCapture> & Capture)
```

Границы Ctags · строки 1797–1821

```
1812 Если (Grid.Config.Solver.bGlobalSolveGDFirstOrder)
1814   Возвращает SolveGlobalFieldImplicitR9AB(Grid, Region, Snapshot, Mesh, MaxIterations, bIsInitialSolve, bForceInjectivity, Capture)
1816 Иначе
1818   Вызывает SolveGlobalFieldHessianR9AB(Grid, Region, MaxIterations, Capture)
1819   Возвращает MaxIterations
```

<a id="sym-352567"></a>

## VEUV::FSolver::GetNormalization

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1823 · function

```
VEUV::FUVNormalization VEUV::FSolver::GetNormalization(const FVoxelGrid & Grid,FSolveRegion & Region)
```

Границы Ctags · строки 1823–1888

```
1825 Объявляет — FUVNormalization Out;
1827 Объявляет — int32 CornerCount = Region.SolvedUV.size() / 2;
1830 Вызывает Out.CornerMasks.SetNum(CornerCount, false)
1832 Перебор — for (int32 VoxelIdx : Region.VoxelIndices)
1834   Объявляет — const FVoxelData& Voxel = Grid.Voxels[VoxelIdx];
1835   Если (Voxel.Samples.IsEmpty())
1837     Переходит к следующей итерации — continue;
1841   Цикл — for (int32 i = 0; i < 2; i++)
1843     Цикл — for (int32 j = 0; j < 2; j++)
1845       Цикл — for (int32 k = 0; k < 2; k++)
1847         Объявляет — int32 CornerIdx = Grid.GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
1848         Если (CornerIdx != INDEX_NONE && CornerIdx < CornerCount)
1850           Записывает в Out.CornerMasks[CornerIdx] значение true
1857 Объявляет — float MinU = FLT_MAX, MaxU = -FLT_MAX;
1858 Объявляет — float MinV = FLT_MAX, MaxV = -FLT_MAX;
1861 Цикл — for (int32 i = 0; i < CornerCount; i++)
1863   Если (Out.CornerMasks[i])
1865     Записывает в MinU значение std::min(MinU, Region.SolvedUV[i * 2 + 0])
1866     Записывает в MaxU значение std::max(MaxU, Region.SolvedUV[i * 2 + 0])
1867     Записывает в MinV значение std::min(MinV, Region.SolvedUV[i * 2 + 1])
1868     Записывает в MaxV значение std::max(MaxV, Region.SolvedUV[i * 2 + 1])
1872 Объявляет — float RangeU = MaxU - MinU;
1873 Объявляет — float RangeV = MaxV - MinV;
1876 Если (RangeU < FLT_EPSILON || RangeV < FLT_EPSILON)
1878   Возвращает {}
1882 Объявляет — float MaxRange = FMath::Max(RangeU, RangeV);
1884 Записывает в Out.MinU значение MinU
1885 Записывает в Out.MinV значение MinV
1886 Записывает в Out.UniformScale значение MaxRange
1887 Возвращает Out
```

<a id="sym-352568"></a>

## VEUV::FSolver::Normalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.cpp, строка 1890 · function

```
void VEUV::FSolver::Normalize(const FVoxelGrid & Grid,FSolveRegion & Region)
```

Границы Ctags · строки 1890–1915

```
1892 Объявляет — FUVNormalization Norm = GetNormalization(Grid, Region);
1896 Если (Norm.CornerMasks.Num() == 0)
1898   Завершает вызов без значения
1902 Цикл — for (int32 i = 0; i < Region.SolvedUV.size() / 2; i++)
1904   Если (Norm.CornerMasks[i])
1906     Записывает в Region.SolvedUV[i * 2 + 0] значение (Region.SolvedUV[i * 2 + 0] - Norm.MinU) / Norm.UniformScale
1907     Записывает в Region.SolvedUV[i * 2 + 1] значение (Region.SolvedUV[i * 2 + 1] - Norm.MinV) / Norm.UniformScale
1909   Иначе
1911     Записывает в Region.SolvedUV[i * 2 + 0] значение 0.0f
1912     Записывает в Region.SolvedUV[i * 2 + 1] значение 0.0f
```

<a id="sym-352569"></a>

## VEUV::FSparseResidualArray::Snapshot

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 43 · function

```
FSnapshot VEUV::FSparseResidualArray::Snapshot() const
```

AST · строки 43–46

```
45 Возвращает { ControlOffset, RowOffset, JacobianOffset, IndexOffset }
```

<a id="sym-352570"></a>

## VEUV::FSparseResidualArray::Restore

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 48 · function

```
void VEUV::FSparseResidualArray::Restore(const FSnapshot & Snapshot)
```

AST · строки 48–54

```
50 Записывает в ControlOffset значение Snapshot.ControlsCount
51 Записывает в RowOffset значение Snapshot.RowsCount
52 Записывает в JacobianOffset значение Snapshot.JacobiansCount
53 Записывает в IndexOffset значение Snapshot.IndicesCount
```

<a id="sym-352571"></a>

## VEUV::FSparseResidualArray::Preallocate

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 56 · function

```
void VEUV::FSparseResidualArray::Preallocate(int32 NumControls,int32 MaxInfluencesPerControl,int32 RowsPerControl)
```

AST · строки 56–77

```
58 Если (int32 Num = ControlOffset + NumControls; Num > Controls.Num())
60   Вызывает Controls.SetNumUninitialized(Num)
63 Если (int32 Num = RowOffset + NumControls * RowsPerControl; Num > Rows.Num())
65   Вызывает Rows.SetNumUninitialized(Num)
68 Если (int32 Num = IndexOffset + NumControls * MaxInfluencesPerControl; Num > Indices.Num())
70   Вызывает Indices.SetNumUninitialized(Num)
73 Если (int32 Num = JacobianOffset + NumControls * MaxInfluencesPerControl * RowsPerControl * 2; Num > JacobianResiduals.Num())
75   Вызывает JacobianResiduals.SetNumUninitialized(Num)
```

<a id="sym-352572"></a>

## VEUV::FUVNormalization::Transform

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 124 · function

```
Eigen::Vector2f VEUV::FUVNormalization::Transform(const Eigen::Vector2f & UV) const
```

AST · строки 124–130

```
126 Возвращает Eigen::Vector2f( (UV.x() - MinU) / UniformScale, (UV.y() - MinV) / UniformScale )
```

<a id="sym-352573"></a>

## VEUV::FSolver::SolveContinuousField78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 149 · prototype

```
void VEUV::FSolver::SolveContinuousField78(FVoxelGrid & Grid,FSolveRegion & Region,const TSharedPtr<FDebugCapture> & Capture)
```

Комментарий исходника

```
Solve the continuous parameterization with the R78 residuals.
Progressively seeds one voxel then solves each subsequent voxel against
already-pinned neighbours in a 3x3x3 neighbourhood LLS.
@param Grid Parent grid
@param Region Region to solve for
@param Capture Optional, debug capture
```

<a id="sym-352574"></a>

## VEUV::FSolver::SolveContinuousDenseField78

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 162 · prototype

```
void VEUV::FSolver::SolveContinuousDenseField78(FVoxelGrid & Grid,FSolveRegion & Region,const TSharedPtr<FDebugCapture> & Capture)
```

[Разбор связанной реализации](symbols-0353.md#sym-352558)

Комментарий исходника

```
Solve the continuous parameterization with the R78 residuals.
Globally solves voxels against initial seed set, instead of 3x3x3 LLS.
@param Grid Parent grid
@param Region Region to solve for
@param Capture Optional, debug capture
```

<a id="sym-352575"></a>

## VEUV::FSolver::SolveGlobalFieldR10

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 176 · prototype

```
int32 VEUV::FSolver::SolveGlobalFieldR10(FVoxelGrid & Grid,FSolveRegion & Region,const FEigenMesh & Mesh,int32 MaxIterations,const TSharedPtr<FDebugCapture> & Capture)
```

[Разбор связанной реализации](symbols-0353.md#sym-352565)

Комментарий исходника

```
Solve the global parameterization with the R10 residuals
? Internally this computes R78 on top of R10
@param Grid Parent grid
@param Region Region to solve for
@param MaxIterations Maximum number of iterations
@param Capture Optional, debug capture
```

<a id="sym-352576"></a>

## VEUV::FSolver::SolveGlobalFieldR9AB

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 192 · prototype

```
int32 VEUV::FSolver::SolveGlobalFieldR9AB(FVoxelGrid & Grid,FSolveRegion & Region,Schedulers::FAdam::FCoeffInvariantSnapshot & Snapshot,const VEUV::FEigenMesh & Mesh,int32 MaxIterations,bool bIsInitialSolve,bool bForceInjectivity,const TSharedPtr<FDebugCapture> & Capture)
```

[Разбор связанной реализации](symbols-0353.md#sym-352566)

Комментарий исходника

```
Solve the global parameterization with the R9 residuals
? Internally this computes R78 on top of R9
@param Grid Parent grid
@param Region Region to solve for
@param MaxIterations Maximum number of iterations
@param Capture Optional, debug capture
```

<a id="sym-352577"></a>

## VEUV::FSolver::GetNormalization

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 208 · prototype

```
FUVNormalization VEUV::FSolver::GetNormalization(const FVoxelGrid & Grid,FSolveRegion & Region)
```

[Разбор связанной реализации](symbols-0353.md#sym-352567)

Комментарий исходника

```
Normalize the produced UV solution
@param Grid Parent grid
@param Region Region to normalize for
```

<a id="sym-352578"></a>

## VEUV::FSolver::Normalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSolver.h, строка 218 · prototype

```
void VEUV::FSolver::Normalize(const FVoxelGrid & Grid,FSolveRegion & Region)
```

[Разбор связанной реализации](symbols-0353.md#sym-352568)

Комментарий исходника

```
Normalize the produced UV solution
@param Grid Parent grid
@param Region Region to normalize for
```

<a id="sym-352579"></a>

## FRemapContext::Initialize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 15 · function

```
void FRemapContext::Initialize(int32 ChartCount,int32 VertexCount)
```

AST · строки 15–25

```
17 Вызывает Remaps.SetNum(ChartCount)
19 Вызывает DefaultRemap.VertexRemap.Init(INDEX_NONE, VertexCount)
21 Перебор — for (FRegionRemap& Remap : Remaps)
23   Вызывает Remap.VertexRemap.Init(INDEX_NONE, VertexCount)
```

<a id="sym-352580"></a>

## FRemapContext::GetDefaultRemap

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 27 · function

```
FRegionRemap & FRemapContext::GetDefaultRemap()
```

Границы Ctags · строки 27–30

```
29 Возвращает DefaultRemap
```

<a id="sym-352581"></a>

## FRemapContext::Get

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 32 · function

```
FRegionRemap & FRemapContext::Get(int32 Index)
```

Возвращает результат индексирования Remaps значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Remaps.

Границы Ctags · строки 32–35

```
34 Возвращает Remaps[Index]
```

<a id="sym-352582"></a>

## SplitFacesInternal

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 58 · function

```
void SplitFacesInternal(VEUV::FVoxelGrid & Grid,const VEUV::FEigenMesh & InMesh,VEUV::FEigenMesh & OutMesh,bool bIsVoxelSplit,const VEUV::FGlobalSolveContext * SolveContext,TArray<int32> * OutVertexVoxelIndices,TArray<VEUV::FVertexSource> * OutVertexSources)
```

AST · строки 58–392

```
67 Объявляет — FRemapContext RemapContext;
70 Если (bIsVoxelSplit)
72   Вызывает RemapContext.Initialize(Grid.Voxels.Num(), InMesh.Vertices.Num())
74 Иначе
76   Вызывает RemapContext.Initialize(SolveContext->Charts.Num(), InMesh.Vertices.Num())
80 Объявляет — auto GetRemap = [&](int32 VoxelIndex) -> FRegionRemap& { if (bIsVoxelSplit) { return RemapContext.Get(VoxelIndex); } else { // If charted, reuse the remap for the whole chart (i.e., weld within it) int32 ChartIndex = SolveContext->VoxelChartIndices[VoxelIndex]; if (ChartIndex == INDEX_NONE) { return RemapContext.GetDefaultRemap(); } return RemapContext.Get(ChartIndex); } };
100 Объявляет — auto PullVertex = [&](FRegionRemap& Remap, int32 SourceIndex, int32 VoxelIndex) -> int32 { // If remapped, just reuse if (Remap.VertexRemap[SourceIndex] != INDEX_NONE) { return Remap.VertexRemap[SourceIndex]; } // Set remap int32 Index = OutMesh.Vertices.Num(); Remap.VertexRemap[SourceIndex] = Index; // Append attributes OutMesh.Vertices.Add(InMesh.Vertices[SourceIndex]); // Append voxel association if (OutVertexVoxelIndices) { OutVertexVoxelIndices->Add(VoxelIndex); } // Append identity vertex source if (OutVertexSources) { VEUV::FVertexSource Src; Src.Vertices[0] = SourceIndex; Src.Weights[0] = 1.0f; OutVertexSources->Add(Src); } return Index; };
133 Объявляет — TArray<FFaceClassification> Classifications;
134 Вызывает Classifications.SetNumUninitialized(InMesh.Faces.Num())
137 Вызывает ParallelFor(InMesh.Faces.Num(), [&](int32 FaceIndex) { FFaceClassification& Class = Classifications[FaceIndex]; const Eigen::Vector3i& Face = InMesh.Faces[FaceIndex]; const Eigen::Vector3f& P0 = InMesh.Vertices[Face.x()]; const Eigen::Vector3f& P1 = InMesh.Vertices[Face.y()]; const Eigen::Vector3f& P2 = InMesh.Vertices[Face.z()]; // Find all overlapping voxels TArray<int32, TInlineAllocator<32>> OverlappingVoxels; Grid.FindOverlappingVoxels(P0, P1, P2, OverlappingVoxels); // Guard against degenerate case of triangle that somehow overlapped no voxels if (OverlappingVoxels.IsEmpty()) { Class.Result = EFaceClassification::Split; Class.Value = INDEX_NONE; return; } // If a single one, just append it if (OverlappingVoxels.Num() == 1) { Class.Result = EFaceClassification::Singular; Class.Value = OverlappingVoxels[0]; return; } // Just because we have multiple voxels doesn't mean they aren't a single chart if (!bIsVoxelSplit && SolveContext) { bool bSameChart = true; // Assume its first chart int32 BaseChart = SolveContext->VoxelChartIndices.IsValidIndex(OverlappingVoxels[0]) ? SolveContext->VoxelChartIndices[OverlappingVoxels[0]] : INDEX_NONE; // Do a linear check on all subsequent voxels for (int32 i = 1; i < OverlappingVoxels.Num(); i++) { int32 Chart = SolveContext->VoxelChartIndices.IsValidIndex(OverlappingVoxels[i]) ? SolveContext->VoxelChartIndices[OverlappingVoxels[i]] : INDEX_NONE; if (Chart != BaseChart) { bSameChart = false; break; } } // If the same, accept as is if (bSameChart) { Class.Result = EFaceClassification::Singular; Class.Value = OverlappingVoxels[0]; return; } } // Otherwise, split it Class.Result = EFaceClassification::Split; Class.Value = INDEX_NONE; })
199 Объявляет — TArray<int32, TInlineAllocator<32>> OverlappingVoxels;
200 Объявляет — TArray<Eigen::Vector3f> ClippedVertices;
203 Цикл — for (int32 FaceIndex = 0; FaceIndex < InMesh.Faces.Num(); FaceIndex++)
205   Объявляет — FFaceClassification& Class = Classifications[FaceIndex];
207   Объявляет — const Eigen::Vector3i& Face = InMesh.Faces[FaceIndex];
208   Объявляет — const Eigen::Vector3f& P0 = InMesh.Vertices[Face.x()];
209   Объявляет — const Eigen::Vector3f& P1 = InMesh.Vertices[Face.y()];
210   Объявляет — const Eigen::Vector3f& P2 = InMesh.Vertices[Face.z()];
213   Если (Class.Result == EFaceClassification::Singular)
215     Объявляет — FRegionRemap& Remap = GetRemap(Class.Value);
218     Если (bIsVoxelSplit && Class.Value != INDEX_NONE)
220       Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[Class.Value];
221       Вызывает Voxel.Faces.Add(OutMesh.Faces.Num())
226     Объявляет — auto VertexVoxel = [&Class, &Grid, SolveContext, bIsVoxelSplit](const Eigen::Vector3f& Pos) -> int32 { // Single-voxel case: nothing to disambiguate if (bIsVoxelSplit || Class.Value == INDEX_NONE) { return Class.Value; } // Multi-voxel case: Assign by snapping to voxel, but guard against edge case // where that voxel wound up in a different chart // (e.g. due to floating point error causing the tri-box overlap test to disagree with GetVoxelIndexAtPosition) const int32 PosVoxel = Grid.GetVoxelIndexAtPosition(Pos); if (SolveContext) { const int32 ClassChart = SolveContext->VoxelChartIndices.IsValidIndex(Class.Value) ? SolveContext->VoxelChartIndices[Class.Value] : INDEX_NONE; const int32 PosChart = SolveContext->VoxelChartIndices.IsValidIndex(PosVoxel) ? SolveContext->VoxelChartIndices[PosVoxel] : INDEX_NONE; if (PosChart != ClassChart) { return Class.Value; } } return PosVoxel; };
251     Вызывает OutMesh.Faces.Add(Eigen::Vector3i( PullVertex(Remap, Face.x(), VertexVoxel(P0)), PullVertex(Remap, Face.y(), VertexVoxel(P1)), PullVertex(Remap, Face.z(), VertexVoxel(P2)) ))
257     Переходит к следующей итерации — continue;
261   Вызывает OverlappingVoxels.Reset()
262   Вызывает Grid.FindOverlappingVoxels(P0, P1, P2, OverlappingVoxels)
265   Перебор — for (int32 VoxelIndex : OverlappingVoxels)
267     Объявляет — VEUV::FVoxelData& Voxel = Grid.Voxels[VoxelIndex];
268     Вызывает ClippedVertices.Empty()
270     Объявляет — FRegionRemap& Remap = GetRemap(VoxelIndex);
273     Вызывает VEUV::Geometry::ClipTriangleToVoxel( P0, P1, P2, Voxel.LogicalMin, Voxel.LogicalMax, ClippedVertices )
279     Если (ClippedVertices.Num() < 3)
281       Переходит к следующей итерации — continue;
284     Объявляет — TArray<int32, TInlineAllocator<16>> ClippedIndices;
285     Вызывает ClippedIndices.SetNumUninitialized(ClippedVertices.Num())
288     Цикл — for (int32 PointIdx = 0; PointIdx < ClippedVertices.Num(); PointIdx++)
290       Объявляет — const Eigen::Vector3f& Point = ClippedVertices[PointIdx];
293       Объявляет — Eigen::Vector3f Bary = VEUV::Geometry::GetBarycentrics(Point, P0, P1, P2);
296       Объявляет — int32 WeldedIndex = INDEX_NONE;
297       Цикл — for (int32 BaryIndex = 0; BaryIndex < 3; BaryIndex++)
299         Если (Bary[BaryIndex] <= 1.0f - 1e-4f)
301           Переходит к следующей итерации — continue;
304         Объявляет — int32 SourceIdx = Face[BaryIndex];
307         Если (Remap.VertexRemap[SourceIdx] != INDEX_NONE)
309           Записывает в WeldedIndex значение Remap.VertexRemap[SourceIdx]
311         Иначе
314           Записывает в WeldedIndex значение OutMesh.Vertices.Num()
315           Записывает в Remap.VertexRemap[SourceIdx] значение WeldedIndex
316           Вызывает OutMesh.Vertices.Add(InMesh.Vertices[SourceIdx])
319           Если (OutVertexVoxelIndices)
321             Вызывает OutVertexVoxelIndices->Add(VoxelIndex)
325           Если (OutVertexSources)
327             Объявляет — VEUV::FVertexSource Source;
328             Записывает в Source.Vertices[0] значение SourceIdx
329             Записывает в Source.Weights[0] значение 1.0f
330             Вызывает OutVertexSources->Add(Source)
334         Выходит из ближайшего цикла или switch — break;
338       Если (WeldedIndex != INDEX_NONE)
340         Записывает в ClippedIndices[PointIdx] значение WeldedIndex
342       Иначе
345         Объявляет — int32 NewIndex = OutMesh.Vertices.Num();
346         Записывает в ClippedIndices[PointIdx] значение NewIndex
347         Вызывает OutMesh.Vertices.Add(Point)
350         Если (OutVertexVoxelIndices)
352           Вызывает OutVertexVoxelIndices->Add(VoxelIndex)
356         Если (OutVertexSources)
358           Объявляет — VEUV::FVertexSource& Source = OutVertexSources->AddDefaulted_GetRef();
359           Записывает в Source.Vertices[0] значение Face.x()
360           Записывает в Source.Vertices[1] значение Face.y()
361           Записывает в Source.Vertices[2] значение Face.z()
362           Записывает в Source.Weights[0] значение Bary.x()
363           Записывает в Source.Weights[1] значение Bary.y()
364           Записывает в Source.Weights[2] значение Bary.z()
370     Цикл — for (int32 i = 1; i < ClippedIndices.Num() - 1; i++)
372       Объявляет — int32 I0 = ClippedIndices[0];
373       Объявляет — int32 I1 = ClippedIndices[i];
374       Объявляет — int32 I2 = ClippedIndices[i + 1];
377       Если (I0 == I1 || I1 == I2 || I0 == I2)
379         Переходит к следующей итерации — continue;
383       Если (bIsVoxelSplit)
385         Вызывает Voxel.Faces.Add(OutMesh.Faces.Num())
388       Вызывает OutMesh.Faces.Add(Eigen::Vector3i(I0, I1, I2))
```

<a id="sym-352583"></a>

## SplitFacesInternal::__anon5de166200102

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 81 · function

```
FRegionRemap & SplitFacesInternal::__anon5de166200102(int32 VoxelIndex)
```

Лямбда AST · строки 81–97

```
80 Захват лямбды — [&]
82 Если (bIsVoxelSplit)
84   Возвращает RemapContext.Get(VoxelIndex)
86 Иначе
89   Объявляет — int32 ChartIndex = SolveContext->VoxelChartIndices[VoxelIndex];
90   Если (ChartIndex == INDEX_NONE)
92     Возвращает RemapContext.GetDefaultRemap()
95   Возвращает RemapContext.Get(ChartIndex)
```

<a id="sym-352584"></a>

## SplitFacesInternal::__anon5de166200202

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 101 · function

```
int32 SplitFacesInternal::__anon5de166200202(FRegionRemap& Remap, int32 SourceIndex, int32 VoxelIndex)
```

Лямбда AST · строки 101–131

```
100 Захват лямбды — [&]
103 Если (Remap.VertexRemap[SourceIndex] != INDEX_NONE)
105   Возвращает Remap.VertexRemap[SourceIndex]
109 Объявляет — int32 Index = OutMesh.Vertices.Num();
110 Записывает в Remap.VertexRemap[SourceIndex] значение Index
113 Вызывает OutMesh.Vertices.Add(InMesh.Vertices[SourceIndex])
116 Если (OutVertexVoxelIndices)
118   Вызывает OutVertexVoxelIndices->Add(VoxelIndex)
122 Если (OutVertexSources)
124   Объявляет — VEUV::FVertexSource Src;
125   Записывает в Src.Vertices[0] значение SourceIndex
126   Записывает в Src.Weights[0] значение 1.0f
127   Вызывает OutVertexSources->Add(Src)
130 Возвращает Index
```

<a id="sym-352585"></a>

## SplitFacesInternal::__anon5de166200302

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 138 · function

```
SplitFacesInternal::__anon5de166200302(int32 FaceIndex)
```

Лямбда AST · строки 138–197

```
137 Захват лямбды — [&]
139 Объявляет — FFaceClassification& Class = Classifications[FaceIndex];
141 Объявляет — const Eigen::Vector3i& Face = InMesh.Faces[FaceIndex];
142 Объявляет — const Eigen::Vector3f& P0 = InMesh.Vertices[Face.x()];
143 Объявляет — const Eigen::Vector3f& P1 = InMesh.Vertices[Face.y()];
144 Объявляет — const Eigen::Vector3f& P2 = InMesh.Vertices[Face.z()];
147 Объявляет — TArray<int32, TInlineAllocator<32>> OverlappingVoxels;
148 Вызывает Grid.FindOverlappingVoxels(P0, P1, P2, OverlappingVoxels)
151 Если (OverlappingVoxels.IsEmpty())
153   Записывает в Class.Result значение EFaceClassification::Split
154   Записывает в Class.Value значение INDEX_NONE
155   Завершает вызов без значения
159 Если (OverlappingVoxels.Num() == 1)
161   Записывает в Class.Result значение EFaceClassification::Singular
162   Записывает в Class.Value значение OverlappingVoxels[0]
163   Завершает вызов без значения
167 Если (!bIsVoxelSplit && SolveContext)
169   Объявляет — bool bSameChart = true;
172   Объявляет — int32 BaseChart = SolveContext->VoxelChartIndices.IsValidIndex(OverlappingVoxels[0]) ? SolveContext->VoxelChartIndices[OverlappingVoxels[0]] : INDEX_NONE;
175   Цикл — for (int32 i = 1; i < OverlappingVoxels.Num(); i++)
177     Объявляет — int32 Chart = SolveContext->VoxelChartIndices.IsValidIndex(OverlappingVoxels[i]) ? SolveContext->VoxelChartIndices[OverlappingVoxels[i]] : INDEX_NONE;
178     Если (Chart != BaseChart)
180       Записывает в bSameChart значение false
181       Выходит из ближайшего цикла или switch — break;
186   Если (bSameChart)
188     Записывает в Class.Result значение EFaceClassification::Singular
189     Записывает в Class.Value значение OverlappingVoxels[0]
190     Завершает вызов без значения
195 Записывает в Class.Result значение EFaceClassification::Split
196 Записывает в Class.Value значение INDEX_NONE
```

<a id="sym-352586"></a>

## SplitFacesInternal::__anon5de166200402

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 227 · function

```
int32 SplitFacesInternal::__anon5de166200402(const Eigen::Vector3f& Pos)
```

Лямбда AST · строки 227–248

```
226 Захват лямбды — [&Class, &Grid, SolveContext, bIsVoxelSplit]
229 Если (bIsVoxelSplit || Class.Value == INDEX_NONE)
231   Возвращает Class.Value
237 Объявляет — const int32 PosVoxel = Grid.GetVoxelIndexAtPosition(Pos);
238 Если (SolveContext)
240   Объявляет — const int32 ClassChart = SolveContext->VoxelChartIndices.IsValidIndex(Class.Value) ? SolveContext->VoxelChartIndices[Class.Value] : INDEX_NONE;
241   Объявляет — const int32 PosChart = SolveContext->VoxelChartIndices.IsValidIndex(PosVoxel) ? SolveContext->VoxelChartIndices[PosVoxel] : INDEX_NONE;
242   Если (PosChart != ClassChart)
244     Возвращает Class.Value
247 Возвращает PosVoxel
```

<a id="sym-352587"></a>

## VEUV::FSplitMesh::SplitByVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 394 · function

```
void VEUV::FSplitMesh::SplitByVoxels(FVoxelGrid & Grid,const FEigenMesh & InMesh,FEigenMesh & OutMesh,TArray<int32> & OutVertexVoxelIndices,TArray<FVertexSource> & OutVertexSources)
```

Передаёт управление SplitFacesInternal с аргументами  Grid, InMesh, OutMesh, true, nullptr, &OutVertexVoxelIndices, &OutVertexSources . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 394–407

```
401 Вызывает SplitFacesInternal( Grid, InMesh, OutMesh, true, nullptr, &OutVertexVoxelIndices, &OutVertexSources )
```

<a id="sym-352588"></a>

## VEUV::FSplitMesh::SplitByChartSeams

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.cpp, строка 409 · function

```
void VEUV::FSplitMesh::SplitByChartSeams(FVoxelGrid & Grid,const FGlobalSolveContext & SolveContext,const FEigenMesh & InMesh,FEigenMesh & OutMesh,TArray<int32> & OutVertexVoxelIndices,TArray<FVertexSource> & OutVertexSources)
```

Передаёт управление SplitFacesInternal с аргументами  Grid, InMesh, OutMesh, false, &SolveContext, &OutVertexVoxelIndices, &OutVertexSources . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 409–423

```
417 Вызывает SplitFacesInternal( Grid, InMesh, OutMesh, false, &SolveContext, &OutVertexVoxelIndices, &OutVertexSources )
```

<a id="sym-352589"></a>

## VEUV::FSplitMesh::SplitByVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.h, строка 26 · prototype

```
void VEUV::FSplitMesh::SplitByVoxels(FVoxelGrid & Grid,const FEigenMesh & InMesh,FEigenMesh & OutMesh,TArray<int32> & OutVertexVoxelIndices,TArray<FVertexSource> & OutVertexSources)
```

[Разбор связанной реализации](symbols-0353.md#sym-352587)

Комментарий исходника

```
Split a mesh by all voxels
@param Grid Parent grid
@param InMesh Mesh to split
@param OutMesh Split mesh
@param OutVertexVoxelIndices Optiona, voxel association
@param OutVertexSources Optional, sources for interpolation
```

<a id="sym-352590"></a>

## VEUV::FSplitMesh::SplitByChartSeams

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVSplitMesh.h, строка 42 · prototype

```
void VEUV::FSplitMesh::SplitByChartSeams(FVoxelGrid & Grid,const FGlobalSolveContext & SolveContext,const FEigenMesh & InMesh,FEigenMesh & OutMesh,TArray<int32> & OutVertexVoxelIndices,TArray<FVertexSource> & OutVertexSources)
```

[Разбор связанной реализации](symbols-0353.md#sym-352588)

Комментарий исходника

```
Split a mesh by the solution seams
@param Grid Parent grid
@param SolveContext The solution from which the seams are derived
@param InMesh Mesh to split
@param OutMesh Split mesh
@param OutVertexVoxelIndices Optiona, voxel association
@param OutVertexSources Optional, sources for interpolation
```

<a id="sym-352591"></a>

## VEUV::CheckFinite

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVValidation.h, строка 16 · function

```
void VEUV::CheckFinite(float V)
```

AST · строки 16–21

```
18 Ветка препроцессора — #if VEUV_DO_CHECK
19   Вызывает ensureMsgf(FMath::IsFinite(V), TEXT("VEUV: Non-finite scalar value: %f"), V)
```

<a id="sym-352592"></a>

## VEUV::CheckFinite

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVValidation.h, строка 23 · function

```
void VEUV::CheckFinite(const Eigen::Vector3f & V)
```

AST · строки 23–30

```
25 Ветка препроцессора — #if VEUV_DO_CHECK
26   Вызывает ensureMsgf(FMath::IsFinite(V.x()), TEXT("VEUV: Non-finite Vector3f.x: %f"), V.x())
27   Вызывает ensureMsgf(FMath::IsFinite(V.y()), TEXT("VEUV: Non-finite Vector3f.y: %f"), V.y())
28   Вызывает ensureMsgf(FMath::IsFinite(V.z()), TEXT("VEUV: Non-finite Vector3f.z: %f"), V.z())
```

<a id="sym-352593"></a>

## VEUV::CheckNormalized

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVValidation.h, строка 32 · function

```
void VEUV::CheckNormalized(const Eigen::Vector3f & V)
```

AST · строки 32–38

```
34 Ветка препроцессора — #if VEUV_DO_CHECK
35   Вызывает CheckFinite(V)
36   Вызывает ensureMsgf(FMath::Abs(V.squaredNorm() - 1.0f) < 0.01f, TEXT("VEUV: Vector not normalized, squaredNorm: %f"), V.squaredNorm())
```

<a id="sym-352594"></a>

## VEUV::FNormalization::Compute

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 6 · function

```
VEUV::FNormalization VEUV::FNormalization::Compute(TArray<Eigen::Vector3f> & Vertices)
```

Границы Ctags · строки 6–37

```
8 Объявляет — Eigen::Vector3f BoundsMin = Eigen::Vector3f::Constant(FLT_MAX);
9 Объявляет — Eigen::Vector3f BoundsMax = Eigen::Vector3f::Constant(-FLT_MAX);
12 Перебор — for (const Eigen::Vector3f& V : Vertices)
14   Записывает в BoundsMin значение BoundsMin.cwiseMin(V)
15   Записывает в BoundsMax значение BoundsMax.cwiseMax(V)
19 Объявляет — Eigen::Vector3f Extent = (BoundsMax - BoundsMin) * 0.5f;
22 Объявляет — FNormalization Result;
23 Записывает в Result.Center значение (BoundsMin + BoundsMax) * 0.5f
24 Записывает в Result.Scale значение std::max({ Extent.x(), Extent.y(), Extent.z() })
25 Если (Result.Scale < 1e-6f)
27   Записывает в Result.Scale значение 1.0f
31 Перебор — for (Eigen::Vector3f& V : Vertices)
33   Записывает в V значение (V - Result.Center) / Result.Scale
36 Возвращает Result
```

<a id="sym-352595"></a>

## VEUV::FNormalization::ToWorld

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 39 · function

```
Eigen::Vector3f VEUV::FNormalization::ToWorld(const Eigen::Vector3f & Normalized) const
```

Границы Ctags · строки 39–42

```
41 Возвращает Normalized * Scale + Center
```

<a id="sym-352596"></a>

## VEUV::FNormalization::Denormalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 44 · function

```
void VEUV::FNormalization::Denormalize(TArray<Eigen::Vector3f> & Vertices) const
```

Границы Ctags · строки 44–50

```
46 Перебор — for (Eigen::Vector3f& Vertex : Vertices)
48   Записывает в Vertex значение ToWorld(Vertex)
```

<a id="sym-352597"></a>

## VEUV::FVoxelGrid::Distribute

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 52 · function

```
void VEUV::FVoxelGrid::Distribute(const TArray<Eigen::Vector3f> & Vertices,const FVEUVConfig & InConfig)
```

Границы Ctags · строки 52–147

```
54 Записывает в Config значение InConfig
56 Записывает в LogicalMin значение Eigen::Vector3f::Constant(FLT_MAX)
57 Записывает в LogicalMax значение Eigen::Vector3f::Constant(-FLT_MAX)
60 Перебор — for (const Eigen::Vector3f& Pos : Vertices)
62   Записывает в LogicalMin значение LogicalMin.cwiseMin(Pos)
63   Записывает в LogicalMax значение LogicalMax.cwiseMax(Pos)
67 Обновляет LogicalMin операцией -= с Eigen::Vector3f::Constant(1e-4f)
68 Обновляет LogicalMax операцией += с Eigen::Vector3f::Constant(1e-4f)
69 Объявляет — Eigen::Vector3f Extent = LogicalMax - LogicalMin;
73 Объявляет — constexpr float CollapseRatio = 1e-2f;
74 Объявляет — int32 MaxAxisCount = Config.VoxelCount.GetMax();
75 Объявляет — float MaxExtent = Extent.maxCoeff();
76 Объявляет — float MinThickness = MaxExtent / (float)FMath::Max(1, MaxAxisCount);
78 Записывает в VoxelCount значение Config.VoxelCount
79 Цикл — for (int32 Axis = 0; Axis < 3; Axis++)
81   Если (Extent[Axis] < MaxExtent * CollapseRatio)
83     Записывает в VoxelCount[Axis] значение 1
85     Объявляет — const float ExpandBy = (MinThickness - Extent[Axis]) * .5f;
86     Если (ExpandBy > 0.0f)
88       Обновляет LogicalMin[Axis] операцией -= с ExpandBy
89       Обновляет LogicalMax[Axis] операцией += с ExpandBy
93 Записывает в Extent значение LogicalMax - LogicalMin
96 Вызывает Voxels.SetNum(VoxelCount.X * VoxelCount.Y * VoxelCount.Z)
97 Вызывает VoxelIndexMap.Reserve(VoxelCount.X * VoxelCount.Y * VoxelCount.Z)
100 Объявляет — const Eigen::Vector3f VoxelCountF(VoxelCount.X, VoxelCount.Y, VoxelCount.Z);
101 Объявляет — const Eigen::Vector3f VoxelExtent = Extent.cwiseQuotient(VoxelCountF);
104 Цикл — for (int32 z = 0; z < VoxelCount.Z; z++)
106   Цикл — for (int32 y = 0; y < VoxelCount.Y; y++)
108     Цикл — for (int32 x = 0; x < VoxelCount.X; x++)
111       Объявляет — int32 VoxelIndex = z * VoxelCount.Y * VoxelCount.X + y * VoxelCount.X + x;
112       Объявляет — FVoxelData& Voxel = Voxels[VoxelIndex];
115       Записывает в Voxel.ID значение Eigen::Vector3i(x, y, z)
116       Вызывает VoxelIndexMap.Add(FIntVector(x, y, z), VoxelIndex)
119       Записывает в Voxel.LogicalMin значение LogicalMin + VoxelExtent.cwiseProduct(Eigen::Vector3f( static_cast<float>(x), static_cast<float>(y), static_cast<float>(z) ))
128       Записывает в Voxel.LogicalMax значение LogicalMin + VoxelExtent.cwiseProduct(Eigen::Vector3f( static_cast<float>(x + 1), static_cast<float>(y + 1), static_cast<float>(z + 1) ))
138 Записывает в CornerAllocator значение 0
141 Вызывает CornerIndices.SetNumUninitialized((VoxelCount.X + 1) * (VoxelCount.Y + 1) * (VoxelCount.Z + 1))
143 Перебор — for (int32& Index : CornerIndices)
145   Записывает в Index значение INDEX_NONE
```

<a id="sym-352598"></a>

## VEUV::FVoxelGrid::FindOverlappingVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 149 · function

```
void VEUV::FVoxelGrid::FindOverlappingVoxels(const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & C,TArray<int32,TInlineAllocator<32>> & OutVoxelIndices) const
```

Границы Ctags · строки 149–191

```
152 Объявляет — Eigen::Vector3f Extent = LogicalMax - LogicalMin;
153 Объявляет — Eigen::Vector3f VoxelCountF(VoxelCount.X, VoxelCount.Y, VoxelCount.Z);
154 Объявляет — Eigen::Vector3f VoxelExtent = Extent.cwiseQuotient(VoxelCountF);
156 Объявляет — const float TriBoxEpsilon = VoxelExtent.minCoeff() * 1e-5f;
159 Объявляет — Eigen::Vector3f FaceMin = A.cwiseMin(B).cwiseMin(C);
160 Объявляет — Eigen::Vector3f FaceMax = A.cwiseMax(B).cwiseMax(C);
163 Объявляет — Eigen::Vector3i Min = (FaceMin - LogicalMin).cwiseQuotient(VoxelExtent).cast<int>().cwiseMax(Eigen::Vector3i::Zero()).cwiseMin(VoxelCountF.cast<int>() - Eigen::Vector3i::Ones());
164 Объявляет — Eigen::Vector3i Max = (FaceMax - LogicalMin).cwiseQuotient(VoxelExtent).cast<int>().cwiseMax(Eigen::Vector3i::Zero()).cwiseMin(VoxelCountF.cast<int>() - Eigen::Vector3i::Ones());
167 Если (Min == Max)
169   Вызывает OutVoxelIndices.Add(Min.z() * VoxelCount.Y * VoxelCount.X + Min.y() * VoxelCount.X + Min.x())
170   Завершает вызов без значения
174 Цикл — for (int32 z = Min.z(); z <= Max.z(); z++)
176   Цикл — for (int32 y = Min.y(); y <= Max.y(); y++)
178     Цикл — for (int32 x = Min.x(); x <= Max.x(); x++)
180       Объявляет — int32 VoxelIdx = z * VoxelCount.Y * VoxelCount.X + y * VoxelCount.X + x;
181       Объявляет — const FVoxelData& Voxel = Voxels[VoxelIdx];
184       Если (Geometry::TriBoxTest(Voxel.LogicalMin, Voxel.LogicalMax, A, B, C, TriBoxEpsilon))
186         Вызывает OutVoxelIndices.Add(VoxelIdx)
```

<a id="sym-352599"></a>

## VEUV::FVoxelGrid::AllocateCornerIndex

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 193 · function

```
int32 VEUV::FVoxelGrid::AllocateCornerIndex(int32 X,int32 Y,int32 Z)
```

Границы Ctags · строки 193–207

```
195 Объявляет — int32 Idx = Z * (VoxelCount.Y + 1) * (VoxelCount.X + 1) + Y * (VoxelCount.X + 1) + X;
198 Если (CornerIndices[Idx] != INDEX_NONE)
200   Возвращает CornerIndices[Idx]
204 Объявляет — int32 Index = CornerAllocator++;
205 Записывает в CornerIndices[Idx] значение Index
206 Возвращает Index
```

<a id="sym-352600"></a>

## VEUV::FVoxelGrid::SampleUVVoxelLogical

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 209 · function

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUVVoxelLogical(const Eigen::VectorXf & SolvedUV,int32 VoxelIndex,const Eigen::Vector3f & LogicalPosition) const
```

Границы Ctags · строки 209–235

```
211 Объявляет — const FVoxelData& Voxel = Voxels[VoxelIndex];
213 Объявляет — float W[8];
214 Вызывает Geometry::GetTrilinearWeights(LogicalPosition.x(), LogicalPosition.y(), LogicalPosition.z(), W)
216 Объявляет — Eigen::Vector2f UV = Eigen::Vector2f::Zero();
219 Цикл — for (int32 i = 0; i < 2; i++)
221   Цикл — for (int32 j = 0; j < 2; j++)
223     Цикл — for (int32 k = 0; k < 2; k++)
225       Объявляет — int32 CornerIdx = GetCornerIndex(Voxel.ID.x() + i, Voxel.ID.y() + j, Voxel.ID.z() + k);
226       Если (CornerIdx != INDEX_NONE)
228         Обновляет UV операцией += с Eigen::Vector2f(SolvedUV[CornerIdx * 2], SolvedUV[CornerIdx * 2 + 1]) * W[i * 4 + j * 2 + k]
234 Возвращает UV
```

<a id="sym-352601"></a>

## VEUV::FVoxelGrid::SampleUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 237 · function

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUV(const Eigen::VectorXf & SolvedUV,int32 VoxelIndex,const Eigen::Vector3f & LocalPosition) const
```

Границы Ctags · строки 237–242

```
239 Объявляет — const FVoxelData& Voxel = Voxels[VoxelIndex];
240 Объявляет — Eigen::Vector3f NormPos = (LocalPosition - Voxel.LogicalMin).cwiseQuotient(Voxel.LogicalMax - Voxel.LogicalMin);
241 Возвращает SampleUVVoxelLogical(SolvedUV, VoxelIndex, NormPos)
```

<a id="sym-352602"></a>

## VEUV::FVoxelGrid::SampleUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 244 · function

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUV(const Eigen::VectorXf & SolvedUV,const Eigen::Vector3f & Position) const
```

Границы Ctags · строки 244–247

```
246 Возвращает SampleUV(SolvedUV, GetVoxelIndexAtPosition(Position), Position)
```

<a id="sym-352603"></a>

## VEUV::FVoxelGrid::GetVoxelIndexAtPosition

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.cpp, строка 249 · function

```
int32 VEUV::FVoxelGrid::GetVoxelIndexAtPosition(const Eigen::Vector3f & Position) const
```

Границы Ctags · строки 249–263

```
251 Объявляет — Eigen::Vector3f Extent = LogicalMax - LogicalMin;
252 Объявляет — Eigen::Vector3f VoxelCountF(VoxelCount.X, VoxelCount.Y, VoxelCount.Z);
253 Объявляет — Eigen::Vector3f VoxelExtent = Extent.cwiseQuotient(VoxelCountF);
256 Объявляет — Eigen::Vector3i NormCoordinate = (Position - LogicalMin) .cwiseQuotient(VoxelExtent) .cast<int>() .cwiseMax(Eigen::Vector3i::Zero()) .cwiseMin(VoxelCountF.cast<int>() - Eigen::Vector3i::Ones());
262 Возвращает NormCoordinate.z() * VoxelCount.Y * VoxelCount.X + NormCoordinate.y() * VoxelCount.X + NormCoordinate.x()
```

<a id="sym-352604"></a>

## VEUV::FNormalization::Compute

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 78 · prototype

```
FNormalization VEUV::FNormalization::Compute(TArray<Eigen::Vector3f> & Vertices)
```

[Разбор связанной реализации](symbols-0353.md#sym-352594)

Комментарий исходника

```
Compute for a set of vertices
```

<a id="sym-352605"></a>

## VEUV::FNormalization::ToWorld

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 81 · prototype

```
Eigen::Vector3f VEUV::FNormalization::ToWorld(const Eigen::Vector3f & Normalized) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352595)

Комментарий исходника

```
Transform a normalized position to world space
```

<a id="sym-352606"></a>

## VEUV::FNormalization::Denormalize

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 84 · prototype

```
void VEUV::FNormalization::Denormalize(TArray<Eigen::Vector3f> & Vertices) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352596)

Комментарий исходника

```
Denormalize against a set of vertices
```

<a id="sym-352607"></a>

## VEUV::FVoxelGrid::Distribute

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 118 · prototype

```
void VEUV::FVoxelGrid::Distribute(const TArray<Eigen::Vector3f> & Vertices,const FVEUVConfig & Config)
```

[Разбор связанной реализации](symbols-0353.md#sym-352597)

Комментарий исходника

```
Distribute all voxels
@param Vertices Vertices to fit voxel bounds against
@param Config Build config
```

<a id="sym-352608"></a>

## VEUV::FVoxelGrid::FindOverlappingVoxels

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 124 · prototype

```
void VEUV::FVoxelGrid::FindOverlappingVoxels(const Eigen::Vector3f & A,const Eigen::Vector3f & B,const Eigen::Vector3f & C,TArray<int32,TInlineAllocator<32>> & OutVoxelIndices) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352598)

Комментарий исходника

```
Find all voxels that overlap a triangle
@param OutVoxelIndices Intersecting or contained voxel(s)
```

<a id="sym-352609"></a>

## VEUV::FVoxelGrid::SampleUVVoxelLogical

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 133 · prototype

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUVVoxelLogical(const Eigen::VectorXf & SolvedUV,int32 VoxelIndex,const Eigen::Vector3f & LogicalPosition) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352600)

Комментарий исходника

```
Sample the UVs of a particular solution
@param SolvedUV Solved region
@param VoxelIndex Voxel index to sample against
@param LogicalPosition Local position within the logical space, not whole container
@return Evaluated UV
```

<a id="sym-352610"></a>

## VEUV::FVoxelGrid::SampleUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 142 · prototype

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUV(const Eigen::VectorXf & SolvedUV,int32 VoxelIndex,const Eigen::Vector3f & Position) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352601)

Комментарий исходника

```
Sample the UVs of a particular solution
@param SolvedUV Solved region
@param VoxelIndex Voxel index to sample against
@param Position The grid wise position
@return Evaluated UV
```

<a id="sym-352611"></a>

## VEUV::FVoxelGrid::SampleUV

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 150 · prototype

```
Eigen::Vector2f VEUV::FVoxelGrid::SampleUV(const Eigen::VectorXf & SolvedUV,const Eigen::Vector3f & Position) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352602)

Комментарий исходника

```
Sample the UVs of a particular solution
@param SolvedUV Solved region
@param Position The grid wise position
@return Evaluated UV
```

<a id="sym-352612"></a>

## VEUV::FVoxelGrid::GetVoxelIndexAtPosition

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 157 · prototype

```
int32 VEUV::FVoxelGrid::GetVoxelIndexAtPosition(const Eigen::Vector3f & Position) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352603)

Комментарий исходника

```
Find the voxel index that contains a position via floor lookup.
@param Position The grid wise position
@return Voxel index of Position clamped to grid bounds
```

<a id="sym-352613"></a>

## VEUV::FVoxelGrid::AllocateCornerIndex

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 163 · prototype

```
int32 VEUV::FVoxelGrid::AllocateCornerIndex(int32 X,int32 Y,int32 Z)
```

[Разбор связанной реализации](symbols-0353.md#sym-352599)

Комментарий исходника

```
Allocate a new corner index
@return Index, may be reused
```

<a id="sym-352614"></a>

## VEUV::FVoxelGrid::GetCornerIndex

Plugins/Experimental/VEUV/Source/VEUVCore/Private/VEUVVoxelGrid.h, строка 169 · function

```
int32 VEUV::FVoxelGrid::GetCornerIndex(int32 X,int32 Y,int32 Z) const
```

AST · строки 169–173

```
171 Объявляет — int32 Idx = Z * (VoxelCount.Y + 1) * (VoxelCount.X + 1) + Y * (VoxelCount.X + 1) + X;
172 Возвращает CornerIndices[Idx]
```

<a id="sym-352615"></a>

## VEUV::FDebugHistory::Get

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 78 · prototype

```
UE_API FDebugHistory & VEUV::FDebugHistory::Get()
```

[Разбор связанной реализации](symbols-0353.md#sym-352450)

<a id="sym-352616"></a>

## VEUV::FDebugHistory::Add

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 80 · function

```
void VEUV::FDebugHistory::Add(TSharedPtr<FDebugCapture> Capture)
```

AST · строки 80–91

```
83 Объявляет — FScopeLock ScopeLock(&CriticalSection);
84 Вызывает Captures.Add(Capture)
85 Цикл с условием — while (Captures.Num() > MaxHistory)
87   Вызывает Captures.RemoveAt(0)
90 Вызывает OnCaptureAdded.Broadcast()
```

<a id="sym-352617"></a>

## VEUV::FDebugHistory::GetCaptures

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 93 · function

```
TArray<TSharedPtr<FDebugCapture>> VEUV::FDebugHistory::GetCaptures() const
```

AST · строки 93–97

```
95 Объявляет — FScopeLock ScopeLock(&CriticalSection);
96 Возвращает Captures
```

<a id="sym-352618"></a>

## VEUV::FDebugHistory::Clear

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 99 · function

```
void VEUV::FDebugHistory::Clear()
```

AST · строки 99–103

```
101 Объявляет — FScopeLock ScopeLock(&CriticalSection);
102 Вызывает Captures.Reset()
```

<a id="sym-352619"></a>

## VEUV::FDebugHistory::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 107 · prototype

```
VEUV::FDebugHistory::DECLARE_MULTICAST_DELEGATE(FOnCaptureAdded)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureAdded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-352620"></a>

## VEUV::FDebugHistory::FDebugHistory

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVDebugCapture.h, строка 111 · prototype

```
VEUV::FDebugHistory::FDebugHistory()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-352621"></a>

## VEUV::FOptimizer::Compute

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVOptimizer.h, строка 22 · prototype

```
UE_API FResult VEUV::FOptimizer::Compute(const FMesh & InputMesh,const FVEUVConfig & Config)
```

[Разбор связанной реализации](symbols-0353.md#sym-352490)

Комментарий исходника

```
Create and optimize a UV parameterization for a given mesh
@param InputMesh Mesh to parameterize for
@param Config Optimization config
@return Resulting mesh
```

<a id="sym-352622"></a>

## FVEUVConfig::LowQuality

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVTypes.h, строка 216 · function

```
FVEUVConfig FVEUVConfig::LowQuality()
```

AST · строки 216–224

```
218 Объявляет — FVEUVConfig Out = Default;
219 Записывает в Out.Label значение TEXT("LowQuality")
220 Записывает в Out.Solver.GlobalIterations значение 1
221 Записывает в Out.Solver.bEnableChartRefinement значение false
222 Записывает в Out.Sampling.AdaptiveFraction значение 0
223 Возвращает Out
```

<a id="sym-352623"></a>

## VEUV::ENUM_CLASS_FLAGS

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVTypes.h, строка 272 · prototype

```
VEUV::ENUM_CLASS_FLAGS(EChartStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-352624"></a>

## VEUV::FStatistics::ToString

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVTypes.h, строка 331 · function

```
FString VEUV::FStatistics::ToString() const
```

AST · строки 331–367

```
333 Объявляет — FString S;
334 Обновляет S операцией += с FString::Printf(TEXT("[VEUV] Build Report - %s\n"), Label)
335 Обновляет S операцией += с FString::Printf(TEXT("  Mesh\n"))
336 Обновляет S операцией += с FString::Printf(TEXT("    Input          %d verts, %d faces\n"), InputVertices, InputFaces)
337 Обновляет S операцией += с FString::Printf(TEXT("    Output         %d verts, %d faces\n"), OutputVertices, OutputFaces)
338 Обновляет S операцией += с FString::Printf(TEXT("  Grid\n"))
339 Обновляет S операцией += с FString::Printf(TEXT("    Voxels         %d total, %d occupied\n"), VoxelCount, OccupiedVoxels)
340 Обновляет S операцией += с FString::Printf(TEXT("    Charts         %d (%d failed)\n"), ChartCount, FailedChartCount)
341 Объявляет — const double InvertedAreaPct = TotalUVArea > 0.0f ? 100.0 * InvertedUVArea / TotalUVArea : 0.0;
342 Обновляет S операцией += с FString::Printf(TEXT("    Inverted Faces %d (%.3f%% of UV area)\n"), InvertedFaceCount, InvertedAreaPct)
343 Объявляет — const double UnassignedPct = OutputFaces > 0 ? 100.0 * UnassignedFaceCount / OutputFaces : 0.0;
344 Обновляет S операцией += с FString::Printf(TEXT("    Unassigned     %d (%.3f%% of faces)\n"), UnassignedFaceCount, UnassignedPct)
345 Обновляет S операцией += с FString::Printf(TEXT("    Samples        %d (%.1f/voxel)\n"), TotalSamples, OccupiedVoxels > 0 ? static_cast<double>(TotalSamples) / OccupiedVoxels : 0.0)
346 Обновляет S операцией += с FString::Printf(TEXT("    Adaptive       +%d samples\n"), AdaptiveSamplesAdded)
347 Обновляет S операцией += с FString::Printf(TEXT("    Field          %dx%dx%d\n"), ComplexityFieldResolution.X, ComplexityFieldResolution.Y, ComplexityFieldResolution.Z)
348 Обновляет S операцией += с FString::Printf(TEXT("    Rast Width     %d\n"), RasterizationWidth)
349 Обновляет S операцией += с FString::Printf(TEXT("  Timing\n"))
350 Обновляет S операцией += с FString::Printf(TEXT("    Distribute     %7.2f ms\n"), DistributeMs)
351 Обновляет S операцией += с FString::Printf(TEXT("    Split Faces    %7.2f ms\n"), SplitFacesMs)
352 Обновляет S операцией += с FString::Printf(TEXT("    Sample Voxels  %7.2f ms\n"), SampleVoxelsMs)
353 Обновляет S операцией += с FString::Printf(TEXT("    Solve R78      %7.2f ms\n"), ContinuousField78Ms)
354 Обновляет S операцией += с FString::Printf(TEXT("    Adaptive       %7.2f ms\n"), AdaptiveResampleMs)
355 Обновляет S операцией += с FString::Printf(TEXT("    Solve R10      %7.2f ms (%d iters)\n"), GlobalField10Ms, GlobalField10Iterations)
356 Обновляет S операцией += с FString::Printf(TEXT("    Solve R9       %7.2f ms (%d iters)\n"), GlobalField9Ms, GlobalField9Iterations)
357 Обновляет S операцией += с FString::Printf(TEXT("    Normalize      %7.2f ms\n"), NormalizeMs)
358 Обновляет S операцией += с FString::Printf(TEXT("    Charting       %7.2f ms\n"), ChartingMs)
359 Обновляет S операцией += с FString::Printf(TEXT("    Chart Refine   %7.2f ms (%d iters)\n"), ChartRefinementMs, ChartRefinementIterations)
360 Обновляет S операцией += с FString::Printf(TEXT("    Reorient       %7.2f ms\n"), ReorientMs)
361 Обновляет S операцией += с FString::Printf(TEXT("    Pack           %7.2f ms\n"), PackMs)
362 Обновляет S операцией += с FString::Printf(TEXT("    Split Seams    %7.2f ms\n"), SplitFacesChartMs)
363 Обновляет S операцией += с FString::Printf(TEXT("    Eval UVs       %7.2f ms\n"), EvalUVsMs)
364 Обновляет S операцией += с FString::Printf(TEXT("    --------------------------------\n"))
365 Обновляет S операцией += с FString::Printf(TEXT("    Total          %7.2f ms\n"), TotalMs)
366 Возвращает S
```

<a id="sym-352625"></a>

## VEUV::FStatistics::Log

Plugins/Experimental/VEUV/Source/VEUVCore/Public/VEUV/VEUVTypes.h, строка 369 · function

```
void VEUV::FStatistics::Log() const
```

AST · строки 369–372

```
371 Вызывает UE_LOG(LogTemp, Display, TEXT("%s"), *ToString())
```

<a id="sym-352626"></a>

## __anon3eadbbbc0111::UVPhase

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 24 · function

```
float __anon3eadbbbc0111::UVPhase(float X)
```

AST · строки 24–29

```
26 Объявляет — float F = FMath::Frac(X * 5.0f);
27 Объявляет — float D = FMath::Min(F, 1.0f - F);
28 Возвращает 1.0f - FMath::SmoothStep(0.0f, 0.03f, D)
```

<a id="sym-352627"></a>

## __anon3eadbbbc0111::UVToColor

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 31 · function

```
FColor __anon3eadbbbc0111::UVToColor(FVector2f UV)
```

AST · строки 31–37

```
33 Объявляет — float Phase = FMath::Max(UVPhase(UV.X * 20), UVPhase(UV.Y * 20));
34 Объявляет — FLinearColor Base(UV.X, UV.Y, 0.0f, 1.0f);
35 Объявляет — FLinearColor Grid(0.75f, 0.75f, 0.75f, 1.0f);
36 Возвращает FMath::Lerp(Base, Grid, Phase).ToFColor(true)
```

<a id="sym-352628"></a>

## __anon3eadbbbc0111::MurmurMix

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 39 · function

```
uint32 __anon3eadbbbc0111::MurmurMix(uint32 Hash)
```

AST · строки 39–47

```
41 Обновляет Hash операцией ^= с Hash >> 16
42 Обновляет Hash операцией *= с 0x85ebca6b
43 Обновляет Hash операцией ^= с Hash >> 13
44 Обновляет Hash операцией *= с 0xc2b2ae35
45 Обновляет Hash операцией ^= с Hash >> 16
46 Возвращает Hash
```

<a id="sym-352629"></a>

## __anon3eadbbbc0111::ChartToColor

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 49 · function

```
FColor __anon3eadbbbc0111::ChartToColor(int32 Index)
```

AST · строки 49–61

```
51 Если (Index == INDEX_NONE)
53   Возвращает FColor::Black
55 Объявляет — uint32 Hash = MurmurMix(static_cast<uint32>(Index) + 1);
56 Возвращает FColor( static_cast<uint8>((Hash >> 0) & 0xFF), static_cast<uint8>((Hash >> 8) & 0xFF), static_cast<uint8>((Hash >> 16) & 0xFF), 255)
```

<a id="sym-352630"></a>

## SVEUVCanvas::Construct

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 64 · function

```
void SVEUVCanvas::Construct(const FArguments &)
```

Передаёт управление SetClipping с аргументами EWidgetClipping::ClipToBounds. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-352631"></a>

## SVEUVCanvas::Clear

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 69 · function

```
void SVEUVCanvas::Clear()
```

AST · строки 69–76

```
71 Вызывает ClearContent()
72 Записывает в bUniformZoom значение true
73 Записывает в bFlipY значение false
74 Записывает в ViewOffset значение FVector2f(0.0f, 0.0f)
75 Записывает в ViewZoom значение FVector2f(1.0f, 1.0f)
```

<a id="sym-352632"></a>

## SVEUVCanvas::GetScale

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 78 · function

```
FVector2f SVEUVCanvas::GetScale(const FGeometry & Geometry) const
```

AST · строки 78–88

```
80 Если (bUniformZoom)
82   Объявляет — float S = FMath::Max(1.0f, FMath::Min(static_cast<float>(Geometry.GetLocalSize().X), static_cast<float>(Geometry.GetLocalSize().Y)));
83   Возвращает FVector2f(S, S)
85 Возвращает FVector2f( FMath::Max(1.0f, static_cast<float>(Geometry.GetLocalSize().X)), FMath::Max(1.0f, static_cast<float>(Geometry.GetLocalSize().Y)))
```

<a id="sym-352633"></a>

## SVEUVCanvas::ScreenToNormalized

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 90 · function

```
FVector2f SVEUVCanvas::ScreenToNormalized(const FGeometry & Geometry,FVector2f ScreenPos) const
```

AST · строки 90–94

```
92 Объявляет — FVector2f Local = FVector2f(Geometry.AbsoluteToLocal(FVector2D(ScreenPos.X, ScreenPos.Y)));
93 Возвращает Local / GetScale(Geometry)
```

<a id="sym-352634"></a>

## SVEUVCanvas::ScreenToDataUV

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 96 · function

```
FVector2f SVEUVCanvas::ScreenToDataUV(const FGeometry & Geometry,FVector2f ScreenPos) const
```

AST · строки 96–105

```
98 Объявляет — FVector2f Norm = ScreenToNormalized(Geometry, ScreenPos);
99 Объявляет — FVector2f UV = (Norm - ViewOffset) / ViewZoom;
100 Если (bFlipY)
102   Записывает в UV.Y значение -UV.Y
104 Возвращает UV
```

<a id="sym-352635"></a>

## SVEUVCanvas::FitToContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 107 · function

```
void SVEUVCanvas::FitToContent()
```

AST · строки 107–155

```
109 Записывает в ViewOffset значение FVector2f(0.0f, 0.0f)
110 Записывает в ViewZoom значение FVector2f(1.0f, 1.0f)
112 Если (!HasContent())
114   Завершает вызов без значения
117 Объявляет — FBox2f Bounds = GetContentBounds();
118 Объявляет — FVector2f Extent = Bounds.Max - Bounds.Min;
119 Если (Extent.X < FLT_EPSILON || Extent.Y < FLT_EPSILON)
121   Завершает вызов без значения
124 Объявляет — FVector2f LocalSize(GetCachedGeometry().GetLocalSize().X, GetCachedGeometry().GetLocalSize().Y);
125 Объявляет — FVector2f Scale = GetScale(GetCachedGeometry());
126 Объявляет — float NormWidth = LocalSize.X / Scale.X;
127 Объявляет — float NormHeight = LocalSize.Y / Scale.Y;
129 Объявляет — constexpr float Margin = 0.05f;
130 Объявляет — float AvailableWidth = NormWidth - Margin * 2.0f;
131 Объявляет — float AvailableHeight = NormHeight - Margin * 2.0f;
133 Если (bUniformZoom)
135   Объявляет — float Zoom = FMath::Max(1e-6f, FMath::Min(AvailableWidth / Extent.X, AvailableHeight / Extent.Y));
136   Записывает в ViewZoom значение FVector2f(Zoom, Zoom)
138 Иначе
140   Записывает в ViewZoom.X значение FMath::Max(1e-6f, AvailableWidth / Extent.X)
141   Записывает в ViewZoom.Y значение FMath::Max(1e-6f, AvailableHeight / Extent.Y)
144 Записывает в ViewOffset.X значение Margin - Bounds.Min.X * ViewZoom.X
145 Если (bFlipY)
147   Записывает в ViewOffset.Y значение Margin + Bounds.Max.Y * ViewZoom.Y
149 Иначе
151   Записывает в ViewOffset.Y значение Margin - Bounds.Min.Y * ViewZoom.Y
154 Вызывает OnViewChanged.ExecuteIfBound()
```

<a id="sym-352636"></a>

## SVEUVCanvas::DrawGrid

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 157 · function

```
int32 SVEUVCanvas::DrawGrid(FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin,FVector2f AbsOrigin,FVector2f ViewportSize) const
```

AST · строки 157–281

```
165 Объявляет — auto DrawLine = [&](FVector2f A, FVector2f B, const FLinearColor& Color, float Thickness = 1.0f) { FSlateDrawElement::MakeLines( OutDrawElements, LayerId, FPaintGeometry(), { FVector2D(A), FVector2D(B) }, ESlateDrawEffect::None, Color, true, Thickness); };
174 Объявляет — FVector2f ViewMin, ViewMax;
175 Записывает в ViewMin.X значение ((AbsOrigin.X - Origin.X) / Scale.X - ViewOffset.X) / ViewZoom.X
176 Записывает в ViewMax.X значение ((AbsOrigin.X + ViewportSize.X - Origin.X) / Scale.X - ViewOffset.X) / ViewZoom.X
178 Если (bFlipY)
180   Записывает в ViewMin.Y значение -((AbsOrigin.Y + ViewportSize.Y - Origin.Y) / Scale.Y - ViewOffset.Y) / ViewZoom.Y
181   Записывает в ViewMax.Y значение -((AbsOrigin.Y - Origin.Y) / Scale.Y - ViewOffset.Y) / ViewZoom.Y
183 Иначе
185   Записывает в ViewMin.Y значение ((AbsOrigin.Y - Origin.Y) / Scale.Y - ViewOffset.Y) / ViewZoom.Y
186   Записывает в ViewMax.Y значение ((AbsOrigin.Y + ViewportSize.Y - Origin.Y) / Scale.Y - ViewOffset.Y) / ViewZoom.Y
189 Объявляет — float Extent = FMath::Max(ViewMax.X - ViewMin.X, ViewMax.Y - ViewMin.Y);
190 Если (Extent < FLT_EPSILON)
192   Возвращает LayerId
195 Объявляет — float StepPacing = Extent / 16.0f;
196 Объявляет — float GridStep = FMath::Pow(10.0f, FMath::FloorToFloat(FMath::LogX(10.0f, StepPacing)));
198 Если (StepPacing / GridStep > 5.0f)
200   Обновляет GridStep операцией *= с 5.0f
202 Иначе
202   Если (StepPacing / GridStep > 2.0f)
204     Обновляет GridStep операцией *= с 2.0f
207 Объявляет — FLinearColor GridColor(0.15f, 0.15f, 0.15f, 1.0f);
208 Объявляет — FLinearColor XAxisColor = FLinearColor::Red;
209 Объявляет — FLinearColor YAxisColor = FLinearColor::Green;
212 Объявляет — int32 TickDecimals = FMath::Max(0, FMath::CeilToInt32(-FMath::LogX(10.0f, GridStep)));
213 Объявляет — auto FormatTick = [TickDecimals](float Value) -> FString { ANSICHAR Buf[64]; FCStringAnsi::Snprintf(Buf, sizeof(Buf), "%.*f", TickDecimals, Value); return FString(Buf); };
219 Объявляет — FSlateFontInfo TickFont = FCoreStyle::Get().GetFontStyle("SmallFont");
220 Записывает в TickFont.Size значение 11
222 Объявляет — constexpr int32 MaxGridLines = 128;
226 Объявляет — int32 Count = 0;
227 Цикл — for (float X = FMath::FloorToFloat(ViewMin.X / GridStep) * GridStep; X <= ViewMax.X && Count < MaxGridLines; X += GridStep, Count++)
229   Вызывает DrawLine(UVToScreen(FVector2f(X, ViewMin.Y), Scale, Origin), UVToScreen(FVector2f(X, ViewMax.Y), Scale, Origin), GridColor)
231   Объявляет — FVector2f TickPos = UVToScreen(FVector2f(X, 0), Scale, Origin);
232   Объявляет — FString XLabel = FormatTick(X);
233   Объявляет — float CharY = TickPos.Y + 4.0f;
234   Цикл — for (int32 CharIdx = 0; CharIdx < XLabel.Len(); CharIdx++)
236     Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, FPaintGeometry(FVector2D(TickPos.X - 4, CharY), FVector2D(14, 14), 1.0f), XLabel.Mid(CharIdx, 1), TickFont, ESlateDrawEffect::None, GridColor)
240     Обновляет CharY операцией += с 12.0f
247 Объявляет — int32 Count = 0;
248 Цикл — for (float Y = FMath::FloorToFloat(ViewMin.Y / GridStep) * GridStep; Y <= ViewMax.Y && Count < MaxGridLines; Y += GridStep, Count++)
250   Вызывает DrawLine(UVToScreen(FVector2f(ViewMin.X, Y), Scale, Origin), UVToScreen(FVector2f(ViewMax.X, Y), Scale, Origin), GridColor)
252   Объявляет — FVector2f TickPos = UVToScreen(FVector2f(0, Y), Scale, Origin);
253   Объявляет — FString YLabel = FormatTick(Y);
254   Объявляет — float LabelWidth = YLabel.Len() * 7.0f;
255   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, FPaintGeometry(FVector2D(TickPos.X - LabelWidth - 4.0f, TickPos.Y - 7.0f), FVector2D(LabelWidth + 4.0f, 14), 1.0f), YLabel, TickFont, ESlateDrawEffect::None, GridColor)
263 Если (ShouldDrawUnitBox())
265   Объявляет — FLinearColor UnitBoxColor(0.4f, 0.4f, 0.4f, 1.0f);
266   Объявляет — FVector2f C00 = UVToScreen(FVector2f(0, 0), Scale, Origin);
267   Объявляет — FVector2f C10 = UVToScreen(FVector2f(1, 0), Scale, Origin);
268   Объявляет — FVector2f C11 = UVToScreen(FVector2f(1, 1), Scale, Origin);
269   Объявляет — FVector2f C01 = UVToScreen(FVector2f(0, 1), Scale, Origin);
270   Вызывает DrawLine(C00, C10, UnitBoxColor, 2.0f)
271   Вызывает DrawLine(C10, C11, UnitBoxColor, 2.0f)
272   Вызывает DrawLine(C11, C01, UnitBoxColor, 2.0f)
273   Вызывает DrawLine(C01, C00, UnitBoxColor, 2.0f)
277 Вызывает DrawLine(UVToScreen(FVector2f(ViewMin.X, 0), Scale, Origin), UVToScreen(FVector2f(ViewMax.X, 0), Scale, Origin), XAxisColor, 1.5f)
278 Вызывает DrawLine(UVToScreen(FVector2f(0, ViewMin.Y), Scale, Origin), UVToScreen(FVector2f(0, ViewMax.Y), Scale, Origin), YAxisColor, 1.5f)
280 Возвращает LayerId + 1
```

<a id="sym-352637"></a>

## SVEUVCanvas::DrawGrid::__anon3eadbbbc0202

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 166 · function

```
SVEUVCanvas::DrawGrid::__anon3eadbbbc0202(FVector2f A, FVector2f B, const FLinearColor& Color, float Thickness = 1.0f)
```

Лямбда AST · строки 166–171

```
165 Захват лямбды — [&]
167 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, FPaintGeometry(), { FVector2D(A), FVector2D(B) }, ESlateDrawEffect::None, Color, true, Thickness)
```

<a id="sym-352638"></a>

## SVEUVCanvas::DrawGrid::__anon3eadbbbc0302

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 214 · function

```
FString SVEUVCanvas::DrawGrid::__anon3eadbbbc0302(float Value)
```

Лямбда AST · строки 214–218

```
213 Захват лямбды — [TickDecimals]
215 Объявляет — ANSICHAR Buf[64];
216 Вызывает FCStringAnsi::Snprintf(Buf, sizeof(Buf), "%.*f", TickDecimals, Value)
217 Возвращает FString(Buf)
```

<a id="sym-352639"></a>

## SVEUVCanvas::Tick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 283 · function

```
void SVEUVCanvas::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 283–290

```
285 Если (bPendingFitToContent && GetCachedGeometry().GetLocalSize().X > 0 && GetCachedGeometry().GetLocalSize().Y > 0)
287   Записывает в bPendingFitToContent значение false
288   Вызывает FitToContent()
```

<a id="sym-352640"></a>

## SVEUVCanvas::OnPaint

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 292 · function

```
int32 SVEUVCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 292–327

```
297 Если (!HasContent())
299   Возвращает LayerId
302 Объявляет — FVector2f AbsOrigin(AllottedGeometry.AbsolutePosition.X, AllottedGeometry.AbsolutePosition.Y);
303 Объявляет — FVector2f AbsSize(AllottedGeometry.GetAbsoluteSize().X, AllottedGeometry.GetAbsoluteSize().Y);
305 Объявляет — FVector2f Scale;
306 Если (bUniformZoom)
308   Объявляет — float S = FMath::Min(AbsSize.X, AbsSize.Y);
309   Записывает в Scale значение FVector2f(S, S)
311 Иначе
313   Записывает в Scale значение AbsSize
316 Если (Scale.X < 1.0f || Scale.Y < 1.0f)
318   Возвращает LayerId
321 Объявляет — FVector2f Origin = AbsOrigin;
323 Записывает в LayerId значение DrawGrid(OutDrawElements, LayerId, Scale, Origin, AbsOrigin, AbsSize)
324 Записывает в LayerId значение PaintContent(AllottedGeometry, OutDrawElements, LayerId, Scale, Origin)
326 Возвращает LayerId
```

<a id="sym-352641"></a>

## SVEUVCanvas::ComputeDesiredSize

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 329 · function

```
FVector2D SVEUVCanvas::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами FLT_MAX, FLT_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает FVector2D(FLT_MAX, FLT_MAX)
```

<a id="sym-352642"></a>

## SVEUVCanvas::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 334 · function

```
FReply SVEUVCanvas::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 334–346

```
336 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton || MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
339   Записывает в bIsPanning значение true
340   Записывает в PanStart значение FVector2f(MouseEvent.GetScreenSpacePosition().X, MouseEvent.GetScreenSpacePosition().Y)
341   Записывает в PanOffsetStart значение ViewOffset
342   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
345 Возвращает FReply::Unhandled()
```

<a id="sym-352643"></a>

## SVEUVCanvas::OnMouseButtonUp

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 348 · function

```
FReply SVEUVCanvas::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 348–356

```
350 Если (bIsPanning)
352   Записывает в bIsPanning значение false
353   Возвращает FReply::Handled().ReleaseMouseCapture()
355 Возвращает FReply::Unhandled()
```

<a id="sym-352644"></a>

## SVEUVCanvas::OnMouseMove

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 358 · function

```
FReply SVEUVCanvas::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 358–370

```
360 Если (bIsPanning)
362   Объявляет — FVector2f Current(MouseEvent.GetScreenSpacePosition().X, MouseEvent.GetScreenSpacePosition().Y);
363   Объявляет — FVector2f Scale = GetScale(MyGeometry);
364   Объявляет — FVector2f Delta = (Current - PanStart) / (Scale * MyGeometry.Scale);
365   Записывает в ViewOffset значение PanOffsetStart + Delta
366   Вызывает OnViewChanged.ExecuteIfBound()
367   Возвращает FReply::Handled()
369 Возвращает FReply::Unhandled()
```

<a id="sym-352645"></a>

## SVEUVCanvas::OnMouseWheel

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 372 · function

```
FReply SVEUVCanvas::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 372–385

```
374 Объявляет — FVector2f NormPos = ScreenToNormalized(MyGeometry, FVector2f(MouseEvent.GetScreenSpacePosition()));
375 Объявляет — FVector2f NormUV = (NormPos - ViewOffset) / ViewZoom;
377 Объявляет — float ZoomDelta = MouseEvent.GetWheelDelta() > 0 ? 1.1f : 1.0f / 1.1f;
378 Записывает в ViewZoom.X значение FMath::Clamp(ViewZoom.X * ZoomDelta, 1e-6f, 1e6f)
379 Записывает в ViewZoom.Y значение FMath::Clamp(ViewZoom.Y * ZoomDelta, 1e-6f, 1e6f)
381 Записывает в ViewOffset значение NormPos - NormUV * ViewZoom
383 Вызывает OnViewChanged.ExecuteIfBound()
384 Возвращает FReply::Handled()
```

<a id="sym-352646"></a>

## SVEUVMeshViewport::Construct

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 387 · function

```
void SVEUVMeshViewport::Construct(const FArguments & InArgs)
```

AST · строки 387–397

```
389 Вызывает SVEUVCanvas::Construct(SVEUVCanvas::FArguments())
392 Если (UMaterialInterface* Mat = LoadObject<UMaterialInterface>(nullptr, TEXT("/VEUV/M_VeuvDebugUVGrid")))
394   Записывает в GridMaterialBrush значение MakeShared<FSlateMaterialBrush>(FVector2D(64, 64))
395   Вызывает GridMaterialBrush->SetMaterial(Mat)
```

<a id="sym-352647"></a>

## SVEUVMeshViewport::BuildMesh

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 399 · function

```
void SVEUVMeshViewport::BuildMesh(TSharedPtr<VEUV::FDebugCapture> InCapture,EVEUVVisualizationMode Mode)
```

AST · строки 399–479

```
401 Записывает в bUniformZoom значение true
402 Записывает в bFlipY значение false
403 Записывает в bUseMaterialBrush значение (Mode == EVEUVVisualizationMode::UVLayout)
405 Записывает в Capture значение InCapture
406 Объявляет — const VEUV::FResult& Result = Capture->Result;
407 Объявляет — const TArray<FVector2f>& UVs = Result.VertexUVs;
408 Объявляет — const TArray<FIntVector>& Faces = Result.OutputMesh.Faces;
410 Если (Mode == EVEUVVisualizationMode::Faces)
413   Объявляет — int32 NumFaces = Faces.Num();
414   Вызывает Vertices.SetNumUninitialized(NumFaces * 3)
415   Вызывает Indices.SetNumUninitialized(NumFaces * 3)
417   Цикл — for (int32 i = 0; i < NumFaces; i++)
419     Объявляет — const FIntVector& Face = Faces[i];
420     Объявляет — FColor Color = ChartToColor(i);
422     Записывает в Vertices[i * 3 + 0] значение { UVs[Face.X], Color }
423     Записывает в Vertices[i * 3 + 1] значение { UVs[Face.Y], Color }
424     Записывает в Vertices[i * 3 + 2] значение { UVs[Face.Z], Color }
426     Записывает в Indices[i * 3 + 0] значение static_cast<uint32>(i * 3 + 0)
427     Записывает в Indices[i * 3 + 1] значение static_cast<uint32>(i * 3 + 1)
428     Записывает в Indices[i * 3 + 2] значение static_cast<uint32>(i * 3 + 2)
431   Завершает вызов без значения
435 Объявляет — TArray<FColor> VertexColors;
436 Вызывает VertexColors.SetNumZeroed(UVs.Num())
438 Если (Mode == EVEUVVisualizationMode::Charts)
440   Объявляет — bool bHasSelection = (LastHit.ChartIndex != INDEX_NONE);
441   Цикл — for (int32 i = 0; i < Faces.Num(); i++)
443     Объявляет — const FIntVector& Face = Faces[i];
444     Объявляет — int32 ChartIdx = Result.FaceChartIndices.IsValidIndex(i) ? Result.FaceChartIndices[i] : INDEX_NONE;
445     Объявляет — FColor Color = ChartToColor(ChartIdx);
446     Если (bHasSelection && ChartIdx != LastHit.ChartIndex)
448       Записывает в Color.R значение Color.R / 4
449       Записывает в Color.G значение Color.G / 4
450       Записывает в Color.B значение Color.B / 4
452     Записывает в VertexColors[Face.X] значение Color
453     Записывает в VertexColors[Face.Y] значение Color
454     Записывает в VertexColors[Face.Z] значение Color
457 Иначе
459   Цикл — for (int32 i = 0; i < UVs.Num(); i++)
461     Записывает в VertexColors[i] значение UVToColor(UVs[i])
465 Вызывает Vertices.SetNumUninitialized(UVs.Num())
466 Цикл — for (int32 i = 0; i < UVs.Num(); i++)
468   Записывает в Vertices[i] значение { UVs[i], VertexColors[i] }
471 Вызывает Indices.SetNumUninitialized(Faces.Num() * 3)
472 Цикл — for (int32 i = 0; i < Faces.Num(); i++)
474   Объявляет — const FIntVector& Face = Faces[i];
475   Записывает в Indices[i * 3 + 0] значение static_cast<uint32>(Face.X)
476   Записывает в Indices[i * 3 + 1] значение static_cast<uint32>(Face.Y)
477   Записывает в Indices[i * 3 + 2] значение static_cast<uint32>(Face.Z)
```

<a id="sym-352648"></a>

## SVEUVMeshViewport::BuildMeshFromSnapshot

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 481 · function

```
void SVEUVMeshViewport::BuildMeshFromSnapshot(TSharedPtr<VEUV::FDebugCapture> InCapture,const VEUV::FDebugCapture::FGeometrySnapshot & Snapshot)
```

AST · строки 481–503

```
483 Записывает в bUniformZoom значение true
484 Записывает в bFlipY значение false
485 Записывает в bUseMaterialBrush значение true
486 Записывает в Capture значение InCapture
489 Вызывает Vertices.SetNumUninitialized(Snapshot.VertexUVs.Num())
490 Цикл — for (int32 i = 0; i < Snapshot.VertexUVs.Num(); i++)
492   Записывает в Vertices[i] значение { Snapshot.VertexUVs[i], UVToColor(Snapshot.VertexUVs[i]) }
495 Вызывает Indices.SetNumUninitialized(Snapshot.Faces.Num() * 3)
496 Цикл — for (int32 i = 0; i < Snapshot.Faces.Num(); i++)
498   Объявляет — const FInt32Vector3& Face = Snapshot.Faces[i];
499   Записывает в Indices[i * 3 + 0] значение static_cast<uint32>(Face.X)
500   Записывает в Indices[i * 3 + 1] значение static_cast<uint32>(Face.Y)
501   Записывает в Indices[i * 3 + 2] значение static_cast<uint32>(Face.Z)
```

<a id="sym-352649"></a>

## SVEUVMeshViewport::ClearContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 505 · function

```
void SVEUVMeshViewport::ClearContent()
```

AST · строки 505–512

```
507 Вызывает Vertices.Reset()
508 Вызывает Indices.Reset()
509 Вызывает Capture.Reset()
510 Записывает в LastHit значение FVEUVHitResult()
511 Записывает в bIsDraggingSelection значение false
```

<a id="sym-352650"></a>

## SVEUVMeshViewport::GetContentBounds

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 514 · function

```
FBox2f SVEUVMeshViewport::GetContentBounds() const
```

AST · строки 514–526

```
516 Объявляет — FVector2f Min(FLT_MAX, FLT_MAX);
517 Объявляет — FVector2f Max(-FLT_MAX, -FLT_MAX);
518 Перебор — for (const FMeshVertex& V : Vertices)
520   Записывает в Min.X значение FMath::Min(Min.X, V.UV.X)
521   Записывает в Min.Y значение FMath::Min(Min.Y, V.UV.Y)
522   Записывает в Max.X значение FMath::Max(Max.X, V.UV.X)
523   Записывает в Max.Y значение FMath::Max(Max.Y, V.UV.Y)
525 Возвращает FBox2f(Min, Max)
```

<a id="sym-352651"></a>

## SVEUVMeshViewport::PaintContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 528 · function

```
int32 SVEUVMeshViewport::PaintContent(const FGeometry & Geometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin) const
```

AST · строки 528–612

```
531 Объявляет — const FSlateBrush* Brush = (bUseMaterialBrush && GridMaterialBrush.IsValid()) ? GridMaterialBrush.Get() : FCoreStyle::Get().GetDefaultBrush();
534 Объявляет — TArray<FSlateVertex> SlateVerts;
535 Вызывает SlateVerts.SetNumUninitialized(Vertices.Num())
536 Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
538   Объявляет — const FMeshVertex& Vertex = Vertices[i];
539   Объявляет — FVector2f ScreenPos = UVToScreen(Vertex.UV, Scale, Origin);
540   Объявляет — FSlateVertex& SV = SlateVerts[i];
541   Записывает в SV.Position.X значение ScreenPos.X
542   Записывает в SV.Position.Y значение ScreenPos.Y
543   Записывает в SV.TexCoords[0] значение Vertex.UV.X
544   Записывает в SV.TexCoords[1] значение Vertex.UV.Y
545   Записывает в SV.TexCoords[2] значение 1.0f
546   Записывает в SV.TexCoords[3] значение 1.0f
547   Записывает в SV.Color значение Vertex.Color
548   Записывает в SV.MaterialTexCoords значение FVector2f(Vertex.UV.X, Vertex.UV.Y)
549   Записывает в SV.PixelSize[0] значение 1
550   Записывает в SV.PixelSize[1] значение 1
554 Объявляет — FSlateResourceHandle ResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*Brush);
555 Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId, ResourceHandle, SlateVerts, Indices, nullptr, 0, 0, ESlateDrawEffect::None)
558 Если (bShowWireframe)
560   Объявляет — TArray<FSlateVertex> WireVerts = SlateVerts;
563   Вызывает ParallelFor(Indices.Num() / 3, [&](int32 t) { const int32 i = t * 3; FVector2f A(WireVerts[Indices[i]].Position.X, WireVerts[Indices[i]].Position.Y); FVector2f B(WireVerts[Indices[i + 1]].Position.X, WireVerts[Indices[i + 1]].Position.Y); FVector2f C(WireVerts[Indices[i + 2]].Position.X, WireVerts[Indices[i + 2]].Position.Y); float ScreenArea = 0.5f * FMath::Abs((B.X - A.X) * (C.Y - A.Y) - (C.X - A.X) * (B.Y - A.Y)); uint8 Alpha = static_cast<uint8>(FMath::Clamp(ScreenArea / 50.0f, 0.0f, 1.0f) * 255.0f); WireVerts[Indices[i]].Color = FColor(0, 0, 0, Alpha); WireVerts[Indices[i + 1]].Color = FColor(0, 0, 0, Alpha); WireVerts[Indices[i + 2]].Color = FColor(0, 0, 0, Alpha); })
578   Объявляет — FSlateResourceHandle WireResourceHandle = FSlateApplication::Get().GetRenderer()->GetResourceHandle(*FCoreStyle::Get().GetDefaultBrush());
579   Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LayerId + 2, WireResourceHandle, WireVerts, Indices, nullptr, 0, 0, ESlateDrawEffect::PreMultipliedAlpha, ESlateBatchDrawFlag::Wireframe)
583 Если (Capture.IsValid())
585   Перебор — for (const VEUV::FDebugCapture::FChartEVDebug& EV : Capture->ChartEVs)
587     Объявляет — FVector2f Center = UVToScreen(EV.Mean, Scale, Origin);
588     Объявляет — FVector2f End0 = UVToScreen(EV.Mean + EV.EV0, Scale, Origin);
589     Объявляет — FVector2f End1 = UVToScreen(EV.Mean + EV.EV1, Scale, Origin);
591     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 1, FPaintGeometry(), { FVector2D(Center), FVector2D(End0) }, ESlateDrawEffect::None, FLinearColor(0, 1, 1), true, 2.0f)
593     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 1, FPaintGeometry(), { FVector2D(Center), FVector2D(End1) }, ESlateDrawEffect::None, FLinearColor(1, 0, 1), true, 2.0f)
599 Если (LastHit.FaceIndex != INDEX_NONE)
601   Объявляет — FVector2f HitScreen = UVToScreen(LastHit.UV, Scale, Origin);
602   Объявляет — constexpr float Arm = 8.0f;
603   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 2, FPaintGeometry(), { FVector2D(HitScreen.X - Arm, HitScreen.Y), FVector2D(HitScreen.X + Arm, HitScreen.Y) }, ESlateDrawEffect::None, FLinearColor::White, true, 2.0f)
606   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 2, FPaintGeometry(), { FVector2D(HitScreen.X, HitScreen.Y - Arm), FVector2D(HitScreen.X, HitScreen.Y + Arm) }, ESlateDrawEffect::None, FLinearColor::White, true, 2.0f)
611 Возвращает LayerId + 3
```

<a id="sym-352652"></a>

## SVEUVMeshViewport::PaintContent::__anon3eadbbbc0402

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 564 · function

```
SVEUVMeshViewport::PaintContent::__anon3eadbbbc0402(int32 t)
```

Лямбда AST · строки 564–576

```
563 Захват лямбды — [&]
565 Объявляет — const int32 i = t * 3;
566 Объявляет — FVector2f A(WireVerts[Indices[i]].Position.X, WireVerts[Indices[i]].Position.Y);
567 Объявляет — FVector2f B(WireVerts[Indices[i + 1]].Position.X, WireVerts[Indices[i + 1]].Position.Y);
568 Объявляет — FVector2f C(WireVerts[Indices[i + 2]].Position.X, WireVerts[Indices[i + 2]].Position.Y);
570 Объявляет — float ScreenArea = 0.5f * FMath::Abs((B.X - A.X) * (C.Y - A.Y) - (C.X - A.X) * (B.Y - A.Y));
571 Объявляет — uint8 Alpha = static_cast<uint8>(FMath::Clamp(ScreenArea / 50.0f, 0.0f, 1.0f) * 255.0f);
573 Записывает в WireVerts[Indices[i]].Color значение FColor(0, 0, 0, Alpha)
574 Записывает в WireVerts[Indices[i + 1]].Color значение FColor(0, 0, 0, Alpha)
575 Записывает в WireVerts[Indices[i + 2]].Color значение FColor(0, 0, 0, Alpha)
```

<a id="sym-352653"></a>

## SVEUVMeshViewport::HitTest

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 614 · function

```
bool SVEUVMeshViewport::HitTest(const FGeometry & Geometry,FVector2f ScreenPos,FVEUVHitResult & OutHit) const
```

AST · строки 614–641

```
616 Если (!Capture.IsValid() || Indices.IsEmpty())
618   Возвращает false
621 Объявляет — FVector2f UV = ScreenToDataUV(Geometry, ScreenPos);
622 Записывает в OutHit.UV значение UV
624 Объявляет — const TArray<FIntVector>& Faces = Capture->Result.OutputMesh.Faces;
625 Объявляет — const TArray<FVector2f>& UVs = Capture->Result.VertexUVs;
627 Цикл — for (int32 i = 0; i < Faces.Num(); i++)
629   Объявляет — const FIntVector& Face = Faces[i];
630   Объявляет — FVector Bary = FMath::GetBaryCentric2D( FVector2D(UV), FVector2D(UVs[Face.X]), FVector2D(UVs[Face.Y]), FVector2D(UVs[Face.Z]));
633   Если (Bary.X >= 0.0f && Bary.Y >= 0.0f && Bary.Z >= 0.0f)
635     Записывает в OutHit.FaceIndex значение i
636     Записывает в OutHit.ChartIndex значение Capture->Result.FaceChartIndices.IsValidIndex(i) ? Capture->Result.FaceChartIndices[i] : INDEX_NONE
637     Возвращает true
640 Возвращает false
```

<a id="sym-352654"></a>

## SVEUVMeshViewport::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 643 · function

```
FReply SVEUVMeshViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 643–663

```
645 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
647   Объявляет — FVector2f ScreenPos(MouseEvent.GetScreenSpacePosition().X, MouseEvent.GetScreenSpacePosition().Y);
648   Объявляет — FVEUVHitResult Hit;
649   Если (HitTest(MyGeometry, ScreenPos, Hit))
651     Записывает в LastHit значение Hit
653   Иначе
655     Записывает в LastHit значение FVEUVHitResult()
657   Вызывает OnSelectionChanged.ExecuteIfBound(LastHit)
658   Записывает в bIsDraggingSelection значение true
659   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
662 Возвращает SVEUVCanvas::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-352655"></a>

## SVEUVMeshViewport::OnMouseButtonDoubleClick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 665 · function

```
FReply SVEUVMeshViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 665–680

```
667 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
669   Объявляет — FVector2f ScreenPos(MouseEvent.GetScreenSpacePosition().X, MouseEvent.GetScreenSpacePosition().Y);
670   Объявляет — FVEUVHitResult Hit;
671   Если (HitTest(MyGeometry, ScreenPos, Hit))
673     Записывает в LastHit значение Hit
674     Вызывает OnSelectionChanged.ExecuteIfBound(LastHit)
675     Вызывает OnDoubleClick.ExecuteIfBound(LastHit)
677   Возвращает FReply::Handled()
679 Возвращает FReply::Unhandled()
```

<a id="sym-352656"></a>

## SVEUVMeshViewport::OnMouseButtonUp

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 682 · function

```
FReply SVEUVMeshViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 682–690

```
684 Если (bIsDraggingSelection)
686   Записывает в bIsDraggingSelection значение false
687   Возвращает FReply::Handled().ReleaseMouseCapture()
689 Возвращает SVEUVCanvas::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-352657"></a>

## SVEUVMeshViewport::OnMouseMove

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 692 · function

```
FReply SVEUVMeshViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 692–711

```
694 Если (bIsDraggingSelection)
696   Объявляет — FVector2f ScreenPos(MouseEvent.GetScreenSpacePosition().X, MouseEvent.GetScreenSpacePosition().Y);
697   Объявляет — FVEUVHitResult Hit;
698   Если (HitTest(MyGeometry, ScreenPos, Hit))
700     Записывает в LastHit значение Hit
702   Иначе
704     Записывает в LastHit значение FVEUVHitResult()
706   Вызывает OnSelectionChanged.ExecuteIfBound(LastHit)
707   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
708   Возвращает FReply::Handled()
710 Возвращает SVEUVCanvas::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-352658"></a>

## SVEUVPlotViewport::Construct

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 713 · function

```
void SVEUVPlotViewport::Construct(const FArguments & InArgs)
```

AST · строки 713–716

```
715 Вызывает SVEUVCanvas::Construct(SVEUVCanvas::FArguments())
```

<a id="sym-352659"></a>

## SVEUVPlotViewport::BuildPlot

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 718 · function

```
void SVEUVPlotViewport::BuildPlot(TArray<FPlotSeries> && InSeries)
```

AST · строки 718–725

```
720 Записывает в bUniformZoom значение false
721 Записывает в bFlipY значение true
723 Записывает в PlotSeries значение MoveTemp(InSeries)
724 Вызывает HiddenSeries.Reset()
```

<a id="sym-352660"></a>

## SVEUVPlotViewport::ClearContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 727 · function

```
void SVEUVPlotViewport::ClearContent()
```

AST · строки 727–732

```
729 Вызывает PlotSeries.Reset()
730 Вызывает HiddenSeries.Reset()
731 Вызывает LegendEntryBounds.Reset()
```

<a id="sym-352661"></a>

## SVEUVPlotViewport::GetContentBounds

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 734 · function

```
FBox2f SVEUVPlotViewport::GetContentBounds() const
```

AST · строки 734–754

```
736 Объявляет — FVector2f Min(FLT_MAX, FLT_MAX);
737 Объявляет — FVector2f Max(-FLT_MAX, -FLT_MAX);
738 Перебор — for (const FPlotSeries& Series : PlotSeries)
740   Если (HiddenSeries.Contains(Series.Label))
742     Переходит к следующей итерации — continue;
744   Перебор — for (const FVector2f& P : Series.Points)
746     Объявляет — float Y = TransformY(P.Y);
747     Записывает в Min.X значение FMath::Min(Min.X, P.X)
748     Записывает в Min.Y значение FMath::Min(Min.Y, Y)
749     Записывает в Max.X значение FMath::Max(Max.X, P.X)
750     Записывает в Max.Y значение FMath::Max(Max.Y, Y)
753 Возвращает FBox2f(Min, Max)
```

<a id="sym-352662"></a>

## SVEUVPlotViewport::PaintContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 756 · function

```
int32 SVEUVPlotViewport::PaintContent(const FGeometry & Geometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin) const
```

AST · строки 756–826

```
758 Объявляет — FVector2f AbsOrigin(Geometry.AbsolutePosition.X, Geometry.AbsolutePosition.Y);
759 Объявляет — FVector2f AbsSize(Geometry.GetAbsoluteSize().X, Geometry.GetAbsoluteSize().Y);
762 Перебор — for (const FPlotSeries& Series : PlotSeries)
764   Если (Series.Points.Num() < 2 || HiddenSeries.Contains(Series.Label))
766     Переходит к следующей итерации — continue;
769   Объявляет — TArray<FVector2D> LinePoints;
770   Вызывает LinePoints.Reserve(Series.Points.Num())
771   Перебор — for (const FVector2f& P : Series.Points)
773     Вызывает LinePoints.Add(FVector2D(UVToScreen(FVector2f(P.X, TransformY(P.Y)), Scale, Origin)))
776   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Series.Color, true, 2.0f)
782 Вызывает LegendEntryBounds.Reset()
784 Объявляет — FSlateFontInfo LegendFont = FCoreStyle::Get().GetFontStyle("SmallFont");
785 Записывает в LegendFont.Size значение 10
786 Объявляет — constexpr float LegendPadding = 8.0f;
787 Объявляет — constexpr float LineWidth = 20.0f;
788 Объявляет — constexpr float EntryHeight = 16.0f;
789 Объявляет — constexpr float LegendTotalWidth = 100.0f;
792 Объявляет — float LocalLegendX = Geometry.GetLocalSize().X - LegendTotalWidth;
793 Объявляет — float LocalLegendY = LegendPadding;
796 Объявляет — float LegendX = AbsOrigin.X + AbsSize.X - LegendTotalWidth;
797 Объявляет — float LegendY = AbsOrigin.Y + LegendPadding;
799 Цикл — for (int32 i = 0; i < PlotSeries.Num(); i++)
801   Объявляет — const FPlotSeries& Series = PlotSeries[i];
802   Объявляет — bool bHidden = HiddenSeries.Contains(Series.Label);
803   Объявляет — FLinearColor DrawColor = bHidden ? FLinearColor(Series.Color.R * 0.3f, Series.Color.G * 0.3f, Series.Color.B * 0.3f, 0.5f) : Series.Color;
808   Вызывает LegendEntryBounds.Add(FBox2f( FVector2f(LocalLegendX, LocalLegendY), FVector2f(LocalLegendX + LegendTotalWidth, LocalLegendY + EntryHeight)))
812   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 1, FPaintGeometry(), { FVector2D(LegendX, LegendY + EntryHeight * 0.5), FVector2D(LegendX + LineWidth, LegendY + EntryHeight * 0.5) }, ESlateDrawEffect::None, DrawColor, true, 3.0f)
816   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId + 1, FPaintGeometry(FVector2D(LegendX + LineWidth + 4.0f, LegendY), FVector2D(80, EntryHeight), 1.0f), Series.Label, LegendFont, ESlateDrawEffect::None, DrawColor)
820   Обновляет LegendY операцией += с EntryHeight + 2.0f
821   Обновляет LocalLegendY операцией += с EntryHeight + 2.0f
825 Возвращает LayerId + 2
```

<a id="sym-352663"></a>

## SVEUVPlotViewport::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 828 · function

```
FReply SVEUVPlotViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 828–857

```
830 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
832   Объявляет — FVector2D LocalPos2D = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
833   Объявляет — FVector2f LocalPos(LocalPos2D.X, LocalPos2D.Y);
834   Цикл — for (int32 i = 0; i < LegendEntryBounds.Num() && i < PlotSeries.Num(); i++)
836     Объявляет — const FBox2f& Bounds = LegendEntryBounds[i];
837     Если (LocalPos.X >= Bounds.Min.X && LocalPos.X <= Bounds.Max.X && LocalPos.Y >= Bounds.Min.Y && LocalPos.Y <= Bounds.Max.Y)
840       Объявляет — const FString& Label = PlotSeries[i].Label;
841       Если (HiddenSeries.Contains(Label))
843         Вызывает HiddenSeries.Remove(Label)
845       Иначе
847         Вызывает HiddenSeries.Add(Label)
849       Вызывает Invalidate(EInvalidateWidgetReason::Paint)
850       Записывает в bPendingFitToContent значение true
851       Возвращает FReply::Handled()
856 Возвращает SVEUVCanvas::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-352664"></a>

## SVEUVDebugPanel::GetActiveCanvas

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 859 · function

```
SVEUVCanvas * SVEUVDebugPanel::GetActiveCanvas() const
```

AST · строки 859–866

```
861 Если (CurrentMode == EVEUVVisualizationMode::ErrorPlot)
863   Возвращает PlotViewport.Get()
865 Возвращает MeshViewport.Get()
```

<a id="sym-352665"></a>

## SVEUVDebugPanel::Construct

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 868 · function

```
void SVEUVDebugPanel::Construct(const FArguments &)
```

AST · строки 868–1309

```
870 Записывает в CaptureAddedHandle значение VEUV::FDebugHistory::Get().OnCaptureAdded.AddRaw(this, &SVEUVDebugPanel::OnCaptureAdded)
872 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("UV Layout"))).OnClicked_Lambda([this] { SetVisualizationMode(EVEUVVisualizationMode::UVLayout); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("Faces"))).OnClicked_Lambda([this] { SetVisualizationMode(EVEUVVisualizationMode::Faces); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("Charts"))).OnClicked_Lambda([this] { SetVisualizationMode(EVEUVVisualizationMode::Charts); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("Error"))).OnClicked_Lambda([this] { SetVisualizationMode(EVEUVVisualizationMode::ErrorPlot); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("Stats"))).OnClicked_Lambda([this] { SetVisualizationMode(EVEUVVisualizationMode::Stats); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton).Text(FText::FromString(TEXT("Clear"))).OnClicked_Lambda([this] { VEUV::FDebugHistory::Get().Clear(); RefreshCaptureList(); MeshViewport->Clear(); PlotViewport->Clear(); SelectedCaptureIndex = INDEX_NONE; StatsText->SetText(FText::FromString(TEXT("Cleared"))); DrawWorldDebug(); return FReply::Handled(); }) ] + SHorizontalBox::Slot().FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 4, 0) [ SNew(STextBlock).Text(FText::FromString(TEXT("Samples:"))) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SComboButton) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); auto AddEntry = [&](const FText& Label, ESampleFilter Filter) { MenuBuilder.AddMenuEntry(Label, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Filter] { SampleFilter = Filter; DrawWorldDebug(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, Filter] { return SampleFilter == Filter; }) ), NAME_None, EUserInterfaceActionType::RadioButton); }; AddEntry(NSLOCTEXT("VEUV", "SamplesNone", "None"), ESampleFilter::None); AddEntry(NSLOCTEXT("VEUV", "SamplesAll", "All"), ESampleFilter::All); AddEntry(NSLOCTEXT("VEUV", "SamplesArea", "Area"), ESampleFilter::Area); AddEntry(NSLOCTEXT("VEUV", "SamplesComplexity", "Complexity"), ESampleFilter::Complexity); AddEntry(NSLOCTEXT("VEUV", "SamplesAdaptive", "Adaptive"), ESampleFilter::Adaptive); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock).Text_Lambda([this] { switch (SampleFilter) { case ESampleFilter::None: return FText::FromString(TEXT("None")); case ESampleFilter::All: return FText::FromString(TEXT("All")); case ESampleFilter::Area: return FText::FromString(TEXT("Area")); case ESampleFilter::Complexity: return FText::FromString(TEXT("Complexity")); case ESampleFilter::Adaptive: return FText::FromString(TEXT("Adaptive")); default: return FText::FromString(TEXT("?")); } }) ] ] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return bShowVoxels ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { bShowVoxels = (State == ECheckBoxState::Checked); DrawWorldDebug(); }) [SNew(STextBlock).Text(FText::FromString(TEXT("Show Voxels")))] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SNew(SCheckBox) .IsChecked_Lambda([this] { return MeshViewport.IsValid() && MeshViewport->bShowWireframe ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (MeshViewport.IsValid()) { MeshViewport->bShowWireframe = (State == ECheckBoxState::Checked); MeshViewport->Invalidate(EInvalidateWidgetReason::Paint); } }) [SNew(STextBlock).Text(FText::FromString(TEXT("Wireframe")))] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SNew(SButton).Text(FText::FromString(TEXT("Settings"))).OnClicked_Lambda([this] { bShowSettings = !bShowSettings; if (SettingsPanel.IsValid()) { SettingsPanel->SetVisibility(bShowSettings ? EVisibility::Visible : EVisibility::Collapsed); } return FReply::Handled(); }) ] ] // Build selector + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(2) [ SNew(STextBlock).Text(FText::FromString(TEXT("Build:"))) ] + SHorizontalBox::Slot().FillWidth(1.0f).Padding(2) [ SAssignNew(BuildComboBox, SComboBox<TSharedPtr<int32>>) .OptionsSource(&ComboBoxSource) .OnGenerateWidget(this, &SVEUVDebugPanel::GenerateComboBoxRow) .OnSelectionChanged(this, &SVEUVDebugPanel::OnComboBoxSelectionChanged) [ SNew(STextBlock).Text(this, &SVEUVDebugPanel::GetSelectedComboBoxText) ] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SNew(STextBlock).Text(FText::FromString(TEXT("Snapshot:"))) ] + SHorizontalBox::Slot().FillWidth(0.5f).Padding(2) [ SAssignNew(SnapshotComboBox, SComboBox<TSharedPtr<int32>>) .OptionsSource(&SnapshotComboBoxSource) .OnGenerateWidget_Lambda([this](TSharedPtr<int32> InItem) -> TSharedRef<SWidget> { int32 Idx = *InItem; FString Label; if (Idx == INDEX_NONE) { Label = TEXT("(Result)"); } else if (Captures.IsValidIndex(SelectedCaptureIndex)) { const TArray<VEUV::FDebugCapture::FGeometrySnapshot>& Snapshots = Captures[SelectedCaptureIndex]->Snapshots; Label = Snapshots.IsValidIndex(Idx) ? Snapshots[Idx].Name : TEXT("?"); } return SNew(STextBlock).Text(FText::FromString(Label)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<int32> InItem, ESelectInfo::Type) { if (InItem.IsValid()) { SelectedSnapshotIndex = *InItem; RebuildMeshData(); } }) [ SNew(STextBlock).Text_Lambda([this] { if (SelectedSnapshotIndex == INDEX_NONE) { return FText::FromString(TEXT("(Result)")); } if (Captures.IsValidIndex(SelectedCaptureIndex)) { const TArray<VEUV::FDebugCapture::FGeometrySnapshot>& Snapshots = Captures[SelectedCaptureIndex]->Snapshots; if (Snapshots.IsValidIndex(SelectedSnapshotIndex)) { return FText::FromString(Snapshots[SelectedSnapshotIndex].Name); } } return FText::FromString(TEXT("?")); }) ] ] + SHorizontalBox::Slot().FillWidth(0.5f).VAlign(VAlign_Center).Padding(2) [ SNew(SSlider) .Value_Lambda([this] { if (!Captures.IsValidIndex(SelectedCaptureIndex) || Captures[SelectedCaptureIndex]->Snapshots.IsEmpty()) { return 0.0f; } return FMath::Clamp(static_cast<float>(SelectedSnapshotIndex) / FMath::Max(1, Captures[SelectedCaptureIndex]->Snapshots.Num() - 1), 0.0f, 1.0f); }) .OnValueChanged_Lambda([this](float Value) { if (Captures.IsValidIndex(SelectedCaptureIndex) && !Captures[SelectedCaptureIndex]->Snapshots.IsEmpty()) { SelectedSnapshotIndex = FMath::RoundToInt32(Value * (Captures[SelectedCaptureIndex]->Snapshots.Num() - 1)); RebuildMeshData(); } }) .Visibility_Lambda([this] { return (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(2) [ SNew(SComboButton) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); for (float FPS : { 8.0f, 16.0f, 24.0f, 32.0f, 64.0f, 128.0f }) { MenuBuilder.AddMenuEntry( FText::FromString(FString::Printf(TEXT("%.0f fps"), FPS)), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FPS] { PlaybackFPS = FPS; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, FPS] { return PlaybackFPS == FPS; }) ), NAME_None, EUserInterfaceActionType::RadioButton); } return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock).Text_Lambda([this] { return FText::FromString(FString::Printf(TEXT("%.0f fps"), PlaybackFPS)); }) ] .Visibility_Lambda([this] { return (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(2) [ SNew(SButton) .Text_Lambda([this] { return FText::FromString(bPlayingSnapshots ? TEXT("Stop") : TEXT("Play")); }) .OnClicked_Lambda([this] { bPlayingSnapshots = !bPlayingSnapshots; if (bPlayingSnapshots) { PlaybackAccumulator = 0.0f; bool bEOP = Captures.IsValidIndex(SelectedCaptureIndex) && SelectedSnapshotIndex >= Captures[SelectedCaptureIndex]->Snapshots.Num() - 1; if (SelectedSnapshotIndex == INDEX_NONE || bEOP) { SelectedSnapshotIndex = 0; } RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SVEUVDebugPanel::OnPlaybackTick)); } return FReply::Handled(); }) .Visibility_Lambda([this] { return (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] // Settings panel + SVerticalBox::Slot().AutoHeight().MaxHeight(300).Padding(4) [ SAssignNew(SettingsPanel, SBox) ] // Viewport container (swaps between mesh and plot) + SVerticalBox::Slot().FillHeight(1.0f).Padding(4) [ SAssignNew(ViewportContainer, SBox) ] // Status line + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.0f) [ SAssignNew(StatsText, STextBlock) .Text(FText::FromString(TEXT("Enable VEUV.Debug.CaptureEnabled to capture builds"))) ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(4, 0) [ SAssignNew(LogScaleCheckbox, SCheckBox) .IsChecked_Lambda([this] { return PlotViewport.IsValid() && PlotViewport->bLogScale ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (PlotViewport.IsValid()) { PlotViewport->bLogScale = (State == ECheckBoxState::Checked); PlotViewport->RequestFitToContent(); PlotViewport->Invalidate(EInvalidateWidgetReason::Paint); } }) .Visibility_Lambda([this] { return CurrentMode == EVEUVVisualizationMode::ErrorPlot ? EVisibility::Visible : EVisibility::Collapsed; }) [SNew(STextBlock).Text(FText::FromString(TEXT("Log")))] ] ] ]
1208 Вызывает SAssignNew(MeshViewport, SVEUVMeshViewport)
1209 Вызывает SAssignNew(PlotViewport, SVEUVPlotViewport)
1212 Вызывает ViewportContainer->SetContent(MeshViewport.ToSharedRef())
1216 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
1217 Записывает в SettingsStructData значение MakeShared<FStructOnScope>(FVEUVConfig::StaticStruct(), reinterpret_cast<uint8*>(&FVEUVConfig::Default))
1219 Объявляет — FDetailsViewArgs ViewArgs;
1220 Записывает в ViewArgs.bAllowSearch значение true
1221 Записывает в ViewArgs.bShowPropertyMatrixButton значение false
1222 Записывает в ViewArgs.bHideSelectionTip значение true
1223 Записывает в ViewArgs.bShowScrollBar значение true
1225 Объявляет — FStructureDetailsViewArgs StructArgs;
1226 Записывает в StructArgs.bShowObjects значение true
1228 Записывает в SettingsDetailsView значение PropertyModule.CreateStructureDetailView(ViewArgs, StructArgs, SettingsStructData)
1229 Вызывает SettingsDetailsView->GetDetailsView()->SetRootExpansionStates(true, true)
1230 Вызывает SettingsPanel->SetContent(SettingsDetailsView->GetWidget().ToSharedRef())
1232 Вызывает SettingsPanel->SetVisibility(EVisibility::Collapsed)
1235 Объявляет — auto ViewChangedHandler = [this] { SVEUVCanvas* Active = GetActiveCanvas(); if (StatsText.IsValid() && Active) { StatsText->SetText(FText::FromString(FString::Printf( TEXT("Zoom: (%.3f, %.3f)  Offset: (%.3f, %.3f)"), Active->GetViewZoom().X, Active->GetViewZoom().Y, Active->GetViewOffset().X, Active->GetViewOffset().Y))); } };
1246 Вызывает MeshViewport->OnViewChanged.BindLambda(ViewChangedHandler)
1247 Вызывает PlotViewport->OnViewChanged.BindLambda(ViewChangedHandler)
1250 Вызывает MeshViewport->OnSelectionChanged.BindLambda([this](const FVEUVHitResult& Hit) { if (CurrentMode == EVEUVVisualizationMode::Charts && Hit.ChartIndex != LastSelectedChart) { RebuildMeshData(); LastSelectedChart = Hit.ChartIndex; } DrawWorldDebug(); if (GEditor) { for (FLevelEditorViewportClient* VC : GEditor->GetLevelViewportClients()) { if (VC) { VC->Invalidate(); } } } })
1268 Вызывает MeshViewport->OnDoubleClick.BindLambda([this](const FVEUVHitResult& Hit) { if (Hit.FaceIndex == INDEX_NONE || !Captures.IsValidIndex(SelectedCaptureIndex)) { return; } const TSharedPtr<VEUV::FDebugCapture>& Capture = Captures[SelectedCaptureIndex]; const FIntVector& Face = Capture->Result.OutputMesh.Faces[Hit.FaceIndex]; FVector A(Capture->Result.OutputMesh.Vertices[Face.X]); FVector B(Capture->Result.OutputMesh.Vertices[Face.Y]); FVector C(Capture->Result.OutputMesh.Vertices[Face.Z]); FVector Bary = FMath::GetBaryCentric2D( FVector2D(Hit.UV), FVector2D(Capture->Result.VertexUVs[Face.X]), FVector2D(Capture->Result.VertexUVs[Face.Y]), FVector2D(Capture->Result.VertexUVs[Face.Z])); FVector WorldPos = Capture->Config.DebugWorldTransform.TransformPosition(A * Bary.X + B * Bary.Y + C * Bary.Z); if (GEditor) { for (FLevelEditorViewportClient* VC : GEditor->GetLevelViewportClients()) { if (VC && VC->IsPerspective()) { VC->SetViewLocationForOrbiting(WorldPos, 512.0f); VC->Invalidate(); break; } } } })
1304 Вызывает RefreshCaptureList()
1305 Если (Captures.Num() > 0)
1307   Вызывает SelectCapture(Captures.Num() - 1)
```

<a id="sym-352666"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0502

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 881 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0502
```

Лямбда AST · строки 881–881

```
881 Захват лямбды — [this]
881 Вызывает SetVisualizationMode(EVEUVVisualizationMode::UVLayout)
881 Возвращает FReply::Handled()
```

<a id="sym-352667"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0602

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 883 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0602
```

Лямбда AST · строки 883–883

```
883 Захват лямбды — [this]
883 Вызывает SetVisualizationMode(EVEUVVisualizationMode::Faces)
883 Возвращает FReply::Handled()
```

<a id="sym-352668"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0702

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 885 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0702
```

Лямбда AST · строки 885–885

```
885 Захват лямбды — [this]
885 Вызывает SetVisualizationMode(EVEUVVisualizationMode::Charts)
885 Возвращает FReply::Handled()
```

<a id="sym-352669"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0802

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 887 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0802
```

Лямбда AST · строки 887–887

```
887 Захват лямбды — [this]
887 Вызывает SetVisualizationMode(EVEUVVisualizationMode::ErrorPlot)
887 Возвращает FReply::Handled()
```

<a id="sym-352670"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0902

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 889 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0902
```

Лямбда AST · строки 889–889

```
889 Захват лямбды — [this]
889 Вызывает SetVisualizationMode(EVEUVVisualizationMode::Stats)
889 Возвращает FReply::Handled()
```

<a id="sym-352671"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0a02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 893 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0a02
```

Лямбда AST · строки 893–902

```
892 Захват лямбды — [this]
894 Вызывает VEUV::FDebugHistory::Get().Clear()
895 Вызывает RefreshCaptureList()
896 Вызывает MeshViewport->Clear()
897 Вызывает PlotViewport->Clear()
898 Записывает в SelectedCaptureIndex значение INDEX_NONE
899 Вызывает StatsText->SetText(FText::FromString(TEXT("Cleared")))
900 Вызывает DrawWorldDebug()
901 Возвращает FReply::Handled()
```

<a id="sym-352672"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0b02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 914 · function

```
TSharedRef<SWidget> SVEUVDebugPanel::Construct::__anon3eadbbbc0b02()
```

Лямбда AST · строки 914–941

```
913 Захват лямбды — [this]
915 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
916 Объявляет — auto AddEntry = [&](const FText& Label, ESampleFilter Filter) { MenuBuilder.AddMenuEntry(Label, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Filter] { SampleFilter = Filter; DrawWorldDebug(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, Filter] { return SampleFilter == Filter; }) ), NAME_None, EUserInterfaceActionType::RadioButton); };
934 Вызывает AddEntry(NSLOCTEXT("VEUV", "SamplesNone", "None"), ESampleFilter::None)
935 Вызывает AddEntry(NSLOCTEXT("VEUV", "SamplesAll", "All"), ESampleFilter::All)
936 Вызывает AddEntry(NSLOCTEXT("VEUV", "SamplesArea", "Area"), ESampleFilter::Area)
937 Вызывает AddEntry(NSLOCTEXT("VEUV", "SamplesComplexity", "Complexity"), ESampleFilter::Complexity)
938 Вызывает AddEntry(NSLOCTEXT("VEUV", "SamplesAdaptive", "Adaptive"), ESampleFilter::Adaptive)
940 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-352673"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 917 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02(const FText& Label, ESampleFilter Filter)
```

Лямбда AST · строки 917–932

```
916 Захват лямбды — [&]
918 Вызывает MenuBuilder.AddMenuEntry(Label, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Filter] { SampleFilter = Filter; DrawWorldDebug(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, Filter] { return SampleFilter == Filter; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-352674"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02::__anon3eadbbbc0d02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 921 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02::__anon3eadbbbc0d02
```

Лямбда AST · строки 921–924

```
920 Захват лямбды — [this, Filter]
922 Записывает в SampleFilter значение Filter
923 Вызывает DrawWorldDebug()
```

<a id="sym-352675"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02::__anon3eadbbbc0e02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 927 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0b02::__anon3eadbbbc0c02::__anon3eadbbbc0e02
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — [this, Filter]
928 Возвращает SampleFilter == Filter
```

<a id="sym-352676"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc0f02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 945 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc0f02
```

Лямбда AST · строки 945–955

```
944 Захват лямбды — [this]
946 Выбор ветви — switch (SampleFilter)
948   Ветка ESampleFilter::None
948     Возвращает FText::FromString(TEXT("None"))
949   Ветка ESampleFilter::All
949     Возвращает FText::FromString(TEXT("All"))
950   Ветка ESampleFilter::Area
950     Возвращает FText::FromString(TEXT("Area"))
951   Ветка ESampleFilter::Complexity
951     Возвращает FText::FromString(TEXT("Complexity"))
952   Ветка ESampleFilter::Adaptive
952     Возвращает FText::FromString(TEXT("Adaptive"))
953   Ветка default
953     Возвращает FText::FromString(TEXT("?"))
```

<a id="sym-352677"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1002

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 963 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1002
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — [this]
964 Возвращает bShowVoxels ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-352678"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1102

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 967 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1102(ECheckBoxState State)
```

Лямбда AST · строки 967–970

```
966 Захват лямбды — [this]
968 Записывает в bShowVoxels значение (State == ECheckBoxState::Checked)
969 Вызывает DrawWorldDebug()
```

<a id="sym-352679"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1202

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 977 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1202
```

Лямбда AST · строки 977–979

```
976 Захват лямбды — [this]
978 Возвращает MeshViewport.IsValid() && MeshViewport->bShowWireframe ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-352680"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1302

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 981 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1302(ECheckBoxState State)
```

Лямбда AST · строки 981–987

```
980 Захват лямбды — [this]
982 Если (MeshViewport.IsValid())
984   Записывает в MeshViewport->bShowWireframe значение (State == ECheckBoxState::Checked)
985   Вызывает MeshViewport->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-352681"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1402

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 993 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1402
```

Лямбда AST · строки 993–1000

```
992 Захват лямбды — [this]
994 Записывает в bShowSettings значение !bShowSettings
995 Если (SettingsPanel.IsValid())
997   Вызывает SettingsPanel->SetVisibility(bShowSettings ? EVisibility::Visible : EVisibility::Collapsed)
999 Возвращает FReply::Handled()
```

<a id="sym-352682"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1502

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1025 · function

```
TSharedRef<SWidget> SVEUVDebugPanel::Construct::__anon3eadbbbc1502(TSharedPtr<int32> InItem)
```

Лямбда AST · строки 1025–1040

```
1024 Захват лямбды — [this]
1026 Объявляет — int32 Idx = *InItem;
1028 Объявляет — FString Label;
1029 Если (Idx == INDEX_NONE)
1031   Записывает в Label значение TEXT("(Result)")
1033 Иначе
1033   Если (Captures.IsValidIndex(SelectedCaptureIndex))
1035     Объявляет — const TArray<VEUV::FDebugCapture::FGeometrySnapshot>& Snapshots = Captures[SelectedCaptureIndex]->Snapshots;
1036     Записывает в Label значение Snapshots.IsValidIndex(Idx) ? Snapshots[Idx].Name : TEXT("?")
1039 Возвращает SNew(STextBlock).Text(FText::FromString(Label))
```

<a id="sym-352683"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1602

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1042 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1602(TSharedPtr<int32> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 1042–1048

```
1041 Захват лямбды — [this]
1043 Если (InItem.IsValid())
1045   Записывает в SelectedSnapshotIndex значение *InItem
1046   Вызывает RebuildMeshData()
```

<a id="sym-352684"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1702

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1051 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1702
```

Лямбда AST · строки 1051–1066

```
1050 Захват лямбды — [this]
1052 Если (SelectedSnapshotIndex == INDEX_NONE)
1054   Возвращает FText::FromString(TEXT("(Result)"))
1056 Если (Captures.IsValidIndex(SelectedCaptureIndex))
1058   Объявляет — const TArray<VEUV::FDebugCapture::FGeometrySnapshot>& Snapshots = Captures[SelectedCaptureIndex]->Snapshots;
1059   Если (Snapshots.IsValidIndex(SelectedSnapshotIndex))
1061     Возвращает FText::FromString(Snapshots[SelectedSnapshotIndex].Name)
1065 Возвращает FText::FromString(TEXT("?"))
```

<a id="sym-352685"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1802

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1073 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1802
```

Лямбда AST · строки 1073–1079

```
1072 Захват лямбды — [this]
1074 Если (!Captures.IsValidIndex(SelectedCaptureIndex) || Captures[SelectedCaptureIndex]->Snapshots.IsEmpty())
1076   Возвращает 0.0f
1078 Возвращает FMath::Clamp(static_cast<float>(SelectedSnapshotIndex) / FMath::Max(1, Captures[SelectedCaptureIndex]->Snapshots.Num() - 1), 0.0f, 1.0f)
```

<a id="sym-352686"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1902

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1081 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1902(float Value)
```

Лямбда AST · строки 1081–1087

```
1080 Захват лямбды — [this]
1082 Если (Captures.IsValidIndex(SelectedCaptureIndex) && !Captures[SelectedCaptureIndex]->Snapshots.IsEmpty())
1084   Записывает в SelectedSnapshotIndex значение FMath::RoundToInt32(Value * (Captures[SelectedCaptureIndex]->Snapshots.Num() - 1))
1085   Вызывает RebuildMeshData()
```

<a id="sym-352687"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1a02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1089 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1a02
```

Лямбда AST · строки 1089–1092

```
1088 Захват лямбды — [this]
1090 Возвращает (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-352688"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1b02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1098 · function

```
TSharedRef<SWidget> SVEUVDebugPanel::Construct::__anon3eadbbbc1b02()
```

Лямбда AST · строки 1098–1119

```
1097 Захват лямбды — [this]
1099 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1100 Перебор — for (float FPS : { 8.0f, 16.0f, 24.0f, 32.0f, 64.0f, 128.0f })
1102   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(FString::Printf(TEXT("%.0f fps"), FPS)), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FPS] { PlaybackFPS = FPS; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, FPS] { return PlaybackFPS == FPS; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1118 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-352689"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1b02::__anon3eadbbbc1c02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1107 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1b02::__anon3eadbbbc1c02
```

Лямбда AST · строки 1107–1109

```
1106 Захват лямбды — [this, FPS]
1108 Записывает в PlaybackFPS значение FPS
```

<a id="sym-352690"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1b02::__anon3eadbbbc1d02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1112 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1b02::__anon3eadbbbc1d02
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [this, FPS]
1113 Возвращает PlaybackFPS == FPS
```

<a id="sym-352691"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1e02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1123 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1e02
```

Лямбда AST · строки 1123–1125

```
1122 Захват лямбды — [this]
1124 Возвращает FText::FromString(FString::Printf(TEXT("%.0f fps"), PlaybackFPS))
```

<a id="sym-352692"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc1f02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1128 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc1f02
```

Лямбда AST · строки 1128–1131

```
1127 Захват лямбды — [this]
1129 Возвращает (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-352693"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2002

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1136 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2002
```

Лямбда AST · строки 1136–1136

```
1136 Захват лямбды — [this]
1136 Возвращает FText::FromString(bPlayingSnapshots ? TEXT("Stop") : TEXT("Play"))
```

<a id="sym-352694"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2102

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1138 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2102
```

Лямбда AST · строки 1138–1154

```
1137 Захват лямбды — [this]
1139 Записывает в bPlayingSnapshots значение !bPlayingSnapshots
1140 Если (bPlayingSnapshots)
1142   Записывает в PlaybackAccumulator значение 0.0f
1144   Объявляет — bool bEOP = Captures.IsValidIndex(SelectedCaptureIndex) && SelectedSnapshotIndex >= Captures[SelectedCaptureIndex]->Snapshots.Num() - 1;
1145   Если (SelectedSnapshotIndex == INDEX_NONE || bEOP)
1147     Записывает в SelectedSnapshotIndex значение 0
1150   Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SVEUVDebugPanel::OnPlaybackTick))
1153 Возвращает FReply::Handled()
```

<a id="sym-352695"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2202

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1156 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2202
```

Лямбда AST · строки 1156–1159

```
1155 Захват лямбды — [this]
1157 Возвращает (Captures.IsValidIndex(SelectedCaptureIndex) && Captures[SelectedCaptureIndex]->Snapshots.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-352696"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2302

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1186 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2302
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [this]
1187 Возвращает PlotViewport.IsValid() && PlotViewport->bLogScale ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-352697"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2402

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1190 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2402(ECheckBoxState State)
```

Лямбда AST · строки 1190–1197

```
1189 Захват лямбды — [this]
1191 Если (PlotViewport.IsValid())
1193   Записывает в PlotViewport->bLogScale значение (State == ECheckBoxState::Checked)
1194   Вызывает PlotViewport->RequestFitToContent()
1195   Вызывает PlotViewport->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-352698"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2502

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1199 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2502
```

Лямбда AST · строки 1199–1201

```
1198 Захват лямбды — [this]
1200 Возвращает CurrentMode == EVEUVVisualizationMode::ErrorPlot ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-352699"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2602

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1236 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2602
```

Лямбда AST · строки 1236–1245

```
1235 Захват лямбды — [this]
1237 Объявляет — SVEUVCanvas* Active = GetActiveCanvas();
1238 Если (StatsText.IsValid() && Active)
1240   Вызывает StatsText->SetText(FText::FromString(FString::Printf( TEXT("Zoom: (%.3f, %.3f)  Offset: (%.3f, %.3f)"), Active->GetViewZoom().X, Active->GetViewZoom().Y, Active->GetViewOffset().X, Active->GetViewOffset().Y)))
```

<a id="sym-352700"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2702

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1251 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2702(const FVEUVHitResult& Hit)
```

Лямбда AST · строки 1251–1265

```
1250 Захват лямбды — [this]
1252 Если (CurrentMode == EVEUVVisualizationMode::Charts && Hit.ChartIndex != LastSelectedChart)
1254   Вызывает RebuildMeshData()
1255   Записывает в LastSelectedChart значение Hit.ChartIndex
1257 Вызывает DrawWorldDebug()
1258 Если (GEditor)
1260   Перебор — for (FLevelEditorViewportClient* VC : GEditor->GetLevelViewportClients())
1262     Если (VC)
1262       Вызывает VC->Invalidate()
```

<a id="sym-352701"></a>

## SVEUVDebugPanel::Construct::__anon3eadbbbc2802

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1269 · function

```
SVEUVDebugPanel::Construct::__anon3eadbbbc2802(const FVEUVHitResult& Hit)
```

Лямбда AST · строки 1269–1302

```
1268 Захват лямбды — [this]
1270 Если (Hit.FaceIndex == INDEX_NONE || !Captures.IsValidIndex(SelectedCaptureIndex))
1272   Завершает вызов без значения
1275 Объявляет — const TSharedPtr<VEUV::FDebugCapture>& Capture = Captures[SelectedCaptureIndex];
1276 Объявляет — const FIntVector& Face = Capture->Result.OutputMesh.Faces[Hit.FaceIndex];
1278 Объявляет — FVector A(Capture->Result.OutputMesh.Vertices[Face.X]);
1279 Объявляет — FVector B(Capture->Result.OutputMesh.Vertices[Face.Y]);
1280 Объявляет — FVector C(Capture->Result.OutputMesh.Vertices[Face.Z]);
1282 Объявляет — FVector Bary = FMath::GetBaryCentric2D( FVector2D(Hit.UV), FVector2D(Capture->Result.VertexUVs[Face.X]), FVector2D(Capture->Result.VertexUVs[Face.Y]), FVector2D(Capture->Result.VertexUVs[Face.Z]));
1288 Объявляет — FVector WorldPos = Capture->Config.DebugWorldTransform.TransformPosition(A * Bary.X + B * Bary.Y + C * Bary.Z);
1290 Если (GEditor)
1292   Перебор — for (FLevelEditorViewportClient* VC : GEditor->GetLevelViewportClients())
1294     Если (VC && VC->IsPerspective())
1296       Вызывает VC->SetViewLocationForOrbiting(WorldPos, 512.0f)
1297       Вызывает VC->Invalidate()
1298       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-352702"></a>

## SVEUVDebugPanel::~SVEUVDebugPanel

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1311 · function

```
SVEUVDebugPanel::~SVEUVDebugPanel()
```

AST · строки 1311–1320

```
1313 Вызывает VEUV::FDebugHistory::Get().OnCaptureAdded.Remove(CaptureAddedHandle)
1315 Объявляет — UWorld* DebugWorld = GEngine ? GEngine->GetWorldContexts()[0].World() : nullptr;
1316 Если (DebugWorld)
1318   Вызывает FlushPersistentDebugLines(DebugWorld)
```

<a id="sym-352703"></a>

## SVEUVDebugPanel::OnCaptureAdded

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1322 · function

```
void SVEUVDebugPanel::OnCaptureAdded()
```

AST · строки 1322–1340

```
1324 Объявляет — TWeakPtr<SVEUVDebugPanel> WeakThis = SharedThis(this);
1325 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis] { TSharedPtr<SVEUVDebugPanel> This = WeakThis.Pin(); if (!This) { return; } This->RefreshCaptureList(); if (This->Captures.Num() > 0) { int32 Last = This->Captures.Num() - 1; This->SelectCapture(Last); if (This->BuildComboBox.IsValid() && This->ComboBoxSource.IsValidIndex(Last)) { This->BuildComboBox->SetSelectedItem(This->ComboBoxSource[Last]); } } })
```

<a id="sym-352704"></a>

## SVEUVDebugPanel::OnCaptureAdded::__anon3eadbbbc2902

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1326 · function

```
SVEUVDebugPanel::OnCaptureAdded::__anon3eadbbbc2902
```

Лямбда AST · строки 1326–1339

```
1325 Захват лямбды — [WeakThis]
1327 Объявляет — TSharedPtr<SVEUVDebugPanel> This = WeakThis.Pin();
1328 Если (!This)
1328   Завершает вызов без значения
1329 Вызывает This->RefreshCaptureList()
1330 Если (This->Captures.Num() > 0)
1332   Объявляет — int32 Last = This->Captures.Num() - 1;
1333   Вызывает This->SelectCapture(Last)
1334   Если (This->BuildComboBox.IsValid() && This->ComboBoxSource.IsValidIndex(Last))
1336     Вызывает This->BuildComboBox->SetSelectedItem(This->ComboBoxSource[Last])
```

<a id="sym-352705"></a>

## SVEUVDebugPanel::RefreshCaptureList

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1342 · function

```
void SVEUVDebugPanel::RefreshCaptureList()
```

AST · строки 1342–1346

```
1344 Записывает в Captures значение VEUV::FDebugHistory::Get().GetCaptures()
1345 Вызывает RebuildComboBoxSource()
```

<a id="sym-352706"></a>

## SVEUVDebugPanel::RebuildComboBoxSource

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1348 · function

```
void SVEUVDebugPanel::RebuildComboBoxSource()
```

AST · строки 1348–1359

```
1350 Вызывает ComboBoxSource.Reset()
1351 Цикл — for (int32 i = 0; i < Captures.Num(); i++)
1353   Вызывает ComboBoxSource.Add(MakeShared<int32>(i))
1355 Если (BuildComboBox.IsValid())
1357   Вызывает BuildComboBox->RefreshOptions()
```

<a id="sym-352707"></a>

## SVEUVDebugPanel::OnComboBoxSelectionChanged

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1361 · function

```
void SVEUVDebugPanel::OnComboBoxSelectionChanged(TSharedPtr<int32> InItem,ESelectInfo::Type)
```

AST · строки 1361–1367

```
1363 Если (InItem.IsValid())
1365   Вызывает SelectCapture(*InItem)
```

<a id="sym-352708"></a>

## SVEUVDebugPanel::GenerateComboBoxRow

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1369 · function

```
TSharedRef<SWidget> SVEUVDebugPanel::GenerateComboBoxRow(TSharedPtr<int32> InItem)
```

AST · строки 1369–1381

```
1371 Объявляет — int32 CaptureIndex = *InItem;
1372 Объявляет — FString Label;
1373 Если (Captures.IsValidIndex(CaptureIndex))
1375   Объявляет — const TSharedPtr<VEUV::FDebugCapture>& Capture = Captures[CaptureIndex];
1376   Записывает в Label значение FString::Printf(TEXT("#%d - %s (%d charts, %.0f ms)"), CaptureIndex, *Capture->Timestamp.ToString(TEXT("%H:%M:%S")), Capture->Result.Charts.Num(), Capture->Result.Stats.TotalMs)
1380 Возвращает SNew(STextBlock).Text(FText::FromString(Label))
```

<a id="sym-352709"></a>

## SVEUVDebugPanel::GetSelectedComboBoxText

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1383 · function

```
FText SVEUVDebugPanel::GetSelectedComboBoxText() const
```

AST · строки 1383–1393

```
1385 Если (Captures.IsValidIndex(SelectedCaptureIndex))
1387   Объявляет — const TSharedPtr<VEUV::FDebugCapture>& Capture = Captures[SelectedCaptureIndex];
1388   Возвращает FText::FromString(FString::Printf(TEXT("#%d - %s (%d charts, %.0f ms)"), SelectedCaptureIndex, *Capture->Timestamp.ToString(TEXT("%H:%M:%S")), Capture->Result.Charts.Num(), Capture->Result.Stats.TotalMs))
1392 Возвращает FText::FromString(TEXT("No captures"))
```

<a id="sym-352710"></a>

## SVEUVDebugPanel::SelectCapture

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1395 · function

```
void SVEUVDebugPanel::SelectCapture(int32 Index)
```

AST · строки 1395–1425

```
1397 Записывает в SelectedCaptureIndex значение Index
1398 Записывает в SelectedSnapshotIndex значение INDEX_NONE
1399 Записывает в MeshViewport->LastHit значение FVEUVHitResult()
1402 Вызывает SnapshotComboBoxSource.Reset()
1403 Вызывает SnapshotComboBoxSource.Add(MakeShared<int32>(INDEX_NONE))
1405 Если (Captures.IsValidIndex(Index))
1407   Цикл — for (int32 i = 0; i < Captures[Index]->Snapshots.Num(); i++)
1409     Вызывает SnapshotComboBoxSource.Add(MakeShared<int32>(i))
1413 Если (SnapshotComboBox.IsValid())
1415   Вызывает SnapshotComboBox->RefreshOptions()
1416   Вызывает SnapshotComboBox->SetSelectedItem(SnapshotComboBoxSource[0])
1419 Вызывает RebuildMeshData()
1420 Если (SVEUVCanvas* Active = GetActiveCanvas())
1422   Вызывает Active->RequestFitToContent()
1424 Вызывает DrawWorldDebug()
```

<a id="sym-352711"></a>

## SVEUVDebugPanel::SetVisualizationMode

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1427 · function

```
void SVEUVDebugPanel::SetVisualizationMode(EVEUVVisualizationMode Mode)
```

AST · строки 1427–1447

```
1429 Записывает в CurrentMode значение Mode
1432 Если (Mode == EVEUVVisualizationMode::ErrorPlot)
1434   Вызывает ViewportContainer->SetContent(PlotViewport.ToSharedRef())
1436 Иначе
1438   Вызывает ViewportContainer->SetContent(MeshViewport.ToSharedRef())
1441 Вызывает RebuildMeshData()
1442 Если (SVEUVCanvas* Active = GetActiveCanvas())
1444   Вызывает Active->RequestFitToContent()
1446 Вызывает DrawWorldDebug()
```

<a id="sym-352712"></a>

## SVEUVDebugPanel::RebuildMeshData

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1449 · function

```
void SVEUVDebugPanel::RebuildMeshData()
```

AST · строки 1449–1542

```
1451 Если (!Captures.IsValidIndex(SelectedCaptureIndex))
1453   Вызывает MeshViewport->Clear()
1454   Вызывает PlotViewport->Clear()
1455   Вызывает StatsText->SetText(FText::FromString(TEXT("No capture selected")))
1456   Завершает вызов без значения
1459 Объявляет — const TSharedPtr<VEUV::FDebugCapture>& Capture = Captures[SelectedCaptureIndex];
1461 Если (CurrentMode == EVEUVVisualizationMode::Stats)
1463   Вызывает MeshViewport->Clear()
1464   Вызывает StatsText->SetText(FText::FromString(Capture->Result.Stats.ToString()))
1465   Завершает вызов без значения
1468 Если (CurrentMode == EVEUVVisualizationMode::ErrorPlot)
1470   Объявляет — TArray<SVEUVPlotViewport::FPlotSeries> Series;
1472   Если (!Capture->R78ErrorHistory.IsEmpty())
1474     Объявляет — SVEUVPlotViewport::FPlotSeries& R78 = Series.AddDefaulted_GetRef();
1475     Записывает в R78.Label значение TEXT("R78")
1476     Записывает в R78.Color значение FLinearColor(0.0f, 0.8f, 1.0f)
1477     Цикл — for (int32 i = 0; i < Capture->R78ErrorHistory.Num(); i++)
1479       Вызывает R78.Points.Add(FVector2f(static_cast<float>(i), Capture->R78ErrorHistory[i]))
1483   Если (!Capture->R9ErrorHistory.IsEmpty())
1485     Объявляет — SVEUVPlotViewport::FPlotSeries& R9 = Series.AddDefaulted_GetRef();
1486     Записывает в R9.Label значение TEXT("R9")
1487     Записывает в R9.Color значение FLinearColor(1.0f, 0.5f, 0.0f)
1488     Цикл — for (int32 i = 0; i < Capture->R9ErrorHistory.Num(); i++)
1490       Вызывает R9.Points.Add(FVector2f(static_cast<float>(i), Capture->R9ErrorHistory[i]))
1494   Если (!Capture->R9GradNormHistory.IsEmpty())
1496     Объявляет — SVEUVPlotViewport::FPlotSeries& R9Loss = Series.AddDefaulted_GetRef();
1497     Записывает в R9Loss.Label значение TEXT("R9-GradNorm")
1498     Записывает в R9Loss.Color значение FLinearColor(1.0f, 0.0f, 1.0f)
1499     Цикл — for (int32 i = 0; i < Capture->R9GradNormHistory.Num(); i++)
1501       Вызывает R9Loss.Points.Add(FVector2f(static_cast<float>(i), Capture->R9GradNormHistory[i]))
1505   Если (!Capture->R10GradNormHistory.IsEmpty())
1507     Объявляет — SVEUVPlotViewport::FPlotSeries& R10Loss = Series.AddDefaulted_GetRef();
1508     Записывает в R10Loss.Label значение TEXT("R10-GradNorm")
1509     Записывает в R10Loss.Color значение FLinearColor(1.0f, 1.0f, 0.0f)
1510     Цикл — for (int32 i = 0; i < Capture->R10GradNormHistory.Num(); i++)
1512       Вызывает R10Loss.Points.Add(FVector2f(static_cast<float>(i), Capture->R10GradNormHistory[i]))
1516   Вызывает PlotViewport->BuildPlot(MoveTemp(Series))
1517   Вызывает StatsText->SetText(FText::FromString(FString::Printf( TEXT("R78: %d points, R9: %d points, R9Grad: %d points, R10Grad: %d points"), Capture->R78ErrorHistory.Num(), Capture->R9ErrorHistory.Num(), Capture->R9GradNormHistory.Num(), Capture->R10GradNormHistory.Num())))
1521   Завершает вызов без значения
1525 Если (SelectedSnapshotIndex != INDEX_NONE && Capture->Snapshots.IsValidIndex(SelectedSnapshotIndex))
1527   Вызывает MeshViewport->BuildMeshFromSnapshot(Capture, Capture->Snapshots[SelectedSnapshotIndex])
1528   Вызывает StatsText->SetText(FText::FromString(FString::Printf( TEXT("Snapshot: %s (%d faces)"), *Capture->Snapshots[SelectedSnapshotIndex].Name, Capture->Snapshots[SelectedSnapshotIndex].Faces.Num() )))
1534 Иначе
1536   Вызывает MeshViewport->BuildMesh(Capture, CurrentMode)
1537   Вызывает StatsText->SetText(FText::FromString(FString::Printf( TEXT("%d faces, %d charts, %.1f ms total"), Capture->Result.OutputMesh.Faces.Num(), Capture->Result.Charts.Num(), Capture->Result.Stats.TotalMs )))
```

<a id="sym-352713"></a>

## SVEUVDebugPanel::OnPlaybackTick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1544 · function

```
EActiveTimerReturnType SVEUVDebugPanel::OnPlaybackTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 1544–1590

```
1547 Если (!bPlayingSnapshots || !Captures.IsValidIndex(SelectedCaptureIndex))
1549   Записывает в bPlayingSnapshots значение false
1550   Возвращает EActiveTimerReturnType::Stop
1554 Объявляет — const TArray<VEUV::FDebugCapture::FGeometrySnapshot>& Snapshots = Captures[SelectedCaptureIndex]->Snapshots;
1555 Если (Snapshots.IsEmpty())
1557   Записывает в bPlayingSnapshots значение false
1558   Возвращает EActiveTimerReturnType::Stop
1562 Обновляет PlaybackAccumulator операцией += с InDeltaTime
1563 Объявляет — float FrameInterval = 1.0f / FMath::Max(1.0f, PlaybackFPS);
1564 Объявляет — int32 FramesToAdvance = FMath::FloorToInt32(PlaybackAccumulator / FrameInterval);
1565 Обновляет PlaybackAccumulator операцией -= с FramesToAdvance * FrameInterval
1567 Если (FramesToAdvance <= 0)
1569   Возвращает EActiveTimerReturnType::Continue
1573 Записывает в SelectedSnapshotIndex значение FMath::Min(SelectedSnapshotIndex + FramesToAdvance, Snapshots.Num() - 1)
1574 Если (SelectedSnapshotIndex >= Snapshots.Num() - 1)
1576   Записывает в SelectedSnapshotIndex значение Snapshots.Num() - 1
1577   Записывает в bPlayingSnapshots значение false
1578   Вызывает RebuildMeshData()
1579   Возвращает EActiveTimerReturnType::Stop
1583 Если (SnapshotComboBox.IsValid() && SnapshotComboBoxSource.IsValidIndex(SelectedSnapshotIndex + 1))
1585   Вызывает SnapshotComboBox->SetSelectedItem(SnapshotComboBoxSource[SelectedSnapshotIndex + 1])
1588 Вызывает RebuildMeshData()
1589 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-352714"></a>

## SVEUVDebugPanel::DrawWorldDebug

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1592 · function

```
void SVEUVDebugPanel::DrawWorldDebug()
```

AST · строки 1592–1689

```
1594 Объявляет — TWeakPtr<SVEUVDebugPanel> WeakThis = SharedThis(this);
1595 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis] { TSharedPtr<SVEUVDebugPanel> This = WeakThis.Pin(); if (!This) { return; } UWorld* DebugWorld = GEngine ? GEngine->GetWorldContexts()[0].World() : nullptr; if (!DebugWorld) { return; } FlushPersistentDebugLines(DebugWorld); if (!This->Captures.IsValidIndex(This->SelectedCaptureIndex)) { return; } const TSharedPtr<VEUV::FDebugCapture>& Capture = This->Captures[This->SelectedCaptureIndex]; if (This->SampleFilter != ESampleFilter::None) { for (const VEUV::FDebugCapture::FDebugSample& S : Capture->Samples) { bool bShow = false; switch (This->SampleFilter) { case ESampleFilter::All: bShow = true; break; case ESampleFilter::Area: bShow = (S.Type == EVEUVSampleType::Area); break; case ESampleFilter::Complexity: bShow = (S.Type == EVEUVSampleType::Complexity); break; case ESampleFilter::Adaptive: bShow = (S.Type == EVEUVSampleType::Adaptive); break; default: break; } if (bShow) { DrawDebugPoint(DebugWorld, S.Position, 6.5f, S.Color, true, -1.0f, SDPG_Foreground); } } } if (This->bShowVoxels) { if (This->CurrentMode == EVEUVVisualizationMode::Charts) { int32 SelectedChart = This->MeshViewport->LastHit.ChartIndex; bool bHasSelection = (SelectedChart != INDEX_NONE); for (int32 ChartIdx = 0; ChartIdx < Capture->Result.Charts.Num(); ChartIdx++) { if (bHasSelection && ChartIdx != SelectedChart) { continue; } FColor ChartColor = ChartToColor(ChartIdx); for (int32 VoxelIndex : Capture->Result.Charts[ChartIdx].VoxelIndices) { const VEUV::FDebugCapture::FVoxelDebug& Voxel = Capture->Voxels[VoxelIndex]; DrawDebugSolidBox(DebugWorld, Voxel.Center, Voxel.Extent, FColor(ChartColor.R, ChartColor.G, ChartColor.B, 32), true); DrawDebugBox(DebugWorld, Voxel.Center, Voxel.Extent, ChartColor, true, -1.0f, bHasSelection ? SDPG_Foreground : 0); } } } else { for (const VEUV::FDebugCapture::FVoxelDebug& Voxel : Capture->Voxels) { DrawDebugBox(DebugWorld, Voxel.Center, Voxel.Extent, FColor(180, 180, 180), true); } } } const FVEUVHitResult& Hit = This->MeshViewport->LastHit; if (Hit.FaceIndex != INDEX_NONE && Hit.FaceIndex < Capture->Result.OutputMesh.Faces.Num()) { const FIntVector& Face = Capture->Result.OutputMesh.Faces[Hit.FaceIndex]; FVector A(Capture->Result.OutputMesh.Vertices[Face.X]); FVector B(Capture->Result.OutputMesh.Vertices[Face.Y]); FVector C(Capture->Result.OutputMesh.Vertices[Face.Z]); FVector Bary = FMath::GetBaryCentric2D( FVector2D(Hit.UV), FVector2D(Capture->Result.VertexUVs[Face.X]), FVector2D(Capture->Result.VertexUVs[Face.Y]), FVector2D(Capture->Result.VertexUVs[Face.Z])); FVector WorldPos = Capture->Config.DebugWorldTransform.TransformPosition(A * Bary.X + B * Bary.Y + C * Bary.Z); constexpr float LineLen = 10000.0f; DrawDebugLine(DebugWorld, WorldPos - FVector(LineLen, 0, 0), WorldPos + FVector(LineLen, 0, 0), FColor(255, 80, 80), true, -1.0f, SDPG_Foreground, 5.5f); DrawDebugLine(DebugWorld, WorldPos - FVector(0, LineLen, 0), WorldPos + FVector(0, LineLen, 0), FColor(80, 255, 80), true, -1.0f, SDPG_Foreground, 5.5f); DrawDebugLine(DebugWorld, WorldPos - FVector(0, 0, LineLen), WorldPos + FVector(0, 0, LineLen), FColor(80, 80, 255), true, -1.0f, SDPG_Foreground, 5.5f); DrawDebugSphere(DebugWorld, WorldPos, 24.0f, 12, FColor::White, true, -1.0f, SDPG_Foreground, 5.0f); } })
```

<a id="sym-352715"></a>

## SVEUVDebugPanel::DrawWorldDebug::__anon3eadbbbc2a02

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.cpp, строка 1596 · function

```
SVEUVDebugPanel::DrawWorldDebug::__anon3eadbbbc2a02
```

Лямбда AST · строки 1596–1688

```
1595 Захват лямбды — [WeakThis]
1597 Объявляет — TSharedPtr<SVEUVDebugPanel> This = WeakThis.Pin();
1598 Если (!This)
1598   Завершает вызов без значения
1600 Объявляет — UWorld* DebugWorld = GEngine ? GEngine->GetWorldContexts()[0].World() : nullptr;
1601 Если (!DebugWorld)
1603   Завершает вызов без значения
1606 Вызывает FlushPersistentDebugLines(DebugWorld)
1608 Если (!This->Captures.IsValidIndex(This->SelectedCaptureIndex))
1610   Завершает вызов без значения
1613 Объявляет — const TSharedPtr<VEUV::FDebugCapture>& Capture = This->Captures[This->SelectedCaptureIndex];
1615 Если (This->SampleFilter != ESampleFilter::None)
1617   Перебор — for (const VEUV::FDebugCapture::FDebugSample& S : Capture->Samples)
1619     Объявляет — bool bShow = false;
1620     Выбор ветви — switch (This->SampleFilter)
1622       Ветка ESampleFilter::All
1622         Записывает в bShow значение true
1622         Выходит из ближайшего цикла или switch — break;
1623       Ветка ESampleFilter::Area
1623         Записывает в bShow значение (S.Type == EVEUVSampleType::Area)
1623         Выходит из ближайшего цикла или switch — break;
1624       Ветка ESampleFilter::Complexity
1624         Записывает в bShow значение (S.Type == EVEUVSampleType::Complexity)
1624         Выходит из ближайшего цикла или switch — break;
1625       Ветка ESampleFilter::Adaptive
1625         Записывает в bShow значение (S.Type == EVEUVSampleType::Adaptive)
1625         Выходит из ближайшего цикла или switch — break;
1626       Ветка default
1626         Выходит из ближайшего цикла или switch — break;
1629     Если (bShow)
1631       Вызывает DrawDebugPoint(DebugWorld, S.Position, 6.5f, S.Color, true, -1.0f, SDPG_Foreground)
1636 Если (This->bShowVoxels)
1638   Если (This->CurrentMode == EVEUVVisualizationMode::Charts)
1640     Объявляет — int32 SelectedChart = This->MeshViewport->LastHit.ChartIndex;
1641     Объявляет — bool bHasSelection = (SelectedChart != INDEX_NONE);
1643     Цикл — for (int32 ChartIdx = 0; ChartIdx < Capture->Result.Charts.Num(); ChartIdx++)
1645       Если (bHasSelection && ChartIdx != SelectedChart)
1645         Переходит к следующей итерации — continue;
1647       Объявляет — FColor ChartColor = ChartToColor(ChartIdx);
1648       Перебор — for (int32 VoxelIndex : Capture->Result.Charts[ChartIdx].VoxelIndices)
1650         Объявляет — const VEUV::FDebugCapture::FVoxelDebug& Voxel = Capture->Voxels[VoxelIndex];
1651         Вызывает DrawDebugSolidBox(DebugWorld, Voxel.Center, Voxel.Extent, FColor(ChartColor.R, ChartColor.G, ChartColor.B, 32), true)
1652         Вызывает DrawDebugBox(DebugWorld, Voxel.Center, Voxel.Extent, ChartColor, true, -1.0f, bHasSelection ? SDPG_Foreground : 0)
1656   Иначе
1658     Перебор — for (const VEUV::FDebugCapture::FVoxelDebug& Voxel : Capture->Voxels)
1660       Вызывает DrawDebugBox(DebugWorld, Voxel.Center, Voxel.Extent, FColor(180, 180, 180), true)
1665 Объявляет — const FVEUVHitResult& Hit = This->MeshViewport->LastHit;
1666 Если (Hit.FaceIndex != INDEX_NONE && Hit.FaceIndex < Capture->Result.OutputMesh.Faces.Num())
1668   Объявляет — const FIntVector& Face = Capture->Result.OutputMesh.Faces[Hit.FaceIndex];
1670   Объявляет — FVector A(Capture->Result.OutputMesh.Vertices[Face.X]);
1671   Объявляет — FVector B(Capture->Result.OutputMesh.Vertices[Face.Y]);
1672   Объявляет — FVector C(Capture->Result.OutputMesh.Vertices[Face.Z]);
1674   Объявляет — FVector Bary = FMath::GetBaryCentric2D( FVector2D(Hit.UV), FVector2D(Capture->Result.VertexUVs[Face.X]), FVector2D(Capture->Result.VertexUVs[Face.Y]), FVector2D(Capture->Result.VertexUVs[Face.Z]));
1680   Объявляет — FVector WorldPos = Capture->Config.DebugWorldTransform.TransformPosition(A * Bary.X + B * Bary.Y + C * Bary.Z);
1682   Объявляет — constexpr float LineLen = 10000.0f;
1683   Вызывает DrawDebugLine(DebugWorld, WorldPos - FVector(LineLen, 0, 0), WorldPos + FVector(LineLen, 0, 0), FColor(255, 80, 80), true, -1.0f, SDPG_Foreground, 5.5f)
1684   Вызывает DrawDebugLine(DebugWorld, WorldPos - FVector(0, LineLen, 0), WorldPos + FVector(0, LineLen, 0), FColor(80, 255, 80), true, -1.0f, SDPG_Foreground, 5.5f)
1685   Вызывает DrawDebugLine(DebugWorld, WorldPos - FVector(0, 0, LineLen), WorldPos + FVector(0, 0, LineLen), FColor(80, 80, 255), true, -1.0f, SDPG_Foreground, 5.5f)
1686   Вызывает DrawDebugSphere(DebugWorld, WorldPos, 24.0f, 12, FColor::White, true, -1.0f, SDPG_Foreground, 5.0f)
```

<a id="sym-352716"></a>

## SVEUVCanvas::SLATE_BEGIN_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 30 · function

```
SVEUVCanvas::SLATE_BEGIN_ARGS(SVEUVCanvas)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-352717"></a>

## SVEUVCanvas::SLATE_END_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 31 · prototype

```
SVEUVCanvas::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-352718"></a>

## SVEUVCanvas::Clear

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 36 · prototype

```
void SVEUVCanvas::Clear()
```

[Разбор связанной реализации](symbols-0353.md#sym-352631)

Комментарий исходника

```
Reset view and content
```

<a id="sym-352719"></a>

## SVEUVCanvas::FitToContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 39 · prototype

```
void SVEUVCanvas::FitToContent()
```

[Разбор связанной реализации](symbols-0353.md#sym-352635)

Комментарий исходника

```
Fit the view to content bounds
```

<a id="sym-352720"></a>

## SVEUVCanvas::RequestFitToContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 42 · function

```
void SVEUVCanvas::RequestFitToContent()
```

Выполняет присваивание bPendingFitToContent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bPendingFitToContent значение true
```

<a id="sym-352721"></a>

## SVEUVCanvas::GetViewOffset

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 45 · function

```
FVector2f SVEUVCanvas::GetViewOffset() const
```

AST · строки 45–45

```
45 Возвращает ViewOffset
```

<a id="sym-352722"></a>

## SVEUVCanvas::GetViewZoom

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 46 · function

```
FVector2f SVEUVCanvas::GetViewZoom() const
```

AST · строки 46–46

```
46 Возвращает ViewZoom
```

<a id="sym-352723"></a>

## SVEUVCanvas::DECLARE_DELEGATE

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 48 · prototype

```
SVEUVCanvas::DECLARE_DELEGATE(FOnViewChanged)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnViewChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-352724"></a>

## SVEUVCanvas::Tick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 52 · prototype

```
void SVEUVCanvas::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0353.md#sym-352639)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-352725"></a>

## SVEUVCanvas::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 53 · prototype

```
FReply SVEUVCanvas::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352642)

<a id="sym-352726"></a>

## SVEUVCanvas::OnMouseButtonUp

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 54 · prototype

```
FReply SVEUVCanvas::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352643)

<a id="sym-352727"></a>

## SVEUVCanvas::OnMouseMove

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 55 · prototype

```
FReply SVEUVCanvas::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352644)

<a id="sym-352728"></a>

## SVEUVCanvas::OnMouseWheel

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 56 · prototype

```
FReply SVEUVCanvas::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352645)

<a id="sym-352729"></a>

## SVEUVCanvas::GetContentBounds

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 60 · function

```
FBox2f SVEUVCanvas::GetContentBounds() const
```

Возвращает результат FBox2f с аргументами FVector2f::ZeroVector, FVector2f::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает FBox2f(FVector2f::ZeroVector, FVector2f::ZeroVector)
```

<a id="sym-352730"></a>

## SVEUVCanvas::PaintContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 63 · function

```
int32 SVEUVCanvas::PaintContent(const FGeometry & Geometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin) const
```

AST · строки 63–63

```
63 Возвращает LayerId
```

<a id="sym-352731"></a>

## SVEUVCanvas::ClearContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 66 · function

```
void SVEUVCanvas::ClearContent()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-352732"></a>

## SVEUVCanvas::HasContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 69 · function

```
bool SVEUVCanvas::HasContent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-352733"></a>

## SVEUVCanvas::UVToScreen

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 72 · function

```
FVector2f SVEUVCanvas::UVToScreen(FVector2f UV,FVector2f Scale,FVector2f Origin) const
```

AST · строки 72–78

```
74 Объявляет — float Y = bFlipY ? -UV.Y : UV.Y;
75 Возвращает FVector2f( (UV.X * ViewZoom.X + ViewOffset.X) * Scale.X + Origin.X, (Y * ViewZoom.Y + ViewOffset.Y) * Scale.Y + Origin.Y)
```

<a id="sym-352734"></a>

## SVEUVCanvas::GetScale

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 81 · prototype

```
FVector2f SVEUVCanvas::GetScale(const FGeometry & Geometry) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352632)

Комментарий исходника

```
Get the pixel-to-normalized scale factor
```

<a id="sym-352735"></a>

## SVEUVCanvas::ScreenToNormalized

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 84 · prototype

```
FVector2f SVEUVCanvas::ScreenToNormalized(const FGeometry & Geometry,FVector2f ScreenPos) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352633)

Комментарий исходника

```
Convert screen position to normalized viewport coordinates
```

<a id="sym-352736"></a>

## SVEUVCanvas::ScreenToDataUV

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 87 · prototype

```
FVector2f SVEUVCanvas::ScreenToDataUV(const FGeometry & Geometry,FVector2f ScreenPos) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352634)

Комментарий исходника

```
Convert screen position to data-space UV coordinates
```

<a id="sym-352737"></a>

## SVEUVCanvas::OnPaint

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 107 · prototype

```
int32 SVEUVCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352640)

Комментарий исходника

```
SLeafWidget overrides
```

<a id="sym-352738"></a>

## SVEUVCanvas::ComputeDesiredSize

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 108 · prototype

```
FVector2D SVEUVCanvas::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352641)

<a id="sym-352739"></a>

## SVEUVCanvas::DrawGrid

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 111 · prototype

```
int32 SVEUVCanvas::DrawGrid(FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin,FVector2f AbsOrigin,FVector2f ViewportSize) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352636)

Комментарий исходника

```
Draw the background grid, axes, and tick labels
```

<a id="sym-352740"></a>

## SVEUVCanvas::ShouldDrawUnitBox

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 114 · function

```
bool SVEUVCanvas::ShouldDrawUnitBox() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-352741"></a>

## SVEUVMeshViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 133 · function

```
SVEUVMeshViewport::SLATE_BEGIN_ARGS(SVEUVMeshViewport)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-352742"></a>

## SVEUVMeshViewport::SLATE_END_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 134 · prototype

```
SVEUVMeshViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-352743"></a>

## SVEUVMeshViewport::BuildMesh

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 139 · prototype

```
void SVEUVMeshViewport::BuildMesh(TSharedPtr<VEUV::FDebugCapture> InCapture,EVEUVVisualizationMode Mode)
```

[Разбор связанной реализации](symbols-0353.md#sym-352647)

Комментарий исходника

```
Build mesh from a debug capture
```

<a id="sym-352744"></a>

## SVEUVMeshViewport::BuildMeshFromSnapshot

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 142 · prototype

```
void SVEUVMeshViewport::BuildMeshFromSnapshot(TSharedPtr<VEUV::FDebugCapture> InCapture,const VEUV::FDebugCapture::FGeometrySnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-0353.md#sym-352648)

Комментарий исходника

```
Build mesh from a geometry snapshot
```

<a id="sym-352745"></a>

## SVEUVMeshViewport::HitTest

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 145 · prototype

```
bool SVEUVMeshViewport::HitTest(const FGeometry & Geometry,FVector2f ScreenPos,FVEUVHitResult & OutHit) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352653)

Комментарий исходника

```
Find the face and chart at a screen position
```

<a id="sym-352746"></a>

## SVEUVMeshViewport::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 148 · prototype

```
FReply SVEUVMeshViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352654)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-352747"></a>

## SVEUVMeshViewport::OnMouseButtonDoubleClick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 149 · prototype

```
FReply SVEUVMeshViewport::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352655)

<a id="sym-352748"></a>

## SVEUVMeshViewport::OnMouseButtonUp

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 150 · prototype

```
FReply SVEUVMeshViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352656)

<a id="sym-352749"></a>

## SVEUVMeshViewport::OnMouseMove

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 151 · prototype

```
FReply SVEUVMeshViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352657)

<a id="sym-352750"></a>

## SVEUVMeshViewport::DECLARE_DELEGATE_OneParam

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 153 · prototype

```
SVEUVMeshViewport::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,const FVEUVHitResult &)
```

Явное объявление · строки 153–153

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,const FVEUVHitResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-352751"></a>

## SVEUVMeshViewport::DECLARE_DELEGATE_OneParam

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 156 · prototype

```
SVEUVMeshViewport::DECLARE_DELEGATE_OneParam(FOnDoubleClick,const FVEUVHitResult &)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDoubleClick,const FVEUVHitResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-352752"></a>

## SVEUVMeshViewport::GetContentBounds

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 164 · prototype

```
FBox2f SVEUVMeshViewport::GetContentBounds() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352650)

<a id="sym-352753"></a>

## SVEUVMeshViewport::PaintContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 165 · prototype

```
int32 SVEUVMeshViewport::PaintContent(const FGeometry & Geometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352651)

<a id="sym-352754"></a>

## SVEUVMeshViewport::ClearContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 166 · prototype

```
void SVEUVMeshViewport::ClearContent()
```

[Разбор связанной реализации](symbols-0353.md#sym-352649)

<a id="sym-352755"></a>

## SVEUVMeshViewport::HasContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 167 · function

```
bool SVEUVMeshViewport::HasContent() const
```

AST · строки 167–167

```
167 Возвращает !Vertices.IsEmpty()
```

<a id="sym-352756"></a>

## SVEUVMeshViewport::ShouldDrawUnitBox

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 168 · function

```
bool SVEUVMeshViewport::ShouldDrawUnitBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–168

```
168 Возвращает true
```

<a id="sym-352757"></a>

## SVEUVPlotViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 191 · function

```
SVEUVPlotViewport::SLATE_BEGIN_ARGS(SVEUVPlotViewport)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-352758"></a>

## SVEUVPlotViewport::SLATE_END_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 192 · prototype

```
SVEUVPlotViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-352759"></a>

## SVEUVPlotViewport::BuildPlot

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 197 · prototype

```
void SVEUVPlotViewport::BuildPlot(TArray<FPlotSeries> && InSeries)
```

[Разбор связанной реализации](symbols-0353.md#sym-352659)

Комментарий исходника

```
Build plot from series data
```

<a id="sym-352760"></a>

## SVEUVPlotViewport::OnMouseButtonDown

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 200 · prototype

```
FReply SVEUVPlotViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352663)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-352761"></a>

## SVEUVPlotViewport::GetContentBounds

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 206 · prototype

```
FBox2f SVEUVPlotViewport::GetContentBounds() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352661)

<a id="sym-352762"></a>

## SVEUVPlotViewport::PaintContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 207 · prototype

```
int32 SVEUVPlotViewport::PaintContent(const FGeometry & Geometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,FVector2f Scale,FVector2f Origin) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352662)

<a id="sym-352763"></a>

## SVEUVPlotViewport::ClearContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 208 · prototype

```
void SVEUVPlotViewport::ClearContent()
```

[Разбор связанной реализации](symbols-0353.md#sym-352660)

<a id="sym-352764"></a>

## SVEUVPlotViewport::HasContent

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 209 · function

```
bool SVEUVPlotViewport::HasContent() const
```

AST · строки 209–209

```
209 Возвращает !PlotSeries.IsEmpty()
```

<a id="sym-352765"></a>

## SVEUVPlotViewport::TransformY

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 213 · function

```
float SVEUVPlotViewport::TransformY(float Y) const
```

AST · строки 213–217

```
215 Объявляет — constexpr float Knee = 1000.0f;
216 Возвращает bLogScale ? Knee * std::log1p(Y / Knee) : Y
```

<a id="sym-352766"></a>

## SVEUVDebugPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 227 · function

```
SVEUVDebugPanel::SLATE_BEGIN_ARGS(SVEUVDebugPanel)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-352767"></a>

## SVEUVDebugPanel::SLATE_END_ARGS

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 228 · prototype

```
SVEUVDebugPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-352768"></a>

## SVEUVDebugPanel::~SVEUVDebugPanel

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 231 · prototype

```
SVEUVDebugPanel::~SVEUVDebugPanel()
```

[Разбор связанной реализации](symbols-0353.md#sym-352702)

<a id="sym-352769"></a>

## SVEUVDebugPanel::OnCaptureAdded

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 234 · prototype

```
void SVEUVDebugPanel::OnCaptureAdded()
```

[Разбор связанной реализации](symbols-0353.md#sym-352703)

<a id="sym-352770"></a>

## SVEUVDebugPanel::RefreshCaptureList

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 235 · prototype

```
void SVEUVDebugPanel::RefreshCaptureList()
```

[Разбор связанной реализации](symbols-0353.md#sym-352705)

<a id="sym-352771"></a>

## SVEUVDebugPanel::RebuildComboBoxSource

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 236 · prototype

```
void SVEUVDebugPanel::RebuildComboBoxSource()
```

[Разбор связанной реализации](symbols-0353.md#sym-352706)

<a id="sym-352772"></a>

## SVEUVDebugPanel::SelectCapture

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 237 · prototype

```
void SVEUVDebugPanel::SelectCapture(int32 Index)
```

[Разбор связанной реализации](symbols-0353.md#sym-352710)

<a id="sym-352773"></a>

## SVEUVDebugPanel::SetVisualizationMode

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 238 · prototype

```
void SVEUVDebugPanel::SetVisualizationMode(EVEUVVisualizationMode Mode)
```

[Разбор связанной реализации](symbols-0353.md#sym-352711)

<a id="sym-352774"></a>

## SVEUVDebugPanel::RebuildMeshData

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 239 · prototype

```
void SVEUVDebugPanel::RebuildMeshData()
```

[Разбор связанной реализации](symbols-0353.md#sym-352712)

<a id="sym-352775"></a>

## SVEUVDebugPanel::DrawWorldDebug

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 240 · prototype

```
void SVEUVDebugPanel::DrawWorldDebug()
```

[Разбор связанной реализации](symbols-0353.md#sym-352714)

<a id="sym-352776"></a>

## SVEUVDebugPanel::OnPlaybackTick

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 242 · prototype

```
EActiveTimerReturnType SVEUVDebugPanel::OnPlaybackTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0353.md#sym-352713)

<a id="sym-352777"></a>

## SVEUVDebugPanel::GetActiveCanvas

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 245 · prototype

```
SVEUVCanvas * SVEUVDebugPanel::GetActiveCanvas() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352664)

Комментарий исходника

```
Get whichever canvas is currently active
```

<a id="sym-352778"></a>

## SVEUVDebugPanel::GenerateComboBoxRow

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 247 · prototype

```
TSharedRef<SWidget> SVEUVDebugPanel::GenerateComboBoxRow(TSharedPtr<int32> InItem)
```

[Разбор связанной реализации](symbols-0353.md#sym-352708)

<a id="sym-352779"></a>

## SVEUVDebugPanel::OnComboBoxSelectionChanged

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 248 · prototype

```
void SVEUVDebugPanel::OnComboBoxSelectionChanged(TSharedPtr<int32> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0353.md#sym-352707)

<a id="sym-352780"></a>

## SVEUVDebugPanel::GetSelectedComboBoxText

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVDebugPanel.h, строка 249 · prototype

```
FText SVEUVDebugPanel::GetSelectedComboBoxText() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352709)

<a id="sym-352781"></a>

## FVEUVEditorModule::StartupModule

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVEditorModule.cpp, строка 17 · function

```
void FVEUVEditorModule::StartupModule()
```

AST · строки 17–34

```
19 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( VEUVDebugTabName, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(NomadTab) .Label(LOCTEXT("VEUVDebugTab", "VEUV Debug")) [ SNew(SVEUVDebugPanel) ]; })) .SetDisplayName(LOCTEXT("VEUVDebugTab", "VEUV Debug")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsMiscCategory() )
```

<a id="sym-352782"></a>

## FVEUVEditorModule::StartupModule::__anon1419f1520102

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVEditorModule.cpp, строка 22 · function

```
TSharedRef<SDockTab> FVEUVEditorModule::StartupModule::__anon1419f1520102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 22–29

```
21 Захват лямбды — []
23 Возвращает SNew(SDockTab) .TabRole(NomadTab) .Label(LOCTEXT("VEUVDebugTab", "VEUV Debug")) [ SNew(SVEUVDebugPanel) ]
```

<a id="sym-352783"></a>

## FVEUVEditorModule::ShutdownModule

Plugins/Experimental/VEUV/Source/VEUVEditor/Private/VEUVEditorModule.cpp, строка 36 · function

```
void FVEUVEditorModule::ShutdownModule()
```

AST · строки 36–39

```
38 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(VEUVDebugTabName)
```

<a id="sym-352784"></a>

## PackMinMax

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/HeightfieldMinMaxRender.usf, строка 12 · function

```
float4 PackMinMax(in float2 UnPacked)
```

AST · строки 12–21

```
14 Объявляет — uint2 UnPackedUint = floor(UnPacked * 65535.f);
15 Объявляет — float4 Packed = float4( (float)(UnPackedUint.y >> 8) / 255.f, (float)(UnPackedUint.x & 0xff) / 255.f, (float)(UnPackedUint.x >> 8) / 255.f, (float)(UnPackedUint.y & 0xff) / 255.f);
20 Возвращает Packed
```

<a id="sym-352785"></a>

## UnPackMinMax

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/HeightfieldMinMaxRender.usf, строка 23 · function

```
float2 UnPackMinMax(in float4 Packed)
```

AST · строки 23–29

```
25 Объявляет — uint4 PackedScaled = (uint4)floor(Packed *= 255.f);
26 Объявляет — uint2 UnPackedScaled = uint2(PackedScaled.z << 8 | PackedScaled.y, PackedScaled.x << 8 | PackedScaled.w);
27 Объявляет — float2 UnPacked = (float2)UnPackedScaled / 65535.f;
28 Возвращает UnPacked
```

<a id="sym-352786"></a>

## Min4

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/HeightfieldMinMaxRender.usf, строка 32 · function

```
float Min4(in float4 Values,in float ReplaceZero)
```

AST · строки 32–36

```
34 Записывает в Values значение select(Values == 0, ReplaceZero, Values)
35 Возвращает min(min(min(Values.x, Values.y), Values.z), Values.w)
```

<a id="sym-352787"></a>

## Max4

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/HeightfieldMinMaxRender.usf, строка 38 · function

```
float Max4(in float4 Values)
```

AST · строки 38–41

```
40 Возвращает max(max(max(Values.x, Values.y), Values.z), Values.w)
```

<a id="sym-352788"></a>

## GetVirtualLevelFromPhysicalAddress

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 52 · function

```
uint GetVirtualLevelFromPhysicalAddress(uint InPhysicalAddress)
```

AST · строки 52–56

```
55 Возвращает InPhysicalAddress & 0xf
```

<a id="sym-352789"></a>

## VirtualToPhysicalUV

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 59 · function

```
float2 VirtualToPhysicalUV(float2 InVirtualUV,uint InPhysicalAddress,float4 InTransformFactors,uint InNumAddressBits)
```

AST · строки 59–72

```
62 Объявляет — float PageX = (float)((InPhysicalAddress >> 4) & ((1u << InNumAddressBits) - 1));
63 Объявляет — float PageY = (float)(InPhysicalAddress >> (4 + InNumAddressBits));
64 Объявляет — float UVScale = 1.f / (float)(1u << GetVirtualLevelFromPhysicalAddress(InPhysicalAddress));
66 Объявляет — float2 BaseUV = float2(PageX, PageY) * InTransformFactors.x;
67 Объявляет — float2 PageUV = InVirtualUV * InTransformFactors.y;
68 Объявляет — float2 BorderUV = InTransformFactors.z;
69 Объявляет — float2 HalfTexelUV = InTransformFactors.w;
71 Возвращает BaseUV + PageUV + BorderUV - HalfTexelUV
```

<a id="sym-352790"></a>

## GetVirtualToPhysicalUVTransform

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 75 · function

```
float3 GetVirtualToPhysicalUVTransform(uint2 InPos,uint InLevel,uint InPhysicalAddress,float4 InTransformFactors,uint InNumAddressBits)
```

AST · строки 75–86

```
77 Объявляет — uint LodShift = (uint)max((int)GetVirtualLevelFromPhysicalAddress(InPhysicalAddress) - (int)InLevel, 0);
78 Объявляет — float PosDivider = 1.f / (float)(1u << LodShift);
79 Объявляет — float2 MinVirtualUV = frac((float2)InPos * PosDivider);
80 Объявляет — float2 MaxVirtualUV = MinVirtualUV + PosDivider;
82 Объявляет — float2 MinPhysicalUV = VirtualToPhysicalUV(MinVirtualUV, InPhysicalAddress, InTransformFactors, InNumAddressBits);
83 Объявляет — float2 MaxPhysicalUV = VirtualToPhysicalUV(MaxVirtualUV, InPhysicalAddress, InTransformFactors, InNumAddressBits);
85 Возвращает float3(MinPhysicalUV, MaxPhysicalUV.x - MinPhysicalUV.x)
```

<a id="sym-352791"></a>

## OcclusionTest

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 89 · function

```
bool OcclusionTest(uint2 InPos,int InLevel)
```

AST · строки 89–97

```
91 Объявляет — int OcclusionLevel = InLevel - OcclusionLevelOffset;
92 Если (OcclusionLevel < 0)
94   Возвращает true
96 Возвращает OcclusionTexture.Load(uint3(InPos, OcclusionLevel)) == 0
```

<a id="sym-352792"></a>

## UnPackMinMaxHeight

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 100 · function

```
float2 UnPackMinMaxHeight(float4 InPacked)
```

AST · строки 100–106

```
102 Объявляет — uint4 PackedScaled = (uint4)floor(InPacked *= 255.f);
103 Объявляет — uint2 UnPackedScaled = uint2(PackedScaled.x << 8 | PackedScaled.y, PackedScaled.z << 8 | PackedScaled.w);
104 Объявляет — float2 UnPacked = (float2)UnPackedScaled / 65535.f;
105 Возвращает UnPacked
```

<a id="sym-352793"></a>

## UnPackMinMaxLodBias

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 109 · function

```
float2 UnPackMinMaxLodBias(float4 InPacked,float InLodBiasScale)
```

AST · строки 109–112

```
111 Возвращает float2(CalculateBiasLod(InPacked.x, InLodBiasScale), CalculateBiasLod(InPacked.y, InLodBiasScale))
```

<a id="sym-352794"></a>

## PlaneTestAABB

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 115 · function

```
bool PlaneTestAABB(float4 InPlanes[5],float3 InCenter,float3 InExtent)
```

AST с фрагментами · строки 115–132

```
117 Объявляет — bool bPlaneTest = true;
119 Фрагмент с неоднозначным синтаксисом — [unroll]
120 Цикл — for (uint PlaneIndex = 0; PlaneIndex < 5; ++PlaneIndex)
122   Объявляет — float3 PlaneSigns;
123   Записывает в PlaneSigns.x значение InPlanes[PlaneIndex].x >= 0.f ? 1.f : -1.f
124   Записывает в PlaneSigns.y значение InPlanes[PlaneIndex].y >= 0.f ? 1.f : -1.f
125   Записывает в PlaneSigns.z значение InPlanes[PlaneIndex].z >= 0.f ? 1.f : -1.f
127   Объявляет — bool bInsidePlane = dot(InPlanes[PlaneIndex], float4(InCenter + InExtent * PlaneSigns, 1.0f)) > 0.f;
128   Записывает в bPlaneTest значение bPlaneTest && bInsidePlane
131 Возвращает bPlaneTest
```

<a id="sym-352795"></a>

## SquaredMinDistanceToAABB

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 135 · function

```
float SquaredMinDistanceToAABB(float3 InPos,float3 InMin,float3 InMax,float3 InScale)
```

AST · строки 135–140

```
137 Объявляет — float3 D1 = max(InMin - InPos, 0) * InScale;
138 Объявляет — float3 D2 = max(InPos - InMax, 0) * InScale;
139 Возвращает dot(D1, D1) + dot(D2, D2)
```

<a id="sym-352796"></a>

## SquaredMaxDistanceToAABB

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 143 · function

```
float SquaredMaxDistanceToAABB(float3 InPos,float3 InMin,float3 InMax,float3 InScale)
```

AST · строки 143–147

```
145 Объявляет — float3 D = max(abs(InPos - InMin), (InPos - InMax)) * InScale;
146 Возвращает dot(D, D)
```

<a id="sym-352797"></a>

## DebugDrawUVBox

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 150 · function

```
void DebugDrawUVBox(float3 InUVMin,float3 InUVMax,float4x4 InTransform,float4 InColor)
```

AST · строки 150–170

```
152 Ветка препроцессора — #if 0 // Enable only if ShaderDrawDebug is enabled
153   Объявляет — float3 WorldPos[8];
154   Записывает в WorldPos[0] значение mul(float4(InUVMin.x, InUVMin.y, InUVMin.z, 1), InTransform)
155   Записывает в WorldPos[1] значение mul(float4(InUVMax.x, InUVMin.y, InUVMin.z, 1), InTransform)
156   Записывает в WorldPos[2] значение mul(float4(InUVMin.x, InUVMax.y, InUVMin.z, 1), InTransform)
157   Записывает в WorldPos[3] значение mul(float4(InUVMax.x, InUVMax.y, InUVMin.z, 1), InTransform)
158   Записывает в WorldPos[4] значение mul(float4(InUVMin.x, InUVMin.y, InUVMax.z, 1), InTransform)
159   Записывает в WorldPos[5] значение mul(float4(InUVMax.x, InUVMin.y, InUVMax.z, 1), InTransform)
160   Записывает в WorldPos[6] значение mul(float4(InUVMin.x, InUVMax.y, InUVMax.z, 1), InTransform)
161   Записывает в WorldPos[7] значение mul(float4(InUVMax.x, InUVMax.y, InUVMax.z, 1), InTransform)
163   Вызывает AddQuadWS(WorldPos[0], WorldPos[2], WorldPos[3], WorldPos[1], InColor)
164   Вызывает AddQuadWS(WorldPos[4], WorldPos[6], WorldPos[7], WorldPos[5], InColor)
165   Вызывает AddLineWS(WorldPos[0], WorldPos[4], InColor, InColor)
166   Вызывает AddLineWS(WorldPos[1], WorldPos[5], InColor, InColor)
167   Вызывает AddLineWS(WorldPos[2], WorldPos[6], InColor, InColor)
168   Вызывает AddLineWS(WorldPos[3], WorldPos[7], InColor, InColor)
```

<a id="sym-352798"></a>

## InitBuffersCS

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 177 · function

```
[numthreads (1,1,1)]void InitBuffersCS()
```

AST · строки 177–209

```
180 Записывает в RWQueueInfo[0].Read значение 0
181 Записывает в RWQueueInfo[0].Write значение 1
182 Записывает в RWQueueInfo[0].NumActive значение 1
184 Записывает в RWQueueBuffer[0] значение Pack(InitQuadItem(0, MaxLevel))
187 Записывает в RWIndirectArgsBuffer[0] значение 0
188 Записывает в RWIndirectArgsBuffer[1] значение 1
189 Записывает в RWIndirectArgsBuffer[2] значение 1
190 Записывает в RWIndirectArgsBuffer[3] значение 0
193 Объявляет — uint FeedbackCount = 0;
195 Цикл — for (uint Level = 0; Level < NumForceLoadLods; ++Level)
197   Цикл — for (uint Y = 0; Y < (1u << Level); ++Y)
199     Цикл — for (uint X = 0; X < (1u << Level); ++X)
201       Объявляет — uint LevelPlusOne = 1 + MaxLevel - Level;
202       Объявляет — uint Feedback = X | (Y << 12) | (LevelPlusOne << 24) | PageTableFeedbackId;
203       Записывает в RWFeedbackBuffer[++FeedbackCount] значение Feedback
208 Записывает в RWFeedbackBuffer[0] значение FeedbackCount
```

<a id="sym-352799"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 229 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-352800"></a>

## InterlockedAdd

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 332 · prototype

```
InterlockedAdd(RWFeedbackBuffer[0],NumFeedbackItems,FeedbackPos)
```

Вхождение вызова · строки 332–332

```
332 В теле другой функции вызывается InterlockedAdd(RWFeedbackBuffer[0], NumFeedbackItems, FeedbackPos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-352801"></a>

## DeviceMemoryBarrier

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 351 · prototype

```
DeviceMemoryBarrier()
```

Комментарий исходника

```
Exit if no work was found.
```

<a id="sym-352802"></a>

## InitInstanceBufferCS

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.usf, строка 364 · function

```
[numthreads (1,1,1)]void InitInstanceBufferCS()
```

AST · строки 364–371

```
366 Записывает в RWIndirectArgsBuffer[0] значение NumIndices
367 Записывает в RWIndirectArgsBuffer[1] значение 0
368 Записывает в RWIndirectArgsBuffer[2] значение 0
369 Записывает в RWIndirectArgsBuffer[3] значение 0
370 Записывает в RWIndirectArgsBuffer[4] значение 0
```

<a id="sym-352803"></a>

## Pack

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 25 · function

```
uint Pack(QuadItem Item)
```

AST · строки 25–31

```
27 Объявляет — uint PackedItem = 0;
28 Обновляет PackedItem операцией |= с Item.Address
29 Обновляет PackedItem операцией |= с Item.Level << 24
30 Возвращает PackedItem
```

<a id="sym-352804"></a>

## InitQuadItem

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 33 · function

```
QuadItem InitQuadItem(uint Address,uint Level)
```

AST · строки 33–39

```
35 Объявляет — QuadItem Item;
36 Записывает в Item.Address значение Address
37 Записывает в Item.Level значение Level
38 Возвращает Item
```

<a id="sym-352805"></a>

## UnpackQuadItem

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 41 · function

```
QuadItem UnpackQuadItem(uint PackedItem)
```

AST · строки 41–47

```
43 Объявляет — QuadItem Item;
44 Записывает в Item.Address значение PackedItem & 0x00FFFFFF
45 Записывает в Item.Level значение PackedItem >> 24
46 Возвращает Item
```

<a id="sym-352806"></a>

## Pack

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 58 · function

```
uint2 Pack(QuadRenderItem Item)
```

AST · строки 58–67

```
60 Объявляет — uint2 PackedItem = 0;
61 Обновляет PackedItem.x операцией |= с Item.Pos.x
62 Обновляет PackedItem.x операцией |= с Item.Pos.y << 12
63 Обновляет PackedItem.x операцией |= с Item.Level << 24
64 Обновляет PackedItem.y операцией |= с Item.PhysicalAddress & 0x000FFFFF
65 Обновляет PackedItem.y операцией |= с Item.bCull ? 1 << 20 : 0
66 Возвращает PackedItem
```

<a id="sym-352807"></a>

## InitQuadRenderItem

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 69 · function

```
QuadRenderItem InitQuadRenderItem(uint2 Pos,uint Level,uint PhysicalAddress,bool bCull)
```

AST · строки 69–77

```
71 Объявляет — QuadRenderItem Item;
72 Записывает в Item.Pos значение Pos
73 Записывает в Item.Level значение Level
74 Записывает в Item.PhysicalAddress значение PhysicalAddress
75 Записывает в Item.bCull значение bCull
76 Возвращает Item
```

<a id="sym-352808"></a>

## UnpackQuadRenderItem

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 79 · function

```
QuadRenderItem UnpackQuadRenderItem(uint2 PackedItem)
```

AST · строки 79–88

```
81 Объявляет — QuadRenderItem Item;
82 Записывает в Item.Pos.x значение PackedItem.x & 0x00000FFF
83 Записывает в Item.Pos.y значение (PackedItem.x & 0x00FFF000) >> 12
84 Записывает в Item.Level значение PackedItem.x >> 24
85 Записывает в Item.PhysicalAddress значение PackedItem.y & 0x000FFFFF
86 Записывает в Item.bCull значение ((PackedItem.y & 0x00100000) >> 20) == 1
87 Возвращает Item
```

<a id="sym-352809"></a>

## UnpackPos

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 97 · function

```
uint2 UnpackPos(QuadRenderInstance Item)
```

AST · строки 97–100

```
99 Возвращает uint2(Item.PosLevelPacked & 0x00000FFF, (Item.PosLevelPacked & 0x00FFF000) >> 12)
```

<a id="sym-352810"></a>

## UnpackLevel

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 102 · function

```
uint UnpackLevel(QuadRenderInstance Item)
```

AST · строки 102–105

```
104 Возвращает Item.PosLevelPacked >> 24
```

<a id="sym-352811"></a>

## CalculateDistanceLod

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 109 · function

```
float CalculateDistanceLod(float InDistanceSq,float4 InLodFactors)
```

AST · строки 109–115

```
111 Объявляет — float ScaledDistance = sqrt(InDistanceSq) * InLodFactors.w;
112 Объявляет — float LodForDistance0 = saturate(ScaledDistance / (InLodFactors.x * InLodFactors.y));
113 Объявляет — float LodForDistanceN = log2(1 + max((ScaledDistance / InLodFactors.x - InLodFactors.y), 0)) / log2(InLodFactors.z);
114 Возвращает LodForDistance0 + LodForDistanceN
```

<a id="sym-352812"></a>

## CalculateBiasLod

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMesh.ush, строка 118 · function

```
float CalculateBiasLod(float InValue,float InLodBiasScale)
```

AST · строки 118–121

```
120 Возвращает max((InValue - 0.05f) * InLodBiasScale - 1.f, 0)
```

<a id="sym-352813"></a>

## GetPrimitiveData

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 35 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 35–38

```
37 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-352814"></a>

## GetLodBias

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 49 · function

```
float GetLodBias(float2 InUV,float InLodBiasScale)
```

AST · строки 49–52

```
51 Возвращает CalculateBiasLod(VHM.LodBiasTexture.SampleLevel(VHM.LodBiasSampler, InUV, 0), InLodBiasScale)
```

<a id="sym-352815"></a>

## MorphVertex

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 55 · function

```
float2 MorphVertex(float2 InLocalUV,uint InGridSize,uint InMorphFactorFloor,float InMorphFactorFrac)
```

AST · строки 55–70

```
57 Объявляет — float2 MorphedUV = InLocalUV;
60 Объявляет — float MorphGridSize = InGridSize >> InMorphFactorFloor;
61 Объявляет — float2 MorphGridDimensions = float2(MorphGridSize, 1.f / MorphGridSize);
62 Объявляет — float2 MorphOffset1 = frac(InLocalUV * MorphGridDimensions.x) * MorphGridDimensions.y;
63 Обновляет MorphedUV операцией -= с MorphOffset1
66 Объявляет — float2 MorphOffset2 = frac(MorphedUV * MorphGridDimensions.x * 0.5f) * MorphGridDimensions.y * 2.f;
67 Обновляет MorphedUV операцией -= с MorphOffset2 * InMorphFactorFrac
69 Возвращает MorphedUV
```

<a id="sym-352816"></a>

## GetVertexFactoryIntermediates

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 73 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 73–149

```
75 Объявляет — FVertexFactoryIntermediates Intermediates;
76 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
78 Объявляет — const QuadRenderInstance Item = InstanceBuffer[Input.InstanceId];
79 Объявляет — const uint2 Pos = UnpackPos(Item);
80 Объявляет — const uint Level = UnpackLevel(Item);
82 Объявляет — const float3 LocalUVTransform = Item.UVTransform;
84 Объявляет — uint2 VertexCoord = uint2(Input.VertexId % GRID_SIZE, Input.VertexId / GRID_SIZE);
85 Объявляет — float2 LocalUV = (float2)VertexCoord / (float)(GRID_SIZE - 1);
88 Объявляет — float2 XY = ((float2)Pos + LocalUV) * (float)(1u << Level);
89 Объявляет — float2 NormalizedPos = (XY * VHM.PageTableSize.zw);
90 Объявляет — float SampleLevel = Level;
94 Объявляет — float2 LocalPhysicalUV = LocalUVTransform.xy + LocalUV * LocalUVTransform.z;
95 Объявляет — float Height = VHM.HeightTexture.SampleLevel(VHM.HeightSampler, LocalPhysicalUV, 0);
96 Объявляет — float3 WorldPos = mul(float4(NormalizedPos, Height, 1), VHM.VirtualHeightfieldToWorld).xyz;
97 Объявляет — float DistanceSq = dot(LodViewOrigin - WorldPos, LodViewOrigin - WorldPos);
98 Объявляет — float LodForDistance = CalculateDistanceLod(DistanceSq, LodDistances);
99 Объявляет — float LodBias = GetLodBias(NormalizedPos, VHM.LodBiasScale);
103 Объявляет — float LodClamped = clamp(LodForDistance - LodBias, (float)Level, VHM.MaxLod);
106 Объявляет — float LodMorphFloor = floor(LodClamped) - (float)Level;
107 Объявляет — float LodMorphCeil = ceil(LodClamped) - (float)Level;
108 Объявляет — float LodMorphFrac = LodClamped - (LodMorphFloor + (float)Level);
114 Записывает в LodMorphFrac значение 0
117 Записывает в LocalUV значение MorphVertex(LocalUV, GRID_SIZE - 1, (uint)LodMorphFloor, LodMorphFrac)
119 Записывает в XY значение ((float2)Pos + LocalUV) * (float)(1u << Level)
120 Записывает в NormalizedPos значение (XY * VHM.PageTableSize.zw)
123 Записывает в SampleLevel значение max(0, LodClamped - 0.5f)
127 Объявляет — VTUniform Uniform = VTUniform_Unpack(VHM.VTPackedUniform);
128 Обновляет Uniform.vPageBorderSize операцией -= с .5f * VHM.PhysicalTextureSize.y
129 Объявляет — VTPageTableUniform PageTableUniform = VTPageTableUniform_Unpack(VHM.VTPackedPageTableUniform0, VHM.VTPackedPageTableUniform1);
130 Объявляет — VTPageTableResult VTResult0 = TextureLoadVirtualPageTableLevel(VHM.PageTableTexture, PageTableUniform, NormalizedPos, VTADDRESSMODE_CLAMP, VTADDRESSMODE_CLAMP, floor(SampleLevel));
131 Объявляет — float2 UV0 = VTComputePhysicalUVs(VTResult0, 0, Uniform);
132 Объявляет — float Height0 = VHM.HeightTexture.SampleLevel(VHM.HeightSampler, UV0, 0);
133 Объявляет — VTPageTableResult VTResult1 = TextureLoadVirtualPageTableLevel(VHM.PageTableTexture, PageTableUniform, NormalizedPos, VTADDRESSMODE_CLAMP, VTADDRESSMODE_CLAMP, ceil(SampleLevel));
134 Объявляет — float2 UV1 = VTComputePhysicalUVs(VTResult1, 0, Uniform);
135 Объявляет — float Height1 = VHM.HeightTexture.SampleLevel(VHM.HeightSampler, UV1, 0);
136 Объявляет — float Height = lerp(Height0.x, Height1.x, frac(SampleLevel));
139 Записывает в Intermediates.VTPos значение float3(NormalizedPos, Height)
142 Записывает в Intermediates.LocalPos значение mul(float4(Intermediates.VTPos, 1), VHM.VirtualHeightfieldToLocal).xyz
144 Записывает в Intermediates.LocalUV значение NormalizedPos
146 Записывает в Intermediates.WorldNormal значение float3(0, 0, 1)
148 Возвращает Intermediates
```

<a id="sym-352817"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 151 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0353.md#sym-352827)

<a id="sym-352818"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 152 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0353.md#sym-352823)

<a id="sym-352819"></a>

## GetMaterialVertexParameters

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 155 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 155–199

```
162 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
164 Записывает в Result.SceneData значение Intermediates.SceneData
166 Записывает в Result.WorldPosition значение WorldPosition
167 Если (bIsPreviousFrame)
169   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
171 Иначе
173   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
175 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
178 Записывает в Result.TangentToWorld значение mul(TangentToLocal, (float3x3)VHM.VirtualHeightfieldToWorld)
179 Записывает в Result.TangentToWorld[2] значение Intermediates.WorldNormal
181 Записывает в Result.PreSkinnedPosition значение WorldPosition
182 Записывает в Result.PreSkinnedNormal значение float3(0, 0, 1)
184 Ветка препроцессора — #if VF_VIRTUAL_HEIGHFIELD_MESH
188 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
189   Объявляет — UNROLL for (int CoordinateIndex = 0;
190   Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
190   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
192   Записывает в Result.TexCoords[CoordinateIndex] значение Intermediates.LocalUV
196 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
198 Возвращает Result
```

<a id="sym-352820"></a>

## GetPrimitiveId

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 202 · function

```
uint GetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 202–205

```
204 Возвращает 0
```

<a id="sym-352821"></a>

## VertexFactoryGetPrimitiveId

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 208 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-352822"></a>

## VertexFactoryGetWorldPosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 214 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 214–218

```
216 Объявляет — FDFMatrix LocalToWorld = GetPrimitiveData(Intermediates).LocalToWorld;
217 Возвращает TransformLocalToTranslatedWorld(Intermediates.LocalPos, LocalToWorld)
```

<a id="sym-352823"></a>

## VertexFactoryGetInstanceSpacePosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 221 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 221–224

```
223 Возвращает Intermediates.LocalPos
```

<a id="sym-352824"></a>

## VertexFactoryGetRasterizedWorldPosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 227 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 227–239

```
229 Ветка препроцессора — #if 0 // todo: rough vertex cull outside bounds
230   Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(GetPrimitiveData(Intermediates).WorldToLocal, ResolvedView.PreViewTranslation);
231   Объявляет — float3 LocalObjectBoundsMin = GetPrimitiveData(Intermediates).LocalObjectBoundsMin - 0.05;
232   Объявляет — float3 LocalObjectBoundsMax = GetPrimitiveData(Intermediates).LocalObjectBoundsMax + 0.05;
233   Объявляет — float3 LocalPos = mul(float4(InWorldPosition.xyz, 1), TranslatedWorldToLocal).xyz;
234   Объявляет — float Divider = (any(LocalPos > LocalObjectBoundsMax) || any(LocalPos < LocalObjectBoundsMin)) ? 0 : 1;
235   Возвращает float4(InWorldPosition.xyz, InWorldPosition.w / Divider)
236   Ветка препроцессора — #else
237     Возвращает InWorldPosition
```

<a id="sym-352825"></a>

## VertexFactoryGetPositionForVertexLighting

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 242 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 242–245

```
244 Возвращает TranslatedWorldPosition
```

<a id="sym-352826"></a>

## VertexFactoryGetPreviousWorldPosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 248 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 248–251

```
250 Возвращает DFTransformLocalToTranslatedWorld(Intermediates.LocalPos, GetPrimitiveData(Intermediates).PreviousLocalToWorld, ResolvedView.PrevPreViewTranslation)
```

<a id="sym-352827"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 254 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 254–257

```
256 Возвращает Intermediates.LocalPos
```

<a id="sym-352828"></a>

## VertexFactoryGetWorldNormal

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 260 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 260–263

```
262 Возвращает Intermediates.WorldNormal
```

<a id="sym-352829"></a>

## VertexFactoryGetTangentToLocal

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 266 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат half3x3 с аргументами 1, 0, 0, 0, 1, 0, 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает half3x3(1, 0, 0, 0, 1, 0, 0, 0, 1)
```

<a id="sym-352830"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 272 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 272–276

```
274 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
275 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-352831"></a>

## SetUV

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 280 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,uint UVIndex,float2 InValue)
```

AST с фрагментами · строки 280–291

```
282 Объявляет — FLATTEN if (UVIndex % 2)
285 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
287 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-352832"></a>

## GetUV

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 293 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,uint UVIndex)
```

AST · строки 293–297

```
295 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
296 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-352833"></a>

## VertexFactoryGetInterpolantsVSToPS

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 302 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 302–323

```
304 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
308 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
310 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
311   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
312   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
313   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
315   Объявляет — UNROLL for (int CoordinateIndex = 0;
316   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
316   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
318   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
322 Возвращает Interpolants
```

<a id="sym-352834"></a>

## GetMaterialPixelParameters

Plugins/Experimental/VirtualHeightfieldMesh/Shaders/Private/VirtualHeightfieldMeshVertexFactory.ush, строка 326 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 326–343

```
329 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
331 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
332   Объявляет — UNROLL for (uint CoordinateIndex = 0;
333   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
333   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
335   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
339 Записывает в Result.TwoSidedSign значение 0
340 Записывает в Result.PrimitiveId значение GetPrimitiveId(Interpolants)
342 Возвращает Result
```

<a id="sym-352835"></a>

## FMinMaxTextureCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 13 · prototype

```
FMinMaxTextureCS::SHADER_USE_PARAMETER_STRUCT(FMinMaxTextureCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-352836"></a>

## TMinMaxTextureCS::DECLARE_SHADER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 45 · prototype

```
TMinMaxTextureCS::DECLARE_SHADER_TYPE(TMinMaxTextureCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-352837"></a>

## TMinMaxTextureCS::TMinMaxTextureCS

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 47 · function

```
TMinMaxTextureCS::TMinMaxTextureCS()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-352838"></a>

## TMinMaxTextureCS::TMinMaxTextureCS

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 50 · function

```
TMinMaxTextureCS::TMinMaxTextureCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 50–52

```
51 Инициализирует — : FMinMaxTextureCS(Initializer)
52 Пустое тело функции.
```

<a id="sym-352839"></a>

## TMinMaxTextureCS::ShouldCompilePermutation

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 54 · function

```
bool TMinMaxTextureCS::ShouldCompilePermutation(FGlobalShaderPermutationParameters const & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-352840"></a>

## TMinMaxTextureCS::ModifyCompilationEnvironment

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 59 · function

```
void TMinMaxTextureCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 59–80

```
61 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
63 Выбор ветви — switch(InputFormat)
65   Ветка EHeight_R16
65     Вызывает OutEnvironment.SetDefine(TEXT("INPUT_FORMAT_R16"), 1)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка EHeight_RG16
66     Вызывает OutEnvironment.SetDefine(TEXT("INPUT_FORMAT_RG16"), 1)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EHeight_RGBA8
67     Вызывает OutEnvironment.SetDefine(TEXT("INPUT_FORMAT_RGBA8"), 1)
67     Выходит из ближайшего цикла или switch — break;
69 Выбор ветви — switch (OutputFormat)
71   Ветка EHeight_R16
71     Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_FORMAT_R16"), 1)
71     Выходит из ближайшего цикла или switch — break;
72   Ветка EHeight_RG16
72     Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_FORMAT_RG16"), 1)
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EHeight_RGBA8
73     Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_FORMAT_RGBA8"), 1)
73     Выходит из ближайшего цикла или switch — break;
75 Выбор ветви — switch (OutputType)
77   Ветка EOutputTexture
77     Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_TYPE_TEXTURE"), 1)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EOutputTexel
78     Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_TYPE_TEXEL"), 1)
78     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-352841"></a>

## IMPLEMENT_MINMAX_SHADER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 88 · prototype

```
IMPLEMENT_MINMAX_SHADER_TYPE(EHeight_R16,EHeight_RG16,EOutputTexture,_R16ToRG16)
```

[Одноимённые определения макроса](macros.md#macro-654)

<a id="sym-352842"></a>

## IMPLEMENT_MINMAX_SHADER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 89 · prototype

```
IMPLEMENT_MINMAX_SHADER_TYPE(EHeight_RG16,EHeight_RG16,EOutputTexture,_RG16ToRG16)
```

[Одноимённые определения макроса](macros.md#macro-654)

<a id="sym-352843"></a>

## IMPLEMENT_MINMAX_SHADER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 90 · prototype

```
IMPLEMENT_MINMAX_SHADER_TYPE(EHeight_RG16,EHeight_RGBA8,EOutputTexel,_RG16ToRGBA8_Texel)
```

[Одноимённые определения макроса](macros.md#macro-654)

<a id="sym-352844"></a>

## IMPLEMENT_MINMAX_SHADER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 91 · prototype

```
IMPLEMENT_MINMAX_SHADER_TYPE(EHeight_RGBA8,EHeight_RGBA8,EOutputTexture,_RGBA8ToRGBA8)
```

[Одноимённые определения макроса](macros.md#macro-654)

<a id="sym-352845"></a>

## __anone44255350111::AddFirstMinMaxPass

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 96 · function

```
void __anone44255350111::AddFirstMinMaxPass(FRDGBuilder & GraphBuilder,FRDGTextureSRVRef Src,FIntPoint SrcSize,int32 SrcMipLevel,FRDGTextureUAVRef Dst)
```

AST · строки 96–111

```
98 Объявляет — TShaderMapRef<TMinMaxTextureCS_R16ToRG16> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
100 Объявляет — FMinMaxTextureCS::FParameters* Parameters = GraphBuilder.AllocParameters<FMinMaxTextureCS::FParameters>();
101 Записывает в Parameters->SrcTexture значение Src
102 Записывает в Parameters->DstTexture значение Dst
103 Записывает в Parameters->SrcTextureSize значение SrcSize
105 Объявляет — const FIntVector GroupCount((SrcSize.X / 2 + 7) / 8, (SrcSize.Y / 2 + 7) / 8, 1);
107 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MinMaxPass"), ComputeShader, Parameters, GroupCount)
```

<a id="sym-352846"></a>

## __anone44255350111::AddMinMaxMipPass

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 115 · function

```
void __anone44255350111::AddMinMaxMipPass(FRDGBuilder & GraphBuilder,FRDGTextureSRVRef Src,FIntPoint SrcSize,int32 SrcMipLevel,FRDGTextureUAVRef Dst)
```

AST · строки 115–136

```
117 Объявляет — TShaderMapRef<ShaderType> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
119 Объявляет — FMinMaxTextureCS::FParameters* Parameters = GraphBuilder.AllocParameters<FMinMaxTextureCS::FParameters>();
120 Записывает в Parameters->SrcTexture значение Src
121 Записывает в Parameters->DstTexture значение Dst
122 Записывает в Parameters->SrcTextureSize значение SrcSize
124 Объявляет — const FIntVector GroupCount((SrcSize.X / 2 + 7) / 8, (SrcSize.Y / 2 + 7) / 8, 1);
126 Вызывает ClearUnusedGraphResources(ComputeShader, Parameters)
128 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MinMaxPass"), Parameters, ERDGPassFlags::Compute, [Parameters, ComputeShader, GroupCount](FRHICommandList& RHICmdList) { FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *Parameters, GroupCount); })
```

<a id="sym-352847"></a>

## __anone44255350111::AddMinMaxMipPass::__anone44255350202

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 133 · function

```
__anone44255350111::AddMinMaxMipPass::__anone44255350202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [Parameters, ComputeShader, GroupCount]
134 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *Parameters, GroupCount)
```

<a id="sym-352848"></a>

## __anone44255350111::AddLastMinMaxPass

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 139 · function

```
void __anone44255350111::AddLastMinMaxPass(FRDGBuilder & GraphBuilder,FRDGTextureSRVRef Src,FIntPoint SrcSize,int32 SrcMipLevel,FRDGTextureUAVRef Dst,FIntPoint DstCoord)
```

AST · строки 139–155

```
141 Объявляет — TShaderMapRef<TMinMaxTextureCS_RG16ToRGBA8_Texel> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
143 Объявляет — FMinMaxTextureCS::FParameters* Parameters = GraphBuilder.AllocParameters<FMinMaxTextureCS::FParameters>();
144 Записывает в Parameters->SrcTexture значение Src
145 Записывает в Parameters->DstTexture значение Dst
146 Записывает в Parameters->SrcTextureSize значение SrcSize
147 Записывает в Parameters->DstTextureCoord значение DstCoord
149 Объявляет — const FIntVector GroupCount((SrcSize.X / 2 + 7) / 8, (SrcSize.Y / 2 + 7) / 8, 1);
151 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MinMaxPass"), ComputeShader, Parameters, GroupCount)
```

<a id="sym-352849"></a>

## VirtualHeightfieldMesh::DownsampleMinMaxAndCopy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 160 · function

```
void VirtualHeightfieldMesh::DownsampleMinMaxAndCopy(FRDGBuilder & GraphBuilder,FRDGTexture * SrcTexture,FIntPoint SrcSize,FRDGTextureUAV * DstTextureUAV,FIntPoint DstCoord)
```

AST · строки 160–212

```
162 Объявляет — const FIntPoint DownsampleTextureSize = FIntPoint(SrcSize.X / 2, SrcSize.X / 2);
163 Объявляет — const int32 NumMips = FMath::FloorLog2(FMath::Max(DownsampleTextureSize.X, DownsampleTextureSize.Y)) + 1;
164 Вызывает check(NumMips > 1)
166 Объявляет — const ETextureCreateFlags TextureFlags = TexCreate_ShaderResource | TexCreate_UAV | TexCreate_RenderTargetable;
167 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(DownsampleTextureSize, PF_R16G16B16A16_UNORM, FClearValueBinding::None, TextureFlags, NumMips);
168 Объявляет — FRDGTextureRef DownsampleTexture = GraphBuilder.CreateTexture(Desc, TEXT("DownsampleTexture"));
170 Объявляет — FIntPoint Size = SrcSize;
171 Цикл — for (int32 MipLevel = 0; MipLevel < NumMips; ++MipLevel)
173   Объявляет — const bool bFirstPass = MipLevel == 0;
174   Объявляет — const bool bLastPass = MipLevel == NumMips - 1;
176   Объявляет — FRDGTextureSRVRef SRV;
177   Если (bFirstPass)
179     Записывает в SRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SrcTexture))
181   Иначе
183     Записывает в SRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(DownsampleTexture, MipLevel - 1))
186   Объявляет — FRDGTextureUAVRef UAV;
187   Если (bLastPass)
189     Записывает в UAV значение DstTextureUAV
191   Иначе
193     Записывает в UAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(DownsampleTexture, MipLevel))
196   Если (bFirstPass)
198     Вызывает AddFirstMinMaxPass(GraphBuilder, SRV, Size, MipLevel, UAV)
200   Иначе
200     Если (!bLastPass)
202       Вызывает AddMinMaxMipPass<TMinMaxTextureCS_RG16ToRG16>(GraphBuilder, SRV, Size, MipLevel, UAV)
204     Иначе
206       Вызывает AddLastMinMaxPass(GraphBuilder, SRV, Size, MipLevel, UAV, DstCoord)
209   Записывает в Size.X значение FMath::Max(Size.X / 2, 1)
210   Записывает в Size.Y значение FMath::Max(Size.Y / 2, 1)
```

<a id="sym-352850"></a>

## VirtualHeightfieldMesh::GenerateMinMaxTextureMips

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxRender.cpp, строка 214 · function

```
void VirtualHeightfieldMesh::GenerateMinMaxTextureMips(FRDGBuilder & GraphBuilder,FRDGTexture * Texture,FIntPoint SrcSize,int32 NumMips)
```

AST · строки 214–227

```
216 Объявляет — FIntPoint Size = SrcSize;
217 Цикл — for (int32 MipLevel = 1; MipLevel < NumMips; ++MipLevel)
219   Объявляет — FRDGTextureSRVRef SRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(Texture, MipLevel - 1));
220   Объявляет — FRDGTextureUAVRef UAV = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel));
222   Вызывает AddMinMaxMipPass<TMinMaxTextureCS_RGBA8ToRGBA8>(GraphBuilder, SRV, Size, MipLevel, UAV)
224   Записывает в Size.X значение FMath::Max(Size.X / 2, 1)
225   Записывает в Size.Y значение FMath::Max(Size.Y / 2, 1)
```

<a id="sym-352851"></a>

## UHeightfieldMinMaxTexture::UHeightfieldMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 10 · function

```
UHeightfieldMinMaxTexture::UHeightfieldMinMaxTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : UObject(ObjectInitializer) , MaxCPULevels(5)
13 Пустое тело функции.
```

<a id="sym-352852"></a>

## UHeightfieldMinMaxTexture::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 18 · function

```
void UHeightfieldMinMaxTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–29

```
20 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
22 Объявляет — static FName MaxCPULevelsName = GET_MEMBER_NAME_CHECKED(UHeightfieldMinMaxTexture, MaxCPULevels);
23 Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == MaxCPULevelsName))
25   Вызывает RebuildCPUTextureData()
27   Вызывает VirtualHeightfieldMesh::NotifyComponents(this)
```

<a id="sym-352853"></a>

## UHeightfieldMinMaxTexture::BuildTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 31 · function

```
void UHeightfieldMinMaxTexture::BuildTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

AST · строки 31–39

```
33 Вызывает RebuildMinMaxTexture(InBuildDesc)
34 Вызывает RebuildLodBiasTexture(InBuildDesc)
35 Вызывает RebuildCPUTextureData()
38 Вызывает VirtualHeightfieldMesh::NotifyComponents(this)
```

<a id="sym-352854"></a>

## UHeightfieldMinMaxTexture::RebuildMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 41 · function

```
void UHeightfieldMinMaxTexture::RebuildMinMaxTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

AST · строки 41–58

```
43 Записывает в Texture значение NewObject<UTexture2D>(this, TEXT("HeightMinMaxTexture"))
45 Объявляет — FTextureFormatSettings Settings;
46 Записывает в Settings.CompressionSettings значение TC_EditorIcon
47 Записывает в Settings.CompressionNone значение true
48 Записывает в Settings.SRGB значение false
50 Записывает в Texture->Filter значение TF_Nearest
51 Записывает в Texture->MipGenSettings значение TMGS_LeaveExistingMips
52 Записывает в Texture->MipLoadOptions значение ETextureMipLoadOptions::AllMips
53 Записывает в Texture->NeverStream значение true
54 Вызывает Texture->SetLayerFormatSettings(0, Settings)
55 Вызывает Texture->Source.Init(InBuildDesc.SizeX, InBuildDesc.SizeY, 1, InBuildDesc.NumMips, TSF_BGRA8, InBuildDesc.Data)
57 Вызывает Texture->PostEditChange()
```

<a id="sym-352855"></a>

## UHeightfieldMinMaxTexture::RebuildLodBiasTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 60 · function

```
void UHeightfieldMinMaxTexture::RebuildLodBiasTexture(FHeightfieldMinMaxTextureBuildDesc const & InBuildDesc)
```

AST · строки 60–247

```
62 Объявляет — TArray<uint8> LodBiasTextureData;
63 Объявляет — TArray<uint32> MinMaxLodBiasTextureData;
68 Объявляет — TArray<uint16> ScratchBuffers[2];
69 Вызывает ScratchBuffers[0].AddDefaulted(InBuildDesc.SizeX * InBuildDesc.SizeY)
70 Вызывает ScratchBuffers[1].AddDefaulted(InBuildDesc.SizeX * InBuildDesc.SizeY)
71 Объявляет — int32 ScratchBufferWriteIndex = 0;
75 Объявляет — uint16 MaxHeightDiff = 1;
76 Цикл — for (uint32 Index = 0; Index < InBuildDesc.SizeX * InBuildDesc.SizeY; ++Index)
78   Объявляет — const uint16 Min = InBuildDesc.Data[Index * 4 + 2] * 256 + InBuildDesc.Data[Index * 4 + 3];
79   Объявляет — const uint16 Max = InBuildDesc.Data[Index * 4 + 0] * 256 + InBuildDesc.Data[Index * 4 + 1];
80   Объявляет — const uint16 HeightDiff = FMath::Max(Max, Min) - Min;
81   Записывает в ScratchBuffers[ScratchBufferWriteIndex][Index] значение HeightDiff
82   Записывает в MaxHeightDiff значение FMath::Max(MaxHeightDiff, HeightDiff)
86 Цикл — for (uint32 Index = 0; Index < InBuildDesc.SizeX * InBuildDesc.SizeY; ++Index)
88   Объявляет — const uint16 NormalizedRange = (uint16)(65535.f * ((float)ScratchBuffers[0][Index] / (float)MaxHeightDiff));
89   Записывает в ScratchBuffers[ScratchBufferWriteIndex][Index] значение NormalizedRange
96 Объявляет — const uint32 NumBlurPasses = 20;
97 Объявляет — const uint16 MaxGradient = 65535 / 10;
99 Цикл — for (uint32 BlurIndex = 0; BlurIndex < NumBlurPasses; ++BlurIndex)
101   Объявляет — const int32 ScratchBufferReadIndex = ScratchBufferWriteIndex;
102   Записывает в ScratchBufferWriteIndex значение 1 - ScratchBufferWriteIndex
104   Цикл — for (int32 Y = 0; Y < (int32)InBuildDesc.SizeY; ++Y)
106     Цикл — for (int32 X = 0; X < (int32)InBuildDesc.SizeX; ++X)
109       Объявляет — uint16 MaxValue = 0;
110       Цикл — for (int32 YOffset = -1; YOffset <= 1; ++YOffset)
112         Объявляет — int32 YCoord = FMath::Clamp<int32>(Y + YOffset, 0, InBuildDesc.SizeY - 1);
113         Цикл — for (int32 XOffset = -1; XOffset <= 1; ++XOffset)
115           Объявляет — int32 XCoord = FMath::Clamp<int32>(X + XOffset, 0, InBuildDesc.SizeX - 1);
117           Записывает в MaxValue значение FMath::Max(MaxValue, ScratchBuffers[ScratchBufferReadIndex][InBuildDesc.SizeY * YCoord + XCoord])
122       Объявляет — const uint16 MinValue = MaxValue > MaxGradient ? MaxValue - MaxGradient : 0;
123       Объявляет — const uint16 CurrentValue = ScratchBuffers[ScratchBufferReadIndex][InBuildDesc.SizeY * Y + X];
124       Объявляет — const uint16 NewValue = FMath::Max(CurrentValue, MinValue);
125       Записывает в ScratchBuffers[ScratchBufferWriteIndex][InBuildDesc.SizeY * Y + X] значение NewValue
133 Объявляет — const int32 ScratchBufferReadIndex = ScratchBufferWriteIndex;
135 Вызывает LodBiasTextureData.AddDefaulted(InBuildDesc.SizeX * InBuildDesc.SizeY)
136 Цикл — for (uint32 Index = 0; Index < InBuildDesc.SizeX * InBuildDesc.SizeY; ++Index)
138   Записывает в LodBiasTextureData[Index] значение ScratchBuffers[ScratchBufferReadIndex][Index] >> 8
145 Записывает в LodBiasTexture значение NewObject<UTexture2D>(this, TEXT("LodBiasTexture"))
147 Объявляет — FTextureFormatSettings Settings;
148 Записывает в Settings.CompressionSettings значение TC_EditorIcon
149 Записывает в Settings.CompressionNone значение true
150 Записывает в Settings.SRGB значение false
152 Записывает в LodBiasTexture->Filter значение TF_Nearest
153 Записывает в LodBiasTexture->MipGenSettings значение TMGS_NoMipmaps
154 Вызывает LodBiasTexture->SetLayerFormatSettings(0, Settings)
155 Вызывает LodBiasTexture->Source.Init(InBuildDesc.SizeX, InBuildDesc.SizeY, 1, 1, TSF_G8, LodBiasTextureData.GetData())
157 Вызывает LodBiasTexture->PostEditChange()
164 Вызывает MinMaxLodBiasTextureData.Reserve(((1 << (2 * InBuildDesc.NumMips)) - 1) / 3)
166 Цикл — for (int32 Y = 0; Y < (int32)InBuildDesc.SizeY; ++Y)
168   Цикл — for (int32 X = 0; X < (int32)InBuildDesc.SizeX; ++X)
170     Объявляет — uint32 MaxValue = 0;
171     Объявляет — uint32 MinValue = 255;
172     Цикл — for (int32 YOffset = -1; YOffset <= 1; ++YOffset)
174       Объявляет — const int32 YCoord = FMath::Clamp<int32>(Y + YOffset, 0, InBuildDesc.SizeY - 1);
175       Цикл — for (int32 XOffset = -1; XOffset <= 1; ++XOffset)
177         Объявляет — const int32 XCoord = FMath::Clamp<int32>(X + XOffset, 0, InBuildDesc.SizeX - 1);
178         Объявляет — const uint32 LodBiasValue = LodBiasTextureData[InBuildDesc.SizeY * YCoord + XCoord];
180         Записывает в MaxValue значение FMath::Max(MaxValue, LodBiasValue)
181         Записывает в MinValue значение FMath::Min(MinValue, LodBiasValue)
187     Вызывает MinMaxLodBiasTextureData.Add((MaxValue << 8) | (MinValue << 16) | 0xFF000000)
194 Объявляет — int32 SizeX = InBuildDesc.SizeX;
195 Объявляет — int32 SizeY = InBuildDesc.SizeY;
196 Объявляет — uint32 const* SourceData = MinMaxLodBiasTextureData.GetData();
197 Цикл — for (uint32 MipIndex = 1; MipIndex < InBuildDesc.NumMips; ++MipIndex)
199   Объявляет — const int32 SourceSizeX = SizeX;
200   Объявляет — const int32 SourceSizeY = SizeY;
202   Записывает в SizeX значение FMath::Max(SizeX >> 1, 1)
203   Записывает в SizeY значение FMath::Max(SizeY >> 1, 1)
205   Цикл — for (int32 Y = 0; Y < SizeY; ++Y)
207     Цикл — for (int32 X = 0; X < SizeX; ++X)
209       Объявляет — const int32 X0 = FMath::Min(X * 2, SourceSizeX - 1);
210       Объявляет — const int32 X1 = FMath::Min(X * 2 + 1, SourceSizeX - 1);
211       Объявляет — const int32 Y0 = FMath::Min(Y * 2, SourceSizeY - 1);
212       Объявляет — const int32 Y1 = FMath::Min(Y * 2 + 1, SourceSizeY - 1);
213       Объявляет — const uint32 S00 = *(SourceData + Y0 * SourceSizeY + X0);
214       Объявляет — const uint32 S10 = *(SourceData + Y0 * SourceSizeY + X1);
215       Объявляет — const uint32 S01 = *(SourceData + Y1 * SourceSizeY + X0);
216       Объявляет — const uint32 S11 = *(SourceData + Y1 * SourceSizeY + X1);
219       Объявляет — const uint32 MaxValue = FMath::Max(FMath::Max(FMath::Max((S00 & 0x00FF00), (S10 & 0x00FF00)), (S01 & 0x00FF00)), (S11 & 0x00FF00));
220       Объявляет — const uint32 MinValue = FMath::Min(FMath::Min(FMath::Min((S00 & 0xFF0000), (S10 & 0xFF0000)), (S01 & 0xFF0000)), (S11 & 0xFF0000));
221       Вызывает MinMaxLodBiasTextureData.Add(MaxValue | MinValue | 0xFF000000)
225   Обновляет SourceData операцией += с SourceSizeX * SourceSizeY
231 Записывает в LodBiasMinMaxTexture значение NewObject<UTexture2D>(this, TEXT("LodBiasMinMaxTexture"))
233 Объявляет — FTextureFormatSettings Settings;
234 Записывает в Settings.CompressionSettings значение TC_EditorIcon
235 Записывает в Settings.CompressionNone значение true
236 Записывает в Settings.SRGB значение false
238 Записывает в LodBiasMinMaxTexture->Filter значение TF_Nearest
239 Записывает в LodBiasMinMaxTexture->MipGenSettings значение TMGS_LeaveExistingMips
240 Записывает в LodBiasMinMaxTexture->MipLoadOptions значение ETextureMipLoadOptions::AllMips
241 Записывает в LodBiasMinMaxTexture->NeverStream значение true
242 Вызывает LodBiasMinMaxTexture->SetLayerFormatSettings(0, Settings)
243 Вызывает LodBiasMinMaxTexture->Source.Init(InBuildDesc.SizeX, InBuildDesc.SizeY, 1, InBuildDesc.NumMips, TSF_BGRA8, (uint8*)MinMaxLodBiasTextureData.GetData())
245 Вызывает LodBiasMinMaxTexture->PostEditChange()
```

<a id="sym-352856"></a>

## UHeightfieldMinMaxTexture::RebuildCPUTextureData

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTexture.cpp, строка 249 · function

```
void UHeightfieldMinMaxTexture::RebuildCPUTextureData()
```

AST · строки 249–288

```
251 Вызывает TextureData.Reset()
252 Вызывает TextureDataMips.Reset()
254 Если (Texture != nullptr && Texture->Source.IsValid() && MaxCPULevels > 0)
256   Объявляет — const int32 NumTextureMips = Texture->Source.GetNumMips();
257   Объявляет — const int32 NumCPUMips = FMath::Min(NumTextureMips, MaxCPULevels);
258   Объявляет — const int32 BaseMipIndex = NumTextureMips - NumCPUMips;
260   Объявляет — const int32 TextureSizeX = Texture->Source.GetSizeX();
261   Объявляет — const int32 TextureSizeY = Texture->Source.GetSizeY();
262   Записывает в TextureDataSize.X значение FMath::Max(TextureSizeX >> BaseMipIndex, 1)
263   Записывает в TextureDataSize.Y значение FMath::Max(TextureSizeY >> BaseMipIndex, 1)
266   Вызывает TextureData.Reserve(((1 << (2 * NumCPUMips)) - 1) / 3)
267   Вызывает TextureDataMips.Reserve(NumCPUMips)
270   Цикл — for (int32 MipIndex = BaseMipIndex; MipIndex < NumTextureMips; ++MipIndex)
272     Вызывает TextureDataMips.Add(TextureData.Num())
274     Объявляет — TArray64<uint8> MipData;
275     Если (Texture->Source.GetMipData(MipData, MipIndex))
277       Цикл — for (int32 Index = 0; Index < MipData.Num(); Index += 4)
279         Объявляет — float Min = (float)(MipData[Index + 2] * 256 + MipData[Index + 3]) / 65535.f;
280         Объявляет — float Max = (float)(MipData[Index + 0] * 256 + MipData[Index + 1]) / 65535.f;
281         Вызывает TextureData.Add(FVector2D(Min, Max))
286   Вызывает TextureData.Shrink()
```

<a id="sym-352857"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::UMaterialExpressionHeightfieldMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 15 · function

```
UMaterialExpressionHeightfieldMinMaxTexture::UMaterialExpressionHeightfieldMinMaxTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–32

```
16 Инициализирует — : Super(ObjectInitializer)
19 Операция — struct FConstructorStatics { FText NAME_VirtualHeightfieldMesh; FConstructorStatics() : NAME_VirtualHeightfieldMesh(LOCTEXT("VirtualHeightfieldMesh", "VirtualHeightfieldMesh")) { } }
27 Объявляет — static FConstructorStatics ConstructorStatics;
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Вызывает MenuCategories.Add(ConstructorStatics.NAME_VirtualHeightfieldMesh)
```

<a id="sym-352858"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::UMaterialExpressionHeightfieldMinMaxTexture::FConstructorStatics::FConstructorStatics

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 22 · function

```
UMaterialExpressionHeightfieldMinMaxTexture::UMaterialExpressionHeightfieldMinMaxTexture::FConstructorStatics::FConstructorStatics()
```

AST · строки 22–25

```
23 Инициализирует — : NAME_VirtualHeightfieldMesh(LOCTEXT("VirtualHeightfieldMesh", "VirtualHeightfieldMesh"))
24 Пустое тело функции.
```

<a id="sym-352859"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 36 · function

```
void UMaterialExpressionHeightfieldMinMaxTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 36–49

```
38 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == TEXT("MinMaxTexture"))
40   Если (MinMaxTexture != nullptr && MinMaxTexture->Texture != nullptr)
42     Записывает в SamplerType значение MaterialExpressionUtils::GetSamplerTypeForTexture(MinMaxTexture->Texture)
44     Вызывает FEditorSupportDelegates::ForcePropertyWindowRebuild.Broadcast(this)
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-352860"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::Compile

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 51 · function

```
int32 UMaterialExpressionHeightfieldMinMaxTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 51–59

```
53 Если (MinMaxTexture != nullptr && MinMaxTexture->Texture != nullptr)
55   Возвращает Compiler->Texture(MinMaxTexture->Texture, SamplerType)
58 Возвращает CompilerError(Compiler, TEXT("Requires valid texture"))
```

<a id="sym-352861"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::CompilePreview

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 61 · function

```
int32 UMaterialExpressionHeightfieldMinMaxTexture::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

AST · строки 61–72

```
63 Если (MinMaxTexture != nullptr && MinMaxTexture->Texture != nullptr)
65   Объявляет — int32 TextureReferenceIndex = INDEX_NONE;
66   Объявляет — int32 TextureCodeIndex = Compiler->Texture(MinMaxTexture->Texture, TextureReferenceIndex, SamplerType, SSM_Wrap_WorldGroupSettings, TMVM_None);
68   Возвращает Compiler->TextureSample(TextureCodeIndex, Compiler->TextureCoordinate(0, false, false), SamplerType)
71 Возвращает CompilerError(Compiler, TEXT("Requires valid texture"))
```

<a id="sym-352862"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetCaption

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 74 · function

```
void UMaterialExpressionHeightfieldMinMaxTexture::GetCaption(TArray<FString> & OutCaptions) const
```

AST · строки 74–77

```
76 Вызывает OutCaptions.Add(TEXT("HeightfieldMinMaxTextureObject"))
```

<a id="sym-352863"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetOutputValueType

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 79 · function

```
EMaterialValueType UMaterialExpressionHeightfieldMinMaxTexture::GetOutputValueType(int32 OutputIndex)
```

AST · строки 79–82

```
81 Возвращает MCT_Texture2D
```

<a id="sym-352864"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetReferencedTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.cpp, строка 86 · function

```
UObject * UMaterialExpressionHeightfieldMinMaxTexture::GetReferencedTexture() const
```

AST · строки 86–89

```
88 Возвращает MinMaxTexture != nullptr ? MinMaxTexture->Texture : nullptr
```

<a id="sym-352865"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 27 · prototype

```
void UMaterialExpressionHeightfieldMinMaxTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352859)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-352866"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::Compile

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 33 · prototype

```
int32 UMaterialExpressionHeightfieldMinMaxTexture::Compile(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0353.md#sym-352860)

<a id="sym-352867"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::CompilePreview

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 34 · prototype

```
int32 UMaterialExpressionHeightfieldMinMaxTexture::CompilePreview(class FMaterialCompiler * Compiler,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0353.md#sym-352861)

<a id="sym-352868"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetCaption

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 35 · prototype

```
void UMaterialExpressionHeightfieldMinMaxTexture::GetCaption(TArray<FString> & OutCaptions) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352862)

<a id="sym-352869"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetOutputValueType

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 36 · prototype

```
EMaterialValueType UMaterialExpressionHeightfieldMinMaxTexture::GetOutputValueType(int32 OutputIndex)
```

[Разбор связанной реализации](symbols-0353.md#sym-352863)

<a id="sym-352870"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::CanReferenceTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 37 · function

```
bool UMaterialExpressionHeightfieldMinMaxTexture::CanReferenceTexture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-352871"></a>

## UMaterialExpressionHeightfieldMinMaxTexture::GetReferencedTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureMaterialExpression.h, строка 39 · prototype

```
UObject * UMaterialExpressionHeightfieldMinMaxTexture::GetReferencedTexture() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352864)

<a id="sym-352872"></a>

## VirtualHeightfieldMesh::NotifyComponents

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureNotify.cpp, строка 12 · function

```
void VirtualHeightfieldMesh::NotifyComponents(UHeightfieldMinMaxTexture const * MinMaxTexture)
```

AST · строки 12–21

```
14 Цикл — for (TObjectIterator<UVirtualHeightfieldMeshComponent> It; It; ++It)
16   Если (It->GetMinMaxTexture() == MinMaxTexture)
18     Вызывает It->MarkRenderStateDirty()
```

<a id="sym-352873"></a>

## VirtualHeightfieldMesh::NotifyComponents

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/HeightfieldMinMaxTextureNotify.h, строка 15 · prototype

```
void VirtualHeightfieldMesh::NotifyComponents(UHeightfieldMinMaxTexture const * MinMaxTexture)
```

[Разбор связанной реализации](symbols-0353.md#sym-352872)

Комментарий исходника

```
Find any UVirtualHeightfieldMeshComponent that reference this UHeightfieldMinMaxTexture and mark them dirty.
We need to do this after editing the UHeightfieldMinMaxTexture settings.
```

<a id="sym-352874"></a>

## AVirtualHeightfieldMesh::AVirtualHeightfieldMesh

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshActor.cpp, строка 10 · function

```
AVirtualHeightfieldMesh::AVirtualHeightfieldMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–28

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в RootComponent значение VirtualHeightfieldMeshComponent = CreateDefaultSubobject<UVirtualHeightfieldMeshComponent>(TEXT("VirtualHeightfieldMeshComponent"))
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Записывает в Box значение CreateDefaultSubobject<UBoxComponent>(TEXT("Bounds"))
18   Вызывает Box->SetBoxExtent(FVector(.5f, .5f, .5f), false)
19   Вызывает Box->SetRelativeTransform(FTransform(FVector(.5f, .5f, .5f)))
20   Записывает в Box->bDrawOnlyIfSelected значение true
21   Вызывает Box->SetIsVisualizationComponent(true)
22   Вызывает Box->SetCollisionEnabled(ECollisionEnabled::NoCollision)
23   Вызывает Box->SetCanEverAffectNavigation(false)
24   Записывает в Box->CanCharacterStepUpOn значение ECanBeCharacterBase::ECB_No
25   Вызывает Box->SetGenerateOverlapEvents(false)
26   Вызывает Box->SetupAttachment(VirtualHeightfieldMeshComponent)
```

<a id="sym-352875"></a>

## UVirtualHeightfieldMeshComponent::UVirtualHeightfieldMeshComponent

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 15 · function

```
UVirtualHeightfieldMeshComponent::UVirtualHeightfieldMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–26

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в CastShadow значение true
19 Записывает в bCastContactShadow значение false
20 Записывает в bUseAsOccluder значение true
21 Записывает в bAffectDynamicIndirectLighting значение false
22 Записывает в bAffectDistanceFieldLighting значение false
23 Записывает в bNeverDistanceCull значение true
24 Записывает в bEnableAutoLODGeneration значение false
25 Записывает в Mobility значение EComponentMobility::Static
```

<a id="sym-352876"></a>

## UVirtualHeightfieldMeshComponent::OnRegister

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 28 · function

```
void UVirtualHeightfieldMeshComponent::OnRegister()
```

AST · строки 28–43

```
30 Записывает в VirtualTextureRef значение VirtualTexture.Get()
32 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = VirtualTextureRef != nullptr ? ToRawPtr(VirtualTextureRef->VirtualTextureComponent) : nullptr;
33 Если (RuntimeVirtualTextureComponent)
36   Вызывает RuntimeVirtualTextureComponent->TransformUpdated.AddUObject(this, &UVirtualHeightfieldMeshComponent::OnVirtualTextureTransformUpdate)
38   Вызывает RuntimeVirtualTextureComponent->GetHidePrimitivesDelegate().AddUObject(this, &UVirtualHeightfieldMeshComponent::GatherHideFlags)
39   Вызывает RuntimeVirtualTextureComponent->MarkRenderStateDirty()
42 Вызывает Super::OnRegister()
```

<a id="sym-352877"></a>

## UVirtualHeightfieldMeshComponent::OnUnregister

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 45 · function

```
void UVirtualHeightfieldMeshComponent::OnUnregister()
```

AST · строки 45–58

```
47 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = VirtualTextureRef != nullptr ? ToRawPtr(VirtualTextureRef->VirtualTextureComponent) : nullptr;
48 Если (RuntimeVirtualTextureComponent)
50   Вызывает RuntimeVirtualTextureComponent->TransformUpdated.RemoveAll(this)
51   Вызывает RuntimeVirtualTextureComponent->GetHidePrimitivesDelegate().RemoveAll(this)
52   Вызывает RuntimeVirtualTextureComponent->MarkRenderStateDirty()
55 Записывает в VirtualTextureRef значение nullptr
57 Вызывает Super::OnUnregister()
```

<a id="sym-352878"></a>

## UVirtualHeightfieldMeshComponent::ApplyWorldOffset

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 60 · function

```
void UVirtualHeightfieldMeshComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 60–64

```
62 Вызывает Super::ApplyWorldOffset(InOffset, bWorldShift)
63 Вызывает MarkRenderStateDirty()
```

<a id="sym-352879"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTextureVolume

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 66 · function

```
ARuntimeVirtualTextureVolume * UVirtualHeightfieldMeshComponent::GetVirtualTextureVolume() const
```

AST · строки 66–69

```
68 Возвращает VirtualTextureRef
```

<a id="sym-352880"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 71 · function

```
URuntimeVirtualTexture * UVirtualHeightfieldMeshComponent::GetVirtualTexture() const
```

AST · строки 71–75

```
73 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = VirtualTextureRef != nullptr ? ToRawPtr(VirtualTextureRef->VirtualTextureComponent) : nullptr;
74 Возвращает RuntimeVirtualTextureComponent ? RuntimeVirtualTextureComponent->GetVirtualTexture() : nullptr
```

<a id="sym-352881"></a>

## UVirtualHeightfieldMeshComponent::GetVirtualTextureTransform

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 77 · function

```
FTransform UVirtualHeightfieldMeshComponent::GetVirtualTextureTransform() const
```

AST · строки 77–81

```
79 Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = VirtualTextureRef != nullptr ? ToRawPtr(VirtualTextureRef->VirtualTextureComponent) : nullptr;
80 Возвращает RuntimeVirtualTextureComponent ? RuntimeVirtualTextureComponent->GetComponentTransform() * RuntimeVirtualTextureComponent->GetTexelSnapTransform() : FTransform::Identity
```

<a id="sym-352882"></a>

## UVirtualHeightfieldMeshComponent::IsVisible

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 83 · function

```
bool UVirtualHeightfieldMeshComponent::IsVisible() const
```

AST · строки 83–90

```
85 Возвращает Super::IsVisible() && GetVirtualTexture() != nullptr && GetVirtualTexture()->GetMaterialType() == ERuntimeVirtualTextureMaterialType::WorldHeight && VirtualHeightfieldMesh::IsEnabled(GetScene() ? GetScene()->GetFeatureLevel() : ERHIFeatureLevel::SM5)
```

<a id="sym-352883"></a>

## UVirtualHeightfieldMeshComponent::CalcBounds

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 92 · function

```
FBoxSphereBounds UVirtualHeightfieldMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 92–95

```
94 Возвращает FBoxSphereBounds(FBox(FVector(0.f, 0.f, 0.f), FVector(1.f, 1.f, 1.f))).TransformBy(LocalToWorld)
```

<a id="sym-352884"></a>

## UVirtualHeightfieldMeshComponent::CreateSceneProxy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 97 · function

```
FPrimitiveSceneProxy * UVirtualHeightfieldMeshComponent::CreateSceneProxy()
```

AST · строки 97–102

```
99 Объявляет — const FStaticFeatureLevel FeatureLevel = GetScene() ? GetScene()->GetFeatureLevel() : ERHIFeatureLevel::SM5;
100 Объявляет — const bool bIsEnabled = VirtualHeightfieldMesh::IsEnabled(FeatureLevel);
101 Возвращает bIsEnabled ? new FVirtualHeightfieldMeshSceneProxy(this) : nullptr
```

<a id="sym-352885"></a>

## UVirtualHeightfieldMeshComponent::SetMaterial

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 104 · function

```
void UVirtualHeightfieldMeshComponent::SetMaterial(int32 InElementIndex,UMaterialInterface * InMaterial)
```

AST · строки 104–111

```
106 Если (InElementIndex == 0 && Material != InMaterial)
108   Записывает в Material значение InMaterial
109   Вызывает MarkRenderStateDirty()
```

<a id="sym-352886"></a>

## UVirtualHeightfieldMeshComponent::GetUsedMaterials

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 113 · function

```
void UVirtualHeightfieldMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 113–119

```
115 Если (Material != nullptr)
117   Вызывает OutMaterials.Add(Material)
```

<a id="sym-352887"></a>

## UVirtualHeightfieldMeshComponent::GatherHideFlags

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 121 · function

```
void UVirtualHeightfieldMeshComponent::GatherHideFlags(bool & InOutHidePrimitivesInEditor,bool & InOutHidePrimitivesInGame) const
```

AST · строки 121–127

```
123 Объявляет — const FStaticFeatureLevel FeatureLevel = GetScene() ? GetScene()->GetFeatureLevel() : ERHIFeatureLevel::SM5;
124 Объявляет — const bool bIsEnabled = VirtualHeightfieldMesh::IsEnabled(FeatureLevel);
125 Обновляет InOutHidePrimitivesInEditor операцией |= с (bIsEnabled && !bHiddenInEditor)
126 Обновляет InOutHidePrimitivesInGame операцией |= с bIsEnabled
```

<a id="sym-352888"></a>

## UVirtualHeightfieldMeshComponent::OnVirtualTextureTransformUpdate

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 129 · function

```
void UVirtualHeightfieldMeshComponent::OnVirtualTextureTransformUpdate(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает MarkRenderStateDirty()
```

<a id="sym-352889"></a>

## UVirtualHeightfieldMeshComponent::PostEditChangeProperty

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 136 · function

```
void UVirtualHeightfieldMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 136–152

```
138 Объявляет — static const FName HideInEditorName = GET_MEMBER_NAME_CHECKED(UVirtualHeightfieldMeshComponent, bHiddenInEditor);
140 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
141 Если (PropertyName == HideInEditorName)
144   Объявляет — URuntimeVirtualTextureComponent* RuntimeVirtualTextureComponent = VirtualTextureRef != nullptr ? ToRawPtr(VirtualTextureRef->VirtualTextureComponent) : nullptr;
145   Если (RuntimeVirtualTextureComponent != nullptr)
147     Вызывает RuntimeVirtualTextureComponent->MarkRenderStateDirty()
151 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-352890"></a>

## UVirtualHeightfieldMeshComponent::IsMinMaxTextureEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 156 · function

```
bool UVirtualHeightfieldMeshComponent::IsMinMaxTextureEnabled() const
```

AST · строки 156–160

```
158 Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = GetVirtualTexture();
159 Возвращает RuntimeVirtualTexture != nullptr && RuntimeVirtualTexture->GetMaterialType() == ERuntimeVirtualTextureMaterialType::WorldHeight
```

<a id="sym-352891"></a>

## UVirtualHeightfieldMeshComponent::InitializeMinMaxTexture

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshComponent.cpp, строка 164 · function

```
void UVirtualHeightfieldMeshComponent::InitializeMinMaxTexture(uint32 InSizeX,uint32 InSizeY,uint32 InNumMips,uint8 * InData)
```

AST · строки 164–180

```
167 Если (MinMaxTexture != nullptr)
169   Объявляет — FHeightfieldMinMaxTextureBuildDesc BuildDesc;
170   Записывает в BuildDesc.SizeX значение InSizeX
171   Записывает в BuildDesc.SizeY значение InSizeY
172   Записывает в BuildDesc.NumMips значение InNumMips
173   Записывает в BuildDesc.Data значение InData
175   Вызывает MinMaxTexture->Modify()
176   Вызывает MinMaxTexture->BuildTexture(BuildDesc)
178   Вызывает MarkRenderStateDirty()
```

<a id="sym-352892"></a>

## VirtualHeightfieldMesh::OnUpdate

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshEnable.cpp, строка 23 · function

```
void VirtualHeightfieldMesh::OnUpdate()
```

AST · строки 23–65

```
25 Объявляет — const bool bEnable = CVarVHMEnable.GetValueOnGameThread() != 0;
27 Объявляет — static bool bLastEnable = !bEnable;
29 Если (bEnable != bLastEnable)
31   Записывает в bLastEnable значение bEnable
33   Объявляет — TArray<URuntimeVirtualTexture*> RuntimeVirtualTextures;
35   Цикл — for (TObjectIterator<UVirtualHeightfieldMeshComponent> It; It; ++It)
37     Вызывает It->MarkRenderStateDirty()
39     Объявляет — ARuntimeVirtualTextureVolume* VirtualTextureVolume = It->GetVirtualTextureVolume();
40     Объявляет — URuntimeVirtualTextureComponent* VirtualTextureComponent = VirtualTextureVolume != nullptr ? ToRawPtr(VirtualTextureVolume->VirtualTextureComponent) : nullptr;
41     Объявляет — URuntimeVirtualTexture* VirtualTexture = VirtualTextureComponent != nullptr ? VirtualTextureComponent->GetVirtualTexture() : nullptr;
43     Если (VirtualTextureComponent != nullptr)
45       Вызывает VirtualTextureComponent->MarkRenderStateDirty()
47     Если (VirtualTexture != nullptr)
49       Вызывает RuntimeVirtualTextures.AddUnique(It->GetVirtualTexture())
53   Цикл — for (TObjectIterator<UPrimitiveComponent> It; It; ++It)
55     Перебор — for (URuntimeVirtualTexture* RuntimeVirtualTexture : RuntimeVirtualTextures)
57       Если (It->GetRuntimeVirtualTextures().Contains(RuntimeVirtualTexture))
59         Вызывает It->MarkRenderStateDirty()
60         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-352893"></a>

## VirtualHeightfieldMesh::GConsoleVariableSink

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshEnable.cpp, строка 67 · prototype

```
FAutoConsoleVariableSink VirtualHeightfieldMesh::GConsoleVariableSink(FConsoleCommandDelegate::CreateStatic (& OnUpdate))
```

Реализация для этой записи пока не установлена.

<a id="sym-352894"></a>

## VirtualHeightfieldMesh::IsEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshEnable.cpp, строка 69 · function

```
bool VirtualHeightfieldMesh::IsEnabled(FStaticFeatureLevel InFeatureLevel)
```

AST · строки 69–72

```
71 Возвращает CVarVHMEnable.GetValueOnAnyThread() != 0 && (InFeatureLevel >= ERHIFeatureLevel::SM5) && UseVirtualTexturing(GetFeatureLevelShaderPlatform(InFeatureLevel))
```

<a id="sym-352895"></a>

## VirtualHeightfieldMesh::IsEnabled

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshEnable.h, строка 10 · prototype

```
bool VirtualHeightfieldMesh::IsEnabled(FStaticFeatureLevel InFeatureLevel)
```

[Разбор связанной реализации](symbols-0353.md#sym-352894)

Комментарий исходника

```
Returns true if VirtualHeightfieldMesh is enabled.
```

<a id="sym-352896"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FVirtualHeightfieldMeshModule,VirtualHeightfieldMesh)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-352897"></a>

## FVirtualHeightfieldMeshModule::StartupModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshModule.cpp, строка 12 · function

```
void FVirtualHeightfieldMeshModule::StartupModule()
```

AST · строки 12–16

```
14 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("VirtualHeightfieldMesh"))->GetBaseDir(), TEXT("Shaders"));
15 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/VirtualHeightfieldMesh"), PluginShaderDir)
```

<a id="sym-352898"></a>

## FVirtualHeightfieldMeshModule::ShutdownModule

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshModule.cpp, строка 18 · function

```
void FVirtualHeightfieldMeshModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-352899"></a>

## DECLARE_GPU_STAT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 30 · prototype

```
DECLARE_GPU_STAT(VirtualHeightfieldMesh)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-352900"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualHeightfieldMesh,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-352901"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualHeightfieldMesh)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-352902"></a>

## VirtualHeightfieldMesh::InitializeInstanceBuffers

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 106 · prototype

```
void VirtualHeightfieldMesh::InitializeInstanceBuffers(FRHICommandListBase & InRHICmdList,FDrawInstanceBuffers & InBuffers)
```

[Разбор связанной реализации](symbols-0353.md#sym-352958)

Комментарий исходника

```
Initialize the FDrawInstanceBuffers objects.
```

<a id="sym-352903"></a>

## VirtualHeightfieldMesh::ReleaseInstanceBuffers

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 109 · function

```
void VirtualHeightfieldMesh::ReleaseInstanceBuffers(FDrawInstanceBuffers & InBuffers)
```

AST · строки 109–116

```
111 Вызывает InBuffers.InstanceBuffer.SafeRelease()
112 Вызывает InBuffers.InstanceBufferUAV.SafeRelease()
113 Вызывает InBuffers.InstanceBufferSRV.SafeRelease()
114 Вызывает InBuffers.IndirectArgsBuffer.SafeRelease()
115 Вызывает InBuffers.IndirectArgsBufferUAV.SafeRelease()
```

<a id="sym-352904"></a>

## FOcclusionResultsKey::FOcclusionResultsKey

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 132 · function

```
FOcclusionResultsKey::FOcclusionResultsKey(FVirtualHeightfieldMeshSceneProxy const * InProxy,FSceneView const * InView)
```

AST · строки 132–136

```
133 Инициализирует — : Proxy(InProxy) , View(InView)
135 Пустое тело функции.
```

<a id="sym-352905"></a>

## GetTypeHash

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 138 · function

```
uint32 GetTypeHash(const FOcclusionResultsKey & InKey)
```

AST · строки 138–141

```
140 Возвращает HashCombine(GetTypeHash(InKey.View), GetTypeHash(InKey.Proxy))
```

<a id="sym-352906"></a>

## operator ==

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 143 · function

```
bool operator ==(const FOcclusionResultsKey & A,const FOcclusionResultsKey & B)
```

AST · строки 143–146

```
145 Возвращает A.View == B.View && A.Proxy == B.Proxy
```

<a id="sym-352907"></a>

## VirtualHeightfieldMesh::CalculateLodRanges

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 156 · function

```
FVector4f VirtualHeightfieldMesh::CalculateLodRanges(FSceneView const * InView,FVirtualHeightfieldMeshSceneProxy const * InProxy)
```

AST · строки 156–168

```
158 Объявляет — const uint32 MaxLevel = InProxy->AllocatedVirtualTexture->GetMaxLevel();
159 Объявляет — const float Lod0UVSize = 1.f / (float)(1 << MaxLevel);
160 Объявляет — const FVector2D Lod0WorldSize = FVector2D(InProxy->UVToWorldScale.X, InProxy->UVToWorldScale.Y) * Lod0UVSize;
161 Объявляет — const float Lod0WorldRadius = Lod0WorldSize.Size();
162 Объявляет — const float ScreenMultiple = FMath::Max(0.5f * InView->ViewMatrices.GetViewToClip().M[0][0], 0.5f * InView->ViewMatrices.GetViewToClip().M[1][1]);
163 Объявляет — const float Lod0Distance = Lod0WorldRadius * ScreenMultiple / InProxy->Lod0ScreenSize;
164 Объявляет — const float ViewLodDistanceFactor = CVarVHMEnableViewLodFactor.GetValueOnRenderThread() == 0 ? 1.f : InView->LODDistanceFactor;
165 Объявляет — const float LodScale = ViewLodDistanceFactor * CVarVHMLodScale.GetValueOnRenderThread();
167 Возвращает FVector4f(Lod0Distance, InProxy->Lod0Distribution, InProxy->LodDistribution, LodScale)
```

<a id="sym-352908"></a>

## FVirtualHeightfieldMeshRendererExtension::FVirtualHeightfieldMeshRendererExtension

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 175 · function

```
FVirtualHeightfieldMeshRendererExtension::FVirtualHeightfieldMeshRendererExtension()
```

AST · строки 175–178

```
176 Инициализирует — : bInFrame(false) , DiscardId(0)
178 Пустое тело функции.
```

<a id="sym-352909"></a>

## FVirtualHeightfieldMeshRendererExtension::~FVirtualHeightfieldMeshRendererExtension

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 180 · function

```
FVirtualHeightfieldMeshRendererExtension::~FVirtualHeightfieldMeshRendererExtension()
```

AST · строки 180–181

```
181 Пустое тело функции.
```

<a id="sym-352910"></a>

## FVirtualHeightfieldMeshRendererExtension::RegisterExtension

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 184 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::RegisterExtension()
```

[Разбор связанной реализации](symbols-0353.md#sym-352920)

Комментарий исходника

```
Call once to register this extension.
```

<a id="sym-352911"></a>

## FVirtualHeightfieldMeshRendererExtension::IsInFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 187 · function

```
bool FVirtualHeightfieldMeshRendererExtension::IsInFrame()
```

AST · строки 187–187

```
187 Возвращает bInFrame
```

<a id="sym-352912"></a>

## FVirtualHeightfieldMeshRendererExtension::AddWork

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 190 · prototype

```
VirtualHeightfieldMesh::FDrawInstanceBuffers & FVirtualHeightfieldMeshRendererExtension::AddWork(FRHICommandListBase & RHICmdList,FVirtualHeightfieldMeshSceneProxy const * InProxy,FSceneView const * InMainView,FSceneView const * InCullView)
```

[Разбор связанной реализации](symbols-0353.md#sym-352922)

Комментарий исходника

```
Call once per frame for each mesh/view that has relevance. This allocates the buffers to use for the frame and adds the work to fill the buffers to the queue.
```

<a id="sym-352913"></a>

## FVirtualHeightfieldMeshRendererExtension::SubmitWork

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 192 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::SubmitWork(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0353.md#sym-352967)

Комментарий исходника

```
Submit all the work added by AddWork(). The work fills all of the buffers ready for use by the referencing mesh batches.
```

<a id="sym-352914"></a>

## FVirtualHeightfieldMeshRendererExtension::ReleaseRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 196 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0353.md#sym-352921)

Комментарий исходника

```
~ Begin FRenderResource Interface
```

<a id="sym-352915"></a>

## FVirtualHeightfieldMeshRendererExtension::BeginFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 201 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::BeginFrame(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0353.md#sym-352923)

Комментарий исходника

```
Called by renderer at start of render frame.
```

<a id="sym-352916"></a>

## FVirtualHeightfieldMeshRendererExtension::EndFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 203 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::EndFrame(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0353.md#sym-352925)

Комментарий исходника

```
Called by renderer at end of render frame.
```

<a id="sym-352917"></a>

## FVirtualHeightfieldMeshRendererExtension::EndFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 204 · prototype

```
void FVirtualHeightfieldMeshRendererExtension::EndFrame()
```

[Разбор связанной реализации](symbols-0353.md#sym-352924)

<a id="sym-352918"></a>

## FVirtualHeightfieldMeshRendererExtension::FWorkDescSort::SortKey

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 240 · function

```
uint32 FVirtualHeightfieldMeshRendererExtension::FWorkDescSort::SortKey(FWorkDesc const & WorkDesc) const
```

AST · строки 240–243

```
242 Возвращает (WorkDesc.ProxyIndex << 24) | (WorkDesc.MainViewIndex << 16) | (WorkDesc.CullViewIndex << 8) | WorkDesc.BufferIndex
```

<a id="sym-352919"></a>

## FVirtualHeightfieldMeshRendererExtension::FWorkDescSort::operator ()

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 245 · function

```
bool FVirtualHeightfieldMeshRendererExtension::FWorkDescSort::operator ()(FWorkDesc const & A,FWorkDesc const & B) const
```

AST · строки 245–248

```
247 Возвращает SortKey(A) < SortKey(B)
```

<a id="sym-352920"></a>

## FVirtualHeightfieldMeshRendererExtension::RegisterExtension

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 255 · function

```
void FVirtualHeightfieldMeshRendererExtension::RegisterExtension()
```

AST · строки 255–264

```
257 Объявляет — static bool bInit = false;
258 Если (!bInit)
260   Вызывает GEngine->GetPreRenderDelegateEx().AddRaw(this, &FVirtualHeightfieldMeshRendererExtension::BeginFrame)
261   Вызывает GEngine->GetPostRenderDelegateEx().AddRaw(this, &FVirtualHeightfieldMeshRendererExtension::EndFrame)
262   Записывает в bInit значение true
```

<a id="sym-352921"></a>

## FVirtualHeightfieldMeshRendererExtension::ReleaseRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 266 · function

```
void FVirtualHeightfieldMeshRendererExtension::ReleaseRHI()
```

Передаёт управление Buffers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает Buffers.Empty()
```

<a id="sym-352922"></a>

## FVirtualHeightfieldMeshRendererExtension::AddWork

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 271 · function

```
VirtualHeightfieldMesh::FDrawInstanceBuffers & FVirtualHeightfieldMeshRendererExtension::AddWork(FRHICommandListBase & RHICmdList,FVirtualHeightfieldMeshSceneProxy const * InProxy,FSceneView const * InMainView,FSceneView const * InCullView)
```

Границы Ctags · строки 271–323

```
273 Объявляет — UE::TScopeLock Lock(Mutex);
276 Если (!ensure(!bInFrame))
278   Вызывает EndFrame()
282 Объявляет — FWorkDesc WorkDesc;
283 Записывает в WorkDesc.ProxyIndex значение SceneProxies.AddUnique(InProxy)
284 Записывает в WorkDesc.MainViewIndex значение MainViews.AddUnique(InMainView)
285 Записывает в WorkDesc.CullViewIndex значение CullViews.AddUnique(InCullView)
286 Записывает в WorkDesc.BufferIndex значение -1
289 Перебор — for (FWorkDesc& It : WorkDescs)
291   Если (It.ProxyIndex == WorkDesc.ProxyIndex && It.MainViewIndex == WorkDesc.MainViewIndex && It.CullViewIndex == WorkDesc.CullViewIndex && It.BufferIndex != -1)
293     Записывает в WorkDesc.BufferIndex значение It.BufferIndex
294     Выходит из ближайшего цикла или switch — break;
299 Если (WorkDesc.BufferIndex == -1)
301   Цикл — for (int32 BufferIndex = 0; BufferIndex < Buffers.Num(); BufferIndex++)
303     Если (DiscardIds[BufferIndex] < DiscardId)
305       Записывает в DiscardIds[BufferIndex] значение DiscardId
306       Записывает в WorkDesc.BufferIndex значение BufferIndex
307       Вызывает WorkDescs.Add(WorkDesc)
308       Выходит из ближайшего цикла или switch — break;
314 Если (WorkDesc.BufferIndex == -1)
316   Вызывает DiscardIds.Add(DiscardId)
317   Записывает в WorkDesc.BufferIndex значение Buffers.AddDefaulted()
318   Вызывает WorkDescs.Add(WorkDesc)
319   Вызывает VirtualHeightfieldMesh::InitializeInstanceBuffers(RHICmdList, Buffers[WorkDesc.BufferIndex])
322 Возвращает Buffers[WorkDesc.BufferIndex]
```

<a id="sym-352923"></a>

## FVirtualHeightfieldMeshRendererExtension::BeginFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 325 · function

```
void FVirtualHeightfieldMeshRendererExtension::BeginFrame(FRDGBuilder & GraphBuilder)
```

AST · строки 325–339

```
327 Объявляет — UE::TScopeLock Lock(Mutex);
329 Если (!ensure(!bInFrame))
331   Вызывает EndFrame()
333 Записывает в bInFrame значение true
335 Если (WorkDescs.Num() > 0)
337   Вызывает SubmitWork(GraphBuilder)
```

<a id="sym-352924"></a>

## FVirtualHeightfieldMeshRendererExtension::EndFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 341 · function

```
void FVirtualHeightfieldMeshRendererExtension::EndFrame()
```

AST · строки 341–370

```
343 Объявляет — UE::TScopeLock Lock(Mutex);
344 Вызывает ensure(bInFrame)
345 Записывает в bInFrame значение false
347 Вызывает SceneProxies.Reset()
348 Вызывает MainViews.Reset()
349 Вызывает CullViews.Reset()
350 Вызывает WorkDescs.Reset()
353 Операция — DiscardId++
355 Цикл — for (int32 Index = 0; Index < DiscardIds.Num();)
357   Если (DiscardId - DiscardIds[Index] > 4u)
359     Вызывает VirtualHeightfieldMesh::ReleaseInstanceBuffers(Buffers[Index])
360     Вызывает Buffers.RemoveAtSwap(Index)
361     Вызывает DiscardIds.RemoveAtSwap(Index)
363   Иначе
365     Операция — ++Index
369 Записывает в GOcclusionResetRequired значение true
```

<a id="sym-352925"></a>

## FVirtualHeightfieldMeshRendererExtension::EndFrame

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 372 · function

```
void FVirtualHeightfieldMeshRendererExtension::EndFrame(FRDGBuilder & GraphBuilder)
```

Передаёт управление EndFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает EndFrame()
```

<a id="sym-352926"></a>

## FVirtualHeightfieldMeshSceneProxy::FVirtualHeightfieldMeshSceneProxy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 379 · function

```
FVirtualHeightfieldMeshSceneProxy::FVirtualHeightfieldMeshSceneProxy(UVirtualHeightfieldMeshComponent * InComponent)
```

AST · строки 379–428

```
380 Инициализирует — : FPrimitiveSceneProxy(InComponent, NAME_VirtualHeightfieldMesh) , bHiddenInEditor(InComponent->GetHiddenInEditor()) , RuntimeVirtualTexture(InComponent->GetVirtualTexture()) , HeightMinMaxTexture(nullptr) , LodBiasTexture(nullptr) , LodBiasMinMaxTexture(nullptr) , AllocatedVirtualTexture(nullptr) , bCallbackRegistered(false) , NumQuadsPerTileSide(0) , VertexFactory(nullptr) , Lod0ScreenSize(InComponent->GetLod0ScreenSize()) , Lod0Distribution(InComponent->GetLod0Distribution()) , LodDistribution(InComponent->GetLodDistribution()) , LodBiasScale(InComponent->GetLodBiasScale()) , NumForceLoadLods(InComponent->GetNumForceLoadLods()) , NumOcclusionLods(0) , OcclusionGridSize(0, 0)
398 Вызывает GVirtualHeightfieldMeshViewRendererExtension.RegisterExtension()
401 Записывает в bHasDeformableMesh значение false
403 Объявляет — UMaterialInterface* ComponentMaterial = InComponent->GetMaterial();
404 Объявляет — const bool bValidMaterial = ComponentMaterial != nullptr && ComponentMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_VirtualHeightfieldMesh);
405 Записывает в Material значение bValidMaterial ? ComponentMaterial->GetRenderProxy() : UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
406 Записывает в MaterialRelevance значение Material->GetMaterialInterface()->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
408 Объявляет — const FTransform VirtualTextureTransform = InComponent->GetVirtualTextureTransform();
410 Записывает в UVToWorldScale значение VirtualTextureTransform.GetScale3D()
411 Записывает в UVToWorld значение VirtualTextureTransform.ToMatrixWithScale()
413 Записывает в WorldToUV значение UVToWorld.Inverse()
414 Записывает в WorldToUVTransposeAdjoint значение WorldToUV.TransposeAdjoint()
417 Записывает в UVToLocal значение FMatrix::Identity
419 Объявляет — UHeightfieldMinMaxTexture* HeightfieldMinMaxTexture = InComponent->GetMinMaxTexture();
420 Если (HeightfieldMinMaxTexture != nullptr)
422   Записывает в HeightMinMaxTexture значение HeightfieldMinMaxTexture->Texture
423   Вызывает BuildOcclusionVolumes(HeightfieldMinMaxTexture->TextureData, HeightfieldMinMaxTexture->TextureDataSize, HeightfieldMinMaxTexture->TextureDataMips, InComponent->GetNumOcclusionLods())
425   Записывает в LodBiasTexture значение HeightfieldMinMaxTexture->LodBiasTexture
426   Записывает в LodBiasMinMaxTexture значение HeightfieldMinMaxTexture->LodBiasMinMaxTexture
```

<a id="sym-352927"></a>

## FVirtualHeightfieldMeshSceneProxy::GetTypeHash

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 430 · function

```
SIZE_T FVirtualHeightfieldMeshSceneProxy::GetTypeHash() const
```

AST · строки 430–434

```
432 Объявляет — static size_t UniquePointer;
433 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-352928"></a>

## FVirtualHeightfieldMeshSceneProxy::GetMemoryFootprint

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 436 · function

```
uint32 FVirtualHeightfieldMeshSceneProxy::GetMemoryFootprint() const
```

AST · строки 436–439

```
438 Возвращает (sizeof(*this) + FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-352929"></a>

## FVirtualHeightfieldMeshSceneProxy::OnTransformChanged

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 441 · function

```
void FVirtualHeightfieldMeshSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 441–449

```
443 Записывает в UVToLocal значение UVToWorld * GetLocalToWorld().Inverse()
447 Вызывает DefaultOcclusionVolumes.Reset()
448 Вызывает DefaultOcclusionVolumes.Add(GetBounds())
```

<a id="sym-352930"></a>

## FVirtualHeightfieldMeshSceneProxy::CreateRenderThreadResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 451 · function

```
void FVirtualHeightfieldMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 451–504

```
453 Если (RuntimeVirtualTexture != nullptr)
455   Если (!bCallbackRegistered)
457     Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback(RuntimeVirtualTexture->GetProducerHandle(), &OnVirtualTextureDestroyedCB, this)
458     Записывает в bCallbackRegistered значение true
461   Если (RuntimeVirtualTexture->GetMaterialType() == ERuntimeVirtualTextureMaterialType::WorldHeight)
463     Записывает в AllocatedVirtualTexture значение RuntimeVirtualTexture->GetAllocatedVirtualTexture()
464     Записывает в NumQuadsPerTileSide значение RuntimeVirtualTexture->GetTileSize()
466     Если (AllocatedVirtualTexture != nullptr)
469       Объявляет — FVirtualHeightfieldMeshVertexFactoryParameters UniformParams;
470       Записывает в UniformParams.PageTableTexture значение AllocatedVirtualTexture->GetPageTableTexture(0)
471       Записывает в UniformParams.HeightTexture значение AllocatedVirtualTexture->GetPhysicalTextureSRV(0, false)
472       Записывает в UniformParams.HeightSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
473       Записывает в UniformParams.LodBiasTexture значение LodBiasTexture ? LodBiasTexture->GetResource()->TextureRHI : GBlackTexture->TextureRHI
474       Записывает в UniformParams.LodBiasSampler значение TStaticSamplerState<SF_Point>::GetRHI()
475       Записывает в UniformParams.NumQuadsPerTileSide значение NumQuadsPerTileSide
477       Объявляет — FUintVector4 PackedUniform;
478       Вызывает AllocatedVirtualTexture->GetPackedUniform(&PackedUniform, 0)
479       Записывает в UniformParams.VTPackedUniform значение PackedUniform
480       Объявляет — FUintVector4 PackedPageTableUniform[2];
481       Вызывает AllocatedVirtualTexture->GetPackedPageTableUniform(PackedPageTableUniform)
482       Записывает в UniformParams.VTPackedPageTableUniform0 значение PackedPageTableUniform[0]
483       Записывает в UniformParams.VTPackedPageTableUniform1 значение PackedPageTableUniform[1]
485       Объявляет — const float PageTableSizeX = AllocatedVirtualTexture->GetWidthInTiles();
486       Объявляет — const float PageTableSizeY = AllocatedVirtualTexture->GetHeightInTiles();
487       Записывает в UniformParams.PageTableSize значение FVector4f(PageTableSizeX, PageTableSizeY, 1.f / PageTableSizeX, 1.f / PageTableSizeY)
489       Объявляет — const float PhysicalTextureSize = AllocatedVirtualTexture->GetPhysicalTextureSize(0);
490       Записывает в UniformParams.PhysicalTextureSize значение FVector2f(PhysicalTextureSize, 1.f / PhysicalTextureSize)
492       Записывает в UniformParams.VirtualHeightfieldToLocal значение FMatrix44f(UVToLocal)
493       Записывает в UniformParams.VirtualHeightfieldToWorld значение FMatrix44f(UVToWorld)
495       Записывает в UniformParams.MaxLod значение AllocatedVirtualTexture->GetMaxLevel()
496       Записывает в UniformParams.LodBiasScale значение LodBiasScale
499       Записывает в VertexFactory значение new FVirtualHeightfieldMeshVertexFactory(GetScene().GetFeatureLevel(), UniformParams)
500       Вызывает VertexFactory->InitResource(RHICmdList)
```

<a id="sym-352931"></a>

## FVirtualHeightfieldMeshSceneProxy::DestroyRenderThreadResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 506 · function

```
void FVirtualHeightfieldMeshSceneProxy::DestroyRenderThreadResources()
```

AST · строки 506–520

```
508 Если (VertexFactory != nullptr)
510   Вызывает VertexFactory->ReleaseResource()
511   Операция — delete VertexFactory
512   Записывает в VertexFactory значение nullptr
515 Если (bCallbackRegistered)
517   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
518   Записывает в bCallbackRegistered значение false
```

<a id="sym-352932"></a>

## FVirtualHeightfieldMeshSceneProxy::OnVirtualTextureDestroyedCB

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 522 · function

```
void FVirtualHeightfieldMeshSceneProxy::OnVirtualTextureDestroyedCB(const FVirtualTextureProducerHandle & InHandle,void * Baton)
```

AST · строки 522–527

```
524 Объявляет — FVirtualHeightfieldMeshSceneProxy* SceneProxy = (FVirtualHeightfieldMeshSceneProxy*)Baton;
525 Вызывает SceneProxy->DestroyRenderThreadResources()
526 Вызывает SceneProxy->CreateRenderThreadResources(FRHICommandListImmediate::Get())
```

<a id="sym-352933"></a>

## FVirtualHeightfieldMeshSceneProxy::GetViewRelevance

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 529 · function

```
FPrimitiveViewRelevance FVirtualHeightfieldMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 529–546

```
531 Объявляет — const bool bValid = AllocatedVirtualTexture != nullptr;
532 Объявляет — const bool bIsHiddenInEditor = bHiddenInEditor && View->Family->EngineShowFlags.Editor;
534 Объявляет — FPrimitiveViewRelevance Result;
535 Записывает в Result.bDrawRelevance значение bValid && IsShown(View) && !bIsHiddenInEditor
536 Записывает в Result.bShadowRelevance значение bValid && IsShadowCast(View) && ShouldRenderInMainPass() &&!bIsHiddenInEditor
537 Записывает в Result.bDynamicRelevance значение true
538 Записывает в Result.bStaticRelevance значение false
539 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
540 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
541 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
542 Записывает в Result.bTranslucentSelfShadow значение false
543 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
544 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
545 Возвращает Result
```

<a id="sym-352934"></a>

## FVirtualHeightfieldMeshSceneProxy::GetDynamicMeshElements

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 548 · function

```
void FVirtualHeightfieldMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 548–621

```
550 Вызывает check(AllocatedVirtualTexture != nullptr)
552 Если (GVirtualHeightfieldMeshViewRendererExtension.IsInFrame())
559   Завершает вызов без значения
562 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
564   Если (VisibilityMap & (1 << ViewIndex))
566     Объявляет — VirtualHeightfieldMesh::FDrawInstanceBuffers& Buffers = GVirtualHeightfieldMeshViewRendererExtension.AddWork(Collector.GetRHICommandList(), this, ViewFamily.Views[0], Views[ViewIndex]);
568     Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
569     Записывает в Mesh.bWireframe значение AllowDebugViewmodes() && ViewFamily.EngineShowFlags.Wireframe
570     Записывает в Mesh.bUseWireframeSelectionColoring значение IsSelected()
571     Записывает в Mesh.VertexFactory значение VertexFactory
572     Записывает в Mesh.MaterialRenderProxy значение Material
573     Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
574     Записывает в Mesh.Type значение PT_TriangleList
575     Записывает в Mesh.DepthPriorityGroup значение SDPG_World
576     Записывает в Mesh.bCanApplyViewModeOverrides значение true
577     Записывает в Mesh.bUseForMaterial значение true
578     Записывает в Mesh.CastShadow значение true
579     Записывает в Mesh.bUseForDepthPass значение true
581     Вызывает Mesh.Elements.SetNumZeroed(1)
583     Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
585     Записывает в BatchElement.IndexBuffer значение VertexFactory->GetIndexBuffer()
586     Записывает в BatchElement.IndirectArgsBuffer значение Buffers.IndirectArgsBuffer
587     Записывает в BatchElement.IndirectArgsOffset значение 0
589     Записывает в BatchElement.FirstIndex значение 0
590     Записывает в BatchElement.NumPrimitives значение 0
591     Записывает в BatchElement.MinVertexIndex значение 0
592     Записывает в BatchElement.MaxVertexIndex значение 0
594     Записывает в BatchElement.PrimitiveIdMode значение PrimID_ForceZero
595     Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
597     Объявляет — FVirtualHeightfieldMeshUserData* UserData = &Collector.AllocateOneFrameResource<FVirtualHeightfieldMeshUserData>();
598     Записывает в BatchElement.UserData значение (void*)UserData
600     Записывает в UserData->InstanceBufferSRV значение Buffers.InstanceBufferSRV
603     Объявляет — FSceneView const* MainView = ViewFamily.Views[0];
604     Записывает в UserData->LodViewOrigin значение (FVector3f)MainView->ViewMatrices.GetViewOrigin()
606     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
608       Объявляет — const FViewMatrices* FrozenViewMatrices = MainView->State != nullptr ? MainView->State->GetFrozenViewMatrices() : nullptr;
609       Если (FrozenViewMatrices != nullptr)
611         Записывает в UserData->LodViewOrigin значение (FVector3f)FrozenViewMatrices->GetViewOrigin()
615     Записывает в UserData->LodDistances значение VirtualHeightfieldMesh::CalculateLodRanges(MainView, this)
618     Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-352935"></a>

## FVirtualHeightfieldMeshSceneProxy::HasSubprimitiveOcclusionQueries

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 623 · function

```
bool FVirtualHeightfieldMeshSceneProxy::HasSubprimitiveOcclusionQueries() const
```

AST · строки 623–626

```
625 Возвращает CVarVHMOcclusion.GetValueOnAnyThread() != 0
```

<a id="sym-352936"></a>

## FVirtualHeightfieldMeshSceneProxy::GetOcclusionQueries

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 628 · function

```
const TArray<FBoxSphereBounds> * FVirtualHeightfieldMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

AST · строки 628–631

```
630 Возвращает (CVarVHMOcclusion.GetValueOnAnyThread() == 0 || OcclusionVolumes.Num() == 0) ? &DefaultOcclusionVolumes : &OcclusionVolumes
```

<a id="sym-352937"></a>

## FVirtualHeightfieldMeshSceneProxy::BuildOcclusionVolumes

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 633 · function

```
void FVirtualHeightfieldMeshSceneProxy::BuildOcclusionVolumes(TArrayView<FVector2D> const & InMinMaxData,FIntPoint const & InMinMaxSize,TArrayView<int32> const & InMinMaxMips,int32 InNumLods)
```

AST · строки 633–679

```
635 Записывает в NumOcclusionLods значение 0
636 Записывает в OcclusionGridSize значение FIntPoint::ZeroValue
637 Вызывает OcclusionVolumes.Reset()
639 Если (InNumLods > 0 && InMinMaxMips.Num() > 0)
641   Записывает в NumOcclusionLods значение FMath::Min(InNumLods, InMinMaxMips.Num())
643   Объявляет — const int32 BaseLod = InMinMaxMips.Num() - NumOcclusionLods;
644   Записывает в OcclusionGridSize.X значение FMath::Max(InMinMaxSize.X >> BaseLod, 1)
645   Записывает в OcclusionGridSize.Y значение FMath::Max(InMinMaxSize.Y >> BaseLod, 1)
647   Вызывает OcclusionVolumes.Reserve(InMinMaxData.Num() - InMinMaxMips[BaseLod])
649   Цикл — for (int32 LodIndex = BaseLod; LodIndex < InMinMaxMips.Num(); ++LodIndex)
651     Объявляет — int32 SizeX = FMath::Max(InMinMaxSize.X >> LodIndex, 1);
652     Объявляет — int32 SizeY = FMath::Max(InMinMaxSize.Y >> LodIndex, 1);
653     Объявляет — int32 MinMaxDataIndex = InMinMaxMips[LodIndex];
655     Цикл — for (int Y = 0; Y < SizeY; ++Y)
657       Цикл — for (int X = 0; X < SizeX; ++X)
659         Объявляет — FVector2D MinMaxU = FVector2D((float)X / (float)SizeX, (float)(X + 1) / (float)SizeX);
660         Объявляет — FVector2D MinMaxV = FVector2D((float)Y / (float)SizeY, (float)(Y + 1) / (float)SizeY);
661         Объявляет — FVector2D MinMaxZ = InMinMaxData[MinMaxDataIndex++];
663         Объявляет — FVector Pos[8];
664         Записывает в Pos[0] значение UVToWorld.TransformPosition(FVector(MinMaxU.X, MinMaxV.X, MinMaxZ.X))
665         Записывает в Pos[1] значение UVToWorld.TransformPosition(FVector(MinMaxU.Y, MinMaxV.X, MinMaxZ.X))
666         Записывает в Pos[2] значение UVToWorld.TransformPosition(FVector(MinMaxU.X, MinMaxV.Y, MinMaxZ.X))
667         Записывает в Pos[3] значение UVToWorld.TransformPosition(FVector(MinMaxU.Y, MinMaxV.Y, MinMaxZ.X))
668         Записывает в Pos[4] значение UVToWorld.TransformPosition(FVector(MinMaxU.X, MinMaxV.X, MinMaxZ.Y))
669         Записывает в Pos[5] значение UVToWorld.TransformPosition(FVector(MinMaxU.Y, MinMaxV.X, MinMaxZ.Y))
670         Записывает в Pos[6] значение UVToWorld.TransformPosition(FVector(MinMaxU.X, MinMaxV.Y, MinMaxZ.Y))
671         Записывает в Pos[7] значение UVToWorld.TransformPosition(FVector(MinMaxU.Y, MinMaxV.Y, MinMaxZ.Y))
673         Объявляет — const float ExpandOcclusion = 3.f;
674         Вызывает OcclusionVolumes.Add(FBoxSphereBounds(FBox(Pos, 8).ExpandBy(ExpandOcclusion)))
```

<a id="sym-352938"></a>

## FVirtualHeightfieldMeshSceneProxy::AcceptOcclusionResults

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 681 · function

```
void FVirtualHeightfieldMeshSceneProxy::AcceptOcclusionResults(FSceneView const * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

AST · строки 681–696

```
683 Если (GOcclusionResetRequired)
685   Вызывает GOcclusionResults.Reset()
686   Записывает в GOcclusionResetRequired значение false
689 Если (CVarVHMOcclusion.GetValueOnAnyThread() != 0 && Results != nullptr && NumResults > 1)
691   Объявляет — FOcclusionResults& OcclusionResults = GOcclusionResults.Emplace(FOcclusionResultsKey(this, View));
692   Записывает в OcclusionResults.TextureSize значение OcclusionGridSize
693   Записывает в OcclusionResults.NumTextureMips значение NumOcclusionLods
694   Вызывает OcclusionResults.UploadData.Append(Results->GetData() + ResultsStart, NumResults)
```

<a id="sym-352939"></a>

## VirtualHeightfieldMesh::FInitBuffersVHM_CS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 723 · prototype

```
VirtualHeightfieldMesh::FInitBuffersVHM_CS::DECLARE_GLOBAL_SHADER(FInitBuffersVHM_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-352940"></a>

## VirtualHeightfieldMesh::FInitBuffersVHM_CS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 724 · prototype

```
VirtualHeightfieldMesh::FInitBuffersVHM_CS::SHADER_USE_PARAMETER_STRUCT(FInitBuffersVHM_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-352941"></a>

## VirtualHeightfieldMesh::FInitBuffersVHM_CS::SHADER_PARAMETER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 727 · function

```
FParameters, VirtualHeightfieldMesh::FInitBuffersVHM_CS::SHADER_PARAMETER(uint32,MaxLevel)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 727–740

```
739 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-352942"></a>

## VirtualHeightfieldMesh::FCollectQuadsVHM_CS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 749 · prototype

```
VirtualHeightfieldMesh::FCollectQuadsVHM_CS::DECLARE_GLOBAL_SHADER(FCollectQuadsVHM_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-352943"></a>

## VirtualHeightfieldMesh::FCollectQuadsVHM_CS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 750 · prototype

```
VirtualHeightfieldMesh::FCollectQuadsVHM_CS::SHADER_USE_PARAMETER_STRUCT(FCollectQuadsVHM_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-352944"></a>

## VirtualHeightfieldMesh::FCollectQuadsVHM_CS::SHADER_PARAMETER_TEXTURE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 753 · function

```
FParameters, VirtualHeightfieldMesh::FCollectQuadsVHM_CS::SHADER_PARAMETER_TEXTURE(Texture2D,HeightMinMaxTexture)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 753–780

```
779 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-352945"></a>

## VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 789 · prototype

```
VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::DECLARE_GLOBAL_SHADER(FInitInstanceBufferVHM_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-352946"></a>

## VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 790 · prototype

```
VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::SHADER_USE_PARAMETER_STRUCT(FInitInstanceBufferVHM_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-352947"></a>

## VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::SHADER_PARAMETER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 793 · function

```
FParameters, VirtualHeightfieldMesh::FInitInstanceBufferVHM_CS::SHADER_PARAMETER(int32,NumIndices)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 793–800

```
799 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-352948"></a>

## VirtualHeightfieldMesh::FCullInstancesVHM_CS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 809 · prototype

```
VirtualHeightfieldMesh::FCullInstancesVHM_CS::DECLARE_GLOBAL_SHADER(FCullInstancesVHM_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-352949"></a>

## VirtualHeightfieldMesh::FCullInstancesVHM_CS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 810 · prototype

```
VirtualHeightfieldMesh::FCullInstancesVHM_CS::SHADER_USE_PARAMETER_STRUCT(FCullInstancesVHM_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-352950"></a>

## VirtualHeightfieldMesh::FCullInstancesVHM_CS::ShouldCompilePermutation

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 816 · function

```
bool VirtualHeightfieldMesh::FCullInstancesVHM_CS::ShouldCompilePermutation(FGlobalShaderPermutationParameters const & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-352951"></a>

## VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 845 · function

```
void VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 845–860

```
847 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VirtualHeightfieldMesh.MinMaxDefaultTexture"), 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource) .DetermineInititialState() .SetInitActionInitializer();
853 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(Desc);
854 Вызывает Initializer.GetTexture2DSubresource(0).WriteColor(FColor(0, 0, 255, 255))
855 Записывает в TextureRHI значение Initializer.Finalize()
858 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Clamp, AM_Clamp, AM_Clamp);
859 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-352952"></a>

## VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::GetSizeX

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 862 · function

```
uint32 VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::GetSizeX() const
```

AST · строки 862–862

```
862 Возвращает 1
```

<a id="sym-352953"></a>

## VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::GetSizeY

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 863 · function

```
uint32 VirtualHeightfieldMesh::FHeightMinMaxDefaultTexture::GetSizeY() const
```

AST · строки 863–863

```
863 Возвращает 1
```

<a id="sym-352954"></a>

## VirtualHeightfieldMesh::GetViewData

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 879 · function

```
void VirtualHeightfieldMesh::GetViewData(FSceneView const * InSceneView,FViewData & OutViewData)
```

AST с фрагментами · строки 879–898

```
881 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
882   Объявляет — const FViewMatrices* FrozenViewMatrices = InSceneView->State != nullptr ? InSceneView->State->GetFrozenViewMatrices() : nullptr;
883   Если (FrozenViewMatrices != nullptr)
885     Записывает в OutViewData.ViewOrigin значение FrozenViewMatrices->GetViewOrigin()
886     Записывает в OutViewData.ProjectionMatrix значение FrozenViewMatrices->GetViewToClip()
887     Вызывает GetViewFrustumBounds(OutViewData.ViewFrustum, FrozenViewMatrices->GetWorldToClip(), true)
888     Записывает в OutViewData.bViewFrozen значение true
890   Фрагмент с неоднозначным синтаксисом — else
893 Записывает в OutViewData.ViewOrigin значение InSceneView->ViewMatrices.GetViewOrigin()
894 Записывает в OutViewData.ProjectionMatrix значение InSceneView->ViewMatrices.GetViewToClip()
895 Записывает в OutViewData.ViewFrustum значение InSceneView->ViewFrustum
896 Записывает в OutViewData.bViewFrozen значение false
```

<a id="sym-352955"></a>

## VirtualHeightfieldMesh::ConvertPlane

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 901 · function

```
FVector4 VirtualHeightfieldMesh::ConvertPlane(FPlane const & Plane)
```

Возвращает результат FVector4 с аргументами -Plane.X, -Plane.Y, -Plane.Z, Plane.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает FVector4(-Plane.X, -Plane.Y, -Plane.Z, Plane.W)
```

<a id="sym-352956"></a>

## VirtualHeightfieldMesh::TranslatePlane

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 907 · function

```
FPlane VirtualHeightfieldMesh::TranslatePlane(FPlane const & Plane,FVector const & Translation)
```

AST · строки 907–912

```
909 Объявляет — FPlane OutPlane = Plane / Plane.Size();
910 Обновляет OutPlane.W операцией -= с FVector::DotProduct(FVector(OutPlane), Translation)
911 Возвращает OutPlane
```

<a id="sym-352957"></a>

## VirtualHeightfieldMesh::TransformPlane

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 915 · function

```
FPlane VirtualHeightfieldMesh::TransformPlane(FPlane const & Plane,FMatrix const & Matrix,FMatrix const & TransposeAdjoint)
```

AST · строки 915–924

```
917 Объявляет — FVector N(Plane.X, Plane.Y, Plane.Z);
918 Записывает в N значение TransposeAdjoint.TransformVector(N).GetUnsafeNormal3()
920 Объявляет — FVector P(Plane.X * Plane.W, Plane.Y * Plane.W, Plane.Z * Plane.W);
921 Записывает в P значение Matrix.TransformPosition(P)
923 Возвращает FPlane(N, FVector::DotProduct(N, P))
```

<a id="sym-352958"></a>

## VirtualHeightfieldMesh::InitializeInstanceBuffers

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 991 · function

```
void VirtualHeightfieldMesh::InitializeInstanceBuffers(FRHICommandListBase & RHICmdList,FDrawInstanceBuffers & InBuffers)
```

AST · строки 991–1019

```
994 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<VirtualHeightfieldMesh::QuadRenderInstance>(TEXT("VirtualHeightfieldMesh.InstanceBuffer"), CVarVHMMaxRenderItems.GetValueOnRenderThread()) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
999 Записывает в InBuffers.InstanceBuffer значение RHICmdList.CreateBuffer(CreateDesc)
1000 Записывает в InBuffers.InstanceBufferUAV значение RHICmdList.CreateUnorderedAccessView( InBuffers.InstanceBuffer, FRHIViewDesc::CreateBufferUAV() .SetTypeFromBuffer(InBuffers.InstanceBuffer))
1004 Записывает в InBuffers.InstanceBufferSRV значение RHICmdList.CreateShaderResourceView(InBuffers.InstanceBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(InBuffers.InstanceBuffer))
1007 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("VirtualHeightfieldMesh.InstanceIndirectArgsBuffer"), 5) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::DrawIndirect) .SetInitialState(ERHIAccess::IndirectArgs);
1012 Записывает в InBuffers.IndirectArgsBuffer значение RHICmdList.CreateBuffer(CreateDesc)
1013 Записывает в InBuffers.IndirectArgsBufferUAV значение RHICmdList.CreateUnorderedAccessView( InBuffers.IndirectArgsBuffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-352959"></a>

## VirtualHeightfieldMesh::InitializeResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1022 · function

```
void VirtualHeightfieldMesh::InitializeResources(FRDGBuilder & GraphBuilder,FProxyDesc const & InDesc,FMainViewDesc const & InMainViewDesc,FVolatileResources & OutResources)
```

AST · строки 1022–1041

```
1024 Записывает в OutResources.QueueInfo значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(WorkerQueueInfo), 1), TEXT("VirtualHeightfieldMesh.QueueInfo"))
1025 Записывает в OutResources.QueueInfoUAV значение GraphBuilder.CreateUAV(OutResources.QueueInfo)
1026 Записывает в OutResources.QueueBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), InDesc.MaxPersistentQueueItems), TEXT("VirtualHeightfieldMesh.QuadQueue"))
1027 Записывает в OutResources.QueueBufferUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutResources.QueueBuffer, PF_R32_UINT))
1029 Записывает в OutResources.QuadBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32) * 2, InDesc.MaxRenderItems), TEXT("VirtualHeightfieldMesh.QuadBuffer"))
1030 Записывает в OutResources.QuadBufferUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutResources.QuadBuffer, PF_R32G32_UINT))
1031 Записывает в OutResources.QuadBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(OutResources.QuadBuffer, PF_R32G32_UINT))
1033 Объявляет — FRDGBufferDesc FeedbackBufferDesc = FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), InDesc.MaxFeedbackItems);
1034 Записывает в FeedbackBufferDesc.Usage значение EBufferUsageFlags(FeedbackBufferDesc.Usage | BUF_SourceCopy)
1035 Записывает в OutResources.FeedbackBuffer значение GraphBuilder.CreateBuffer(FeedbackBufferDesc, TEXT("VirtualHeightfieldMesh.FeedbackBuffer"))
1036 Записывает в OutResources.FeedbackBufferUAV значение GraphBuilder.CreateUAV(FRDGBufferUAVDesc(OutResources.FeedbackBuffer, PF_R32_UINT))
1038 Записывает в OutResources.IndirectArgsBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateIndirectDesc(IndirectArgsByteSize), TEXT("VirtualHeightfieldMesh.IndirectArgsBuffer"))
1039 Записывает в OutResources.IndirectArgsBufferUAV значение GraphBuilder.CreateUAV(OutResources.IndirectArgsBuffer)
1040 Записывает в OutResources.IndirectArgsBufferSRV значение GraphBuilder.CreateSRV(OutResources.IndirectArgsBuffer)
```

<a id="sym-352960"></a>

## VirtualHeightfieldMesh::AddPass_TransitionAllDrawBuffers

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1044 · function

```
void VirtualHeightfieldMesh::AddPass_TransitionAllDrawBuffers(FRDGBuilder & GraphBuilder,TArray<VirtualHeightfieldMesh::FDrawInstanceBuffers> const & Buffers,TArrayView<int32> const & BufferIndices,bool bToWrite)
```

AST · строки 1044–1077

```
1046 Объявляет — TArray<FRHIUnorderedAccessView*> OverlapUAVs;
1047 Вызывает OverlapUAVs.Reserve(BufferIndices.Num())
1049 Объявляет — TArray<FRHITransitionInfo> TransitionInfos;
1050 Вызывает TransitionInfos.Reserve(BufferIndices.Num() * 2)
1052 Перебор — for (int32 BufferIndex : BufferIndices)
1054   Объявляет — FRHIUnorderedAccessView* IndirectArgsBufferUAV = Buffers[BufferIndex].IndirectArgsBufferUAV;
1055   Объявляет — FRHIUnorderedAccessView* InstanceBufferUAV = Buffers[BufferIndex].InstanceBufferUAV;
1057   Вызывает OverlapUAVs.Add(IndirectArgsBufferUAV)
1059   Вызывает TransitionInfos.Add(FRHITransitionInfo(IndirectArgsBufferUAV, bToWrite ? ERHIAccess::IndirectArgs : ERHIAccess::UAVMask, bToWrite ? ERHIAccess::UAVMask : ERHIAccess::IndirectArgs))
1060   Вызывает TransitionInfos.Add(FRHITransitionInfo(InstanceBufferUAV, bToWrite ? ERHIAccess::SRVMask : ERHIAccess::UAVMask, bToWrite ? ERHIAccess::UAVMask : ERHIAccess::SRVMask))
1063 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("TransitionAllDrawBuffers"), [bToWrite, OverlapUAVs, TransitionInfos](FRHICommandList& InRHICmdList) { if (!bToWrite) { InRHICmdList.EndUAVOverlap(OverlapUAVs); } InRHICmdList.Transition(TransitionInfos); if (bToWrite) { InRHICmdList.BeginUAVOverlap(OverlapUAVs); } })
```

<a id="sym-352961"></a>

## VirtualHeightfieldMesh::AddPass_TransitionAllDrawBuffers::__anonae91a70f0102

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1064 · function

```
VirtualHeightfieldMesh::AddPass_TransitionAllDrawBuffers::__anonae91a70f0102(FRHICommandList& InRHICmdList)
```

Лямбда AST · строки 1064–1076

```
1063 Захват лямбды — [bToWrite, OverlapUAVs, TransitionInfos]
1065 Если (!bToWrite)
1067   Вызывает InRHICmdList.EndUAVOverlap(OverlapUAVs)
1070 Вызывает InRHICmdList.Transition(TransitionInfos)
1072 Если (bToWrite)
1074   Вызывает InRHICmdList.BeginUAVOverlap(OverlapUAVs)
```

<a id="sym-352962"></a>

## VirtualHeightfieldMesh::AddPass_InitBuffers

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1080 · function

```
void VirtualHeightfieldMesh::AddPass_InitBuffers(FRDGBuilder & GraphBuilder,FGlobalShaderMap * InGlobalShaderMap,FProxyDesc const & InDesc,FVolatileResources & InVolatileResources)
```

AST · строки 1080–1105

```
1082 Объявляет — TShaderMapRef<FInitBuffersVHM_CS> ComputeShader(InGlobalShaderMap);
1084 Объявляет — FInitBuffersVHM_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FInitBuffersVHM_CS::FParameters>();
1085 Записывает в PassParameters->MaxLevel значение InDesc.MaxLevel
1086 Записывает в PassParameters->NumForceLoadLods значение InDesc.NumForceLoadLods
1087 Записывает в PassParameters->PageTableFeedbackId значение InDesc.PageTableFeedbackId
1088 Записывает в PassParameters->RWQueueInfo значение InVolatileResources.QueueInfoUAV
1089 Записывает в PassParameters->RWQueueBuffer значение InVolatileResources.QueueBufferUAV
1090 Записывает в PassParameters->RWQuadBuffer значение InVolatileResources.QuadBufferUAV
1091 Записывает в PassParameters->RWIndirectArgsBuffer значение InVolatileResources.IndirectArgsBufferUAV
1092 Записывает в PassParameters->RWFeedbackBuffer значение InVolatileResources.FeedbackBufferUAV
1094 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("InitBuffers"), PassParameters, ERDGPassFlags::Compute, [PassParameters, ComputeShader](FRHICommandList& RHICmdList) { //todo: If feedback parsing understands append counter we don't need to fully clear RHICmdList.ClearUAVUint(PassParameters->RWFeedbackBuffer->GetRHI(), FUintVector4(0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff)); FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, FIntVector(1, 1, 1)); })
```

<a id="sym-352963"></a>

## VirtualHeightfieldMesh::AddPass_InitBuffers::__anonae91a70f0202

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1099 · function

```
VirtualHeightfieldMesh::AddPass_InitBuffers::__anonae91a70f0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1099–1104

```
1098 Захват лямбды — [PassParameters, ComputeShader]
1101 Вызывает RHICmdList.ClearUAVUint(PassParameters->RWFeedbackBuffer->GetRHI(), FUintVector4(0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff))
1103 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, *PassParameters, FIntVector(1, 1, 1))
```

<a id="sym-352964"></a>

## VirtualHeightfieldMesh::AddPass_CollectQuads

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1108 · function

```
void VirtualHeightfieldMesh::AddPass_CollectQuads(FRDGBuilder & GraphBuilder,FGlobalShaderMap * InGlobalShaderMap,FProxyDesc const & InDesc,FVolatileResources & InVolatileResources,FMainViewDesc const & InViewDesc)
```

AST · строки 1108–1143

```
1110 Объявляет — TShaderMapRef<FCollectQuadsVHM_CS> ComputeShader(InGlobalShaderMap);
1112 Объявляет — FCollectQuadsVHM_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCollectQuadsVHM_CS::FParameters>();
1113 Записывает в PassParameters->HeightMinMaxTexture значение InDesc.HeightMinMaxTexture
1114 Записывает в PassParameters->LodBiasMinMaxTexture значение InDesc.LodBiasMinMaxTexture
1115 Записывает в PassParameters->MinMaxTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1116 Записывает в PassParameters->MinMaxLevelOffset значение InDesc.MinMaxLevelOffset
1117 Записывает в PassParameters->OcclusionTexture значение InViewDesc.OcclusionTexture
1118 Записывает в PassParameters->OcclusionLevelOffset значение InViewDesc.OcclusionLevelOffset
1119 Записывает в PassParameters->PageTableTexture значение InDesc.PageTableTexture
1120 Записывает в PassParameters->MaxLevel значение InDesc.MaxLevel
1121 Записывает в PassParameters->PageTableSize значение FVector4f(InDesc.PageTableSize)
1122 Записывает в PassParameters->PageTableFeedbackId значение InDesc.PageTableFeedbackId
1123 Записывает в PassParameters->UVToWorld значение FMatrix44f(InDesc.UVToWorld)
1124 Записывает в PassParameters->UVToWorldScale значение (FVector3f)InDesc.UVToWorldScale
1125 Записывает в PassParameters->ViewOrigin значение (FVector3f)InViewDesc.ViewOrigin
1126 Записывает в PassParameters->LodDistances значение FVector4f(InViewDesc.LodDistances)
1127 Записывает в PassParameters->LodBiasScale значение InViewDesc.LodBiasScale
1128 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < 5; ++PlaneIndex)
1130   Записывает в PassParameters->FrustumPlanes[PlaneIndex] значение FVector4f(InViewDesc.Planes[PlaneIndex])
1132 Записывает в PassParameters->QueueBufferSizeMask значение InDesc.MaxPersistentQueueItems - 1
1133 Записывает в PassParameters->RWQueueInfo значение InVolatileResources.QueueInfoUAV
1134 Записывает в PassParameters->RWQueueBuffer значение InVolatileResources.QueueBufferUAV
1135 Записывает в PassParameters->RWQuadBuffer значение InVolatileResources.QuadBufferUAV
1136 Записывает в PassParameters->RWIndirectArgsBuffer значение InVolatileResources.IndirectArgsBufferUAV
1137 Записывает в PassParameters->RWFeedbackBuffer значение InVolatileResources.FeedbackBufferUAV
1139 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CollectQuads"), ComputeShader, PassParameters, FIntVector(InDesc.NumCollectPassWavefronts, 1, 1))
```

<a id="sym-352965"></a>

## VirtualHeightfieldMesh::AddPass_InitInstanceBuffer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1146 · function

```
void VirtualHeightfieldMesh::AddPass_InitInstanceBuffer(FRDGBuilder & GraphBuilder,FGlobalShaderMap * InGlobalShaderMap,int32 NumQuadsPerTileSide,FDrawInstanceBuffers & InOutputResources)
```

AST · строки 1146–1158

```
1148 Объявляет — TShaderMapRef<FInitInstanceBufferVHM_CS> ComputeShader(InGlobalShaderMap);
1150 Объявляет — FInitInstanceBufferVHM_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FInitInstanceBufferVHM_CS::FParameters>();
1151 Записывает в PassParameters->NumIndices значение NumQuadsPerTileSide * NumQuadsPerTileSide * 6
1152 Записывает в PassParameters->RWIndirectArgsBuffer значение InOutputResources.IndirectArgsBufferUAV
1154 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("InitInstanceBuffer"), ComputeShader, PassParameters, FIntVector(1, 1, 1))
```

<a id="sym-352966"></a>

## VirtualHeightfieldMesh::AddPass_CullInstances

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1161 · function

```
void VirtualHeightfieldMesh::AddPass_CullInstances(FRDGBuilder & GraphBuilder,FGlobalShaderMap * InGlobalShaderMap,FProxyDesc const & InDesc,FVolatileResources & InVolatileResources,FDrawInstanceBuffers & InOutputResources,FChildViewDesc const & InViewDesc)
```

AST · строки 1161–1193

```
1163 Объявляет — FCullInstancesVHM_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCullInstancesVHM_CS::FParameters>();
1164 Записывает в PassParameters->HeightMinMaxTexture значение InDesc.HeightMinMaxTexture
1165 Записывает в PassParameters->MinMaxTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1166 Записывает в PassParameters->MinMaxLevelOffset значение InDesc.MinMaxLevelOffset
1167 Записывает в PassParameters->PageTableTexture значение InDesc.PageTableTexture
1168 Записывает в PassParameters->PageTableSize значение FVector4f(InDesc.PageTableSize)
1169 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < 5; ++PlaneIndex)
1171   Записывает в PassParameters->FrustumPlanes[PlaneIndex] значение FVector4f(InViewDesc.Planes[PlaneIndex])
1173 Записывает в PassParameters->PhysicalPageTransform значение FVector4f(InDesc.PhysicalPageTransform)
1174 Записывает в PassParameters->NumPhysicalAddressBits значение InDesc.NumPhysicalAddressBits
1175 Записывает в PassParameters->QuadBuffer значение InVolatileResources.QuadBufferSRV
1176 Записывает в PassParameters->IndirectArgsBuffer значение InVolatileResources.IndirectArgsBuffer
1177 Записывает в PassParameters->IndirectArgsBufferSRV значение InVolatileResources.IndirectArgsBufferSRV
1178 Записывает в PassParameters->RWInstanceBuffer значение InOutputResources.InstanceBufferUAV
1179 Записывает в PassParameters->RWIndirectArgsBuffer значение InOutputResources.IndirectArgsBufferUAV
1181 Объявляет — int32 IndirectArgOffset = VirtualHeightfieldMesh::IndirectArgsByteOffset_FinalCull;
1183 Объявляет — FCullInstancesVHM_CS::FPermutationDomain PermutationVector;
1184 Вызывает PermutationVector.Set<FCullInstancesVHM_CS::FReuseCullDim>(InViewDesc.bIsMainView)
1186 Объявляет — TShaderMapRef<FCullInstancesVHM_CS> ComputeShader(InGlobalShaderMap, PermutationVector);
1187 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CullInstances"), ComputeShader, PassParameters, InVolatileResources.IndirectArgsBuffer, IndirectArgOffset)
```

<a id="sym-352967"></a>

## FVirtualHeightfieldMeshRendererExtension::SubmitWork

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.cpp, строка 1196 · function

```
void FVirtualHeightfieldMeshRendererExtension::SubmitWork(FRDGBuilder & GraphBuilder)
```

AST · строки 1196–1380

```
1198 Вызывает SCOPE_CYCLE_COUNTER(STAT_VirtualHeightfieldMesh_SubmitWork)
1199 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, VirtualHeightfieldMesh, "VirtualHeightfieldMesh")
1202 Вызывает WorkDescs.Sort(FWorkDescSort())
1205 Объявляет — TArray<int32, TInlineAllocator<8>> UsedBufferIndices;
1206 Перебор — for (FWorkDesc WorkdDesc : WorkDescs)
1208   Вызывает UsedBufferIndices.Add(WorkdDesc.BufferIndex)
1210 Вызывает AddPass_TransitionAllDrawBuffers(GraphBuilder, Buffers, UsedBufferIndices, true)
1213 Перебор — for (FWorkDesc WorkDesc : WorkDescs)
1215   Объявляет — const int32 NumQuadsPerTileSide = SceneProxies[WorkDesc.ProxyIndex]->NumQuadsPerTileSide;
1216   Вызывает AddPass_InitInstanceBuffer(GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), NumQuadsPerTileSide, Buffers[WorkDesc.BufferIndex])
1220 Объявляет — const int32 NumWorkItems = WorkDescs.Num();
1221 Объявляет — int32 WorkIndex = 0;
1222 Цикл с условием — while (WorkIndex < NumWorkItems)
1225   Объявляет — FVirtualHeightfieldMeshSceneProxy const* Proxy = SceneProxies[WorkDescs[WorkIndex].ProxyIndex];
1226   Объявляет — IAllocatedVirtualTexture* AllocatedVirtualTexture = Proxy->AllocatedVirtualTexture;
1228   Объявляет — const float PageSize = AllocatedVirtualTexture->GetVirtualTileSize();
1229   Объявляет — const float PageBorderSize = AllocatedVirtualTexture->GetTileBorderSize();
1230   Объявляет — const float PageAndBorderSize = PageSize + PageBorderSize * 2.f;
1231   Объявляет — const float HalfTexelSize = 0.5f;
1232   Объявляет — const float PhysicalTextureSize = AllocatedVirtualTexture->GetPhysicalTextureSize(0);
1233   Объявляет — const FVector4 PhysicalPageTransform = FVector4(PageAndBorderSize, PageSize, PageBorderSize, HalfTexelSize) * (1.f / PhysicalTextureSize);
1235   Объявляет — const float PageTableSizeX = AllocatedVirtualTexture->GetWidthInTiles();
1236   Объявляет — const float PageTableSizeY = AllocatedVirtualTexture->GetHeightInTiles();
1237   Объявляет — const FVector4 PageTableSize = FVector4(PageTableSizeX, PageTableSizeY, 1.f / PageTableSizeX, 1.f / PageTableSizeY);
1239   Объявляет — VirtualHeightfieldMesh::FProxyDesc ProxyDesc;
1240   Записывает в ProxyDesc.PageTableTexture значение AllocatedVirtualTexture->GetPageTableTexture(0)
1241   Записывает в ProxyDesc.HeightMinMaxTexture значение Proxy->HeightMinMaxTexture ? Proxy->HeightMinMaxTexture->GetResource()->TextureRHI : VirtualHeightfieldMesh::GHeightMinMaxDefaultTexture->TextureRHI
1242   Записывает в ProxyDesc.LodBiasMinMaxTexture значение Proxy->LodBiasMinMaxTexture ? Proxy->LodBiasMinMaxTexture->GetResource()->TextureRHI : GBlackTexture->TextureRHI
1243   Записывает в ProxyDesc.MinMaxLevelOffset значение ProxyDesc.HeightMinMaxTexture->GetNumMips() - 1 - AllocatedVirtualTexture->GetMaxLevel()
1244   Записывает в ProxyDesc.MaxLevel значение AllocatedVirtualTexture->GetMaxLevel()
1245   Записывает в ProxyDesc.NumForceLoadLods значение FMath::Min<uint32>(FMath::Max(Proxy->NumForceLoadLods, 0), ProxyDesc.MaxLevel + 1)
1246   Записывает в ProxyDesc.PageTableSize значение PageTableSize
1247   Записывает в ProxyDesc.PhysicalPageTransform значение PhysicalPageTransform
1248   Записывает в ProxyDesc.NumPhysicalAddressBits значение AllocatedVirtualTexture->GetPageTableFormat() == EVTPageTableFormat::UInt16 ? 6 : 8
1249   Записывает в ProxyDesc.PageTableFeedbackId значение AllocatedVirtualTexture->GetSpaceID() << 28
1250   Записывает в ProxyDesc.UVToWorld значение Proxy->UVToWorld
1251   Записывает в ProxyDesc.UVToWorldScale значение Proxy->UVToWorldScale
1252   Записывает в ProxyDesc.NumQuadsPerTileSide значение Proxy->NumQuadsPerTileSide
1253   Записывает в ProxyDesc.MaxPersistentQueueItems значение 1 << FMath::CeilLogTwo(CVarVHMMaxPersistentQueueItems.GetValueOnRenderThread())
1254   Записывает в ProxyDesc.MaxRenderItems значение CVarVHMMaxRenderItems.GetValueOnRenderThread()
1255   Записывает в ProxyDesc.MaxFeedbackItems значение CVarVHMMaxFeedbackItems.GetValueOnRenderThread()
1256   Записывает в ProxyDesc.NumCollectPassWavefronts значение CVarVHMCollectPassWavefronts.GetValueOnRenderThread()
1258   Цикл с условием — while (WorkIndex < NumWorkItems && SceneProxies[WorkDescs[WorkIndex].ProxyIndex] == Proxy)
1261     Объявляет — FSceneView const* MainView = MainViews[WorkDescs[WorkIndex].MainViewIndex];
1263     Объявляет — VirtualHeightfieldMesh::FViewData MainViewData;
1264     Вызывает VirtualHeightfieldMesh::GetViewData(MainView, MainViewData)
1266     Объявляет — VirtualHeightfieldMesh::FMainViewDesc MainViewDesc;
1267     Записывает в MainViewDesc.ViewDebug значение MainView
1270     Записывает в MainViewDesc.ViewOrigin значение Proxy->WorldToUV.TransformPosition(MainViewData.ViewOrigin)
1271     Записывает в MainViewDesc.LodDistances значение FVector4(VirtualHeightfieldMesh::CalculateLodRanges(MainView, Proxy))
1272     Записывает в MainViewDesc.LodBiasScale значение Proxy->LodBiasScale
1274     Объявляет — const int32 MainViewNumPlanes = FMath::Min(MainViewData.ViewFrustum.Planes.Num(), 5);
1275     Цикл — for (int32 PlaneIndex = 0; PlaneIndex < MainViewNumPlanes; ++PlaneIndex)
1277       Объявляет — FPlane Plane = MainViewData.ViewFrustum.Planes[PlaneIndex];
1278       Записывает в Plane значение VirtualHeightfieldMesh::TransformPlane(Plane, Proxy->WorldToUV, Proxy->WorldToUVTransposeAdjoint)
1279       Записывает в MainViewDesc.Planes[PlaneIndex] значение VirtualHeightfieldMesh::ConvertPlane(Plane)
1281     Цикл — for (int32 PlaneIndex = MainViewNumPlanes; PlaneIndex < 5; ++PlaneIndex)
1283       Записывает в MainViewDesc.Planes[PlaneIndex] значение FPlane(0, 0, 0, 1)
1286     Объявляет — FOcclusionResults* OcclusionResults = GOcclusionResults.Find(FOcclusionResultsKey(Proxy, MainView));
1287     Если (OcclusionResults == nullptr)
1289       Записывает в MainViewDesc.OcclusionTexture значение GBlackTexture->TextureRHI
1290       Записывает в MainViewDesc.OcclusionLevelOffset значение (int32)ProxyDesc.MaxLevel
1292     Иначе
1294       Если (!OcclusionResults->UploadData.IsEmpty())
1296         Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VirtualHeightfieldMesh.OcclusionTexture"), OcclusionResults->TextureSize, PF_G8) .SetNumMips(OcclusionResults->NumTextureMips) .SetFlags(ETextureCreateFlags::ShaderResource);
1301         Записывает в OcclusionResults->OcclusionTexture значение GraphBuilder.RHICmdList.CreateTexture(Desc)
1303         Объявляет — int32 SourceIndex = 0;
1305         Объявляет — FIntPoint Size = OcclusionResults->TextureSize;
1306         Цикл — for (int32 MipIndex = 0; MipIndex < OcclusionResults->NumTextureMips; ++MipIndex)
1308           Объявляет — uint32 Stride;
1309           Объявляет — uint8* Dst = (uint8*)GraphBuilder.RHICmdList.LockTexture2D(OcclusionResults->OcclusionTexture, MipIndex, RLM_WriteOnly, Stride, false);
1311           Цикл — for (int Y = 0; Y < Size.Y; ++Y)
1313             Цикл — for (int X = 0; X < Size.X; ++X)
1315               Записывает в Dst[Y * Stride + X] значение OcclusionResults->UploadData[SourceIndex++] ? 255 : 0
1319           Вызывает GraphBuilder.RHICmdList.UnlockTexture2D(OcclusionResults->OcclusionTexture, MipIndex, false)
1321           Записывает в Size.X значение FMath::Max(Size.X / 2, 1)
1322           Записывает в Size.Y значение FMath::Max(Size.Y / 2, 1)
1325         Вызывает OcclusionResults->UploadData.Empty()
1328       Записывает в MainViewDesc.OcclusionTexture значение OcclusionResults->OcclusionTexture
1329       Записывает в MainViewDesc.OcclusionLevelOffset значение (int32)ProxyDesc.MaxLevel - OcclusionResults->NumTextureMips + 1
1333     Объявляет — VirtualHeightfieldMesh::FVolatileResources VolatileResources;
1334     Вызывает VirtualHeightfieldMesh::InitializeResources(GraphBuilder, ProxyDesc, MainViewDesc, VolatileResources)
1337     Вызывает VirtualHeightfieldMesh::AddPass_InitBuffers(GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), ProxyDesc, VolatileResources)
1338     Вызывает VirtualHeightfieldMesh::AddPass_CollectQuads(GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), ProxyDesc, VolatileResources, MainViewDesc)
1340     Объявляет — FVirtualTextureFeedbackBufferDesc Desc;
1341     Записывает в Desc.BufferSize значение CVarVHMMaxFeedbackItems.GetValueOnRenderThread()
1342     Записывает в Desc.bSizeInHeader значение true
1343     Вызывает SubmitVirtualTextureFeedbackBuffer(GraphBuilder, VolatileResources.FeedbackBuffer, Desc)
1345     Цикл с условием — while (WorkIndex < NumWorkItems && SceneProxies[WorkDescs[WorkIndex].ProxyIndex] == Proxy && MainViews[WorkDescs[WorkIndex].MainViewIndex] == MainView)
1348       Объявляет — FSceneView const* CullView = CullViews[WorkDescs[WorkIndex].CullViewIndex];
1349       Объявляет — FConvexVolume const* ShadowFrustum = CullView->GetDynamicMeshElementsShadowCullFrustum();
1350       Объявляет — FConvexVolume const& Frustum = ShadowFrustum != nullptr && ShadowFrustum->Planes.Num() > 0 ? *ShadowFrustum : CullView->ViewFrustum;
1351       Объявляет — const FVector PreShadowTranslation = ShadowFrustum != nullptr ? CullView->GetPreShadowTranslation() : FVector::ZeroVector;
1353       Объявляет — VirtualHeightfieldMesh::FChildViewDesc ChildViewDesc;
1354       Записывает в ChildViewDesc.ViewDebug значение MainView
1355       Записывает в ChildViewDesc.bIsMainView значение CullView == MainView
1357       Объявляет — const int32 ChildViewNumPlanes = FMath::Min(Frustum.Planes.Num(), 5);
1358       Цикл — for (int32 PlaneIndex = 0; PlaneIndex < ChildViewNumPlanes; ++PlaneIndex)
1360         Объявляет — FPlane Plane = Frustum.Planes[PlaneIndex];
1361         Записывает в Plane значение VirtualHeightfieldMesh::TranslatePlane(Plane, PreShadowTranslation)
1362         Записывает в Plane значение VirtualHeightfieldMesh::TransformPlane(Plane, Proxy->WorldToUV, Proxy->WorldToUVTransposeAdjoint)
1363         Записывает в ChildViewDesc.Planes[PlaneIndex] значение VirtualHeightfieldMesh::ConvertPlane(Plane)
1365       Цикл — for (int32 PlaneIndex = ChildViewNumPlanes; PlaneIndex < 5; ++PlaneIndex)
1367         Записывает в MainViewDesc.Planes[PlaneIndex] значение FPlane(0, 0, 0, 1)
1371       Вызывает VirtualHeightfieldMesh::AddPass_CullInstances(GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), ProxyDesc, VolatileResources, Buffers[WorkDescs[WorkIndex].BufferIndex], ChildViewDesc)
1373       Операция — WorkIndex++
1379 Вызывает AddPass_TransitionAllDrawBuffers(GraphBuilder, Buffers, UsedBufferIndices, false)
```

<a id="sym-352968"></a>

## FVirtualHeightfieldMeshSceneProxy::FVirtualHeightfieldMeshSceneProxy

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 15 · prototype

```
FVirtualHeightfieldMeshSceneProxy::FVirtualHeightfieldMeshSceneProxy(class UVirtualHeightfieldMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0353.md#sym-352926)

<a id="sym-352969"></a>

## FVirtualHeightfieldMeshSceneProxy::GetTypeHash

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 19 · prototype

```
SIZE_T FVirtualHeightfieldMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352927)

Комментарий исходника

```
~ Begin FPrimitiveSceneProxy Interface
```

<a id="sym-352970"></a>

## FVirtualHeightfieldMeshSceneProxy::GetMemoryFootprint

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 20 · prototype

```
uint32 FVirtualHeightfieldMeshSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352928)

<a id="sym-352971"></a>

## FVirtualHeightfieldMeshSceneProxy::CreateRenderThreadResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 21 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0353.md#sym-352930)

<a id="sym-352972"></a>

## FVirtualHeightfieldMeshSceneProxy::DestroyRenderThreadResources

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 22 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-0353.md#sym-352931)

<a id="sym-352973"></a>

## FVirtualHeightfieldMeshSceneProxy::OnTransformChanged

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 23 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0353.md#sym-352929)

<a id="sym-352974"></a>

## FVirtualHeightfieldMeshSceneProxy::HasSubprimitiveOcclusionQueries

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 24 · prototype

```
bool FVirtualHeightfieldMeshSceneProxy::HasSubprimitiveOcclusionQueries() const
```

[Разбор связанной реализации](symbols-0353.md#sym-352935)

<a id="sym-352975"></a>

## FVirtualHeightfieldMeshSceneProxy::GetOcclusionQueries

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 25 · prototype

```
const TArray<FBoxSphereBounds> * FVirtualHeightfieldMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352936)

<a id="sym-352976"></a>

## FVirtualHeightfieldMeshSceneProxy::AcceptOcclusionResults

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 26 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-352977"></a>

## FVirtualHeightfieldMeshSceneProxy::GetViewRelevance

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 27 · prototype

```
FPrimitiveViewRelevance FVirtualHeightfieldMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352933)

<a id="sym-352978"></a>

## FVirtualHeightfieldMeshSceneProxy::GetDynamicMeshElements

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 28 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0353.md#sym-352934)

<a id="sym-352979"></a>

## FVirtualHeightfieldMeshSceneProxy::BuildOcclusionVolumes

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 32 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::BuildOcclusionVolumes(TArrayView<FVector2D> const & InMinMaxData,FIntPoint const & InMinMaxSize,TArrayView<int32> const & InMinMaxMips,int32 InNumLods)
```

[Разбор связанной реализации](symbols-0353.md#sym-352937)

<a id="sym-352980"></a>

## FVirtualHeightfieldMeshSceneProxy::OnVirtualTextureDestroyedCB

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshSceneProxy.h, строка 33 · prototype

```
void FVirtualHeightfieldMeshSceneProxy::OnVirtualTextureDestroyedCB(const FVirtualTextureProducerHandle & InHandle,void * Baton)
```

[Разбор связанной реализации](symbols-0353.md#sym-352932)

<a id="sym-352981"></a>

## __anon50b29fb50111::CreateIndexBuffer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 16 · function

```
FBufferRHIRef __anon50b29fb50111::CreateIndexBuffer(FRHICommandListBase & RHICmdList,uint32 NumQuadsPerSide)
```

AST · строки 16–68

```
18 Объявляет — TArray<T> Indices;
21 Вызывает Indices.Reserve(NumQuadsPerSide * NumQuadsPerSide * 6)
24 Цикл — for (uint32 Morton = 0; Morton < NumQuadsPerSide * NumQuadsPerSide; Morton++)
26   Объявляет — uint32 SquareX = FMath::ReverseMortonCode2(Morton);
27   Объявляет — uint32 SquareY = FMath::ReverseMortonCode2(Morton >> 1);
29   Объявляет — bool ForwardDiagonal = false;
31   Ветка препроцессора — #if 0
33     Если (SquareX % 2)
35       Записывает в ForwardDiagonal значение !ForwardDiagonal
37     Если (SquareY % 2)
39       Записывает в ForwardDiagonal значение !ForwardDiagonal
42   Объявляет — int32 Index0 = SquareX + SquareY * (NumQuadsPerSide + 1);
43   Объявляет — int32 Index1 = Index0 + 1;
44   Объявляет — int32 Index2 = Index0 + (NumQuadsPerSide + 1);
45   Объявляет — int32 Index3 = Index2 + 1;
47   Если (!ForwardDiagonal)
49     Вызывает Indices.Add(Index3)
50     Вызывает Indices.Add(Index1)
51     Вызывает Indices.Add(Index0)
52     Вызывает Indices.Add(Index0)
53     Вызывает Indices.Add(Index2)
54     Вызывает Indices.Add(Index3)
56   Иначе
58     Вызывает Indices.Add(Index3)
59     Вызывает Indices.Add(Index1)
60     Вызывает Indices.Add(Index2)
61     Вызывает Indices.Add(Index0)
62     Вызывает Indices.Add(Index2)
63     Вызывает Indices.Add(Index1)
67 Возвращает UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FVirtualHeightfieldMeshIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-352982"></a>

## FVirtualHeightfieldMeshIndexBuffer::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 71 · function

```
void FVirtualHeightfieldMeshIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 71–82

```
73 Записывает в NumIndices значение NumQuadsPerSide * NumQuadsPerSide * 6
74 Если (NumQuadsPerSide < 256)
76   Записывает в IndexBufferRHI значение CreateIndexBuffer<uint16>(RHICmdList, NumQuadsPerSide)
78 Иначе
80   Записывает в IndexBufferRHI значение CreateIndexBuffer<uint32>(RHICmdList, NumQuadsPerSide)
```

<a id="sym-352983"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 90 · prototype

```
FVirtualHeightfieldMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FVirtualHeightfieldMeshVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-352984"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::Bind

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 93 · function

```
void FVirtualHeightfieldMeshVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 93–98

```
95 Вызывает InstanceBufferParameter.Bind(ParameterMap, TEXT("InstanceBuffer"))
96 Вызывает LodViewOriginParameter.Bind(ParameterMap, TEXT("LodViewOrigin"))
97 Вызывает LodDistancesParameter.Bind(ParameterMap, TEXT("LodDistances"))
```

<a id="sym-352985"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::GetElementShaderBindings

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 100 · function

```
void FVirtualHeightfieldMeshVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const class FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const class FVertexFactory * InVertexFactory,const struct FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 100–118

```
111 Объявляет — FVirtualHeightfieldMeshVertexFactory* VertexFactory = (FVirtualHeightfieldMeshVertexFactory*)InVertexFactory;
112 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FVirtualHeightfieldMeshVertexFactoryParameters>(), VertexFactory->UniformBuffer)
114 Объявляет — FVirtualHeightfieldMeshUserData* UserData = (FVirtualHeightfieldMeshUserData*)BatchElement.UserData;
115 Вызывает ShaderBindings.Add(InstanceBufferParameter, UserData->InstanceBufferSRV)
116 Вызывает ShaderBindings.Add(LodViewOriginParameter, UserData->LodViewOrigin)
117 Вызывает ShaderBindings.Add(LodDistancesParameter, UserData->LodDistances)
```

<a id="sym-352986"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 121 · prototype

```
FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,InstanceBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-352987"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 122 · prototype

```
FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,LodViewOriginParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-352988"></a>

## FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 123 · prototype

```
FVirtualHeightfieldMeshVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderParameter,LodDistancesParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-352989"></a>

## IMPLEMENT_TYPE_LAYOUT

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 126 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FVirtualHeightfieldMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-352990"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 128 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FVirtualHeightfieldMeshVertexFactory,SF_Vertex,FVirtualHeightfieldMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-352991"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 129 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FVirtualHeightfieldMeshVertexFactory,SF_Pixel,FVirtualHeightfieldMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-352992"></a>

## FVirtualHeightfieldMeshVertexFactory::FVirtualHeightfieldMeshVertexFactory

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 132 · function

```
FVirtualHeightfieldMeshVertexFactory::FVirtualHeightfieldMeshVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,const FVirtualHeightfieldMeshVertexFactoryParameters & InParams)
```

AST · строки 132–137

```
133 Инициализирует — : FVertexFactory(InFeatureLevel) , Params(InParams)
136 Записывает в IndexBuffer значение new FVirtualHeightfieldMeshIndexBuffer(InParams.NumQuadsPerTileSide)
```

<a id="sym-352993"></a>

## FVirtualHeightfieldMeshVertexFactory::~FVirtualHeightfieldMeshVertexFactory

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 139 · function

```
FVirtualHeightfieldMeshVertexFactory::~FVirtualHeightfieldMeshVertexFactory()
```

AST · строки 139–142

```
141 Операция — delete IndexBuffer
```

<a id="sym-352994"></a>

## FVirtualHeightfieldMeshVertexFactory::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 144 · function

```
void FVirtualHeightfieldMeshVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 144–177

```
146 Записывает в UniformBuffer значение FVirtualHeightfieldMeshVertexFactoryBufferRef::CreateUniformBufferImmediate(Params, UniformBuffer_MultiFrame)
148 Вызывает IndexBuffer->InitResource(RHICmdList)
150 Объявляет — FVertexStream NullVertexStream;
151 Записывает в NullVertexStream.VertexBuffer значение nullptr
152 Записывает в NullVertexStream.Stride значение 0
153 Записывает в NullVertexStream.Offset значение 0
154 Записывает в NullVertexStream.VertexStreamUsage значение EVertexStreamUsage::ManualFetch
156 Вызывает check(Streams.Num() == 0)
157 Вызывает Streams.Add(NullVertexStream)
159 Объявляет — FVertexDeclarationElementList Elements;
162 Ветка препроцессора — #if 0
163   Объявляет — const bool bCanUseGPUScene = UseGPUScene(GMaxRHIShaderPlatform, GMaxRHIFeatureLevel);
166   Объявляет — const uint8 Index = static_cast<uint8>(EVertexInputStreamType::Default);
167   Записывает в PrimitiveIdStreamIndex[Index] значение -1
168   Если (GetType()->SupportsPrimitiveIdStream() && bCanUseGPUScene)
171     Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&GPrimitiveIdDummy, 0, 0, sizeof(uint32), VET_UInt, EVertexStreamUsage::Instancing), 13))
172     Записывает в PrimitiveIdStreamIndex[Index] значение Elements.Last().StreamIndex
176 Вызывает InitDeclaration(Elements)
```

<a id="sym-352995"></a>

## FVirtualHeightfieldMeshVertexFactory::ReleaseRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 179 · function

```
void FVirtualHeightfieldMeshVertexFactory::ReleaseRHI()
```

AST · строки 179–189

```
181 Вызывает UniformBuffer.SafeRelease()
183 Если (IndexBuffer)
185   Вызывает IndexBuffer->ReleaseResource()
188 Вызывает FVertexFactory::ReleaseRHI()
```

<a id="sym-352996"></a>

## FVirtualHeightfieldMeshVertexFactory::ShouldCompilePermutation

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 191 · function

```
bool FVirtualHeightfieldMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 191–199

```
194 Если (!IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
196   Возвращает false
198 Возвращает (Parameters.MaterialParameters.MaterialDomain == MD_Surface && Parameters.MaterialParameters.bIsUsedWithVirtualHeightfieldMesh) || Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-352997"></a>

## FVirtualHeightfieldMeshVertexFactory::ModifyCompilationEnvironment

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 201 · function

```
void FVirtualHeightfieldMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 201–213

```
203 Вызывает OutEnvironment.SetDefine(TEXT("VF_VIRTUAL_HEIGHFIELD_MESH"), 1)
204 Ветка препроцессора — #if 0
205   Объявляет — const bool bUseGPUSceneAndPrimitiveIdStream = Parameters.VertexFactoryType->SupportsPrimitiveIdStream() && UseGPUScene(Parameters.Platform, GetMaxSupportedFeatureLevel(Parameters.Platform)) // TODO: support GPUScene on mobile && !IsMobilePlatform(Parameters.Platform);
211   Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bUseGPUSceneAndPrimitiveIdStream)
```

<a id="sym-352998"></a>

## FVirtualHeightfieldMeshVertexFactory::ValidateCompiledResult

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.cpp, строка 215 · function

```
void FVirtualHeightfieldMeshVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

AST · строки 215–225

```
217 Ветка препроцессора — #if 0
218   Если (Type->SupportsPrimitiveIdStream() && UseGPUScene(Platform, GetMaxSupportedFeatureLevel(Platform)) && ParameterMap.ContainsParameterAllocation(FPrimitiveUniformShaderParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
222     Вызывает OutErrors.AddUnique(*FString::Printf(TEXT("Shader attempted to bind the Primitive uniform buffer even though Vertex Factory %s computes a PrimitiveId per-instance.  This will break auto-instancing.  Shaders should use GetPrimitiveData(Parameters).Member instead of Primitive.Member."), Type->GetName()))
```

<a id="sym-352999"></a>

## FVirtualHeightfieldMeshIndexBuffer::FVirtualHeightfieldMeshIndexBuffer

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 51 · function

```
FVirtualHeightfieldMeshIndexBuffer::FVirtualHeightfieldMeshIndexBuffer(int32 InNumQuadsPerSide)
```

AST · строки 51–53

```
52 Инициализирует — : NumQuadsPerSide(InNumQuadsPerSide)
53 Пустое тело функции.
```

<a id="sym-353000"></a>

## FVirtualHeightfieldMeshIndexBuffer::InitRHI

Plugins/Experimental/VirtualHeightfieldMesh/Source/VirtualHeightfieldMesh/Private/VirtualHeightfieldMeshVertexFactory.h, строка 55 · prototype

```
void FVirtualHeightfieldMeshIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0353.md#sym-352982)

